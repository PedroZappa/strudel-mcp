# Integration investigation: strudel-lsp-server

Status: Phase 0 read-only investigation, with dependency and version facts
updated on 2026-12-28 after the `1.9.4` upgrade. The original findings came
from the local checkout at `../strudel-lsp-server`, its docs/tests, and a
read-only npm registry metadata fetch.

## Identity and distribution

| Property | Value |
|---|---|
| Local directory | `../strudel-lsp-server` |
| npm package | `strudel-lsp-server` |
| Version | `1.9.4` (exact pin in `package.json` / `package-lock.json`) |
| License | **AGPL-3.0-or-later** |
| Language/runtime | TypeScript ESM on Node `^24 \|\| ^26`, npm `>=11 <12` |
| Binary | `strudel-lsp-server` → `dist/src/server.js` |
| Transport | stdio only; JSON-RPC with `Content-Length: N\r\n\r\n<UTF-8 JSON>` framing |
| Root library export | **none** (`main`/`exports` absent) |

Runtime dependencies are exact pins: `strudel-formatter@0.3.1`,
`tree-sitter@0.25.1`, `tree-sitter-strudel@3.0.2`,
`vscode-languageserver@11.0.1`, `vscode-languageserver-textdocument@1.0.16`.
Version `1.9.4` pins the formatter and parser upgrades, regenerates the real
corpus to 484 clean parses with 0 parser gaps, and closes the former
`filterHaps`/`register` gaps. The advertised capability matrix, configuration
keys and defaults, diagnostic codes and diagnostic sources are unchanged
(upstream ADR-192–194).
`server/` and `client/` are quarantined legacy prototypes and are not published.

## Architecture relevant to MCP

- `src/server.ts`: LSP entry point; registers all handlers and calls
  `connection.listen()`. Stdout is protocol-only; logs go to stderr.
- `src/syntax/`: tree-sitter adapter (`parse`, incremental `update`, `nodeAt`)
  loaded through `createRequire`; UTF-16 offsets.
- `src/semantic/`: parser-independent semantic engine producing scopes,
  symbols, references, inferred types, and `miniNotationArguments`.
- `src/miniNotation/`: a local, hand-written lexer and recovery AST (details
  below). `@strudel/mini` is a devDependency only, not used at runtime.
- `src/languageDatabase/`: generated metadata snapshot (`generated.js` in the
  published 1.9.4 dist; `generated.ts` in the source tree), plus curated
  runtime and Hydra facts. The pinned published artifact embeds 1,301 named
  symbol records for Strudel 1.3.0 across 17 sources.
- `src/features/`: transport-independent providers for diagnostics, hover,
  completion, signature help, navigation, symbols, formatting, semantic
  tokens, folding, inlay hints, and code actions.

## Public interfaces

### LSP over stdio (primary)

Standard methods include `textDocument/completion`, `hover`, `definition`,
`references`, `documentSymbol`, `workspace/symbol`, `formatting`,
`rangeFormatting`, `foldingRange`, `selectionRange`, `inlayHint`,
`semanticTokens/full|range|full/delta`, `prepareRename`, `rename`,
`signatureHelp`, `diagnostic` (pull), and push `publishDiagnostics`;
plus `workspace/configuration`, `didChangeConfiguration`, and
`$/cancelRequest`.

**No custom LSP methods.** The only non-standard wire detail is an additive
`range` property on the `textDocument/signatureHelp` result. Unknown methods
return `-32601`; exit code is 0 after `shutdown`+`exit`, 1 for `exit` without
`shutdown`.

There is no CLI for language queries. `scripts/*.mjs` are development/release
tools; `scripts/extract-pattern-methods.mjs` prints a fixed Pattern-method
inventory only.

### Headless library calls (code exists, no public CLI)

The same analysis used by the server can be invoked directly in Node:

```ts
const adapter = createSyntaxAdapter();
const database = createDefaultLanguageDatabase();
const catalog = createCatalogFromLanguageDatabase(database);
const engine = createSemanticEngine(catalog);
const syntax = adapter.parse({ uri, version: 1, text });
const semantic = engine.analyze(syntax);
const diagnostics = provideDiagnostics({ uri, text, syntax, semantic, database });
```

`DocumentAnalysisService.open()` wraps parse + analyze. These entry points are
used by tests and `scripts/validate-corpus.mjs`, but are not exposed through a
published JSON command. Deep imports like
`strudel-lsp-server/dist/src/miniNotation/analyzer.js` are technically possible
(no `exports` map), but are an unsupported assumption. Do not import
`dist/src/server.js` as a library: it starts the connection as a side effect.

### Drivable from Rust

Yes, with a small LSP client: Content-Length framing, request correlation,
notifications, cancellation, and capability negotiation.
`test/helpers/rawStdioClient.ts` is a complete TypeScript reference
implementation; `docs/LSP_PROTOCOL.md` documents the contract.

## Mini-notation intelligence

The LSP has a local lexer + recovery AST, exposed by
`src/miniNotation/index.ts`:

```ts
analyzeMiniNotation(documentText, startOffset, endOffset): MiniNotationAnalysis
buildMiniNotationAst(documentText, startOffset, endOffset, tokens, issues): MiniNotationAst
miniNotationAstNodes(root)
TOKEN_DESCRIPTIONS
```

Node kinds: `sequence`, `subsequence`, `alternation`, `polymeter`, `euclid`,
`step`, `rest`, `number`, `operator`, `unknown`, `error`. Issue codes are only
`unmatched-close`, `mismatched-close`, `empty-group`, and `empty-step`.
Outputs are JSON-serializable with absolute ranges. The analyzer is
deliberately conservative: unclosed delimiters and bare trailing operators are
suppressed for live coding, and ambiguous forms such as `%`, `**`, and `::`
are silently accepted. It models syntax shape and recovery, not pitch, sample
identity, or randomness.

Full-document analysis only calls this for catalog-designated mini-notation
arguments of strings/templates. Over LSP this yields mini-aware diagnostics,
hover, completion, and semantic tokens, but **not** raw token streams or AST
JSON. `strudel_parse_mini` and `strudel_pattern_structure` therefore cannot be
fully delivered over the current LSP surface without a new headless adapter.

## Diagnostics

`provideDiagnostics(context)` returns `LanguageDiagnostic` values with
`range`, `severity`, `message`, `source`, optional `code`, and optional `fix`.
Codes: `syntax-error`, `unknown-global`, `unknown-pattern-method`,
`empty-group`, `unmatched-close`, `mismatched-close`, `empty-step`. Semantic
diagnostics use `source: "strudel"`; mini ones use `source: "strudel-mini"`.
If the syntax tree has errors, semantic and mini findings are suppressed.

Over LSP, use `textDocument/diagnostic` (pull) or
`textDocument/didOpen`/`didChange` plus `publishDiagnostics`.

## Data artifacts

`src/languageDatabase/generated.js` in the pinned published
`strudel-lsp-server@1.9.4` embeds a Strudel 1.3.0 snapshot
(`schemaVersion: 1`, `id: "strudel-1.3.0"`, `strudelVersion: "1.3.0"`) with
1,301 symbol records across 17 sources, including descriptions, examples,
signatures and provenance. It ships as an ES module, not standalone JSON; a
Rust consumer would need a one-time build-time extraction or a Node-side
emitter. Runtime/Hydra facts are separate TS/JS constants. The published npm
tarball does not include `validation/real-corpus.json`; the older 1.2.6
counts (1,242 records, 16 sources, 484 examples, 1,646 symbols, 473 mini
arguments) describe an earlier source snapshot, not this pin. Server ADR-198
describes a newer `strudel-1.3.0:ab7c1e9e` snapshot (1,803 symbols, 2,165
references, 292 unresolved) on server `main`, which is not yet published in
1.9.4.

## Integration options

| Option | Assessment |
|---|---|
| Spawn LSP over stdio | **Recommended** for analysis tools: diagnostics, hover, completion, signature help, symbols, formatting. Zero duplication; upgrades by pinning a newer npm version. |
| New headless JSON CLI | Needed only if raw mini AST or full semantic JSON is required. Thin glue, but new maintained surface; ideally contributed upstream. |
| Deep ESM imports | Unsupported contract; no root export; must not be relied on. |
| Read generated metadata directly | Viable for `strudel_lookup`/`strudel_api_metadata`; requires a version-pinned one-time transform to JSON and provenance recording. |
| Port semantic/mini logic to Rust | Rejected: duplicative and subject to drift; conflicts with the reuse philosophy. |

A pragmatic combination is one LSP subprocess for analysis plus build-time
extraction of the pinned metadata snapshot for documentation tools.

## Reusable tests and fixtures

- `test/miniNotation/analyzer.test.ts` / `ast.test.ts`: compact inline cases
  including `bd sd [hh?0.2]*2, ~`, `a!3 <bd hh> bd:0:0.3`, malformed groups,
  and deliberately silent live-edit forms.
- `benchmarks/fixtures/*.strudel`: `small-live-edit`, `medium-composition`,
  `large-pattern-set`, `incomplete-live`, and workspace patterns — ready-made
  documents for real integration tests.
- `test/helpers/rawStdioClient.ts`: reference framing/request/cancellation
  harness.
- `validation/real-corpus.json`: expected aggregate counts, not source text.

## Risks and decisions required

1. **Node 24 or 26 runtime required** for the LSP child process; native
   tree-sitter prebuilds are validated on Linux x64, macOS arm64, and Windows
   x64, best-effort elsewhere.
2. **AGPL-3.0-or-later** declared for the server (1.9.4), its parser (3.0.2),
   `strudel-formatter` (0.3.1) and all of their dependencies. Spawning a
   separate stdio process is the conservative posture; embedding or
   redistributing upstream JS/generated snapshots may create distribution
   obligations. Legal review required before bundling.
3. **No structured mini AST or full semantic JSON over LSP** — blocks the
   literal `strudel_parse_mini`/`strudel_pattern_structure` contracts.
4. **Host-expression parser gaps closed**: pinned `tree-sitter-strudel@3.0.2`
   supports `%`, `&&`, `||`, `??`, compound assignments, optional calls and
   Unicode identifiers, and the pinned server's regenerated real corpus has
   484 clean parses / 0 parser gaps (including the former `filterHaps`/
   `register` gaps). Other grammar limits remain (`**`, rest/spread, default
   imports, loops, classes); a parse error must not be equated with invalid
   Strudel.
5. **Docs drift**: upstream README lags the registry; pin exact versions.
6. **Mini-notation is intentionally partial**; tool descriptions must not claim
   a full compiler or evaluation.

## Recommendation

Use `strudel-lsp-server@1.9.4` as the language-intelligence subprocess for
`strudel_validate`, `strudel_diagnostics`, and `strudel_explain` once the
minimal MCP server is working. Do not depend on it for mini-notation AST output
or for authoritative API documentation; those require a separate adapter or
build-time data extraction. Keep all child-process interaction behind a Rust
integration trait so it can be replaced without changing the domain layer.
