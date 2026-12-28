# Integration investigation: tree-sitter-strudel

Status: Phase 0 read-only investigation. No files outside this repository were
modified; no dependencies were installed and no builds were run. Findings come
from the local checkout at `../tree-sitter-strdl`, its committed
`Cargo.toml`/`Cargo.lock`/sources/docs, and crates.io/npm registry metadata.

## Identity and distribution

| Property | Value |
|---|---|
| Local directory | `../tree-sitter-strdl` |
| Rust crate name | `tree-sitter-strudel` (directory and repo are `tree-sitter-strdl`) |
| Version | `3.0.2` |
| Edition | 2021 |
| License | **AGPL-3.0-or-later** |
| Repository | `https://github.com/pedrozappa/tree-sitter-strdl` |
| Published | crates.io and npm as `tree-sitter-strudel` 3.0.2; PyPI as `tree-sitter-strudel` |
| Rust crate identifier | `tree_sitter_strudel` |

Dependency declaration for a downstream Rust crate:

```toml
[dependencies]
tree-sitter = "=0.25.10"       # runtime; parser ABI 15 requires >= 0.25
tree-sitter-strudel = "=3.0.2" # published crate, not the directory name
```

The upstream compatibility policy recommends pinning the exact grammar version.
For local development a `path = "../tree-sitter-strdl"` dependency can be used,
but a bare path dependency must not be the only declaration in a distributed
crate: consumers would need that checkout. Combine `version` with a local
`[patch.crates-io]`, or keep the path dependency confined to this workspace.

## Build requirements

- Generated C (`src/parser.c`, `src/scanner.c`, `src/tree_sitter/*.h`),
  `src/node-types.json`, grammar source, and both query files are committed and
  included in the published crate (`include` in `Cargo.toml`).
- `bindings/rust/build.rs` compiles the C with the `cc` crate. A C compiler is
  required at build time; Node/npm is **not** required for downstream builds.
- The finished binary embeds the compiled parser; no grammar source is needed at
  runtime. Initial uncached builds require network access to fetch crates.
- Parser ABI is 15 (`LANGUAGE_VERSION 15` in `src/parser.c`).
- Caveat: upstream's Rust gate forces GNU `ld.bfd` on Linux because `ld.lld`
  failed there. Watch for this when validating the first build.

## Public Rust API

`bindings/rust/lib.rs` exposes exactly four constants and no functions, structs,
or traits:

```rust
pub const LANGUAGE: LanguageFn = unsafe { LanguageFn::from_raw(tree_sitter_strudel) };
pub const NODE_TYPES: &str = include_str!("../../src/node-types.json");
pub const HIGHLIGHTS_QUERY: &str = include_str!("../../queries/highlights.scm");
pub const LOCALS_QUERY: &str = include_str!("../../queries/locals.scm");
```

`LANGUAGE` is a `tree_sitter_language::LanguageFn`, not a
`tree_sitter::Language`; convert with `.into()`:

```rust
use tree_sitter::Parser;

let language: tree_sitter::Language = tree_sitter_strudel::LANGUAGE.into();
let mut parser = Parser::new();
parser.set_language(&language)?;
let tree = parser.parse(source, None).ok_or("parse failed")?;
```

`NODE_TYPES` is a JSON string (60 named nodes, 40 fields). Parse it with
`serde_json` only if the MCP layer needs schema introspection; do not duplicate
the node list by hand.

## Grammar coverage relevant to MCP tools

Supported: JS declarations, labeled statements (`$: note("c3")`), method
chains, member/computed access, arrow and named functions, arrays/objects,
arithmetic/comparison operators, template literals and substitutions, strings,
imports (named only), try/catch, and comments (`//`, `/* */`, `--`).

Mini-notation is recognized syntactically inside double-quoted strings and
untagged template literals. A recognized literal exposes a `pattern` field:

```rust
if let Some(pattern) = node.child_by_field_name("pattern") {
    // pattern.kind() == "mini_pattern"
}
```

Mini node types include `mini_pattern`, `mini_sequence`, `mini_stack`,
`mini_choice`, `mini_feet`, `mini_subsequence`, `mini_slow_sequence`,
`mini_polymeter`, `mini_step`, `mini_rest`, `mini_number`, `mini_fast`,
`mini_slow`, `mini_weight`, `mini_replicate`, `mini_degrade`,
`mini_euclidean`, `mini_tail`, and `mini_range`.

Not supported by the grammar: object shorthand/destructuring, rest/spread
arguments, default imports, `**`, bitwise operators, loops, and classes. Parser
`3.0.2` supports `%`, `&&`, `||`, `??`, compound assignments, optional
calls/chains, and Unicode identifiers; `assignment_expression` exposes an
anonymous `operator` field. `strudel_validate` must not equate "grammar cannot parse" with
"invalid Strudel"; distinguish syntax coverage from language validity.

The grammar has no semantics: no Strudel API names, no evaluation. API metadata
must come from Strudel Atlas, not from this crate.

## Queries

`queries/highlights.scm` and `queries/locals.scm` are exported as
`HIGHLIGHTS_QUERY` and `LOCALS_QUERY`. Highlights include semantic roles such as
`@function.call`, `@function.method`, `@mini.euclidean`, `@mini.polymeter`, and
`@mini.choice`. Locals define scopes, definitions, and references. There is no
`injections.scm` or `tags.scm` — mini-notation is parsed natively through the
`pattern` field, so no injection query is needed. `test/query/*.scm` files are
assertion probes, not official captures; they are useful templates for MCP
inspection queries. Resolve overlapping captures by byte range and query
priority, following `docs/queries.md` in the upstream project.

## Tests and fixtures available

- `test/corpus/`: 45 files, 248 grammar cases; useful as MCP parser fixtures.
- `test/fixtures/`: `mini-notation.strdl`, `test.strdl`, incremental edit
  sequences, and a regression inventory.
- `test/query/`: capture-probe queries.
- Rust-side tests upstream are minimal (one grammar-load test plus a doc test);
  this project must add its own parse/query behavior tests.

## Risks and decisions required

1. **Licensing (resolved for the Rust parser).** `3.0.2` declares AGPL-3.0-or-later;
   earlier `1.1.x` releases were MIT. Embedding this parser into a distributed
   MCP binary creates network-copyleft obligations. This project must not pick a
   license or assume compatibility without an explicit owner decision.
2. **Version pinning.** Exact-version pinning is recommended upstream; decide
   this project pins `=3.0.2` and how updates are evaluated.
3. **Local source dependency.** Path dependencies ease local development but
   break distribution; use a published dependency for release builds.
4. **Coverage limits.** Validation output must expose parse coverage limits
   rather than silently rejecting valid Strudel constructs.
5. **Stale upstream docs.** `docs/build-and-generation.md` claims no external
   scanner, but `grammar.js` declares one and `src/scanner.c` is compiled;
   `README.md` gives a stale npm install name. Trust `Cargo.toml`, `grammar.js`,
   and `tree-sitter.json`.

## Recommendation

Adopt `tree-sitter-strudel` 3.0.2 as the structural parser for
`strudel_parse`, `strudel_inspect`, and `strudel_validate`, subject to the
licensing decision. Reuse `LANGUAGE`, `NODE_TYPES`, `HIGHLIGHTS_QUERY`, and
`LOCALS_QUERY` directly; read mini-notation from the `pattern` field instead of
writing a second parser. Do not use this crate for API documentation or
semantic validation.
