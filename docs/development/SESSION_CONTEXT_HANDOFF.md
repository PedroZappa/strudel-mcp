# Handoff: write live editor context for `strudel-mcp`

**Status:** MCP-side provider implemented on 2026-12-26 (D-11, R-13). This
document specifies the companion `strdl-nvim` writer; implementing it requires
a new ADR in `strdl-nvim` per ADR-0064.

## Contract

`strudel-mcp` reads **only** the path set by `STRUDEL_MCP_CONTEXT_FILE` when a
session resource is requested. The file must be a single JSON object with
exactly these allow-listed fields (`deny_unknown_fields` in Rust; unknown keys
are rejected):

```json
{
  "uri": "file:///path/to/pattern.strdl",
  "version": 4,
  "language_id": "strudel",
  "cursor": {"line": 0, "utf16_column": 11},
  "selection": null,
  "pattern_excerpt": "s(\"bd sd\")",
  "diagnostics": [
    {"severity": "information", "code": "unknown-global", "message": "..."}
  ],
  "captured_at_ms": 1766750000000
}
```

- `uri`: absolute document URI (`file://` or equivalent).
- `version`: non-negative integer buffer version.
- `cursor`: UTF-16 line/column location.
- `selection`: `null` or `{"start": {"line": L, "utf16_column": C},
  "end": {"line": L, "utf16_column": C}}`.
- `pattern_excerpt`: bounded editor-chosen text (≤ 16,384 bytes), typically
  the active line or visual selection. Never dump an entire secret-bearing
  file or unrelated buffer content.
- `diagnostics`: at most 50 items, each with `severity`, `code`, `message`.
- `captured_at_ms`: Unix epoch milliseconds. Snapshots older than 30 seconds
  or more than 5 seconds in the future are rejected.

Limits: 64 KB maximum snapshot size, 16 KB excerpt, 50 diagnostics, 30-second
TTL. Missing, stale or malformed snapshots produce explicit
`backend_unavailable` / `backend_failed` MCP errors, never empty results.

## Writer requirements (`strdl-nvim`)

1. Default-off opt-in under `editor.mcp.context` (`enable = false`,
   `path` or derived per-session runtime path). Never write without opt-in.
2. Atomic replace: write to a temporary file in the same directory with mode
   `0600`, then rename over the target. Avoid partial reads and world-readable
   files.
3. Throttle writes on `TextChanged`, `CursorMoved` and diagnostic updates;
   refresh at least once every 15 seconds while the buffer is active so the
   30-second TTL does not lapse. Clear or stop updating when disabled.
4. Allow-list fields only; no environment variables, file paths beyond `uri`,
   credentials, or unrelated buffer text.
5. Add an ADR in `strdl-nvim` and deterministic fake-transport/writer tests;
   keep the MCP context writer outside required gates unless explicitly
   approved.

## MCP resources and prompt

- `strudel://session/buffer`: `uri`, `version`, `language_id`, `cursor`,
  `pattern_excerpt`, `captured_at_ms`, `source: "editor-context"`.
- `strudel://session/selection`: `uri`, `version`, `selection`,
  `pattern_excerpt`, `captured_at_ms`, `source`.
- `strudel://session/diagnostics`: `uri`, `version`, `diagnostics`,
  `captured_at_ms`, `source`.
- Prompt `diagnose_live_context` routes agents through these resources and
  existing tools; it never executes or auditions code.

## Verification already performed (MCP side)

`make verify`: 83 tests passed, including `FileContextProvider` unit tests
(valid, missing, stale, unknown field, oversized excerpt) and a stdio test
spawning the binary with `STRUDEL_MCP_CONTEXT_FILE` and reading
`strudel://session/buffer`.
