# syntax=docker/dockerfile:1
#
# Build and test image for the Rust client. The host needs only Docker — no
# rustup, no cargo, no toolchain download.
FROM rust:1.100-alpine

# The alpine image has no C toolchain; a crate that later pulls in a native
# dependency would fail to link without one.
RUN apk add --no-cache musl-dev

# clippy and rustfmt ship as separate components.
RUN rustup component add clippy rustfmt

ENV CARGO_TERM_COLOR=always \
    CARGO_INCREMENTAL=0

WORKDIR /src

# Manifests first so the dependency layer caches; there are no dependencies
# yet, but this keeps the shape correct once there are.
COPY Cargo.toml ./

COPY . .

# Formatting is checked, not applied; clippy runs with warnings as errors so a
# lint cannot rot in the tree; then the tests.
RUN cargo fmt --check \
    && cargo clippy --all-targets -- -D warnings \
    && cargo test --all-targets

CMD ["cargo", "test", "--all-targets"]
