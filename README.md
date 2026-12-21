# strudel-mcp

A standalone Model Context Protocol server that exposes Strudel language
intelligence: documentation lookup, structural inspection, diagnostics and
formatting. It reuses Strudel Atlas, tree-sitter-strudel, strudel-lsp-server
and strudel-formatter rather than duplicating their behavior.

Status: Phases 0–5 complete. The stdio server exposes six tools, a bounded Atlas
resource namespace and six tool-grounded prompts. Real npm-backed integration
tests cover the LSP and formatter. An opt-in OpenCode compatibility wizard is
available but is not part of the test gate.

## Workspace

| Crate | Responsibility |
|---|---|
| `strudel-core` | MCP-independent domain models, error taxonomy and integration traits |
| `strudel-integrations` | Backend configuration and, in later phases, adapters to Strudel tooling |
| `strudel-mcp` | MCP tool schemas and, in later phases, protocol handlers and the binary |

## Development

```sh
cargo fmt -p strudel-core -p strudel-integrations -p strudel-mcp -- --check
cargo check --workspace --all-targets --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
```

The authoritative specification is [`AGENTS.md`](AGENTS.md); outstanding work
is in [`ROADMAP.md`](ROADMAP.md); architecture and decisions are under
[`docs/`](docs/).

## License

AGPL-3.0-only. See [`LICENSE`](LICENSE).
