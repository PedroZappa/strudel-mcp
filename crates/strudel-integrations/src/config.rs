use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use strudel_core::{DocQuery, IntegrationError};

/// Resource limits applied before any backend is invoked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Limits {
    pub max_source_bytes: usize,
    pub max_nodes: u32,
    pub max_search_limit: u32,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            max_source_bytes: 65_536,
            max_nodes: 20_000,
            max_search_limit: 50,
        }
    }
}

impl Limits {
    /// Check that every limit is usable.
    pub fn validate(&self) -> Result<(), String> {
        if self.max_source_bytes == 0 {
            return Err("max_source_bytes must be greater than zero".to_owned());
        }
        if self.max_nodes == 0 {
            return Err("max_nodes must be greater than zero".to_owned());
        }
        if self.max_search_limit == 0 {
            return Err("max_search_limit must be greater than zero".to_owned());
        }
        Ok(())
    }
}

/// Configuration for optional backends and all request limits.
///
/// Backends are disabled when their command or runtime is unset. A missing
/// Node runtime therefore degrades only the tools that require it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct BackendConfig {
    /// Fallback Atlas data root if the embedded dataset is not used.
    pub atlas_data_root: Option<PathBuf>,
    /// Language-server executable, for example `strudel-lsp-server`.
    pub lsp_command: Option<String>,
    /// Node executable used by the formatter bridge.
    pub node_runtime: Option<String>,
    pub limits: Limits,
}

impl Default for BackendConfig {
    fn default() -> Self {
        Self {
            atlas_data_root: None,
            lsp_command: Some(
                concat!(
                    env!("CARGO_MANIFEST_DIR"),
                    "/../../node_modules/.bin/strudel-lsp-server"
                )
                .to_owned(),
            ),
            node_runtime: Some("node".to_owned()),
            limits: Limits::default(),
        }
    }
}

impl BackendConfig {
    /// Validate configured commands and limits.
    pub fn validate(&self) -> Result<(), String> {
        self.limits.validate()?;
        if let Some(command) = &self.lsp_command
            && command.trim().is_empty()
        {
            return Err("lsp_command must not be empty when set".to_owned());
        }
        if let Some(runtime) = &self.node_runtime
            && runtime.trim().is_empty()
        {
            return Err("node_runtime must not be empty when set".to_owned());
        }
        Ok(())
    }

    /// Apply configured limits to a documentation query before any backend call.
    pub fn validate_query(&self, query: &DocQuery) -> Result<(), IntegrationError> {
        query.validate(self.limits.max_search_limit)
    }
}

#[cfg(test)]
mod tests {
    use strudel_core::DocQuery;

    use super::{BackendConfig, Limits};

    #[test]
    fn defaults_are_usable() {
        let config = BackendConfig::default();
        assert_eq!(config.limits.max_source_bytes, 65_536);
        assert_eq!(config.limits.max_nodes, 20_000);
        assert_eq!(config.limits.max_search_limit, 50);
        assert_eq!(config.validate(), Ok(()));
    }

    #[test]
    fn zero_limits_are_rejected() {
        let limits = Limits {
            max_nodes: 0,
            ..Limits::default()
        };
        assert!(limits.validate().is_err());
    }

    #[test]
    fn empty_commands_are_rejected() {
        let config = BackendConfig {
            lsp_command: Some("  ".to_owned()),
            ..BackendConfig::default()
        };
        assert!(config.validate().is_err());
    }

    #[test]
    fn config_round_trips_through_json() {
        let config = BackendConfig::default();
        let json = serde_json::to_string(&config).expect("serialize");
        let decoded: BackendConfig = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(decoded, config);
    }

    #[test]
    fn configured_limits_apply_to_queries() {
        let config = BackendConfig::default();
        let query: DocQuery = serde_json::from_value(serde_json::json!({
            "query": "gain",
            "limit": 10
        }))
        .expect("deserialize");
        assert_eq!(config.validate_query(&query), Ok(()));
    }
}
