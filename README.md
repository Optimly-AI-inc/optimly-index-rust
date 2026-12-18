# optimly (Rust)

Read-only client for the public [Optimly Brand Index](https://optimly.ai).

Status: **scaffold**. The HTTP client lands next; today the crate only exposes
`hello()`, `BASE_URL` and `VERSION`.

## Development

The host needs Docker and nothing else — no rustup, no cargo:

```sh
make check     # fmt --check, clippy -D warnings, and tests in the image
make test      # tests only
make shell     # interactive shell in the image
```
