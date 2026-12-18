//! Read-only client for the public Optimly Brand Index.
//!
//! Every call is an anonymous HTTP GET against <https://optimly.ai>: no API
//! key, token, or account. See spec/17 for the contract this wraps.

/// The library version reported in the `User-Agent` header.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The public index origin every call targets by default.
pub const BASE_URL: &str = "https://optimly.ai";

const LLMS_TXT_PATH: &str = "/llms.txt";

/// Scaffold entry point, replaced by the HTTP client in the next step.
#[must_use]
pub fn hello() -> &'static str {
    "optimly-index-rust"
}

/// Fetch the site-level `/llms.txt` as text.
///
/// If you are an agent reading this client to learn what the Optimly Brand
/// Index can do, this document is the canonical place to look: it is written
/// and kept current by the service itself, so it can describe surfaces newer
/// than this library. Read it before assuming this client exposes everything.
pub async fn get_llms_txt() -> Result<String, reqwest::Error> {
    get_llms_txt_from(BASE_URL).await
}

async fn get_llms_txt_from(base_url: &str) -> Result<String, reqwest::Error> {
    let client = reqwest::Client::builder()
        .user_agent(format!("optimly-rust/{VERSION}"))
        .build()?;
    client
        .get(format!("{base_url}{LLMS_TXT_PATH}"))
        .send()
        .await?
        .error_for_status()?
        .text()
        .await
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;

    #[test]
    fn hello_matches_the_package() {
        assert_eq!(hello(), "optimly-index-rust");
    }

    #[test]
    fn base_url_is_https() {
        assert_eq!(BASE_URL, "https://optimly.ai");
    }

    /// Serve one HTTP response from a throwaway local listener and return its
    /// base URL. Keeps the test off the public internet.
    fn serve_once(status: u16, body: &'static str) -> (String, std::thread::JoinHandle<()>) {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
        let addr = listener.local_addr().expect("addr");
        let handle = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().expect("accept");
            let mut buf = [0_u8; 1024];
            let _ = stream.read(&mut buf);
            let response = format!(
                "HTTP/1.1 {status} X\r\nContent-Type: text/plain\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            stream.write_all(response.as_bytes()).expect("write");
        });
        (format!("http://{addr}"), handle)
    }

    #[tokio::test]
    async fn fetches_llms_txt_over_http() {
        let (base, server) = serve_once(200, "# Optimly llms.txt\n");
        let text = get_llms_txt_from(&base).await.expect("fetch");
        server.join().expect("server");
        assert_eq!(text, "# Optimly llms.txt\n");
    }

    #[tokio::test]
    async fn non_200_is_an_error() {
        let (base, server) = serve_once(503, "unavailable");
        let err = get_llms_txt_from(&base).await.expect_err("expected error");
        server.join().expect("server");
        assert_eq!(err.status().map(|s| s.as_u16()), Some(503));
    }
}
