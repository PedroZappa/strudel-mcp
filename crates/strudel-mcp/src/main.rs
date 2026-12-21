use std::sync::Arc;

use anyhow::{Context, Result};
use rmcp::{ServiceExt, transport::stdio};
use strudel_integrations::{
    AtlasAdapter, BackendConfig, FormatterAdapter, LspAdapter, TreeSitterParser,
    UnavailableFormatter, UnavailableLanguageAnalyzer,
};
use strudel_mcp::server::StrudelServer;
use tracing::warn;
use tracing_subscriber::EnvFilter;

const FORMATTER_BRIDGE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../strudel-integrations/resources/formatter_bridge.js"
);

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let config = BackendConfig::default();
    config.validate().map_err(anyhow::Error::msg)?;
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

    let formatter: Arc<dyn strudel_core::Formatter> = match &config.node_runtime {
        Some(runtime) => match FormatterAdapter::new(runtime, FORMATTER_BRIDGE.as_ref()).await {
            Ok(adapter) => Arc::new(adapter),
            Err(error) => {
                warn!("formatter backend unavailable: {error}");
                Arc::new(UnavailableFormatter::new(error.to_string()))
            }
        },
        None => Arc::new(UnavailableFormatter::new("no node_runtime configured")),
    };

    let server = StrudelServer::new(atlas.clone(), syntax, analyzer, formatter, atlas, limits);
    let service = server
        .serve(stdio())
        .await
        .context("start MCP stdio service")?;
    service.waiting().await.context("MCP service stopped")?;
    Ok(())
}
