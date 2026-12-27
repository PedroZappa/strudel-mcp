//! Configuration and backend boundary for Strudel intelligence adapters.
//!
//! Phase 2 adds the Atlas and tree-sitter adapters. Language-server and
//! formatter adapters arrive in Phase 3.

pub mod atlas;
pub mod config;
pub mod context;
pub mod formatter;
pub mod lsp;
mod offsets;
pub mod runtime;
pub mod tree_sitter;

pub use atlas::AtlasAdapter;
pub use config::{BackendConfig, Limits};
pub use context::{FileContextProvider, UnavailableSessionContext};
pub use formatter::{FormatterAdapter, UnavailableFormatter};
pub use lsp::{LspAdapter, UnavailableLanguageAnalyzer};
pub use runtime::{LoopbackPatternRuntime, UnavailablePatternRuntime};
pub use tree_sitter::TreeSitterParser;
