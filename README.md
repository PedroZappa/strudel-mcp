# strudel-mcp

A standalone Model Context Protocol server that exposes Strudel language
intelligence: documentation lookup, structural inspection, diagnostics and
formatting. It reuses Strudel Atlas, tree-sitter-strudel, strudel-lsp-server
and strudel-formatter rather than duplicating their behavior.

Status: Phases 0–6, R-10 and R-11–R-13 are closed; `v0.1.0` is released from
`main`. Branch `dev` adds Tier 2 LSP tools, Tier 3 opt-in session context
resources and Tier 4 A1 opt-in muted pattern events; the stdio server exposes
14 tools, a bounded Atlas resource namespace, 3 opt-in session context
resources and 9 tool-grounded prompts. Real npm-backed integration tests cover
the LSP and formatter. An opt-in OpenCode compatibility wizard is available
but is not part of the test gate. Outstanding work and operator decisions are
tracked in [`ROADMAP.md`](ROADMAP.md).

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
