//! MCP-independent domain models, errors and integration contracts.
//!
//! Nothing in this crate depends on MCP, Tokio, or any Strudel backend. Types
//! derive `serde` and `JsonSchema` so the protocol layer can generate tool
//! schemas directly from them.

pub mod error;
pub mod model;
pub mod traits;

pub use error::IntegrationError;
pub use model::*;
pub use traits::*;
