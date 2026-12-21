.PHONY: help fmt fmt-check check clippy test build-release package verify

# Formatting is scoped to the workspace crates: `cargo fmt --all` also reaches
# the external Atlas path dependency, which is owned by another repository.
CRATES := -p strudel-core -p strudel-integrations -p strudel-mcp

help: ## Show available targets
	@grep -E '^[a-zA-Z_-]+:.*?## .*$$' $(MAKEFILE_LIST) | sort | awk 'BEGIN {FS = ":.*?## "}; {printf "%-16s %s\n", $$1, $$2}'

fmt: ## Format the three workspace crates
	cargo fmt $(CRATES)

fmt-check: ## Check formatting without writing files
	cargo fmt $(CRATES) -- --check

check: fmt-check ## Run the full local gate (format, check, clippy, test)
	cargo check --workspace --all-targets --locked
	cargo clippy --workspace --all-targets --locked -- -D warnings
	cargo test --workspace --locked

clippy: ## Lint with warnings denied
	cargo clippy --workspace --all-targets --locked -- -D warnings

test: ## Run all workspace tests
	cargo test --workspace --locked

build-release: ## Build the release binary
	cargo build --release --locked -p strudel-mcp

package: build-release ## Stage a distributable directory under dist/
	mkdir -p dist/strudel-mcp/examples/opencode
	mkdir -p dist/strudel-mcp/resources
	install -m 755 target/release/strudel-mcp dist/strudel-mcp/
	install -m 644 LICENSE THIRD_PARTY_NOTICES.md README.md CHANGELOG.md package.json package-lock.json dist/strudel-mcp/
	install -m 644 examples/opencode/opencode.jsonc dist/strudel-mcp/examples/opencode/
	install -m 644 docs/development/release-notes-template.md dist/strudel-mcp/RELEASE_NOTES.md
	install -m 644 crates/strudel-integrations/resources/formatter_bridge.js dist/strudel-mcp/resources/

verify: check build-release ## Run the gate and build the release binary
