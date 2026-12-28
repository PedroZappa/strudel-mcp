# Integration investigation: mini-notation intelligence

Status: Phase 0 read-only investigation, synthesized from the four sibling
project investigations, with dependency versions updated on 2026-12-28. No
parser was written or executed in this repository.

## Where mini-notation intelligence actually lives

| Component | What it provides | Reusable from Rust? |
|---|---|---|
| `tree-sitter-strudel` 3.0.2 (Rust, AGPL-3.0-or-later) | Structural CST inside double-quoted strings and untagged template literals; `mini_pattern` and 18 related node types reached via `child_by_field_name("pattern")` | Yes, directly as a linked crate |
| `strudel-lsp-server` 1.9.4 (Node, AGPL-3.0-or-later) | Hand-written lexer + recovery AST with 20 token kinds and 4 structural issue codes; mini-aware diagnostics/hover/completion when called through LSP | Only indirectly: LSP projections; raw token/AST JSON is internal, reachable only by unsupported deep import or a new headless adapter |
| `strudel-atlas` 0.2.0 (Rust, crates.io, AGPL-3.0-or-later) | 12 `mini_notation_operator` entities with `symbol`, semantics, operand/nesting rules, examples; ranked symbol matching in `search_entities` | Yes, via library types; `parser_mappings` are currently empty |
| `strudel-formatter` 0.3.1 (Node, AGPL-3.0-or-later) | Treats mini-notation as opaque and preserves it verbatim | Yes, via a Node adapter; no restructuring |

The upstream Strudel parser is `@strudel/mini` (krill PEG grammar),
`AGPL-3.0-or-later`. The pinned LSP package lists 1.3.0 only as a
devDependency for corpus and metadata work; it is not a runtime dependency.
Tree-sitter's own `docs/mini-notation.md` records syntax facts derived from
that upstream source without copying its code.

## Structural parsing (available now)

`tree-sitter-strudel` recognizes mini-notation inside double-quoted strings and
untagged templates. Single-quoted strings, tagged templates, object keys, and
module specifiers remain ordinary JavaScript. Recognized forms include steps,
rests, subsequences, slow sequences, polymeters, stacks, choices, feet,
`*`/`/`/`@`/`_`/`!`/`?`, Euclidean rhythms, tail `:`, ranges `..`, step
markers `^`, and raw escapes.

Exposed node types include `mini_pattern`, `mini_sequence`, `mini_stack`,
`mini_choice`, `mini_feet`, `mini_subsequence`, `mini_slow_sequence`,
`mini_polymeter`, `mini_step`, `mini_rest`, `mini_number`, `mini_fast`,
`mini_slow`, `mini_weight`, `mini_replicate`, `mini_degrade`,
`mini_euclidean`, `mini_tail`, and `mini_range`. `HIGHLIGHTS_QUERY` captures
several of these (slow sequence, polymeter, Euclidean, choice, stack, tail,
range).

This is syntax shape only. There is no evaluation of pitches, samples,
randomness, or event timing.

## Semantic mini-notation (partial, not exposed)

The LSP's `src/miniNotation/index.ts` exports:

```ts
analyzeMiniNotation(documentText, startOffset, endOffset): MiniNotationAnalysis
buildMiniNotationAst(documentText, startOffset, endOffset, tokens, issues): MiniNotationAst
miniNotationAstNodes(root)
TOKEN_DESCRIPTIONS
```

`MiniNotationAnalysis` contains JSON-serializable tokens with absolute ranges
and an AST with node kinds `sequence`, `subsequence`, `alternation`,
`polymeter`, `euclid`, `step`, `rest`, `number`, `operator`, `unknown`, `error`.
Issue codes are only `unmatched-close`, `mismatched-close`, `empty-group`, and
`empty-step`. The analyzer deliberately suppresses unclosed delimiters, bare
trailing operators, and ambiguous live-coding forms such as `%`, `**`, and
`::`. It models syntax shape and recovery, not evaluation.

Full-document analysis invokes it only for catalog-designated mini-notation
arguments of strings/templates. Over LSP it surfaces diagnostics, hover,
completion, and semantic tokens, but **not** the raw token stream or AST JSON.
The README/docs call it "not a full mini-notation compiler".

## Documentation layer

Atlas holds 12 `mini_notation_operator` entities keyed by a required `symbol`
field, with semantics, operand rules, constraints, nesting rules, precedence,
associativity, and examples. `search_entities` gives exact symbol matches high
rank (`MatchType::Symbol`). However, all `parser_mappings` entries are empty,
so there is currently no authoritative symbol-to-CST-node mapping to rely on.

## Decisions and constraints

1. **Do not write a third mini-notation parser.** Reuse tree-sitter's CST for
   structure and the LSP's analyzer for diagnostics where available.
2. **Name tools honestly.** An initially available `strudel_parse_mini` can
   return CST-derived structure; it must not claim to resolve pitches, sample
   identities, randomness, or event timing.
3. **Full mini AST requires new surface.** Delivering token/AST JSON needs a
   documented headless adapter contributed to `strudel-lsp-server`, not deep
   ESM imports from this project.
4. **Formatter is opaque by design.** `strudel_format` preserves pattern text;
   document this so agents do not expect mini-notation reformatting.
5. **Offset units differ.** Tree-sitter reports byte offsets; LSP and the
   formatter use UTF-16 code units. The domain layer must make the unit
   explicit and convert only at integration boundaries.

## Tier 1 implementation (2026-12-26)

`strudel_parse_mini` and `strudel_pattern_structure` now expose the tree-sitter
`mini_pattern` CST directly with `syntax_only: true`, rebased byte spans and
no evaluation (R-11). Semantic token/AST output still waits for a documented
upstream headless adapter (R-07).

## Recommendation

Phase 2: expose mini-notation structure through `strudel_inspect` using the
tree-sitter `pattern` field, plus Atlas symbol lookup for operator explanations.
Phase 3+: route mini-aware diagnostics through the LSP subprocess. Defer a
standalone `strudel_parse_mini` with token/AST output until an upstream headless
adapter exists; do not implement a competing parser in this repository.
