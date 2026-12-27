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
| `strudel-integrations` | Backend configuration and adapters for Strudel tooling |
| `strudel-mcp` | MCP tool, resource and prompt handlers and the stdio binary |

## Development

```sh
make help
make check
make build-release
```

`make check` runs the package-scoped format check, workspace check, Clippy with
warnings denied, and all tests. `make package` stages a distributable directory
under `dist/`. Backend locations can be overridden with `STRUDEL_MCP_LSP_COMMAND`,
`STRUDEL_MCP_NODE_RUNTIME`, `STRUDEL_MCP_FORMATTER_BRIDGE`,
`STRUDEL_MCP_ATLAS_DATA_ROOT`, `STRUDEL_MCP_CONTEXT_FILE` and the opt-in
muted runtime settings `STRUDEL_MCP_RUNTIME_ENDPOINT` /
`STRUDEL_MCP_RUNTIME_GRANT_FILE`.

See `docs/development/release.md` for the Phase 6 release plan and its open
decisions.

The authoritative specification is [`AGENTS.md`](AGENTS.md); outstanding work
is in [`ROADMAP.md`](ROADMAP.md); architecture and decisions are under
[`docs/`](docs/).

## License

AGPL-3.0-or-later. See [`LICENSE`](LICENSE).
