# OpenCode compatibility wizard manual

This manual owns the tiers, prerequisites, verdict protocol, result contract
and triage for the opt-in compatibility wizard. The wizard itself is never
part of `check`, `verify`, or CI.

## Prerequisites

- The server binary has been built: `cargo build --locked -p strudel-mcp`.
- OpenCode V2 is installed and `opencode --version` works.
- The operator runs the wizard explicitly, for example:

```sh
cargo run -p strudel-mcp --bin strudel-mcp-wizard -- --run
```

Standard flags:

| Flag | Meaning |
|---|---|
| `--run` | Start the interactive wizard. |
| `--list` | List cases; no launch, no verdicts. |
| `--only ID[,ID]` | Run only the named cases. |
| `--tier baseline|core|stress` | Run only one tier. |
| `--resume PATH` | Skip IDs already present in a JSONL handoff. |
| `--no-launch` | Print steps but do not launch the OpenCode command. |
| `--results PATH` | Override the JSONL handoff path. |
| `-h`, `--help` | Show help. |

## Tiers

Tiers escalate monotonically; do not skip ahead. A failure in an early tier
makes later results hard to interpret.

| Rank | Tier | Cases |
|---|---|---|
| 0 | `baseline` | `connection`, `tool_list` |
| 1 | `core` | `lookup_structured`, `inspect_mini`, `error_rendering` |
| 2 | `stress` | `large_inspect`, `code_mode`, `resource_reads` |

The catalog and its renderers live in `crates/strudel-mcp/src/wizard.rs` as
pure functions. `crates/strudel-mcp/src/bin/strudel-mcp-wizard.rs` owns all
process launching and terminal I/O. Deterministic tests assert catalog
uniqueness, tier escalation, fixture content and verdict serialization.

## Procedure

For each case the wizard:

1. Creates a self-contained fixture directory under
   `$TMPDIR/opencode/strudel-mcp-wizard/<case-id>/`.
2. Writes `opencode.json` (the exact config for that case) and `CASE.md`
   containing a paste-ready task, numbered actions, explicit **Pass when** and
   **Fail if** criteria, and repeatable commands as comments.
3. Prints the case details **before** launching, launches the hardcoded command,
   then prints the details **again** because alternate-screen terminals can
   erase the first print. Human-facing text is coloured like the sibling Strudel
   scripts: cyan for the task, green for pass criteria, red for fail criteria,
   yellow for skips/warnings, blue for phases, bold for headings.
4. Prompts for a verdict. `NO_COLOR`, `STRDL_NO_COLOR`, `FORCE_COLOR` and TTY
   detection follow `strdl-nvim/scripts/terminal-colors.sh`. Generated fixtures
   and JSONL verdicts remain plain and uncoloured.

A human performs the visible checks in OpenCode and supplies the verdict. The
wizard never claims a human verdict as agent-authored verification.

### What you actually do

- **Baseline cases** use the terminal. Run the printed `REPEATABLE COMMAND`
  exactly and compare the output with `PASS WHEN`.
- **Core and stress cases** use the OpenCode prompt. Copy the text shown after
  `TASK — paste this into OpenCode:` into the prompt box, submit it, then follow
  the numbered `DO THESE STEPS`.
- Decide using `PASS WHEN` and `FAIL IF`, not a general impression. If the
  client truncates a large result so the field cannot be read, that is a fail
  for `large_inspect`, not a skip.
- Use `s` only for an environment limitation (no TUI, missing binary, wrong
  platform), never for an observed regression.

## Response protocol

| Input | Meaning |
|---|---|
| `[p]ass` | Expected behavior observed. |
| `[f]ail` | Unexpected behavior; the wizard asks for a short reason. |
| `[s]kip` | Environment limitation, not a regression; asks for the limit. |
| `[n]ote` | Record context without a pass/fail judgment. |
| `[r]elaunch` | Print and launch the case again. |
| `[q]uit` | Stop; previously recorded verdicts are preserved. |

## Result contract

Each verdict appends one JSON line containing:

- `version`: handoff format version (currently `"1"`).
- `timestamp`: ISO-8601 UTC timestamp.
- `case_id`: stable catalog ID.
- `status`: `pass`, `fail`, `skip` or `note`.
- `title` and `tier`: human context.
- `note`: optional reason or observation.

Default path: `$TMPDIR/opencode/strudel-mcp-wizard/results.jsonl`. Hand this
file back to the agent together with any terminal limitations.

## Triage

- **`fail`**: include the case ID, tier, short reason and what OpenCode
  rendered. Do not change tests or lower a gate to make it pass.
- **`skip`**: name the environment limit (missing binary, no TUI, platform).
  A skip is not a regression and does not close a case as passed.
- **`note`**: use for observations that need later investigation.
- **`relaunch`**: use when the first launch did not actually display the case.
- **Re-running a fixed failure**: `--resume` skips every ID already in a file,
  including failed ones. Use a fresh handoff file instead, for example
  `--results $TMPDIR/opencode/strudel-mcp-wizard/stress-rerun.jsonl` together
  with `--only large_inspect,code_mode,resource_reads`. Keep the old file as
  evidence; hand back whichever file contains the latest verdicts.
- **Early failure**: stop escalating; investigate before running higher tiers.
- **Code Mode vs native listing**: record which mode the fixture used; tool
  names differ (`tools.strdl.*` versus `strdl_strudel_*`).
- **Resources**: Phase 4 ships bounded `strudel://atlas/*` resources, the
  `strudel://atlas/entities/{id}` template, and opt-in `strudel://session/*`
  resources (`docs/protocol/tools.md`). The `resource_reads` case expects
  advertised resources to be listed, one bounded read to succeed, and a
  missing ID to produce an explicit not-found error.
