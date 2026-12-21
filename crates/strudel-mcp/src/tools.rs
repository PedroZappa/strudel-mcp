//! Generated tool schemas for the first milestone.
//!
//! Schemas come from domain types in `strudel-core` so the MCP layer never
//! maintains a second copy of the tool contracts.

use schemars::schema_for;
use serde_json::Value;
use strudel_core::{DocHit, DocQuery, ParseOutcome, ParseRequest};

/// JSON Schema for `strudel_lookup` input.
pub fn lookup_input_schema() -> Value {
    serde_json::to_value(schema_for!(DocQuery)).expect("JSON Schema is serializable")
}

/// JSON Schema for `strudel_lookup` output.
pub fn lookup_output_schema() -> Value {
    serde_json::to_value(schema_for!(Vec<DocHit>)).expect("JSON Schema is serializable")
}

/// JSON Schema for `strudel_inspect` input.
pub fn inspect_input_schema() -> Value {
    serde_json::to_value(schema_for!(ParseRequest)).expect("JSON Schema is serializable")
}

/// JSON Schema for `strudel_inspect` output.
pub fn inspect_output_schema() -> Value {
    serde_json::to_value(schema_for!(ParseOutcome)).expect("JSON Schema is serializable")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_rmcp_schema<T: rmcp::schemars::JsonSchema>() {}

    #[test]
    fn lookup_input_requires_query_and_publishes_bounds() {
        let schema = lookup_input_schema();
        assert_eq!(schema["required"][0], "query");
        assert_eq!(schema["properties"]["query"]["maxLength"], 200);
        assert_eq!(schema["properties"]["query"]["minLength"], 1);
        assert_eq!(schema["properties"]["limit"]["maximum"], 50);
        assert_eq!(schema["properties"]["limit"]["minimum"], 1);
        assert_eq!(schema["properties"]["limit"]["default"], 10);
    }

    #[test]
    fn lookup_output_is_an_array() {
        let schema = lookup_output_schema();
        assert_eq!(schema["type"], "array");
    }

    #[test]
    fn inspect_input_requires_source_and_publishes_bounds() {
        let schema = inspect_input_schema();
        assert_eq!(schema["required"][0], "source");
        assert_eq!(schema["properties"]["source"]["maxLength"], 65_536);
        assert_eq!(schema["properties"]["max_nodes"]["maximum"], 20_000);
        assert_eq!(schema["properties"]["max_nodes"]["default"], 1000);
        assert_eq!(schema["properties"]["include_text"]["default"], true);
    }

    #[test]
    fn inspect_output_is_a_structured_object() {
        let schema = inspect_output_schema();
        assert_eq!(schema["type"], "object");
        for field in ["root", "diagnostics", "coverage", "truncated"] {
            assert!(
                schema["required"]
                    .as_array()
                    .expect("required array")
                    .iter()
                    .any(|value| value == field),
                "missing required field {field}"
            );
        }
    }

    #[test]
    fn domain_types_satisfy_rmcp_schema_trait() {
        assert_rmcp_schema::<DocQuery>();
        assert_rmcp_schema::<ParseRequest>();
        assert_rmcp_schema::<DocHit>();
        assert_rmcp_schema::<ParseOutcome>();
    }
}
