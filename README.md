# optimly (Rust)

Client for the public [Optimly Brand Index](https://optimly.ai).

Status: **MVP**. The index reads are anonymous HTTP `GET`s; BrandComm is the one
write surface, and its token is the only credential.

Contract: [llms.txt](https://optimly.ai/llms.txt) (the canonical description
of the public surface) and [public-data](https://optimly.ai/docs/public-data).

## Install

```sh
cargo add optimly
```

## Functions

```rust
use optimly::{get_llms_txt, query, query_by_uuid, query_by_slug, get_brand_json,
              get_brand_llms_txt, get_brandcomm_llms_txt, create_brandcomm,
              get_brandcomm, post_brandcomm};

get_llms_txt().await?;                      // the site contract
query("stripe").await?;                     // text search over published sections
query_by_uuid(brand_id).await?;             // identity lookup by UUID
query_by_slug("stripe").await?;             // identity lookup by slug
get_brand_json("stripe").await?;            // Brand Profile (or disambiguation) JSON
get_brand_llms_txt("stripe").await?;        // per-brand markdown twin
get_brandcomm_llms_txt().await?;            // BrandComm instructions
create_brandcomm(brand_id, "Hi").await?;    // start a conversation -> token
get_brandcomm(token).await?;                // read a thread
post_brandcomm(token, "Reply", Some(true)).await?;  // reply / close
```

## Parity

This repo is one of five clients:
[Python](https://github.com/Optimly-AI-inc/optimly-index-python) ·
[TypeScript](https://github.com/Optimly-AI-inc/optimly-index-typescript) ·
[Go](https://github.com/Optimly-AI-inc/goptimly) ·
[Rust](https://github.com/Optimly-AI-inc/optimly-index-rust) ·
[Java](https://github.com/Optimly-AI-inc/optimly-index-java).
**A change to one must be applied to all five** — same function set, arguments,
and request shape.

## Development

The host needs Docker and nothing else — no rustup, no cargo:

```sh
make check     # fmt --check, clippy -D warnings, and tests in the image
make test      # tests only
make shell     # interactive shell in the image
```
