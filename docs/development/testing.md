# Testing strategy (Phase 0 proposal)

Status: plan, not implemented. Phase 0 ran no builds or tests in this
repository because no code exists yet.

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

Expected local gate once code exists:

```sh
cargo fmt -p strudel-core -p strudel-integrations -p strudel-mcp -- --check
cargo check --workspace --all-targets --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
```

Formatting is scoped to the three workspace crates: `cargo fmt --all` also
reaches the external Atlas path dependency, whose working tree is owned by
another project and must not be reformatted here.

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

## Phase 0 verification status

Commands executed: repository and sibling directory listings, `rustc
--version`, `cargo --version`, `cargo search`/`cargo info` for publication
metadata, read-only `git status`/`git log`, and documentation fetches from
modelcontextprotocol.io, docs.rs/crates.io, and opencode.ai.

Commands not executed: `cargo build`, `cargo test`, `cargo clippy`, `cargo fmt`,
`npm install`, `npm test`, and any sibling project build. No test result in
this document is claimed as verified by execution.
