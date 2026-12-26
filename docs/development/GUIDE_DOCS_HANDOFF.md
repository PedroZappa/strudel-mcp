# Handoff: expose Atlas guides through MCP

**Status:** implemented and verified on 2026-12-26; see
[`../../archive/R-10-2026-12-26.md`](../../archive/R-10-2026-12-26.md).
Operator decisions (see `../../PLAN_GUIDE_DOCS.md`): all four `strudel.cc`
sections are in scope; `strudel-atlas 0.2.0` was published to crates.io and
pinned; no new MCP tool is required.
Feed this file to the `strudel-mcp` agent after Phase 1 passes in
[`../../../strudel-atlas/docs/GUIDE_DOCS_HANDOFF.md`](../../../strudel-atlas/docs/GUIDE_DOCS_HANDOFF.md)
and the operator has settled the distribution decision in
[`../../../PLAN_GUIDE_DOCS.md`](../../../PLAN_GUIDE_DOCS.md).

**Goal:** expose the newly ingested Strudel guide/concept entities from
`strudel-atlas` `0.2.0` through existing MCP resources and lookup tools.

## Context

- `crates/strudel-integrations/src/atlas.rs` embeds the Atlas dataset at
  compile time via
  `strudel_atlas::embedded::{DATASET_JSON, SOURCES_JSON, MANIFEST_JSON}`.
- `crates/strudel-integrations/Cargo.toml` pins
  `strudel-atlas = "=0.1.0"`; bump to the published `=0.2.0`, or use an
  approved local path/patch override during development.
- `DOMAINS` in `atlas.rs` defines `strudel://atlas/<slug>` resources;
  `domain_for_entity_type` maps `EntityType` to those slugs.
- `resources/read` and the `strudel://atlas/entities/{id}` template already
  exist in `crates/strudel-mcp/src/server.rs` and return a full `DocEntry` JSON
  via `AtlasAdapter::entity_resource`.
- `strudel_lookup` in `server.rs` currently hardcodes
  `"dataset_version": "0.1.0"`.

## Implementation tasks

1. Bump the `strudel-atlas` dependency to `=0.2.0` (or approved override) and
   derive `dataset_version` in `strudel_lookup` from the Atlas manifest rather
   than a hardcoded string.
2. Add a `guides` domain to `DOMAINS` (or extend `concepts` if that better
   matches Atlas domains) and map `EntityType::Tutorial`, `Recipe`,
   `Technique`, `Workflow` and `Concept` to the appropriate domain in
   `domain_for_entity_type`. Ensure `strudel://atlas/entities/{id}` returns
   full prose, examples, sources and attribution for guide entities.
3. Update tests in `crates/strudel-mcp/tests/stdio.rs` and any integration
   assertions to cover guide lookup and guide resource reads; keep stdio
   clean.
4. Update `docs/integrations/strudel-atlas.md`, `docs/protocol/*` and
   `CHANGELOG.md` to reflect the new Atlas pin and guide resources.

## Boundaries

- Do not create a second documentation database; all prose comes from Atlas.
- Do not make `strdl-nvim` an MCP client from this side; this project is a
  protocol server only.
- Follow `AGENTS.md`: no arbitrary shell execution, no network at runtime,
  explicit error responses, bounded payloads.

## Exit criteria

Report exact commands and results:

- `make verify` and `make build-release`
- stdio protocol tests pass, including `resources/list`,
  `resources/read` for `strudel://atlas/entities/<guide-id>`, and
  `strudel_lookup` returning `dataset_version: "0.2.0"`
- built binary at `target/release/strudel-mcp` is available for Phase 3/4

## Next handoff

After verification, proceed to
[`../../../strdl-nvim/docs/PLAN_MCP_GUIDE_DOCS.md`](../../../strdl-nvim/docs/PLAN_MCP_GUIDE_DOCS.md).
