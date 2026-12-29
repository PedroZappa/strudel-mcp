# strudel-mcp

A standalone Model Context Protocol server that exposes Strudel language
intelligence: documentation lookup, structural inspection, diagnostics and
formatting. It reuses Strudel Atlas, tree-sitter-strudel, strudel-lsp-server
and strudel-formatter rather than duplicating their behavior.

Status: `v0.2.1` is released from `main` with the Linux x64 archive; Phases 0–6
and R-10–R-17 are closed. Current pins are `strudel-atlas =0.2.1`,
`tree-sitter-strudel =3.0.2`, `strudel-lsp-server@1.9.4` and
`strudel-formatter@0.3.1`; ubuntu-latest CI runs `make verify` on every push
and pull request. The stdio server exposes 14 tools, a bounded Atlas
resource namespace, 3 opt-in session context resources and 9 tool-grounded
prompts, including Tier 2 LSP tools, Tier 3 live context and Tier 4 A1 opt-in
muted pattern events. Real npm-backed integration tests cover the LSP and
formatter. An opt-in OpenCode compatibility wizard is available but is not
part of the test gate. Outstanding work is tracked in [`ROADMAP.md`](ROADMAP.md).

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
