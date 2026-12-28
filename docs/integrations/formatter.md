# Integration investigation: strudel-formatter

Status: Phase 0 read-only investigation, with dependency and license facts
updated on 2026-12-28 after the `0.3.1` upgrade. The original findings came
from the local checkout at `../strudel-formatter`, its published npm metadata,
and read-only smoke calls against the already-built `.build/` output in that
checkout.

## Identity and distribution

| Property | Value |
|---|---|
| Local directory | `../strudel-formatter` |
| npm package | `strudel-formatter` (unscoped) |
| Version | `0.3.1` (exact pin in `package.json` / `package-lock.json`) |
| Language | TypeScript compiled to CommonJS in `.build/` |
| License | **AGPL-3.0-or-later** (0.1.0 declared AGPL-3.0-only) |
| Node engine | `>=18` |
| Runtime dependencies | `tree-sitter@0.25.1`, `tree-sitter-strudel@3.0.2` (exact pins) |
| `bin` entry | **none** — no CLI exists |

This project pins `strudel-formatter@0.3.1`. The smoke output below is from the
Phase 0 `0.1.0` investigation; the exported API, defaults, diagnostic codes
and well-formed output are unchanged in `0.3.1`. The `0.3.x` line preserves
`assignment_expression.operator` on compound assignments and `?.` tokens on
optional chaining.

## Architecture and public API

The formatter does not implement its own parser. It uses
`tree-sitter-strudel` through `src/parser/strudel-parser.ts` and keeps
mini-notation content opaque (`src/strudel/mini-notation.ts`). Offsets are
UTF-16 code units, matching the Node tree-sitter binding.

Exact exported API:

```ts
export interface Formatter {
  format(source: string, options?: PartialFormatConfig): FormatResult;
  formatRange(source: string, range: SourceRange, options?: PartialFormatConfig): FormatResult;
  check(source: string, options?: PartialFormatConfig): FormatCheckResult;
}
export function createFormatter(options?: PartialFormatConfig): Formatter;

export interface SourceRange { readonly startUtf16: number; readonly endUtf16: number }
export interface FormatResult {
  readonly formatted: string;
  readonly changed: boolean;
  readonly diagnostics: readonly FormatDiagnostic[];
  readonly metadata: FormatMetadata;
}
```

`FormatDiagnostic` has `code`, `severity`, `message`, and optional
`startUtf16`/`endUtf16`. Codes include `SYNTAX_ERROR`, `MISSING_SYNTAX`,
`UNSAFE_REGION_PRESERVED`, `UNSUPPORTED_SYNTAX`, `INVALID_IGNORE_DIRECTIVE`,
`RANGE_NOT_SAFE`, `INVALID_CONFIG`, and `INTERNAL_ERROR`. Branch on `code`, not
on message text. Errors thrown before/inside formatting are
`FormatterConfigError`, `FormatterParserError`, and `FormatterInternalError`.
Malformed source under the default `errorPolicy: "safe"` does not throw: it
returns diagnostics and `metadata.partial = true`.

Observable smoke result:

```json
{"formatted":"$: note(\"c3 e3 g3\").gain(0.7)","changed":true,"diagnostics":[],
 "metadata":{"parserErrors":0,"partial":false,"parserVersion":"2.0.3","formatterVersion":"0.1.0"}}
```

`durationMs` is typed as optional and was absent in that output. Formatting is
documented as deterministic and idempotent.

### No CLI

There is no `bin`, no `src/cli.ts`, and no stdin/stdout handling anywhere in
`src/` or `lsp/`. The published `files` allowlist excludes scripts. A process
boundary must be supplied by this project.

## Relationship to the other components

- Formatter `0.3.1` depends on tree-sitter-strudel **3.0.2**, the same
  parser version used by the Rust crate and strudel-lsp-server. Parser recovery
  output is still explicitly not stable across versions, so pin exactly.
- strudel-lsp-server **1.9.4** depends on `strudel-formatter@0.3.1` and
  exposes `textDocument/formatting` / `textDocument/rangeFormatting` that
  delegate to it. Range formatting currently returns whole-document edits.
- The LSP project loads the formatter's CommonJS entry points through a typed
  `createRequire` bridge; that is a proven cross-module integration pattern.

## Integration options

| Option | Assessment |
|---|---|
| Spawn a formatter CLI | Not available; no CLI exists. Would require an upstream change. |
| Published npm package + thin Node adapter process | **Recommended.** Version-pinned install plus a small CommonJS adapter launched once, speaking newline-delimited JSON over stdin/stdout. Keeps rules upstream. |
| Port rules to Rust | Rejected: roughly 3,425 lines of TypeScript including a layout engine, ~15 rule modules, range-safety analysis, config validation, and recovery heuristics. Duplicates upstream behavior and parity burden. |
| Delegate through strudel-lsp-server over LSP | Possible if LSP is already required for other tools; otherwise a heavier session than a single formatting tool needs. |

Recommended adapter request shape:

```json
{"mode":"format","source":"...","options":{"printWidth":100}}
```

Response: one JSON line mirroring `FormatResult`, plus an error discriminator
for the three `Formatter*Error` classes. Prefer a persistent child process over
spawn-per-request: recorded benchmarks show P95 rising to roughly 619 ms at
5,000 lines and 1,236 ms at 10,000 lines, so Node startup would dominate
typical calls. These figures are quoted from upstream benchmarks, not
re-measured here.

Rust-side mapping should validate config ranges early (`tabWidth` 1–16,
`printWidth` 20–1000, `blankLines.maxConsecutive` 0–10) and reject unknown
keys, since the formatter validator does so. For the first tool, expose
full-document `format` only; add `formatRange` later with UTF-16 offsets.

## Tests and fixtures

Upstream reports 185 tests (`npm test`) across unit, fixture, property, fuzz,
and LSP layers; this figure was not independently verified. `tests/fixtures/`
contains 51 `(input.strdl, expected.strdl)` triples plus 17 config overrides
and 3 diagnostic expectations, covering whitespace, indentation, calls,
arrays/objects, strings/comments, method chains, mini-notation, templates,
imports/exports, incomplete source, unsupported syntax, and real-world code.
These are good direct integration vectors for a Rust bridge: exact output,
`changed`, diagnostic codes, `partial`, and idempotency are all asserted
upstream. An idempotency check and tests for `FormatterConfigError` and
`RANGE_NOT_SAFE` should be added on the Rust side.

## Risks and decisions required

1. **Node runtime and npm install required.** Installing packages and adding a
   runtime dependency need explicit approval (global standards §6/§7).
2. **AGPL-3.0-or-later.** Formatter `0.3.1` and its pinned parser `3.0.2`
   declare the same license as this project; legal review before distribution
   still covers AGPL compliance and source availability (D-04/D-10).
3. **No upstream transport.** A small adapter must be owned and tested here.
4. **Stale docs.** Registry/lockfile are authoritative over "not published"
   statements in upstream docs.
5. **Exact parser pin.** Keep the npm and Rust parser pins aligned at `3.0.2`.
6. **No mini-notation restructuring.** The formatter only preserves pattern
   content; structured mini-notation output must come from another component.

## Recommendation

Defer `strudel_format` until the first milestone is working. When implemented,
treat `strudel-formatter@0.3.1` as an external engine behind a thin, persistent
Node adapter, mirror its result/diagnostic types in MCP-independent Rust domain
types, and reuse its fixture corpus for integration tests. Do not port the
formatter rules.
