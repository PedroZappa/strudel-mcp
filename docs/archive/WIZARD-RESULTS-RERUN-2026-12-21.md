# Archive — stress-case re-run (2026-12-21)

**Owner:** historical triage record for the second JSONL handoff at
`/tmp/opencode/strudel-mcp-wizard/stress-rerun.jsonl`. The original run and its
failure are preserved in
[`WIZARD-RESULTS-2026-12-21.md`](WIZARD-RESULTS-2026-12-21.md); this file is
not a rewrite of it.

| Case | Tier | Status | Triage |
| --- | --- | --- | --- |
| `large_inspect` | stress | pass | Fix confirmed: bounded response, `truncated: true`, no client hang. |
| `code_mode` | stress | pass | Tools are reachable through `tools.strdl` with Code Mode enabled. |
| `resource_reads` | stress | pass | No resources are advertised and the client handles it gracefully. |

Combined with the first run, all 8 wizard cases now have a human-recorded
verdict. There are no skips and no unresolved failures. The earlier
`large_inspect` failure was a genuine server defect, fixed by the indexed-CST
representation and authoritative request node limit; its regression test is in
`crates/strudel-integrations/src/tree_sitter.rs`.

No npm dependency was installed during either wizard run. The npm approval for
Phase 3 remains recorded but unused.
