# Testing strategy

Status: implemented and verified across Phases 1–5. This document owns the test
layers, fixtures and the local gate; closed phase records are in
[`docs/archive/`](../archive/).

## Principles

- Tests are part of implementation, not a final step.
- Every bug fix adds or updates a regression test that fails before the fix.
- Never weaken, skip, or delete a test, lint, or type check to make validation
  pass. Any such change needs a documented rationale and explicit approval.
- Distinguish unit tests, protocol tests, real integration tests, and mocked
  integration tests. Never present a mocked test as real integration.
- Report exactly which commands were run.

## Layers

### 1. Unit tests (`strudel-core`)

- Domain model serialization/deserialization with `serde_json`.
- Error taxonomy: every `IntegrationError` variant maps to the documented MCP
  result shape (mapping tested in `strudel-mcp`).
- Offset conversions: byte ↔ UTF-16, including non-ASCII source.
- `DocQuery` validation and limits.
- Request/response schema generation: required fields, `additionalProperties:
  false`, bounds.

Use Atlas's own `tests/fixtures/valid/*.json` (7) and `invalid/*.json` (13)
as small model fixtures, plus hand-written non-ASCII cases.

### 2. Adapter tests (`strudel-integrations`)

| Adapter | Real fixtures | Mocked cases |
|---|---|---|
| Atlas | Sibling `generated/dataset.json` or local `data/` root; 91 entities, 12 aliases | Missing/corrupt data root; oversized limit; duplicate IDs |
| tree-sitter | Selected `../tree-sitter-strdl/test/corpus` cases, `test/fixtures/mini-notation.strdl`, `test.strdl` | Depth/node caps; unparseable input; unsupported constructs |
| LSP | `../strudel-lsp-server/benchmarks/fixtures/*.strudel` driven against the real npm binary | Fake framed responses for framing/cancellation tests |
| Formatter | 51 `../strudel-formatter/tests/fixtures/*/{input,expected}.strdl` triples with config overrides | `FormatterConfigError`, `RANGE_NOT_SAFE`, child exit/restart |

Mark real and mocked tests clearly (naming, module documentation, or test
attributes). A real integration test must use the actual backend, not a fixture
that mimics its output.

Add Rust-side parse/query tests: upstream tree-sitter only tests that the
grammar loads from Rust, so behavior coverage here is not inherited.

### 3. Protocol tests (`strudel-mcp`)

- In-process transport: `server/discover`, legacy `initialize`, tool list,
  prompt/resource list, tool calls, unknown method, invalid params, malformed
  JSON-RPC, cancellation, and shutdown.
- Stdio integration: spawn the built binary and speak raw JSON-RPC over its
  stdin/stdout. Assert stdout carries only JSON-RPC and logs go to stderr.
- Generated tool schemas: `inputSchema` and `outputSchema` present, valid
  JSON Schema 2020-12, and bounded.
- Resource reads: stable URIs, bounded payloads, template expansion,
  not-found error code consistent with the negotiated protocol version.
- OpenCode compatibility: configured as a local server, tools appear and
  execute. This is a real-client check, distinct from protocol conformance.

### 4. Performance baselines

Establish before any optimization claim. Measure startup latency, discovery
latency, lookup latency, parse latency (small/medium/large), memory usage, and
behavior under repeated requests. Track p50/p95/p99, not only averages.
Do not invent thresholds; record hardware and backend versions with results.

## Command gate

Local gate:

```sh
cargo fmt --all -- --check
cargo check --workspace --all-targets --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
```

`Cargo.lock` must be committed. Modifying Git state (including `git add`,
`git commit`, and `git push`) requires explicit per-command approval. Installing
npm packages for the LSP/formatter adapters also requires approval.

## Manual compatibility wizard

Protocol conformance tests cannot verify what an agent actually sees in a real
client. After the first user-visible feature is implemented (Phase 2 tools),
ask the operator whether they want an opt-in interactive wizard to exercise
tool discovery, structured results, error rendering, Code Mode vs direct tool
listing, and resource reads in OpenCode. Do not add such a wizard to `check`,
`verify`, or CI without explicit opt-in. If created, keep its case catalog pure
and importable, print case details before and after launching the client, use
`[p]ass/[f]ail/[s]kip/[n]ote/[r]elaunch/[q]uit`, and append one JSON verdict
line per case with version, ISO timestamp, case ID, status, and optional note.

## Current verification

`make check` (`cargo fmt --all -- --check`, workspace check, Clippy
`-D warnings`, workspace tests): passed on 2026-12-22 — 50 tests passed, 0
failed, including real npm-backed LSP/formatter integration tests and raw stdio
protocol tests.

## Historical Phase 0 verification status

The section below is a historical record of Phase 0, before code existed.
Implemented phase results are in `docs/archive/PHASE-1-2026-12-21.md` through
`PHASE-5-2026-12-21.md` and `docs/archive/R-08-2026-12-21.md`.

Commands executed: repository and sibling directory listings, `rustc
--version`, `cargo --version`, `cargo search`/`cargo info` for publication
metadata, read-only `git status`/`git log`, and documentation fetches from
modelcontextprotocol.io, docs.rs/crates.io, and opencode.ai.

Commands not executed: `cargo build`, `cargo test`, `cargo clippy`, `cargo fmt`,
`npm install`, `npm test`, and any sibling project build. No test result in
that phase was claimed as verified by execution.
