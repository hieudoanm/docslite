.PHONY: build release run test lint clippy fmt fmt-check ci install clean

CARGO ?= cargo

build: ## Debug build (workspace)
	$(CARGO) build

release: ## Release build of the docslite CLI
	$(CARGO) build --release -p docslite-cli

run: release ## Run docslite: make run -- --db app.db.json find users
	./target/release/docslite $(ARGS)

test: ## Run workspace tests
	$(CARGO) test --workspace

lint: clippy ## Alias for clippy

clippy: ## Clippy with warnings denied
	$(CARGO) clippy --workspace --all-targets -- -D warnings

fmt: ## Format all Rust code
	$(CARGO) fmt --all

fmt-check: ## Verify formatting (CI check)
	$(CARGO) fmt --all -- --check

ci: ## Reproduce the CI flow locally
	$(CARGO) fmt --all -- --check
	$(CARGO) clippy --workspace --all-targets -- -D warnings
	$(CARGO) test --workspace

install: release ## Install docslite to ~/.local/bin
	./scripts/install-local.sh

clean: ## Remove build outputs
	$(CARGO) clean
