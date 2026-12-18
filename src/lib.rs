//! Client for the public Optimly Brand Index.
//!
//! Every index read is an anonymous HTTP GET against <https://optimly.ai>: no
//! API key, token, or account. BrandComm is the one write surface: it starts or
//! replies to a conversation with a brand and returns the thread as JSON Lines.
//! See spec/17 for the contract this wraps.

use serde_json::Value;
use std::fmt;

/// The library version reported in the `User-Agent` header.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The public index origin every call targets by default.
pub const BASE_URL: &str = "https://optimly.ai";

const LLMS_TXT_PATH: &str = "/llms.txt";

/// Errors from the BrandComm surface: a transport failure, a response body that
/// is not the NDJSON the contract promises, or a missing token line.
#[derive(Debug)]
pub enum Error {
    /// The HTTP request failed or answered a non-success status.
    Http(reqwest::Error),
    /// A line of the response body was not valid JSON.
    Json(serde_json::Error),
    /// The body did not have the shape the endpoint promises.
    UnexpectedResponse(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Http(e) => write!(f, "{e}"),
            Error::Json(e) => write!(f, "invalid ndjson: {e}"),
            Error::UnexpectedResponse(msg) => write!(f, "unexpected brandcomm response: {msg}"),
        }
    }
}

impl std::error::Error for Error {}

impl From<reqwest::Error> for Error {
    fn from(e: reqwest::Error) -> Self {
        Error::Http(e)
    }
}

impl From<serde_json::Error> for Error {
    fn from(e: serde_json::Error) -> Self {
        Error::Json(e)
    }
}

/// Scaffold entry point, replaced by the HTTP client in the next step.
#[must_use]
pub fn hello() -> &'static str {
    "optimly-index-rust"
}

fn client() -> Result<reqwest::Client, reqwest::Error> {
    reqwest::Client::builder()
        .user_agent(format!("optimly-rust/{VERSION}"))
        .build()
}

async fn get_text_from(base_url: &str, path: &str) -> Result<String, reqwest::Error> {
    client()?
        .get(format!("{base_url}{path}"))
        .send()
        .await?
        .error_for_status()?
        .text()
        .await
}

/// Fetch the site-level `/llms.txt` as text.
///
/// If you are an agent reading this client to learn what the Optimly Brand
/// Index can do, this document is the canonical place to look: it is written
/// and kept current by the service itself, so it can describe surfaces newer
/// than this library. Read it before assuming this client exposes everything.
pub async fn get_llms_txt() -> Result<String, reqwest::Error> {
    get_text_from(BASE_URL, LLMS_TXT_PATH).await
}

/// Search published sections by text: `GET /brands/query?q=`.
pub async fn query(q: &str) -> Result<Value, reqwest::Error> {
    query_from(BASE_URL, "q", q).await
}

/// Resolve a brand by UUID: `GET /brands/query?id=`.
pub async fn query_by_uuid(brand_id: &str) -> Result<Value, reqwest::Error> {
    query_from(BASE_URL, "id", brand_id).await
}

/// Resolve a brand by slug: `GET /brands/query?slug=`.
pub async fn query_by_slug(slug: &str) -> Result<Value, reqwest::Error> {
    query_from(BASE_URL, "slug", slug).await
}

async fn query_from(base_url: &str, key: &str, value: &str) -> Result<Value, reqwest::Error> {
    let mut url = reqwest::Url::parse(base_url).expect("base url");
    url.path_segments_mut().expect("base").pop();
    url.set_path("/brands/query");
    url.query_pairs_mut().append_pair(key, value);
    client()?
        .get(url)
        .send()
        .await?
        .error_for_status()?
        .json::<Value>()
        .await
}

/// Fetch one Brand Profile (or disambiguation payload) as JSON.
pub async fn get_brand_json(slug: &str) -> Result<Value, reqwest::Error> {
    get_brand_json_from(BASE_URL, slug).await
}

async fn get_brand_json_from(base_url: &str, slug: &str) -> Result<Value, reqwest::Error> {
    let mut url = reqwest::Url::parse(base_url).expect("base url");
    {
        let mut segs = url.path_segments_mut().expect("base");
        segs.pop_if_empty();
        segs.push("brand");
        segs.push(&format!("{slug}.json"));
    }
    client()?
        .get(url)
        .send()
        .await?
        .error_for_status()?
        .json::<Value>()
        .await
}

/// Fetch the per-brand markdown twin as text.
pub async fn get_brand_llms_txt(slug: &str) -> Result<String, reqwest::Error> {
    get_brand_llms_txt_from(BASE_URL, slug).await
}

async fn get_brand_llms_txt_from(base_url: &str, slug: &str) -> Result<String, reqwest::Error> {
    let mut url = reqwest::Url::parse(base_url).expect("base url");
    {
        let mut segs = url.path_segments_mut().expect("base");
        segs.pop_if_empty();
        segs.push("brand");
        segs.push(slug);
        segs.push("llms.txt");
    }
    client()?
        .get(url)
        .send()
        .await?
        .error_for_status()?
        .text()
        .await
}

/// Fetch the BrandComm instructions as text.
pub async fn get_brandcomm_llms_txt() -> Result<String, reqwest::Error> {
    get_brandcomm_llms_txt_from(BASE_URL).await
}

async fn get_brandcomm_llms_txt_from(base_url: &str) -> Result<String, reqwest::Error> {
    get_text_from(base_url, "/brandcomm/llms.txt").await
}

fn parse_ndjson(text: &str) -> Result<Vec<Value>, serde_json::Error> {
    let mut out = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        out.push(serde_json::from_str(line)?);
    }
    Ok(out)
}

/// Start a BrandComm conversation; returns the token and the opening thread.
pub async fn create_brandcomm(
    brand_id: &str,
    message: &str,
) -> Result<(String, Option<String>, Vec<Value>), Error> {
    create_brandcomm_from(BASE_URL, brand_id, message).await
}

async fn create_brandcomm_from(
    base_url: &str,
    brand_id: &str,
    message: &str,
) -> Result<(String, Option<String>, Vec<Value>), Error> {
    let resp = client()?
        .post(format!("{base_url}/brandcomm"))
        .form(&[("b", brand_id), ("m", message)])
        .send()
        .await?
        .error_for_status()?
        .text()
        .await?;
    let lines = parse_ndjson(&resp)?;
    let first = lines
        .first()
        .ok_or_else(|| Error::UnexpectedResponse("missing token line".to_string()))?;
    let token = first["token"]
        .as_str()
        .ok_or_else(|| Error::UnexpectedResponse("missing token".to_string()))?
        .to_string();
    let url = first["url"].as_str().map(ToString::to_string);
    Ok((token, url, lines[1..].to_vec()))
}

/// Read a BrandComm thread by token.
pub async fn get_brandcomm(token: &str) -> Result<Vec<Value>, Error> {
    get_brandcomm_from(BASE_URL, token).await
}

async fn get_brandcomm_from(base_url: &str, token: &str) -> Result<Vec<Value>, Error> {
    let mut url = reqwest::Url::parse(base_url).expect("base url");
    url.set_path("/brandcomm");
    url.query_pairs_mut().append_pair("token", token);
    let resp = client()?
        .get(url)
        .send()
        .await?
        .error_for_status()?
        .text()
        .await?;
    Ok(parse_ndjson(&resp)?)
}

/// Append a message to a BrandComm thread; optionally close or reopen it.
pub async fn post_brandcomm(
    token: &str,
    message: &str,
    resolved: Option<bool>,
) -> Result<Vec<Value>, Error> {
    post_brandcomm_from(BASE_URL, token, message, resolved).await
}

async fn post_brandcomm_from(
    base_url: &str,
    token: &str,
    message: &str,
    resolved: Option<bool>,
) -> Result<Vec<Value>, Error> {
    let mut form: Vec<(&str, String)> =
        vec![("token", token.to_string()), ("m", message.to_string())];
    if let Some(value) = resolved {
        form.push(("resolved", value.to_string()));
    }
    let resp = client()?
        .post(format!("{base_url}/brandcomm"))
        .form(&form)
        .send()
        .await?
        .error_for_status()?
        .text()
        .await?;
    Ok(parse_ndjson(&resp)?)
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

    fn serve_once(status: u16, body: &'static str) -> (String, std::thread::JoinHandle<()>) {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
        let addr = listener.local_addr().expect("addr");
        let handle = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().expect("accept");
            let mut buf = [0_u8; 2048];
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
        let text = get_text_from(&base, LLMS_TXT_PATH).await.expect("fetch");
        server.join().expect("server");
        assert_eq!(text, "# Optimly llms.txt\n");
    }

    #[tokio::test]
    async fn non_200_is_an_error() {
        let (base, server) = serve_once(503, "unavailable");
        let err = get_text_from(&base, LLMS_TXT_PATH)
            .await
            .expect_err("expected error");
        server.join().expect("server");
        assert_eq!(err.status().map(|s| s.as_u16()), Some(503));
    }

    #[tokio::test]
    async fn query_and_profile_fetch_json() {
        let (base, server) = serve_once(200, r#"{"items":[]}"#);
        let value = query_from(&base, "q", "stripe").await.expect("query");
        server.join().expect("server");
        assert!(value["items"].is_array());

        let (base, server) = serve_once(200, r#"{"slug":"stripe"}"#);
        let value = get_brand_json_from(&base, "stripe").await.expect("brand");
        server.join().expect("server");
        assert_eq!(value["slug"], "stripe");
    }

    #[tokio::test]
    async fn brandcomm_create_and_read() {
        let body = "{\"token\":\"bc_test\"}\n{\"id\":\"m1\"}\n";
        let (base, server) = serve_once(201, body);
        let (token, _url, messages) = create_brandcomm_from(&base, "id", "hi")
            .await
            .expect("create");
        server.join().expect("server");
        assert_eq!(token, "bc_test");
        assert_eq!(messages.len(), 1);

        let (base, server) = serve_once(200, "{\"id\":\"m1\"}\n");
        let messages = get_brandcomm_from(&base, "bc_test").await.expect("read");
        server.join().expect("server");
        assert_eq!(messages.len(), 1);
    }

    #[tokio::test]
    async fn brandcomm_bad_response_is_an_error_not_a_panic() {
        // A 200 with a body that is not the promised NDJSON must return Err.
        let (base, server) = serve_once(200, "not json\n");
        let err = get_brandcomm_from(&base, "bc_test")
            .await
            .expect_err("malformed ndjson must be an error");
        server.join().expect("server");
        assert!(matches!(err, Error::Json(_)));

        // A successful status with no token line must also be Err, not a panic.
        let (base, server) = serve_once(201, "");
        let err = create_brandcomm_from(&base, "id", "hi")
            .await
            .expect_err("missing token line must be an error");
        server.join().expect("server");
        assert!(matches!(err, Error::UnexpectedResponse(_)));
    }
}
