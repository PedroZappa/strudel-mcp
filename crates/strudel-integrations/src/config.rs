use std::{env, path::PathBuf};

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
    /// JavaScript bridge script for the formatter.
    pub formatter_bridge: Option<PathBuf>,
    /// Optional allow-listed live editor context snapshot file.
    pub context_file: Option<PathBuf>,
    /// Opt-in literal loopback endpoint of the dedicated muted runtime listener.
    pub runtime_endpoint: Option<String>,
    /// Private `0600` grant file written by `strdl-nvim` (ADR-0083).
    pub runtime_grant_file: Option<PathBuf>,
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
            formatter_bridge: Some(
                PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("resources/formatter_bridge.js"),
            ),
            context_file: None,
            runtime_endpoint: None,
            runtime_grant_file: None,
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
        if let Some(bridge) = &self.formatter_bridge
            && bridge.as_os_str().is_empty()
        {
            return Err("formatter_bridge must not be empty when set".to_owned());
        }
        if let Some(context) = &self.context_file
            && context.as_os_str().is_empty()
        {
            return Err("context_file must not be empty when set".to_owned());
        }
        if let Some(endpoint) = &self.runtime_endpoint
            && !valid_loopback_endpoint(endpoint)
        {
            return Err("runtime_endpoint must be literal 127.0.0.1:<port>".to_owned());
        }
        if let Some(grant) = &self.runtime_grant_file
            && grant.as_os_str().is_empty()
        {
            return Err("runtime_grant_file must not be empty when set".to_owned());
        }
        Ok(())
    }

    /// Read configuration from the process environment with `STRUDEL_MCP_`
    /// prefixed variable names. Unset variables keep the defaults; invalid
    /// values fail with the variable name and the reason so they are never
    /// silently ignored.
    pub fn from_env() -> Result<Self, String> {
        let mut config = Self::default();
        config.apply_overrides(|key| match env::var(key) {
            Ok(value) => Some(Ok(value)),
            Err(env::VarError::NotPresent) => None,
            Err(env::VarError::NotUnicode(_)) => Some(Err(format!("{key} is not valid UTF-8"))),
        })?;
        config.validate()?;
        Ok(config)
    }

    fn apply_overrides<F>(&mut self, get: F) -> Result<(), String>
    where
        F: Fn(&str) -> Option<Result<String, String>>,
    {
        let string = |key: &str| -> Result<Option<String>, String> { get(key).transpose() };
        let limit = |key: &str| -> Result<Option<usize>, String> {
            let Some(raw) = string(key)? else {
                return Ok(None);
            };
            let value = raw.trim().parse::<usize>().map_err(|error| {
                format!("{key} must be a positive integer, got {raw:?} ({error})")
            })?;
            if value == 0 {
                return Err(format!("{key} must be greater than zero, got {raw:?}"));
            }
            Ok(Some(value))
        };

        if let Some(value) = string("STRUDEL_MCP_LSP_COMMAND")? {
            self.lsp_command = Some(value);
        }
        if let Some(value) = string("STRUDEL_MCP_NODE_RUNTIME")? {
            self.node_runtime = Some(value);
        }
        if let Some(value) = string("STRUDEL_MCP_FORMATTER_BRIDGE")? {
            self.formatter_bridge = Some(PathBuf::from(value));
        }
        if let Some(value) = string("STRUDEL_MCP_ATLAS_DATA_ROOT")? {
            self.atlas_data_root = Some(PathBuf::from(value));
        }
        if let Some(value) = string("STRUDEL_MCP_CONTEXT_FILE")? {
            self.context_file = Some(PathBuf::from(value));
        }
        if let Some(value) = string("STRUDEL_MCP_RUNTIME_ENDPOINT")? {
            self.runtime_endpoint = Some(value);
        }
        if let Some(value) = string("STRUDEL_MCP_RUNTIME_GRANT_FILE")? {
            self.runtime_grant_file = Some(PathBuf::from(value));
        }
        if let Some(value) = limit("STRUDEL_MCP_MAX_SOURCE_BYTES")? {
            self.limits.max_source_bytes = value;
        }
        if let Some(value) = limit("STRUDEL_MCP_MAX_NODES")? {
            self.limits.max_nodes = u32::try_from(value)
                .map_err(|_| format!("STRUDEL_MCP_MAX_NODES must fit in u32, got {value}"))?;
        }
        if let Some(value) = limit("STRUDEL_MCP_MAX_SEARCH_LIMIT")? {
            self.limits.max_search_limit = u32::try_from(value).map_err(|_| {
                format!("STRUDEL_MCP_MAX_SEARCH_LIMIT must fit in u32, got {value}")
            })?;
        }
        Ok(())
    }

    /// Apply configured limits to a documentation query before any backend call.
    pub fn validate_query(&self, query: &DocQuery) -> Result<(), IntegrationError> {
        query.validate(self.limits.max_search_limit)
    }
}

/// Strict literal loopback endpoint grammar shared by config and runtime.
pub(crate) fn valid_loopback_endpoint(endpoint: &str) -> bool {
    let Some(port) = endpoint.strip_prefix("127.0.0.1:") else {
        return false;
    };
    let bytes = port.as_bytes();
    if bytes.is_empty()
        || bytes.len() > 5
        || bytes[0] == b'0'
        || !bytes.iter().all(u8::is_ascii_digit)
    {
        return false;
    }
    port.parse::<u16>().is_ok_and(|value| value > 0)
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
    fn env_overrides_are_applied() {
        let mut config = BackendConfig::default();
        let values = std::collections::HashMap::from([
            ("STRUDEL_MCP_LSP_COMMAND", "/opt/strudel-lsp-server"),
            ("STRUDEL_MCP_NODE_RUNTIME", "/opt/node"),
            ("STRUDEL_MCP_FORMATTER_BRIDGE", "/opt/bridge.js"),
            ("STRUDEL_MCP_CONTEXT_FILE", "/tmp/strdl-context.json"),
            ("STRUDEL_MCP_MAX_NODES", "250"),
        ]);
        config
            .apply_overrides(|key| values.get(key).map(|value| Ok((*value).to_owned())))
            .expect("overrides are valid");
        assert_eq!(
            config.lsp_command.as_deref(),
            Some("/opt/strudel-lsp-server")
        );
        assert_eq!(config.node_runtime.as_deref(), Some("/opt/node"));
        assert_eq!(
            config.formatter_bridge.as_deref(),
            Some(std::path::Path::new("/opt/bridge.js"))
        );
        assert_eq!(
            config.context_file.as_deref(),
            Some(std::path::Path::new("/tmp/strdl-context.json"))
        );
        assert_eq!(config.limits.max_nodes, 250);
        assert_eq!(config.validate(), Ok(()));
    }

    #[test]
    fn invalid_env_limits_report_the_variable_and_value() {
        let values =
            std::collections::HashMap::from([("STRUDEL_MCP_MAX_NODES", "not-a-number".to_owned())]);
        let error = BackendConfig::default()
            .apply_overrides(|key| values.get(key).map(|value| Ok(value.clone())))
            .expect_err("invalid limit must not be ignored");
        assert!(error.contains("STRUDEL_MCP_MAX_NODES"), "{error}");
        assert!(error.contains("not-a-number"), "{error}");

        let zero = std::collections::HashMap::from([("STRUDEL_MCP_MAX_NODES", "0".to_owned())]);
        let error = BackendConfig::default()
            .apply_overrides(|key| zero.get(key).map(|value| Ok(value.clone())))
            .expect_err("zero limit must not be ignored");
        assert!(error.contains("greater than zero"), "{error}");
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
