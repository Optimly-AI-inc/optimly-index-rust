# Every target runs in Docker. The host needs Docker and nothing else — no
# rustup, no cargo registry cache. That keeps the build reproducible and stops
# this repository from writing anything outside the checkout.
IMAGE  := optimly-index-rust-dev
DOCKER := docker
# The anonymous volume preserves the image's target/ after the checkout is
# bind-mounted over /src, so local runs reuse the image's build cache.
CARGO  := $(DOCKER) run --rm -v "$(CURDIR)":/src -v /src/target -w /src $(IMAGE)

.PHONY: help build test clippy fmt check shell clean

help: ## Show this help
	@grep -hE '^[a-zA-Z_-]+:.*?## ' $(MAKEFILE_LIST) | awk -F':.*?## ' '{printf "  %-9s %s\n", $$1, $$2}'

build: ## Build the Docker image (fmt, clippy and tests run in it)
	$(DOCKER) build -t $(IMAGE) .

test: build ## Run the tests
	$(CARGO) cargo test --all-targets

clippy: build ## Run clippy with warnings as errors
	$(CARGO) cargo clippy --all-targets -- -D warnings

fmt: build ## Check formatting (does not rewrite files)
	$(CARGO) cargo fmt --check

check: build ## The full gate CI runs
	$(CARGO) sh -c 'cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test --all-targets'

shell: build ## Interactive shell in the image
	$(DOCKER) run --rm -it -v "$(CURDIR)":/src -v /src/target -w /src $(IMAGE) sh

clean: ## Remove the local image
	-$(DOCKER) rmi $(IMAGE)
