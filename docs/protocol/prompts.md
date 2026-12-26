# Prompts (Phase 5, extended in Tiers 1 and 3)

Nine reusable workflows are exposed as MCP prompts. Each prompt is a
deterministic, tool-grounded instruction template: it tells the agent which
server tools and resources to call before answering, and explicitly forbids
execution or claims the tools did not verify.

| Prompt | Argument | Workflow |
|---|---|---|
| `explain_strudel_code` | `code` | `strudel_inspect` → `strudel_lookup` → `strudel_diagnostics` if needed |
| `debug_strudel_pattern` | `code` | `strudel_inspect` → `strudel_validate` → `strudel_lookup` on named symbols |
| `create_strudel_pattern` | `idea` | `strudel_lookup` → `strudel_find_examples` → `strudel_validate` → `strudel_format` |
| `optimize_strudel_expression` | `code` | `strudel_inspect` → `strudel_diagnostics` → `strudel_lookup` → `strudel_format` |
| `translate_musical_idea` | `idea` | `strudel_lookup` → concepts/examples resources → validate → format |
| `explore_mini_notation` | `notation` | `strudel_parse_mini` → `strudel_pattern_structure` → `strudel://atlas/mini-notation` → `strudel_lookup` |
| `evolve_live_pattern` | `code` | inspect/validate/diagnostics → `strudel_pattern_structure` → `strudel_find_examples` + `strudel://atlas/guides` → validate + range format |
| `explain_guide_concept` | `idea` | `strudel_lookup` (`category: "guide"`) → `strudel://atlas/guides` → `strudel_api_metadata` → `strudel_inspect` / `strudel_parse_mini` |
| `diagnose_live_context` | `idea` | `strudel://session/{buffer,selection,diagnostics}` → inspect/validate → lookup/complete → range format |

Arguments are typed structs deriving `serde::Deserialize` and
`schemars::JsonSchema`, so `prompts/list` publishes their schemas. Prompt text
is produced by pure functions in `crates/strudel-mcp/src/prompts.rs`; the MCP
handlers only wrap that text in `PromptMessage`.

## Design rules

- Always route through tools and resources; never rely solely on pretrained
  Strudel knowledge.
- Never execute Strudel source and never claim playback or evaluation results.
- Surface grammar coverage limits: a parse error is not automatically an
  invalid pattern, and mini-notation structure is not musical evaluation.
- Keep templates short and deterministic; no timestamps, environment values,
  or hidden state.

## OpenCode naming

OpenCode exposes prompts as commands named `<server>:<prompt>`. With the server
configured as `strdl`, these appear as `/strdl:explain_strudel_code`,
`/strdl:debug_strudel_pattern`, and so on. Command text fills prompt arguments
in order; quote values containing spaces.

## Verification

Pure prompt tests assert the catalog size, tool references, resource references,
and the no-execution language. A stdio protocol test lists all nine prompts and
retrieves `explore_mini_notation`, checking that the returned text names
`strudel_parse_mini`, `strudel_pattern_structure` and
`strudel://atlas/mini-notation`.
