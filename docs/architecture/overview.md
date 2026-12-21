# Architecture and ecosystem investigation (Phase 0)

Status: investigation and proposal. Nothing in this document describes
implemented functionality. All Phase 0 work was read-only: no external
repository was modified and no dependency was installed. Detailed evidence is
in `docs/integrations/`. This document owns architecture detail; the living
index of outstanding work is [`ROADMAP.md`](../../ROADMAP.md), and the closed
Phase 0 record is in
[`docs/archive/ROADMAP-2026-12-21.md`](../archive/ROADMAP-2026-12-21.md).

## 1. Repository starting point

`strudel-mcp` contains only `AGENTS.md` and `.git`; `main` has no commits.
There is no prior code, workspace manifest, or configuration to preserve.

Toolchain: `rustc`/`cargo` 1.100.1 (Arch Linux packages). `rustup` is not
installed, so a `rust-toolchain.toml` would not be honored on this machine.
Record the MSRV as `rust-version = "1.88"` in `Cargo.toml` instead. `cargo fmt`,
`clippy`, and `test` are available.

## 2. Protocol and SDK findings

| Topic | Finding | Consequence |
|---|---|---|
| Latest MCP spec | `2026-07-28` | Stateless core; protocol version and client capabilities travel in every request `_meta`; `resultType` on results; `server/discover` for capability discovery. |
| Official Rust SDK | `rmcp` 3.16.0, MSRV 1.88, edition 2024, Apache-2.0 | Use it; do not hand-roll JSON-RPC. It implements `2026-07-28` and remains compatible with `2025-11-25` and earlier. |
| Lifecycle | `rmcp` server handles both `initialize` and `server/discover` by default; `supported_protocol_versions()` can narrow the set | No custom lifecycle code is needed. AGENTS.md's "correct initialization and lifecycle" requirement is satisfied by the SDK. |
| stdio | `transport-io` feature; `(stdin(), stdout())` | stdout reserved for JSON-RPC; all logging to stderr via `tracing`. |
| Tools | `#[tool_router]`, `#[tool_handler]`, `Parameters<T: JsonSchema>` | Typed input/output schemas generated as JSON Schema 2020-12. |
| Errors | `Ok(CallToolResult::error(..))` for tool-level failures; `Err(McpError)` for unroutable protocol errors | Domain errors must map explicitly; never convert failures into successful-looking results. |
| chrono | `chrono` is a default feature; SDK README cites RUSTSEC-2026-0543 | Use `default-features = false` with explicit features. |
| OpenCode | V2 config uses `mcp.servers.<name>` with `type: "local"` and a `command` array; default protocol probes `server/discover`, falling back to legacy `initialize`; Code Mode is default | Supporting `server/discover` avoids a failed probe and an extra short-lived process. Name tools with the `strudel_` prefix; OpenCode renders them as `strudel_<tool>`. |

AGENTS.md was written with an older lifecycle model in mind. The newer spec
does not change the project's goals; it means the server should be stateless
and should answer `server/discover`.

## 3. Ecosystem capability map

| Component | Form | License | Reusable for | Main limitation |
|---|---|---|---|---|
| `strudel-atlas` 0.1.0 | Rust lib + `atlas` CLI; path dependency only | **None declared** | Authoritative docs, typed entities, ranked search, examples | No license; not published; `Atlas::open` needs runtime `data/`; no embedded dataset API |
| `tree-sitter-strudel` 2.1.1 | Published Rust crate + npm/PyPI/Swift bindings | **AGPL-3.0-only** | Structural parsing, mini-notation CST, queries | No semantics; known JS syntax gaps; copyleft obligations |
| `strudel-lsp-server` 1.5.0 | Published npm binary, stdio LSP | **AGPL-3.0-only** | Diagnostics, hover, completion, signature help, symbols, formatting façade | Node 24/26 required; no raw mini AST or full semantic JSON over LSP; no custom methods |
| `strudel-formatter` 0.1.0 | Published npm CommonJS library | **AGPL-3.0-only** | `strudel_format` | No CLI/JSON transport; Node adapter required; pins parser 2.0.3 |

What exists and can be reused: Atlas's knowledge model, entity data, and
ranking; tree-sitter's grammar, CST, queries, and corpus; the LSP's analysis
pipeline and documented protocol; the formatter's rules, config, and 51
fixture triples.

What must be implemented here: the MCP protocol layer, domain types and error
model, integration adapters, a thin Node adapter for the formatter, a thin
lookup adapter over embedded Atlas JSON, any ID/alias index that `Atlas` cannot
provide without a data root, and tests.

What does **not** exist and should not be invented: an embedded-dataset API in
Atlas, a headless JSON command for mini-notation AST, a formatter CLI, a root
library export in the LSP package, or a published Atlas crate.

## 4. Architectural decisions

### 4.1 Layering

Keep MCP at the outside. Four layers, with dependencies pointing inward:

1. **Domain** (`strudel-core`): request/response models, error taxonomy,
   integration traits, value types. No `rmcp`, `tokio`, or Node concepts.
2. **Integrations** (`strudel-integrations`): adapters that implement the
   traits using Atlas, tree-sitter, the LSP subprocess, and the formatter
   bridge. Owns all child-process lifecycle and offset conversion.
3. **MCP protocol** (`strudel-mcp`): tool/resource/prompt registration and
   mapping between domain errors and MCP results.
4. **Runtime**: binary entry point, transports, configuration, logging.

Use three crates; do not add one per integration. Integration adapters are
modules inside `strudel-integrations`, behind traits, so they can be replaced
or disabled independently. MCP-specific types must not leak into the domain
layer. `schemars::JsonSchema` on domain request/response types is acceptable
because it is a generic JSON Schema facility, not an MCP type.

### 4.2 Standalone binary vs runtime data root

Two viable Atlas modes:

- **A — embedded generated JSON.** `include_str!` the committed
  `generated/dataset.json`, deserialize to `Vec<Entity>`, and use
  `search::search_entities`. Standalone binary; needs a small ID/alias/
  relationship adapter; distributes a copy of a generated artifact.
- **B — `Atlas::open(data_root)`.** Full convenience API and raw fields, but
  the installed binary must find `data/` and `sources/` at runtime.

Owner decisions: **A** (embedded generated JSON) and a **path dependency** to
`../strudel-atlas` for development (D-03). Atlas is now AGPL-3.0-only, so
embedding is permitted subject to AGPL compliance. Publication or vendoring is
still required before release. See `docs/architecture/decisions.md`.

### 4.3 Language-intelligence subprocesses

Decision: keep milestone 1 Rust-only — Atlas and tree-sitter, no Node. Introduce
the LSP subprocess only for diagnostics/explain tools and the Node formatter
bridge only for `strudel_format`. Every subprocess stays behind a trait, so a
missing Node runtime degrades only the tools that need it.

### 4.4 Dependency sources

- `rmcp`: crates.io, explicit feature set, lockfile committed.
- `tree-sitter` / `tree-sitter-strudel`: crates.io, exact pins
  (`=0.25.10` / `=2.1.1`) per upstream compatibility policy.
- `strudel-atlas`: path dependency `../strudel-atlas` for development (D-03
  reopened). Do not assume crates.io availability; choose publication or
  vendoring before release.
- LSP/formatter: npm packages pinned exactly (`1.5.0` / `0.1.0`) if and when
  those tools are enabled; installation requires explicit approval.

### 4.5 Protocol posture

Let `rmcp` negotiate both `2026-07-28` and `2025-11-25` by default. Answer
`server/discover` through the SDK's default handler. Narrow
`supported_protocol_versions()` only if a tool relies on a 2026-only feature.
Do not implement tasks, subscriptions, elicitation, or skills in the first
release.

## 5. Proposed workspace

```text
strudel-mcp/
├── Cargo.toml                  # virtual workspace, resolver = "3"
├── Cargo.lock                  # committed
├── README.md
├── LICENSE                     # pending D-01 license decision
├── CHANGELOG.md
├── docs/
│   ├── architecture/
│   │   ├── overview.md         # this document
│   │   ├── shared-intelligence-api.md
│   │   └── decisions.md
│   ├── integrations/
│   │   ├── strudel-atlas.md
│   │   ├── strudel-lsp.md
│   │   ├── tree-sitter.md
│   │   ├── mini-notation.md
│   │   └── formatter.md
│   ├── protocol/
│   │   └── tools.md
│   └── development/
│       └── testing.md
├── crates/
│   ├── strudel-core/
│   │   └── src/{lib.rs,model.rs,error.rs,traits.rs}
│   ├── strudel-integrations/
│   │   ├── src/{lib.rs,atlas.rs,tree_sitter.rs,lsp.rs,formatter.rs}
│   │   └── resources/           # Node bridge script when formatter is enabled
│   └── strudel-mcp/
│       └── src/{main.rs,server.rs,tools.rs,resources.rs}
├── tests/
│   ├── protocol/
│   ├── tools/
│   └── integration/
└── examples/
    └── opencode/                # documented OpenCode config snippet
```

Create only what a phase actually uses; the tree above is the target, not a
requirement to create empty files now.

### Per-crate dependencies (proposed)

`strudel-core`: `serde`, `serde_json`, `thiserror`, `schemars`.

`strudel-integrations`: `strudel-core`, `strudel-atlas` (path),
`tree-sitter = "=0.25.10"`, `tree-sitter-strudel = "=2.1.1"`, `tokio`
(process/IO for later adapters), `tracing`.

`strudel-mcp`: `strudel-core`, `strudel-integrations`, `rmcp` with
`default-features = false, features = ["base64", "macros", "server", "transport-io"]`,
`tokio`, `tracing`, `tracing-subscriber` (stderr only), `serde_json`, `anyhow`
for the binary entry point.

## 6. Shared intelligence interfaces

Defined in `strudel-core`; see `docs/architecture/shared-intelligence-api.md`
for signatures and error mapping. In brief:

- `DocumentationSource`: lookup/get/find-examples over Atlas entities.
- `SyntaxParser`: parse source into a MCP-independent structured tree with
  byte-span diagnostics and coverage metadata.
- `LanguageAnalyzer`: diagnostics/explain via the LSP subprocess.
- `Formatter`: format/check via the Node bridge.
- Reserved: `MiniNotationParser` for a future upstream headless adapter; no
  implementation in milestone 1.

Key invariant: offset units are explicit. Tree-sitter uses byte offsets; LSP and
the formatter use UTF-16 code units. Conversion happens inside adapters.

## 7. First tool schemas and milestone

See `docs/protocol/tools.md`. With Atlas licensed AGPL-3.0-only and a path
dependency approved for development, the first milestone implements **two**
functional tools, as AGENTS.md Phase 2 expected:

1. `strudel_lookup` — ranked documentation search over embedded Atlas data.
2. `strudel_inspect` — structural parse via tree-sitter, including
   mini-notation CST and syntax diagnostics.

Exit criteria for milestone 1 (Phase 2):

- Workspace builds with `cargo build --locked` and passes `cargo test`,
  `cargo clippy -- -D warnings`, and `cargo fmt --check`.
- Server answers `server/discover` and legacy `initialize`, lists both tools
  with generated JSON schemas, and calls them over stdio.
- stdout contains only JSON-RPC; diagnostics go to stderr.
- Malformed requests, unknown tools, empty queries/source, and oversized
  payloads are handled with documented error shapes.
- Real OpenCode discovery is verified with a local `mcp.servers` entry.
- Tests distinguish in-process protocol checks from real stdio checks.
- Project carries AGPL-3.0-only license metadata and notices.

`strudel_validate` starts as a syntax-only projection of `strudel_inspect`;
it gains semantic diagnostics when the LSP adapter lands. `strudel_format`
waits for the Node bridge. `strudel_parse_mini` with token/AST output waits for
an upstream headless adapter.

## 8. Testing strategy

See `docs/development/testing.md`. Summary: unit tests for domain models and
serialization; protocol tests with in-process transports; stdio integration
tests against the built binary; adapter tests using sibling fixtures; real
client verification with OpenCode; baselines before performance claims; no
tests weakened to pass.

## 9. Roadmap (dependencies and blockers)

| Phase | Content | Depends on / blocked by |
|---|---|---|
| 0 — investigation | This document set | Complete |
| 1 — architecture and contracts | Workspace manifests, domain types, error model, traits, tool schemas, test infrastructure | D-01/D-02/D-03/D-04/D-07 decided; D-05/D-06 working assumptions |
| 2 — minimal server | `rmcp` stdio server, discovery/initialize, `strudel_lookup`, `strudel_inspect`, structured errors, protocol tests | Path dependency to local Atlas; AGPL notices in place |
| 3 — language intelligence | LSP adapter: `strudel_validate`, `strudel_diagnostics`, `strudel_explain`; formatter bridge | Explicit npm install approval, Node 24/26, D-06 |
| 4 — Atlas resources | Resource namespace, targeted reads, provenance surfacing | Surface recorded source attribution |
| 5 — AI workflows | Prompt library grounded in the tools | Phases 2–4 |
| 6 — distribution | Release builds, cross-platform checks, config docs, changelog | D-04 legal review, D-03 publication/vendoring, AGPL notices |
| 7 — advanced | Neovim context bridge, runtime integration, mini AST | Upstream headless adapter; not on critical path |

Completed phases must be archived and reduced to a one-line index when the
repository adopts a ROADMAP.md; there is none today.

## 10. Decision summary and remaining owner actions

- **D-01 — resolved:** Atlas is explicitly AGPL-3.0-only (LICENSE, Cargo.toml,
  README, commit `91075fa`, now on `origin/main`). Embedding and redistribution
  are permitted under AGPL terms; notices and source availability must be
  preserved.
- **D-02 — decided: embed generated JSON**, kept generated and version-recorded.
- **D-03 — reopened and decided:** path dependency to `../strudel-atlas` for
  development. Publication or vendoring must be settled before release.
- **D-04 — decided:** link the parser and use subprocesses for LSP/formatter;
  legal review before release is still outstanding.
- **D-07 — decided:** `strudel-mcp` is AGPL-3.0-only.
- **D-08 — resolved upstream:** commit `0967b9f` fills `sources/sources.json`
  with 14 records, all `AGPL-3.0-or-later` with attribution. Preserve that
  attribution in tool output and release notices.
- **D-05 / D-06 — working assumptions:** disable `chrono`; keep Node out of
  milestone 1. Object if either should change.

Phase 0 is complete and the architecture decisions needed for Phase 1 are
settled. Implementation has **not** started; it requires your explicit go-ahead.
