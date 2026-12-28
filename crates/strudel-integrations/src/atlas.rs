//! Adapter over the committed Strudel Atlas dataset.
//!
//! The generated JSON is embedded at compile time so the released binary does
//! not need a runtime `data/` directory. Only the ranking and model types from
//! `strudel-atlas` are reused; no second knowledge model is created here.

use serde_json::{Value, json};
use strudel_atlas::{
    Atlas,
    embedded::{DATASET_JSON, MANIFEST_JSON, SOURCES_JSON},
    export,
    model::{Entity, EntityType, SourceRecord, VerificationStatus},
    search::{MatchType, SearchFilters},
};
use strudel_core::{
    BoxFuture, DocEntry, DocHit, DocQuery, DocumentationSource, EntityKind, ExampleRef,
    IntegrationError, MatchKind, ResourceBody, ResourceDescriptor, ResourceProvider, Verification,
};

use crate::config::Limits;

const DATASET: &str = DATASET_JSON;
const SOURCES: &str = SOURCES_JSON;
const MANIFEST: &str = MANIFEST_JSON;
const ENTITY_URI_PREFIX: &str = "strudel://atlas/entities/";

const DOMAINS: &[(&str, &str, &str)] = &[
    (
        "overview",
        "Atlas overview",
        "Dataset version, counts and source attribution",
    ),
    ("functions", "Functions", "Global Strudel functions"),
    ("methods", "Methods", "Pattern methods"),
    (
        "mini-notation",
        "Mini-notation",
        "Mini-notation operators and constructs",
    ),
    (
        "guides",
        "Guides",
        "Official Strudel website guides, tutorials and recipes",
    ),
    ("packages", "Packages", "Strudel packages and backends"),
    ("examples", "Examples", "Canonical Strudel examples"),
    ("concepts", "Concepts", "Concepts and techniques"),
    (
        "synthesis",
        "Synthesis",
        "Synths, oscillators and instruments",
    ),
    ("effects", "Effects", "Effects, filters and envelopes"),
    ("samples", "Samples", "Samples and sample banks"),
    ("tonal", "Tonal", "Notes, scales and harmony"),
    ("protocols", "Protocols", "Protocol entities"),
];

/// Read-only documentation source and resource provider backed by embedded Atlas data.
pub struct AtlasAdapter {
    atlas: Atlas,
    sources: Vec<SourceRecord>,
    manifest: Value,
    limits: Limits,
}

impl AtlasAdapter {
    /// Load the committed dataset through Atlas's in-memory API.
    pub fn new(limits: Limits) -> Result<Self, IntegrationError> {
        let atlas = Atlas::from_json(DATASET)
            .map_err(|error| IntegrationError::Internal(format!("Atlas dataset: {error}")))?;
        let sources: Vec<SourceRecord> = serde_json::from_str(SOURCES)
            .map_err(|error| IntegrationError::Internal(format!("Atlas sources: {error}")))?;
        let manifest: Value = serde_json::from_str(MANIFEST)
            .map_err(|error| IntegrationError::Internal(format!("Atlas manifest: {error}")))?;
        Ok(Self {
            atlas,
            sources,
            manifest,
            limits,
        })
    }

    /// Number of loaded entities.
    pub fn len(&self) -> usize {
        self.atlas.len()
    }

    /// Whether no entities were loaded.
    pub fn is_empty(&self) -> bool {
        self.atlas.is_empty()
    }

    fn entity(&self, id: &str) -> Option<&Entity> {
        self.atlas.get(id).or_else(|| self.atlas.resolve_alias(id))
    }

    fn to_entry(&self, entity: &Entity) -> Result<DocEntry, IntegrationError> {
        let common = entity.common();
        let details = export::entity_json(entity)
            .map_err(|error| IntegrationError::Internal(format!("Atlas entity JSON: {error}")))?;
        let details: serde_json::Value = serde_json::from_str(&details)
            .map_err(|error| IntegrationError::Internal(format!("Atlas entity JSON: {error}")))?;
        Ok(DocEntry {
            id: common.id.as_str().to_owned(),
            name: common.name.clone(),
            entity_type: map_entity_type(common.entity_type),
            description: common.description.clone(),
            aliases: common.aliases.clone(),
            categories: common.categories.clone(),
            tags: common.tags.clone(),
            package: common.package.clone(),
            verification: map_verification(common.verification),
            version: common.version.clone(),
            sources: common
                .sources
                .iter()
                .map(|source| source.source_id.as_str().to_owned())
                .collect(),
            relationships: common
                .relationships
                .iter()
                .map(|relation| relation.target.clone())
                .collect(),
            details,
        })
    }

    fn examples(&self, query: &str, limit: usize) -> Vec<ExampleRef> {
        let needle = query.to_lowercase();
        let mut results = Vec::new();
        for entity in self.atlas.entities().values() {
            for example in entity_examples(entity) {
                if example.code.to_lowercase().contains(&needle) {
                    results.push(example);
                    if results.len() >= limit {
                        return results;
                    }
                }
            }
        }
        results
    }
}

impl DocumentationSource for AtlasAdapter {
    fn dataset_version(&self) -> Option<&str> {
        self.manifest["dataset_version"].as_str()
    }

    fn search<'a>(
        &'a self,
        query: &'a DocQuery,
    ) -> BoxFuture<'a, Result<Vec<DocHit>, IntegrationError>> {
        Box::pin(async move {
            query.validate(self.limits.max_search_limit)?;
            let filters = to_filters(query);
            let results = self
                .atlas
                .search(&query.query, &filters, query.limit as usize);
            Ok(results
                .into_iter()
                .map(|result| DocHit {
                    id: result.entity_id,
                    name: result.name,
                    entity_type: map_entity_type(result.entity_type),
                    summary: result.description,
                    score: result.score,
                    match_kind: map_match_type(result.match_type),
                    package: result.package,
                    verification: map_verification(result.verification),
                })
                .collect())
        })
    }

    fn get<'a>(&'a self, id: &'a str) -> BoxFuture<'a, Result<Option<DocEntry>, IntegrationError>> {
        Box::pin(async move {
            match self.entity(id) {
                Some(entity) => self.to_entry(entity).map(Some),
                None => Ok(None),
            }
        })
    }

    fn find_examples<'a>(
        &'a self,
        query: &'a DocQuery,
    ) -> BoxFuture<'a, Result<Vec<ExampleRef>, IntegrationError>> {
        Box::pin(async move {
            query.validate(self.limits.max_search_limit)?;
            Ok(self.examples(&query.query, query.limit as usize))
        })
    }
}

impl ResourceProvider for AtlasAdapter {
    fn list(&self) -> BoxFuture<'_, Vec<ResourceDescriptor>> {
        Box::pin(async move {
            DOMAINS
                .iter()
                .map(|(slug, name, description)| ResourceDescriptor {
                    uri: format!("strudel://atlas/{slug}"),
                    name: (*name).to_owned(),
                    description: Some((*description).to_owned()),
                    mime_type: Some("application/json".to_owned()),
                })
                .collect()
        })
    }

    fn read<'a>(
        &'a self,
        uri: &'a str,
    ) -> BoxFuture<'a, Result<Option<ResourceBody>, IntegrationError>> {
        Box::pin(async move {
            let body = if uri == "strudel://atlas/overview" {
                Some(self.overview(uri)?)
            } else if let Some(id) = uri.strip_prefix(ENTITY_URI_PREFIX) {
                self.entity_resource(id)?
            } else if let Some(slug) = uri.strip_prefix("strudel://atlas/") {
                self.domain_resource(uri, slug)?
            } else {
                None
            };
            Ok(body.map(|text| ResourceBody {
                uri: uri.to_owned(),
                mime_type: Some("application/json".to_owned()),
                text,
            }))
        })
    }
}

impl AtlasAdapter {
    fn overview(&self, uri: &str) -> Result<String, IntegrationError> {
        let mut domains = std::collections::BTreeMap::new();
        for entity in self.atlas.entities().values() {
            if let Some(slug) = domain_for_entity(entity) {
                *domains.entry(slug).or_insert(0usize) += 1;
            }
        }
        let sources: Vec<Value> = self
            .sources
            .iter()
            .map(|source| {
                json!({
                    "id": source.source_id.as_str(),
                    "name": source.name,
                    "license": source.license,
                    "attribution": source.attribution,
                })
            })
            .collect();
        let value = json!({
            "uri": uri,
            "name": self.manifest["name"],
            "dataset_version": self.manifest["dataset_version"],
            "schema_version": self.manifest["schema_version"],
            "entity_count": self.len(),
            "domains": domains,
            "sources": sources,
        });
        serde_json::to_string_pretty(&value)
            .map_err(|error| IntegrationError::Internal(format!("Atlas overview JSON: {error}")))
    }

    fn domain_resource(&self, uri: &str, slug: &str) -> Result<Option<String>, IntegrationError> {
        if !DOMAINS.iter().any(|(candidate, _, _)| *candidate == slug) {
            return Ok(None);
        }
        let entities: Vec<Value> = self
            .atlas
            .entities()
            .values()
            .filter(|entity| domain_for_entity(entity) == Some(slug))
            .take(self.limits.max_search_limit as usize)
            .map(|entity| {
                json!({
                    "id": entity.id(),
                    "name": entity.common().name,
                    "entity_type": entity.common().entity_type,
                    "verification": entity.common().verification,
                    "package": entity.common().package,
                })
            })
            .collect();
        let text = serde_json::to_string_pretty(&json!({
            "uri": uri,
            "domain": slug,
            "count": entities.len(),
            "entities": entities,
        }))
        .map_err(|error| {
            IntegrationError::Internal(format!("Atlas {slug} domain JSON: {error}"))
        })?;
        Ok(Some(text))
    }

    fn entity_resource(&self, id: &str) -> Result<Option<String>, IntegrationError> {
        let Some(entity) = self.entity(id) else {
            return Ok(None);
        };
        let entry = self.to_entry(entity)?;
        let text = serde_json::to_string_pretty(&entry).map_err(|error| {
            IntegrationError::Internal(format!("Atlas entity {id} JSON: {error}"))
        })?;
        Ok(Some(text))
    }
}

fn domain_for_entity(entity: &Entity) -> Option<&'static str> {
    if entity
        .common()
        .categories
        .iter()
        .any(|category| category == "guide")
    {
        return Some("guides");
    }
    domain_for_entity_type(entity.common().entity_type)
}

fn domain_for_entity_type(kind: EntityType) -> Option<&'static str> {
    match kind {
        EntityType::Tutorial
        | EntityType::Recipe
        | EntityType::Technique
        | EntityType::Workflow => Some("guides"),
        EntityType::Function => Some("functions"),
        EntityType::Method => Some("methods"),
        EntityType::MiniNotationOperator | EntityType::MiniNotationConstruct => {
            Some("mini-notation")
        }
        EntityType::Package | EntityType::Module | EntityType::OutputBackend => Some("packages"),
        EntityType::Protocol => Some("protocols"),
        EntityType::Example => Some("examples"),
        EntityType::Concept => Some("concepts"),
        EntityType::Synthesizer | EntityType::Oscillator | EntityType::Instrument => {
            Some("synthesis")
        }
        EntityType::Effect | EntityType::Filter | EntityType::Envelope | EntityType::Modulator => {
            Some("effects")
        }
        EntityType::Sample | EntityType::SampleBank => Some("samples"),
        EntityType::Note
        | EntityType::Scale
        | EntityType::Chord
        | EntityType::Interval
        | EntityType::Voicing
        | EntityType::TuningSystem => Some("tonal"),
        _ => None,
    }
}

fn to_filters(query: &DocQuery) -> SearchFilters {
    SearchFilters {
        entity_type: query.entity_type.and_then(filter_entity_type),
        category: query.category.clone(),
        package: query.package.clone(),
        tag: query.tag.clone(),
        ..SearchFilters::default()
    }
}

fn filter_entity_type(kind: EntityKind) -> Option<EntityType> {
    match kind {
        EntityKind::Function => Some(EntityType::Function),
        EntityKind::Method => Some(EntityType::Method),
        EntityKind::MiniNotationOperator => Some(EntityType::MiniNotationOperator),
        EntityKind::MiniNotationConstruct => Some(EntityType::MiniNotationConstruct),
        EntityKind::Package => Some(EntityType::Package),
        EntityKind::Example => Some(EntityType::Example),
        // Other kinds span several concrete Atlas types; use category filters.
        EntityKind::Audio | EntityKind::Concept | EntityKind::MusicTheory | EntityKind::Other => {
            None
        }
    }
}

fn map_entity_type(kind: EntityType) -> EntityKind {
    match kind {
        EntityType::Function => EntityKind::Function,
        EntityType::Method => EntityKind::Method,
        EntityType::MiniNotationOperator => EntityKind::MiniNotationOperator,
        EntityType::MiniNotationConstruct => EntityKind::MiniNotationConstruct,
        EntityType::Package
        | EntityType::Module
        | EntityType::Protocol
        | EntityType::OutputBackend => EntityKind::Package,
        EntityType::Synthesizer
        | EntityType::Oscillator
        | EntityType::Instrument
        | EntityType::Sample
        | EntityType::SampleBank
        | EntityType::Effect
        | EntityType::Filter
        | EntityType::Envelope
        | EntityType::Modulator => EntityKind::Audio,
        EntityType::Note
        | EntityType::Scale
        | EntityType::Chord
        | EntityType::Interval
        | EntityType::Voicing
        | EntityType::TuningSystem => EntityKind::MusicTheory,
        EntityType::Concept
        | EntityType::Technique
        | EntityType::Tutorial
        | EntityType::Recipe
        | EntityType::Workflow => EntityKind::Concept,
        EntityType::Example => EntityKind::Example,
        _ => EntityKind::Other,
    }
}

fn map_verification(status: VerificationStatus) -> Verification {
    match status {
        VerificationStatus::Verified => Verification::Verified,
        VerificationStatus::SourceVerified => Verification::SourceVerified,
        VerificationStatus::DocumentationDerived => Verification::DocumentationDerived,
        VerificationStatus::PartiallyVerified => Verification::PartiallyVerified,
        VerificationStatus::Unverified => Verification::Unverified,
        VerificationStatus::Deprecated => Verification::Deprecated,
        VerificationStatus::Unknown => Verification::Unknown,
    }
}

fn map_match_type(kind: MatchType) -> MatchKind {
    match kind {
        MatchType::ExactId => MatchKind::ExactId,
        MatchType::ExactName => MatchKind::ExactName,
        MatchType::ExactAlias => MatchKind::ExactAlias,
        MatchType::Symbol => MatchKind::Symbol,
        MatchType::Prefix => MatchKind::Prefix,
        MatchType::Fuzzy => MatchKind::Fuzzy,
        MatchType::Category => MatchKind::Category,
        MatchType::Package => MatchKind::Package,
        MatchType::Description => MatchKind::Description,
        MatchType::Example => MatchKind::Example,
    }
}

fn entity_examples(entity: &Entity) -> Vec<ExampleRef> {
    use strudel_atlas::model::Entity as E;
    let id = entity.id().to_owned();
    let examples = match entity {
        E::Function(entry) => entry.details.examples.as_slice(),
        E::Method(entry) => entry.details.examples.as_slice(),
        E::MiniNotationOperator(entry) | E::MiniNotationConstruct(entry) => &entry.examples,
        E::Audio(entry) => &entry.examples,
        E::MusicTheory(entry) => &entry.examples,
        E::Concept(entry) => &entry.examples,
        E::Example(entry) => {
            return vec![ExampleRef {
                id,
                name: None,
                code: entry.code.clone(),
            }];
        }
        E::Package(_) => return Vec::new(),
        E::Generic(entry) => {
            let raw = entry.raw();
            let mut found = Vec::new();
            if let Some(examples) = raw["examples"].as_array() {
                for example in examples {
                    if let Some(code) = example["code"].as_str() {
                        found.push(ExampleRef {
                            id: id.clone(),
                            name: example["name"].as_str().map(str::to_owned),
                            code: code.to_owned(),
                        });
                    } else if let Some(code) = example.as_str() {
                        found.push(ExampleRef {
                            id: id.clone(),
                            name: None,
                            code: code.to_owned(),
                        });
                    }
                }
            }
            if let Some(code) = raw["code"].as_str() {
                found.push(ExampleRef {
                    id,
                    name: None,
                    code: code.to_owned(),
                });
            }
            return found;
        }
    };
    examples
        .iter()
        .map(|example| ExampleRef {
            id: id.clone(),
            name: example.name.clone(),
            code: example.code.clone(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use std::{
        future::Future,
        task::{Context, Poll, Waker},
    };

    use strudel_core::{DocQuery, DocumentationSource, IntegrationError, ResourceProvider};

    use super::AtlasAdapter;
    use crate::config::Limits;

    fn block_on<F: Future>(future: F) -> F::Output {
        let mut context = Context::from_waker(Waker::noop());
        let mut future = std::pin::pin!(future);
        loop {
            match future.as_mut().poll(&mut context) {
                Poll::Ready(output) => return output,
                Poll::Pending => std::thread::yield_now(),
            }
        }
    }

    fn query(text: &str) -> DocQuery {
        DocQuery {
            query: text.to_owned(),
            limit: 10,
            entity_type: None,
            category: None,
            package: None,
            tag: None,
        }
    }

    #[test]
    fn dataset_is_embedded_and_indexed() {
        let adapter = AtlasAdapter::new(Limits::default()).expect("load dataset");
        assert!(!adapter.is_empty());
    }

    #[test]
    fn search_finds_known_symbol() {
        let adapter = AtlasAdapter::new(Limits::default()).expect("load dataset");
        let results = block_on(adapter.search(&query("jux"))).expect("search succeeds");
        assert!(!results.is_empty());
        assert!(results.iter().any(|hit| hit.id == "function.jux"));
    }

    #[test]
    fn alias_resolves_to_canonical_entry() {
        let adapter = AtlasAdapter::new(Limits::default()).expect("load dataset");
        let entry = block_on(adapter.get("s"))
            .expect("get succeeds")
            .expect("alias exists");
        assert_eq!(entry.id, "function.sound");
    }

    #[test]
    fn invalid_query_is_rejected() {
        let adapter = AtlasAdapter::new(Limits::default()).expect("load dataset");
        assert!(matches!(
            block_on(adapter.search(&query(""))),
            Err(IntegrationError::InvalidInput(_))
        ));
    }

    #[test]
    fn resources_are_listed() {
        let adapter = AtlasAdapter::new(Limits::default()).expect("load dataset");
        let listed = block_on(adapter.list());
        assert!(
            listed
                .iter()
                .any(|item| item.uri == "strudel://atlas/overview")
        );
        assert!(
            listed
                .iter()
                .any(|item| item.uri == "strudel://atlas/mini-notation")
        );
    }

    #[test]
    fn overview_includes_source_attribution() {
        let adapter = AtlasAdapter::new(Limits::default()).expect("load dataset");
        let body = block_on(adapter.read("strudel://atlas/overview"))
            .expect("read succeeds")
            .expect("overview exists");
        let value: serde_json::Value = serde_json::from_str(&body.text).expect("valid JSON");
        assert!(value["entity_count"].as_u64().expect("count") > 0);
        assert!(value["sources"].as_array().expect("sources").len() >= 14);
        assert!(body.text.contains("Strudel contributors"));
    }

    #[test]
    fn domain_read_is_bounded_and_structured() {
        let adapter = AtlasAdapter::new(Limits::default()).expect("load dataset");
        let body = block_on(adapter.read("strudel://atlas/functions"))
            .expect("read succeeds")
            .expect("domain exists");
        let value: serde_json::Value = serde_json::from_str(&body.text).expect("valid JSON");
        assert_eq!(value["domain"], "functions");
        assert!(!value["entities"].as_array().expect("entities").is_empty());
    }

    #[test]
    fn guides_domain_and_dataset_version_come_from_atlas() {
        let adapter = AtlasAdapter::new(Limits::default()).expect("load dataset");
        assert_eq!(adapter.dataset_version(), Some("0.2.0"));
        assert!(adapter.len() > 652);

        let body = block_on(adapter.read("strudel://atlas/guides"))
            .expect("read succeeds")
            .expect("guides domain exists");
        let value: serde_json::Value = serde_json::from_str(&body.text).expect("valid JSON");
        assert_eq!(value["domain"], "guides");
        let entities = value["entities"].as_array().expect("entities");
        assert_eq!(entities.len(), 50, "domain collection is bounded");
        assert!(entities.iter().any(|entity| {
            entity["id"]
                .as_str()
                .is_some_and(|id| id.starts_with("concept."))
        }));
    }

    #[test]
    fn guide_entity_exposes_full_prose_and_attribution() {
        let adapter = AtlasAdapter::new(Limits::default()).expect("load dataset");
        let body = block_on(adapter.read("strudel://atlas/entities/tutorial.learn.mini-notation"))
            .expect("read succeeds")
            .expect("guide exists");
        let value: serde_json::Value = serde_json::from_str(&body.text).expect("valid JSON");
        assert_eq!(value["entity_type"], "concept");
        assert!(
            value["details"]["detail"]
                .as_str()
                .expect("prose")
                .contains("mini-notation")
        );
        assert!(
            value["details"]["attribution"]
                .as_str()
                .expect("attribution")
                .contains("strudel.cc")
        );
        assert!(
            !value["details"]["sources"]
                .as_array()
                .expect("sources")
                .is_empty()
        );
    }

    #[test]
    fn entity_template_reads_full_record() {
        let adapter = AtlasAdapter::new(Limits::default()).expect("load dataset");
        let body = block_on(adapter.read("strudel://atlas/entities/function.jux"))
            .expect("read succeeds")
            .expect("entity exists");
        let value: serde_json::Value = serde_json::from_str(&body.text).expect("valid JSON");
        assert_eq!(value["id"], "function.jux");
        assert!(value.get("details").is_some());
    }
}
