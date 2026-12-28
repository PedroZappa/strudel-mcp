use std::sync::Arc;

use anyhow::{Context, Result};
use rmcp::{ServiceExt, transport::stdio};
use strudel_core::{PatternRuntime, SessionContextProvider};
use strudel_integrations::{
    AtlasAdapter, BackendConfig, FileContextProvider, FormatterAdapter, LoopbackPatternRuntime,
    LspAdapter, TreeSitterParser, UnavailableFormatter, UnavailableLanguageAnalyzer,
    UnavailablePatternRuntime, UnavailableSessionContext,
};
use strudel_mcp::server::StrudelServer;
use tracing::warn;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> Result<()> {
    let env_filter = match std::env::var("RUST_LOG") {
        Err(std::env::VarError::NotPresent) => EnvFilter::new("info"),
        Err(std::env::VarError::NotUnicode(_)) => {
            eprintln!("warning: invalid RUST_LOG (not valid UTF-8); using info level");
            EnvFilter::new("info")
        }
        Ok(_) => match EnvFilter::try_from_default_env() {
            Ok(filter) => filter,
            Err(error) => {
                eprintln!("warning: invalid RUST_LOG ({error}); using info level");
                EnvFilter::new("info")
            }
        },
    };
    tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .with_env_filter(env_filter)
        .init();

    tracing::info!(
        repository = env!("CARGO_PKG_REPOSITORY"),
        "starting strudel-mcp"
    );

    let config = BackendConfig::from_env().map_err(anyhow::Error::msg)?;
    let limits = config.limits.clone();
    let atlas = Arc::new(AtlasAdapter::new(limits.clone())?);
    let syntax = Arc::new(TreeSitterParser::new(limits.clone()));

    let analyzer: Arc<dyn strudel_core::LanguageAnalyzer> = match &config.lsp_command {
        Some(command) => match LspAdapter::new(command).await {
            Ok(adapter) => Arc::new(adapter),
            Err(error) => {
                warn!("LSP backend unavailable: {error}");
                Arc::new(UnavailableLanguageAnalyzer::new(error.to_string()))
            }
        },
        None => Arc::new(UnavailableLanguageAnalyzer::new(
            "no lsp_command configured",
        )),
    };

    let formatter: Arc<dyn strudel_core::Formatter> =
        match (&config.node_runtime, &config.formatter_bridge) {
            (Some(runtime), Some(bridge)) => {
                match FormatterAdapter::new(runtime, bridge.as_path()).await {
                    Ok(adapter) => Arc::new(adapter),
                    Err(error) => {
                        warn!("formatter backend unavailable: {error}");
                        Arc::new(UnavailableFormatter::new(error.to_string()))
                    }
                }
            }
            _ => Arc::new(UnavailableFormatter::new(
                "node_runtime or formatter_bridge not configured",
            )),
        };

    let context: Arc<dyn SessionContextProvider> = match &config.context_file {
        Some(path) => Arc::new(FileContextProvider::new(path.clone())),
        None => Arc::new(UnavailableSessionContext::new(
            "context_file not configured; set STRUDEL_MCP_CONTEXT_FILE and enable editor.mcp.context",
        )),
    };

    let runtime: Arc<dyn PatternRuntime> = match &config.runtime_endpoint {
        Some(endpoint) => {
            let grant_file = config
                .runtime_grant_file
                .clone()
                .or_else(|| default_grant_file(std::env::var("XDG_RUNTIME_DIR").ok()));
            match grant_file {
                Some(path) => match LoopbackPatternRuntime::new(endpoint.clone(), path) {
                    Ok(adapter) => Arc::new(adapter),
                    Err(error) => {
                        warn!("muted runtime unavailable: {error}");
                        Arc::new(UnavailablePatternRuntime::new(error.to_string()))
                    }
                },
                None => Arc::new(UnavailablePatternRuntime::new(
                    "STRUDEL_MCP_RUNTIME_GRANT_FILE or XDG_RUNTIME_DIR is required",
                )),
            }
        }
        None => Arc::new(UnavailablePatternRuntime::new(
            "runtime_endpoint not configured; set STRUDEL_MCP_RUNTIME_ENDPOINT",
        )),
    };

    let server = StrudelServer::new(
        atlas.clone(),
        syntax,
        analyzer,
        formatter,
        atlas,
        context,
        runtime,
        limits,
    );
    let service = server
        .serve(stdio())
        .await
        .context("start MCP stdio service")?;
    service.waiting().await.context("MCP service stopped")?;
    Ok(())
}

/// Default grant path matching `strdl-nvim`'s `vim.fn.stdpath('run')` on Linux.
fn default_grant_file(xdg_runtime_dir: Option<String>) -> Option<std::path::PathBuf> {
    xdg_runtime_dir
        .map(|dir| std::path::PathBuf::from(dir).join("nvim/strdl-mcp-runtime/grant.json"))
}

#[cfg(test)]
mod tests {
    use super::default_grant_file;

    #[test]
    fn default_grant_path_matches_strdl_nvim_stdpath_run() {
        assert_eq!(
            default_grant_file(Some("/run/user/1000".to_owned())),
            Some(std::path::PathBuf::from(
                "/run/user/1000/nvim/strdl-mcp-runtime/grant.json"
            ))
        );
        assert_eq!(default_grant_file(None), None);
    }
}
