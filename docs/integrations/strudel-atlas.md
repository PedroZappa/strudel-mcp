# Integration investigation: strudel-atlas

Status: Phase 0 read-only investigation, rechecked 2026-12-21 after a license
was added, 2026-12-22 after `strudel-atlas 0.1.0` was published to crates.io,
and 2026-12-26 after `0.2.0` added official website guide ingestion. Phase 0
findings come from the local checkout at `../strudel-atlas`, its committed
data/schemas/docs, and read-only JSON analysis.

**Recheck result:** commit `91075fa` adds a `LICENSE` file, a `license` field in
`Cargo.toml`, and a README license section. The project is now explicitly
**AGPL-3.0-or-later**. See "License status" below.

## Identity and distribution

| Property | Value |
|---|---|
| Local directory | `../strudel-atlas` |
| Rust crate name | `strudel-atlas` (`strudel_atlas`), version `0.2.0` |
| Edition | 2024 |
| Published on crates.io | Yes: `strudel-atlas 0.2.0` (published 2026-12-26, pinned as `=0.2.0` by `strudel-mcp`; `0.1.0` remains on crates.io for the `v0.1.0` release) |
| Workspace | Standalone crate; no parent workspace |
| License | **AGPL-3.0-or-later** since commit `91075fa` (LICENSE, `license` field, README) |
| Binaries | `atlas` from `src/main.rs` (clap) |
| Dependencies | `serde`, `serde_json`, `thiserror`, `clap`, `clap_complete` |

`clap` and `clap_complete` are ordinary `[dependencies]`, so a library consumer
also resolves them (including `syn 3.0.10`). There is no feature gate to avoid
this; ask Atlas maintainers to move CLI dependencies behind a feature only if
this becomes a concrete cost.

## License status (rechecked 2026-12-21)

- Commit `91075fa` ("chore: add AGPL-3.0 license and README") adds a 35,195-byte
  `LICENSE` containing the full GNU AGPL v3 text, a copyright line
  "Copyright (c) 2026-present Zedro", `license = "AGPL-3.0-or-later"` in
  `Cargo.toml`, and a README "License" section.
- Commit `0967b9f` ("chore: populate source catalog and format code") adds the
  formatting changes and replaces the single null-valued source record with
  14 records. The branch is now in sync with `origin/main` and the working tree
  is clean.
- `sources/sources.json` now records official Strudel reference, mini-notation,
  package, documentation, REPL, sounds, synths, workshop and recipes sources,
  plus upstream repository/krill/package-manifest records. Every record has
  `license: "AGPL-3.0-or-later"` and non-null attribution (for example
  "Generated from Strudel JSDoc; Strudel contributors"). Upstream's
  `or-later` terms match this project's AGPL-3.0-or-later choice.

The license grants redistribution under AGPL-3.0-or-later terms, which means any
derivative work embedding Atlas code or its dataset must itself comply with
AGPL (source availability, license notices, attribution). That is a project
licensing decision, not an automatic approval of a release.

## Public Rust API

Crate root re-exports `Atlas`, `AtlasError`, `SearchFilters`, `SearchResult`,
and modules `atlas`, `export`, `ingestion`, `maintenance`, `model`, `search`.

### `Atlas` — runtime directory-backed dataset

`Atlas::open(root)` reads `<root>/data/manifest.json`,
`<root>/sources/sources.json`, and every `*.json` under `<root>/data/`, then
builds alias and domain indexes. There is **no** public constructor from
entities or JSON. Convenience methods include:

- Identity: `get`, `find_by_id`, `resolve_alias`, `alias_targets`, `aliases`
- Listing/filtering: `entities`, `sources`, `manifest`, `by_package`,
  `by_category`, `by_tag`, `by_type`, `by_verification`, `by_domain`,
  `by_version`, `find_by_name`
- Search: `prefix_search`, `fuzzy_search` (Levenshtein ≤ 2), `search`
- Relationships: `relationships`, `related`

`AtlasError` is `DatasetNotFound | Io | Json | InvalidManifest`. Loader
weaknesses: duplicate IDs are silently overwritten, and any unsupported entity
type aborts the whole load.

### `search` — reusable ranking engine

```rust
pub fn search_entities<'a>(
    entities: impl Iterator<Item = &'a Entity>,
    query: &str,
    filters: &SearchFilters,
    limit: usize,
) -> Vec<SearchResult>
```

This works without an `Atlas`, which is important for an embedded-dataset
consumer. `SearchFilters` supports `entity_type`, `category`, `package`, `tag`,
and `verification`. Ranking is deterministic: exact ID, exact name, mini
symbol, exact alias, prefix, fuzzy, category, package, description, example.
`SearchResult` is **not** `Serialize`, so MCP responses must map it into a
domain type.

### Other modules

- `export::{full_json, compact_json, entity_json, markdown}` — return `String`;
  serialization failures are swallowed to `"[]"` / `""`.
- `ingestion::{load_candidates, normalize_entity, detect_duplicates, fetch_url}`.
  **`fetch_url` shells out to `curl`; never expose it from an MCP tool.**
- `maintenance::{compare_datasets, render_report, EntityChange, ChangeReport}`;
  `Modified` is currently never produced.
- `model` re-exports `Entity`, `EntityCommon`, `EntityId`, `EntityType`,
  `VerificationStatus`, `RelationshipRef`, `Parameter`, `Example`,
  `MiniNotationEntity`, `SourceRecord`, version types, and domain structs.

`Entity` is a 9-variant union (`Function`, `Method`, `MiniNotationOperator`,
`MiniNotationConstruct`, `Package`, `Audio`, `MusicTheory`, `Concept`,
`Example`). Its custom deserializer rejects `recipe` and about 18 other
declared `EntityType` values. Forward compatibility is therefore limited.

## Data model on disk

- `data/`: at Phase 0 investigation, 91 entity files plus `manifest.json`, in 11
  directories: packages
  (18), functions (14), methods (14), mini-notation (12), examples (20),
  concepts (8), synthesis (1), effects (1), samples (1), tonal (1), protocols (1).
  The manifest declares a `recipes` domain, but no such directory or data exists.
- `sources/sources.json`: 14 `SourceRecord` entries at Phase 0 (16 by Phase 4) with URLs, retrieval
  metadata, `license: "AGPL-3.0-or-later"`, and attribution. Several package
  records pin upstream versions (for example `@strudel/reference` 1.2.2 and
  `@strudel/core`/`@strudel/mini` 1.3.0).
- `schemas/`: six JSON Schema 2020-12 contract files; no runtime validator
  dependency by design.
- `generated/`: committed `dataset.json` (107,326 B), `dataset.compact.json`
  (75,261 B), and `reference.md`. At investigation both JSON arrays held 91
  entities in canonical ID order; the committed snapshot has since grown to
  hundreds of entities, so integration tests are count-agnostic. **`upstream_version` is dropped from all 18 package
  records** because `PackageEntity` has no such field. `version_metadata` is
  `{}` in every raw record.
- At investigation all 91 entities had `verification: "documentation_derived"`;
  none were verified against source. Counts have grown upstream; tools always
  surface `verification` rather than assuming it.
- **Current state (2026-12-29):** the pinned `strudel-atlas =0.2.1` crate embeds
  985 entities across 45 sources (`dataset_version: 0.2.1`), including 17
  `operator.mini.*` records with `parser_mappings` and the Kabelsalat `S` fact.
  `generated/live-docs-normalized.json` is Atlas's single owner of normalized
  upstream prose for editor consumers.

## Runtime loading — critical constraint

`Atlas::open(root)` still uses `std::fs` and needs a runtime data root with
`data/` and `sources/`. Upstream later added `Atlas::from_entities` and
`Atlas::from_json`, explicitly for consumers that embed a generated dataset.

The Phase 2 adapter enables Atlas's `embedded-data` feature and reads
`embedded::DATASET_JSON`, `embedded::SOURCES_JSON` and `embedded::MANIFEST_JSON`.
Those constants are compiled inside the Atlas crate, so this repository no
longer uses `include_str!` paths into a sibling checkout. The adapter passes
the dataset to `Atlas::from_json`, reusing Atlas's own ID, alias, relationship
and search indexes instead of maintaining a parallel one. It still distributes
a copy of a generated artifact, which is why the artifact must stay generated
and version-recorded.

Atlas's `docs/integrations.md` names `generated/dataset.json` as the
consumption contract for offline consumers such as Neovim and LSP. Atlas §17.3
says MCP support should expose Atlas queries rather than duplicate the model,
and must not make the core library depend on MCP.

## CLI

`atlas` supports `search`, `info`, `mini`, `package`, `related`, `examples`,
`validate`, `export`, `dataset info|stats`, `candidates list`, and
`completions`. Do **not** shell out from MCP: `--type` is parsed but ignored,
`SearchResult` JSON is hand-built, and the binary location would become a
deployment dependency. Use the library.

## Tests and fixtures

Integration tests cover loading (count-agnostic, aliases, relationships, filters),
search ranking, full dataset validation, generated export, CLI behavior,
performance (< 5 s load), schema files, and invalid model fixtures.
`tests/fixtures/valid/*.json` (7 files) and `tests/fixtures/invalid/*.json`
(13 files) are small, self-contained, and suitable as MCP tool-schema tests.
The real embedded dataset is the integration fixture; its size changes upstream.

## Risks and decisions required

1. **License resolved, obligations remain.** Atlas is AGPL-3.0-or-later and its
   sources are AGPL-3.0-or-later with attribution, so redistribution is
   permitted under AGPL terms. This project must comply with AGPL-3.0-or-later and
   preserve notices/attribution.
2. **Embedded dataset now supported.** `Atlas::from_json` is used by the Phase 2
   adapter; no local index duplication remains.
3. **Not published.** A `path` dependency needs the sibling checkout at build
   time. A crates.io release or vendoring is needed for independent
   distribution; the license and source-catalog commits are on `origin/main`.
4. **Generated JSON loses `upstream_version`** on 18 package records; use the
   raw `data/` tree if that field is required.
5. **Forward compatibility.** Declared `EntityType` values not in the `Entity`
   union will abort loads.
6. **Provenance.** All content is `documentation_derived`; MCP tools must expose
   `verification` so agents do not over-trust it.
7. **Do not advertise recipe resources** — the Phase 0 domain had no data.
   This was superseded by `0.2.0`, which adds the `guides` domain with 12
   recipes, 26 tutorials and 289 guide-derived concepts (979 entities, 44
   sources total).

## 2026-12-26 update — guide docs (`0.2.0`)

`strudel-atlas 0.2.0` ingests the official `strudel.cc` guide pages (`learn/`,
`workshop/`, `recipes/`, `technical-manual/`) into 327 guide-tagged entities
with full prose (`detail`), examples, sources and attribution, all marked
`documentation_derived`. `export::entity_json` now returns
`Result<String, serde_json::Error>`, which the adapter propagates as
`IntegrationError::Internal`. The MCP side adds the `strudel://atlas/guides`
domain, derives `dataset_version` from the embedded manifest via
`DocumentationSource::dataset_version`, and surfaces full guide records
through `strudel://atlas/entities/{id}` without a second documentation store.

## Recommendation

Use `strudel-atlas` as the authoritative documentation source through its
library types and `search_entities`, not through the CLI. Depend on the local
checkout by path, embed the committed `generated/dataset.json`, and add a small
adapter for ID/alias/relationship lookup; do not create a second knowledge
model. Treat the JSON as a generated artifact with a recorded source version
(`0.1.0`). Preserve AGPL notices, source attribution, and source availability.
Before release, decide publication vs vendoring for Atlas.
