use std::process::Stdio;

use serde_json::{Value, json};
use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
    process::{Child, Command},
    time::{Duration, timeout},
};

fn spawn_server() -> Child {
    Command::new(env!("CARGO_BIN_EXE_strudel-mcp"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn strudel-mcp")
}

async fn send(stdin: &mut tokio::process::ChildStdin, message: Value) {
    let line = serde_json::to_string(&message).expect("serialize request");
    stdin
        .write_all(line.as_bytes())
        .await
        .expect("write request");
    stdin.write_all(b"\n").await.expect("write newline");
    stdin.flush().await.expect("flush request");
}

async fn read_response(stdout: &mut BufReader<tokio::process::ChildStdout>) -> Value {
    timeout(Duration::from_secs(15), async {
        loop {
            let mut line = String::new();
            let read = stdout.read_line(&mut line).await.expect("read stdout");
            assert_ne!(read, 0, "server closed stdout before responding");
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            let value: Value = serde_json::from_str(trimmed).expect("valid JSON-RPC message");
            if value.get("id").is_some() {
                return value;
            }
        }
    })
    .await
    .expect("response within timeout")
}

#[tokio::test]
async fn stdio_server_discovers_and_calls_tools() {
    let mut child = spawn_server();
    let mut stdin = child.stdin.take().expect("child stdin");
    let mut stdout = BufReader::new(child.stdout.take().expect("child stdout"));

    send(
        &mut stdin,
        json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "initialize",
            "params": {
                "protocolVersion": "2025-11-25",
                "capabilities": {},
                "clientInfo": {"name": "test-client", "version": "1.0.0"}
            }
        }),
    )
    .await;
    let init = read_response(&mut stdout).await;
    assert_eq!(init["id"], 1);
    assert!(init["result"]["serverInfo"]["name"].is_string());

    send(
        &mut stdin,
        json!({"jsonrpc": "2.0", "method": "notifications/initialized"}),
    )
    .await;

    send(
        &mut stdin,
        json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list", "params": {}}),
    )
    .await;
    let listed = read_response(&mut stdout).await;
    let names: Vec<&str> = listed["result"]["tools"]
        .as_array()
        .expect("tool array")
        .iter()
        .map(|tool| tool["name"].as_str().expect("tool name"))
        .collect();
    for expected in [
        "strudel_lookup",
        "strudel_inspect",
        "strudel_validate",
        "strudel_diagnostics",
        "strudel_explain",
        "strudel_format",
        "strudel_find_examples",
        "strudel_api_metadata",
        "strudel_parse_mini",
        "strudel_pattern_structure",
        "strudel_complete",
        "strudel_symbols",
        "strudel_code_actions",
        "strudel_pattern_events",
    ] {
        assert!(names.contains(&expected), "missing tool {expected}");
    }

    send(
        &mut stdin,
        json!({
            "jsonrpc": "2.0",
            "id": 3,
            "method": "tools/call",
            "params": {
                "name": "strudel_lookup",
                "arguments": {"query": "jux", "limit": 5}
            }
        }),
    )
    .await;
    let called = read_response(&mut stdout).await;
    assert_eq!(
        called["result"]["structuredContent"]["source"],
        "strudel-atlas"
    );
    assert_eq!(
        called["result"]["structuredContent"]["dataset_version"],
        "0.2.1"
    );
    assert!(
        !called["result"]["structuredContent"]["results"]
            .as_array()
            .expect("results array")
            .is_empty()
    );

    send(
        &mut stdin,
        json!({
            "jsonrpc": "2.0",
            "id": 4,
            "method": "tools/call",
            "params": {
                "name": "strudel_inspect",
                "arguments": {"source": "s(\"bd sd\")"}
            }
        }),
    )
    .await;
    let inspected = read_response(&mut stdout).await;
    assert_eq!(
        inspected["result"]["structuredContent"]["root"]["kind"],
        "source_file"
    );

    send(
        &mut stdin,
        json!({
            "jsonrpc": "2.0",
            "id": 5,
            "method": "tools/call",
            "params": {
                "name": "strudel_format",
                "arguments": {
                "source": "$ : note(\"c3\")",
                "options": {},
                "range": {"start_utf16": 0, "end_utf16": 3}
            }
            }
        }),
    )
    .await;
    let formatted = read_response(&mut stdout).await;
    assert_eq!(
        formatted["result"]["structuredContent"]["formatted"],
        "$: note(\"c3\")"
    );

    send(
        &mut stdin,
        json!({
            "jsonrpc": "2.0",
            "id": 6,
            "method": "tools/call",
            "params": {
                "name": "strudel_diagnostics",
                "arguments": {
                    "uri": "file:///stdio.strdl",
                    "source": "notARealFunction(\"x\")",
                    "version": 1
                }
            }
        }),
    )
    .await;
    let diagnostics = read_response(&mut stdout).await;
    assert!(
        !diagnostics["result"]["structuredContent"]["diagnostics"]
            .as_array()
            .expect("diagnostics array")
            .is_empty()
    );

    send(
        &mut stdin,
        json!({
            "jsonrpc": "2.0",
            "id": 12,
            "method": "tools/call",
            "params": {
                "name": "strudel_find_examples",
                "arguments": {"query": "polymeter", "limit": 5}
            }
        }),
    )
    .await;
    let examples = read_response(&mut stdout).await;
    assert!(
        !examples["result"]["structuredContent"]["results"]
            .as_array()
            .expect("examples array")
            .is_empty()
    );
    assert_eq!(
        examples["result"]["structuredContent"]["dataset_version"],
        "0.2.1"
    );

    send(
        &mut stdin,
        json!({
            "jsonrpc": "2.0",
            "id": 13,
            "method": "tools/call",
            "params": {
                "name": "strudel_api_metadata",
                "arguments": {"id": "function.jux"}
            }
        }),
    )
    .await;
    let metadata = read_response(&mut stdout).await;
    assert_eq!(
        metadata["result"]["structuredContent"]["entry"]["id"],
        "function.jux"
    );

    send(
        &mut stdin,
        json!({
            "jsonrpc": "2.0",
            "id": 14,
            "method": "tools/call",
            "params": {
                "name": "strudel_pattern_structure",
                "arguments": {"source": "<bd hh>*2", "include_docs": true}
            }
        }),
    )
    .await;
    let structure = read_response(&mut stdout).await;
    let structure = &structure["result"]["structuredContent"];
    assert_eq!(structure["syntax_only"], true);
    assert!(structure["step_count"].as_u64().unwrap_or(0) >= 2);
    assert!(
        structure["semantic_limits"]
            .as_array()
            .expect("limits")
            .len()
            >= 4
    );
    assert!(
        structure["operator_docs"]
            .as_array()
            .expect("operator docs")
            .iter()
            .any(|doc| doc["doc_id"] == "operator.mini.alternate")
    );

    send(
        &mut stdin,
        json!({
            "jsonrpc": "2.0",
            "id": 15,
            "method": "tools/call",
            "params": {
                "name": "strudel_complete",
                "arguments": {
                    "uri": "file:///stdio.strdl",
                    "source": "note(\"c3\").g",
                    "version": 1,
                    "position": {"line": 0, "utf16_column": 13}
                }
            }
        }),
    )
    .await;
    let completed = read_response(&mut stdout).await;
    assert!(
        completed["result"]["structuredContent"]["items"]
            .as_array()
            .expect("completion array")
            .iter()
            .any(|item| item["label"] == "gain")
    );

    send(
        &mut stdin,
        json!({
            "jsonrpc": "2.0",
            "id": 16,
            "method": "tools/call",
            "params": {
                "name": "strudel_pattern_events",
                "arguments": {"source": "s(\"bd sd\")"}
            }
        }),
    )
    .await;
    let events = read_response(&mut stdout).await;
    assert_eq!(
        events["result"]["structuredContent"]["code"],
        "backend_unavailable"
    );

    send(
        &mut stdin,
        json!({"jsonrpc": "2.0", "id": 7, "method": "resources/list", "params": {}}),
    )
    .await;
    let listed = read_response(&mut stdout).await;
    let uris: Vec<&str> = listed["result"]["resources"]
        .as_array()
        .expect("resource array")
        .iter()
        .map(|item| item["uri"].as_str().expect("resource uri"))
        .collect();
    assert!(uris.contains(&"strudel://atlas/overview"));
    assert!(uris.contains(&"strudel://atlas/mini-notation"));
    assert!(uris.contains(&"strudel://atlas/guides"));

    send(
        &mut stdin,
        json!({"jsonrpc": "2.0", "id": 8, "method": "resources/templates/list", "params": {}}),
    )
    .await;
    let templates = read_response(&mut stdout).await;
    assert!(
        templates["result"]["resourceTemplates"]
            .as_array()
            .expect("template array")
            .iter()
            .any(|item| item["uriTemplate"] == "strudel://atlas/entities/{id}")
    );

    send(
        &mut stdin,
        json!({
            "jsonrpc": "2.0",
            "id": 9,
            "method": "resources/read",
            "params": {"uri": "strudel://atlas/overview"}
        }),
    )
    .await;
    let resource = read_response(&mut stdout).await;
    let text = resource["result"]["contents"][0]["text"]
        .as_str()
        .expect("resource text");
    assert!(text.contains("dataset_version"));
    assert!(text.contains("Strudel contributors"));

    send(
        &mut stdin,
        json!({"jsonrpc": "2.0", "id": 10, "method": "prompts/list", "params": {}}),
    )
    .await;
    let prompted = read_response(&mut stdout).await;
    let prompt_names: Vec<&str> = prompted["result"]["prompts"]
        .as_array()
        .expect("prompt array")
        .iter()
        .map(|item| item["name"].as_str().expect("prompt name"))
        .collect();
    for expected in [
        "explain_strudel_code",
        "debug_strudel_pattern",
        "create_strudel_pattern",
        "optimize_strudel_expression",
        "translate_musical_idea",
        "explore_mini_notation",
        "evolve_live_pattern",
        "explain_guide_concept",
        "diagnose_live_context",
    ] {
        assert!(
            prompt_names.contains(&expected),
            "missing prompt {expected}"
        );
    }

    send(
        &mut stdin,
        json!({
            "jsonrpc": "2.0",
            "id": 11,
            "method": "prompts/get",
            "params": {
                "name": "explore_mini_notation",
                "arguments": {"notation": "bd sd"}
            }
        }),
    )
    .await;
    let prompt = read_response(&mut stdout).await;
    let prompt_text = prompt["result"]["messages"][0]["content"]["text"]
        .as_str()
        .expect("prompt text");
    assert!(prompt_text.contains("strudel_parse_mini"));
    assert!(prompt_text.contains("strudel_pattern_structure"));
    assert!(prompt_text.contains("strudel://atlas/mini-notation"));

    drop(stdin);
    let _ = child.kill().await;
}

#[tokio::test]
async fn stdio_server_exposes_guide_resources_and_manifest_version() {
    let mut child = spawn_server();
    let mut stdin = child.stdin.take().expect("child stdin");
    let mut stdout = BufReader::new(child.stdout.take().expect("child stdout"));

    send(
        &mut stdin,
        json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "initialize",
            "params": {
                "protocolVersion": "2025-11-25",
                "capabilities": {},
                "clientInfo": {"name": "test-client", "version": "1.0.0"}
            }
        }),
    )
    .await;
    read_response(&mut stdout).await;
    send(
        &mut stdin,
        json!({"jsonrpc": "2.0", "method": "notifications/initialized"}),
    )
    .await;

    send(
        &mut stdin,
        json!({
            "jsonrpc": "2.0",
            "id": 2,
            "method": "tools/call",
            "params": {
                "name": "strudel_lookup",
                "arguments": {"query": "polymeter", "limit": 10}
            }
        }),
    )
    .await;
    let looked = read_response(&mut stdout).await;
    let content = &looked["result"]["structuredContent"];
    assert_eq!(content["dataset_version"], "0.2.1");
    assert!(
        content["results"]
            .as_array()
            .expect("results")
            .iter()
            .any(|hit| hit["id"] == "recipe.recipes.recipes.polymeter")
    );

    send(
        &mut stdin,
        json!({
            "jsonrpc": "2.0",
            "id": 3,
            "method": "resources/read",
            "params": {"uri": "strudel://atlas/guides"}
        }),
    )
    .await;
    let guides = read_response(&mut stdout).await;
    let guides_text = guides["result"]["contents"][0]["text"]
        .as_str()
        .expect("guides text");
    let guides_json: Value = serde_json::from_str(guides_text).expect("guides JSON");
    assert_eq!(guides_json["domain"], "guides");
    assert_eq!(guides_json["count"], 50);
    assert!(
        !guides_json["entities"]
            .as_array()
            .expect("entities")
            .is_empty()
    );

    send(
        &mut stdin,
        json!({
            "jsonrpc": "2.0",
            "id": 4,
            "method": "resources/read",
            "params": {"uri": "strudel://atlas/entities/tutorial.learn.mini-notation"}
        }),
    )
    .await;
    let entity = read_response(&mut stdout).await;
    let entity_text = entity["result"]["contents"][0]["text"]
        .as_str()
        .expect("entity text");
    let entity_json: Value = serde_json::from_str(entity_text).expect("entity JSON");
    assert_eq!(entity_json["id"], "tutorial.learn.mini-notation");
    assert!(
        entity_json["details"]["detail"]
            .as_str()
            .expect("guide prose")
            .contains("mini-notation")
    );
    assert!(
        entity_json["details"]["attribution"]
            .as_str()
            .expect("attribution")
            .contains("strudel.cc")
    );
    assert!(
        !entity_json["details"]["sources"]
            .as_array()
            .expect("sources")
            .is_empty()
    );
    assert!(
        !entity_json["details"]["examples"]
            .as_array()
            .expect("examples")
            .is_empty()
    );

    send(
        &mut stdin,
        json!({
            "jsonrpc": "2.0",
            "id": 5,
            "method": "resources/read",
            "params": {"uri": "strudel://atlas/entities/does.not.exist"}
        }),
    )
    .await;
    let missing = read_response(&mut stdout).await;
    assert_eq!(
        missing["error"]["code"], -32002,
        "missing entity is resource_not_found"
    );
    assert!(
        missing["error"]["message"]
            .as_str()
            .expect("error message")
            .contains("resource_not_found")
    );

    drop(stdin);
    let _ = child.kill().await;
}

#[tokio::test]
async fn stdio_server_reads_opt_in_session_context_resources() {
    use std::{
        fs,
        os::unix::fs::PermissionsExt,
        process::id,
        time::{SystemTime, UNIX_EPOCH},
    };

    let now_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_millis() as u64;
    let path = std::env::temp_dir().join(format!("strudel-mcp-stdio-ctx-{}-{now_ms}", id()));
    let snapshot = json!({
        "uri": "file:///live.strdl",
        "version": 4,
        "language_id": "strudel",
        "cursor": {"line": 0, "utf16_column": 11},
        "selection": null,
        "pattern_excerpt": "s(\"bd sd\")",
        "diagnostics": [],
        "captured_at_ms": now_ms,
    });
    fs::write(&path, snapshot.to_string()).expect("write context snapshot");
    fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).expect("chmod");

    let child = Command::new(env!("CARGO_BIN_EXE_strudel-mcp"))
        .env("STRUDEL_MCP_CONTEXT_FILE", &path)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn strudel-mcp");
    let mut child = child;
    let mut stdin = child.stdin.take().expect("child stdin");
    let mut stdout = BufReader::new(child.stdout.take().expect("child stdout"));

    send(
        &mut stdin,
        json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "initialize",
            "params": {
                "protocolVersion": "2025-11-25",
                "capabilities": {},
                "clientInfo": {"name": "test-client", "version": "1.0.0"}
            }
        }),
    )
    .await;
    read_response(&mut stdout).await;
    send(
        &mut stdin,
        json!({"jsonrpc": "2.0", "method": "notifications/initialized"}),
    )
    .await;

    send(
        &mut stdin,
        json!({"jsonrpc": "2.0", "id": 2, "method": "resources/list", "params": {}}),
    )
    .await;
    let listed = read_response(&mut stdout).await;
    let uris: Vec<&str> = listed["result"]["resources"]
        .as_array()
        .expect("resources")
        .iter()
        .map(|item| item["uri"].as_str().expect("uri"))
        .collect();
    for expected in [
        "strudel://session/buffer",
        "strudel://session/selection",
        "strudel://session/diagnostics",
    ] {
        assert!(uris.contains(&expected), "missing {expected}");
    }

    send(
        &mut stdin,
        json!({
            "jsonrpc": "2.0",
            "id": 3,
            "method": "resources/read",
            "params": {"uri": "strudel://session/buffer"}
        }),
    )
    .await;
    let read = read_response(&mut stdout).await;
    let text = read["result"]["contents"][0]["text"]
        .as_str()
        .expect("resource text");
    let value: Value = serde_json::from_str(text).expect("resource JSON");
    assert_eq!(value["uri"], "file:///live.strdl");
    assert_eq!(value["cursor"]["utf16_column"], 11);
    assert_eq!(value["pattern_excerpt"], "s(\"bd sd\")");

    drop(stdin);
    let _ = child.kill().await;
}

#[tokio::test]
async fn stdio_server_answers_server_discover() {
    let mut child = spawn_server();
    let mut stdin = child.stdin.take().expect("child stdin");
    let mut stdout = BufReader::new(child.stdout.take().expect("child stdout"));

    send(
        &mut stdin,
        json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "server/discover",
            "params": {
                "_meta": {
                    "io.modelcontextprotocol/protocolVersion": "2026-07-28",
                    "io.modelcontextprotocol/clientCapabilities": {},
                    "io.modelcontextprotocol/clientInfo": {
                        "name": "test-client",
                        "version": "1.0.0"
                    }
                }
            }
        }),
    )
    .await;
    let discovered = read_response(&mut stdout).await;
    assert_eq!(discovered["id"], 1);
    let versions = discovered["result"]["supportedVersions"]
        .as_array()
        .expect("supported versions");
    assert!(versions.iter().any(|value| value == "2026-07-28"));

    drop(stdin);
    let _ = child.kill().await;
}
