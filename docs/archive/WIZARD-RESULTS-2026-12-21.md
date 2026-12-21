# Archive — first operator wizard run (2026-12-21)

**Owner:** historical triage record for the JSONL handoff at
`/tmp/opencode/strudel-mcp-wizard/results.jsonl`. Raw verdicts remain in that
file; nothing here is reopened.

| Case | Tier | Status | Triage |
| --- | --- | --- | --- |
| `connection` | baseline | pass | Recorded twice by the operator; both passes accepted. |
| `tool_list` | baseline | pass | Both tools are visible on the native list. |
| `lookup_structured` | core | pass | Structured Atlas result rendered correctly. |
| `inspect_mini` | core | pass | CST and mini-notation fields rendered correctly. |
| `error_rendering` | core | pass | Invalid input was visible to the user. |
| `large_inspect` | stress | fail | Real server defect, not an environment limitation. |
| `code_mode` | stress | not run | Operator quit after the failure. |
| `resource_reads` | stress | not run | Operator quit after the failure. |

## `large_inspect` root cause and fix

The operator noted that no response reached the client, matching the case's
`fail_if`. Deterministic reproduction with a 19,980-byte source produced a
194,208,957-byte response in about 9 seconds.

Two defects were found:

1. `StructuredNode` stored each child twice — once in `children` and again in
   `fields` — duplicating every subtree and growing output exponentially.
2. The adapter used the global 20,000-node ceiling instead of the request's
   `max_nodes`, so the tool default could not bound output.

Fix: `fields` now holds indices into `children`; the request limit is
authoritative and capped by configuration; the default `max_nodes` is 1000.
The same request now returns 495,437 bytes in 0.04 s with `truncated: true`.

A regression test (`large_source_serializes_to_a_bounded_response`) fails on the
old representation and passes after the fix. Full gate: fmt/check/clippy clean,
35 tests passing.

No skip was recorded, so there is no environment-limit exclusion to apply. The
two remaining stress cases still need an operator run after the fix.
