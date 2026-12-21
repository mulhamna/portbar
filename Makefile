.DEFAULT_GOAL := help
.PHONY: help build run cli test check release bundle clean smoke

help: ## Show available commands
	@awk -F ':.*## ' '/^[a-z-]+:.*## / {printf "  %-12s %s\n", $$1, $$2}' $(MAKEFILE_LIST)

build: ## Build the desktop app and CLI
	cargo build --locked --workspace

run: ## Run PortBar
	cargo run --locked -p portbar

cli: ## Run just the CLI, e.g. make cli ARGS="--all --json"
	cargo run --locked -p portbar-cli -- $(ARGS)

test: ## Run Rust and UI tests
	cargo test --locked --workspace
	node --test tests/ui*.mjs

check: ## Format check, lint, test and build
	cargo fmt --all -- --check
	cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
	$(MAKE) test
	$(MAKE) build

smoke: build ## Check the scanner against an ephemeral loopback listener
	python3 scripts/smoke.py

release: ## Build optimized binaries
	cargo build --locked --workspace --release

bundle: ## Package the desktop app and CLI for distribution
	bash scripts/package.sh

clean: ## Remove Cargo build output
	cargo clean
