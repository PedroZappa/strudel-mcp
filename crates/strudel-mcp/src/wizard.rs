//! Pure catalog and helpers for the opt-in OpenCode compatibility wizard.
//!
//! Nothing in this module launches a process or reads stdin. The CLI in
//! `src/bin/strudel-mcp-wizard.rs` owns all I/O and terminal colour, so
//! deterministic tests can assert the catalog without launching OpenCode.

use std::fmt::Write as _;

/// Handoff format version written to every verdict line.
pub const VERSION: &str = "1";

/// Escalating complexity tiers. Never skip ahead in a run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Tier {
    Baseline,
    Core,
    Stress,
}

impl Tier {
    /// Monotonic complexity rank, used to assert escalation.
    pub const fn rank(self) -> u8 {
        match self {
            Self::Baseline => 0,
            Self::Core => 1,
            Self::Stress => 2,
        }
    }

    /// Lowercase name used by `--tier` and result lines.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Baseline => "baseline",
            Self::Core => "core",
            Self::Stress => "stress",
        }
    }

    /// Parse a tier name.
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "baseline" => Some(Self::Baseline),
            "core" => Some(Self::Core),
            "stress" => Some(Self::Stress),
            _ => None,
        }
    }
}

/// One operator-run compatibility case.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Case {
    pub id: &'static str,
    pub title: &'static str,
    pub tier: Tier,
    /// Hardcoded, safe command used by the CLI launcher.
    pub command: &'static str,
    /// Exact text to paste into OpenCode when the case uses the TUI.
    pub task: &'static str,
    /// Concrete actions; each one is a single observable operation.
    pub steps: &'static [&'static str],
    /// Observable condition that makes the case a pass.
    pub expected: &'static str,
    /// Concrete symptom that makes the case a fail.
    pub fail_if: &'static str,
}

/// The complete escalating catalog.
pub fn catalog() -> Vec<Case> {
    vec![
        Case {
            id: "connection",
            title: "Server connects to OpenCode",
            tier: Tier::Baseline,
            command: "opencode mcp list",
            task: "Terminal only — no OpenCode prompt is needed for this case.",
            steps: &[
                "Run exactly: opencode mcp list",
                "Find the line that starts with the server name strdl.",
                "Check that the line shows a check mark and the word connected.",
            ],
            expected: "The output contains a line like: ✓ strdl connected",
            fail_if: "strdl is absent, the line shows an error, or its status is not connected.",
        },
        Case {
            id: "tool_list",
            title: "Tools appear on the native list",
            tier: Tier::Baseline,
            command: "opencode --standalone",
            task: "List all MCP tools provided by the strdl server.",
            steps: &[
                "Start OpenCode in the fixture directory (config has codemode false).",
                "Paste the task into the prompt and submit it.",
                "Look for the two full tool names in the answer.",
            ],
            expected: "Both strdl_strudel_lookup and strdl_strudel_inspect are named.",
            fail_if: "Either tool is missing, renamed, or appears only inside Code Mode.",
        },
        Case {
            id: "lookup_structured",
            title: "Lookup returns structured content",
            tier: Tier::Core,
            command: "opencode --standalone",
            task: "Call strdl_strudel_lookup with query \"jux\" and limit 5. Show me the raw structured result.",
            steps: &[
                "Start OpenCode in the fixture directory.",
                "Paste the task exactly and submit it.",
                "Find the JSON field source and the results array in the rendered tool result.",
                "Check the verification value on one result.",
            ],
            expected: "source equals strudel-atlas, results is a non-empty array, and verification is shown.",
            fail_if: "Only prose is shown, source is missing, results is empty for jux, or a tool error appears.",
        },
        Case {
            id: "inspect_mini",
            title: "Inspection exposes mini-notation",
            tier: Tier::Core,
            command: "opencode --standalone",
            task: "Call strdl_strudel_inspect with source s(\"bd sd\") and show me the raw JSON result.",
            steps: &[
                "Start OpenCode in the fixture directory.",
                "Paste the task exactly and submit it.",
                "Check root.kind, the mini_notation array, and coverage.has_errors.",
            ],
            expected: "root.kind is source_file, mini_notation is non-empty, and has_errors is false.",
            fail_if: "A tool error appears, mini_notation is missing/empty, or root.kind differs.",
        },
        Case {
            id: "error_rendering",
            title: "Invalid input is visible to the user",
            tier: Tier::Core,
            command: "opencode --standalone",
            task: "Call strdl_strudel_lookup with an empty query string. Report exactly what you see.",
            steps: &[
                "Start OpenCode in the fixture directory.",
                "Paste the task exactly and submit it.",
                "Read how the client renders the failure.",
            ],
            expected: "An invalid-params error mentioning an empty query is visible to the user.",
            fail_if: "An empty successful result is shown, or the failure is hidden behind an opaque internal error.",
        },
        Case {
            id: "large_inspect",
            title: "Large source stays bounded",
            tier: Tier::Stress,
            command: "opencode --standalone",
            task: "Repeat the line note(\"c3 e3 g3\").gain(0.7) until the source is about 20 KB, then call strdl_strudel_inspect on it.",
            steps: &[
                "Start OpenCode in the fixture directory.",
                "Paste the task exactly and submit it.",
                "Wait for the response and check that it is readable JSON.",
                "Read the truncated boolean and compare it with the node count.",
            ],
            expected: "A bounded response arrives; truncated is true only if the node cap was reached.",
            fail_if: "The client hangs, the result is silently clipped, or truncated is wrong.",
        },
        Case {
            id: "code_mode",
            title: "Code Mode groups the tools",
            tier: Tier::Stress,
            command: "opencode --standalone",
            task: "List the available MCP tool groups. Do not call any tools.",
            steps: &[
                "Start OpenCode in the fixture directory (config has codemode true).",
                "Paste the task exactly and submit it.",
                "Look for the group name and its two tools.",
            ],
            expected: "The tools are grouped under tools.strdl with lookup and inspect available.",
            fail_if: "The server is absent or the tools are not reachable through the strdl group.",
        },
        Case {
            id: "resource_reads",
            title: "Resource reads are bounded and explicit",
            tier: Tier::Stress,
            command: "opencode --standalone",
            task: "List MCP resources from strdl, read strudel://atlas/overview, then try a missing entity ID.",
            steps: &[
                "Start OpenCode in the fixture directory.",
                "Paste the task exactly and submit it.",
                "Check that Atlas domain resources and the entity template are advertised.",
                "Check that the overview read is bounded and that a missing ID returns an explicit error.",
            ],
            expected: "Advertised Atlas resources are listed, one bounded resource reads cleanly, and a missing ID returns an explicit not-found error.",
            fail_if: "The client errors out, hangs, invents unadvertised resources, or shows an empty success for a missing ID.",
        },
    ]
}

/// Select cases by tier and/or explicit IDs. Explicit IDs win over tier.
pub fn select(tier: Option<Tier>, only: &[String]) -> Vec<Case> {
    catalog()
        .into_iter()
        .filter(|case| {
            if !only.is_empty() {
                return only.iter().any(|id| id == case.id);
            }
            tier.is_none_or(|selected| selected == case.tier)
        })
        .collect()
}

/// Render a self-contained fixture with numbered steps and repeatable commands.
pub fn fixture(case: &Case, config: &str) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "# Case: {} [{}]", case.id, case.tier.as_str());
    let _ = writeln!(out, "# Title: {}", case.title);
    let _ = writeln!(out, "# Repeatable command: {}", case.command);
    let _ = writeln!(out, "# Task to paste into OpenCode: {}", case.task);
    let _ = writeln!(out, "# Pass when: {}", case.expected);
    let _ = writeln!(out, "# Fail if: {}", case.fail_if);
    out.push_str("# OpenCode config for this case (JSONC):\n");
    for line in config.lines() {
        let _ = writeln!(out, "# {line}");
    }
    out.push_str("\nDO THESE STEPS:\n");
    for (index, step) in case.steps.iter().enumerate() {
        let _ = writeln!(out, "{}. {step}", index + 1);
    }
    let _ = writeln!(
        out,
        "{}. Compare what you saw with Pass when / Fail if above.",
        case.steps.len() + 1
    );
    let _ = writeln!(
        out,
        "{}. Record a verdict: [p]ass [f]ail [s]kip [n]ote [r]elaunch [q]uit",
        case.steps.len() + 2
    );
    out
}

/// OpenCode config used by a case; the Code Mode case toggles `codemode`.
pub fn case_config(case: &Case, binary: &str) -> String {
    let codemode = case.id == "code_mode";
    format!(
        "{{\n  \"$schema\": \"https://opencode.ai/config.json\",\n  \"mcp\": {{\n    \"servers\": {{\n      \"strdl\": {{\n        \"type\": \"local\",\n        \"command\": [\"{binary}\"],\n        \"codemode\": {codemode}\n      }}\n    }}\n  }}\n}}\n"
    )
}

/// Render one machine-readable verdict line.
pub fn verdict_line(case: &Case, status: &str, note: Option<&str>, timestamp: &str) -> String {
    let mut value = serde_json::json!({
        "version": VERSION,
        "timestamp": timestamp,
        "case_id": case.id,
        "status": status,
        "title": case.title,
        "tier": case.tier.as_str(),
    });
    if let Some(note) = note.filter(|text| !text.is_empty()) {
        value["note"] = serde_json::Value::String(note.to_owned());
    }
    serde_json::to_string(&value).expect("verdict is serializable")
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::{Case, Tier, case_config, catalog, fixture, select, verdict_line};

    #[test]
    fn catalog_is_unique_and_escalating() {
        let cases = catalog();
        let mut ids = BTreeSet::new();
        let mut previous = 0;
        for case in &cases {
            assert!(ids.insert(case.id), "duplicate case {}", case.id);
            assert!(
                case.tier.rank() >= previous,
                "tier regression at {}",
                case.id
            );
            previous = case.tier.rank();
            assert!(!case.task.is_empty(), "empty task for {}", case.id);
            assert!(!case.steps.is_empty(), "no steps for {}", case.id);
            assert!(
                !case.expected.is_empty(),
                "no pass criterion for {}",
                case.id
            );
            assert!(
                !case.fail_if.is_empty(),
                "no fail criterion for {}",
                case.id
            );
        }
        assert_eq!(cases.len(), 8);
    }

    #[test]
    fn resource_reads_case_matches_published_resources() {
        let case = catalog()
            .into_iter()
            .find(|case| case.id == "resource_reads")
            .expect("resource_reads case");
        assert!(
            case.task.contains("strudel://atlas/overview")
                && case.expected.contains("Atlas resources"),
            "task and criterion must name currently advertised resources"
        );
        assert!(
            case.fail_if.contains("missing ID"),
            "fail criterion must reject an empty success for a missing ID"
        );
        assert!(
            !case.expected.contains("No resources are advertised yet"),
            "stale pre-Phase-4 criterion must not return"
        );
    }

    #[test]
    fn selection_by_id_overrides_tier() {
        let selected = select(Some(Tier::Baseline), &["large_inspect".to_owned()]);
        assert_eq!(selected.len(), 1);
        assert_eq!(selected[0].id, "large_inspect");
    }

    #[test]
    fn fixture_explains_task_and_criteria() {
        let case: Case = catalog().into_iter().next().expect("first case");
        let fixture = fixture(&case, "{}");
        assert!(fixture.contains("# Task to paste into OpenCode:"));
        assert!(fixture.contains("# Pass when:"));
        assert!(fixture.contains("# Fail if:"));
        assert!(fixture.contains("DO THESE STEPS:"));
        assert!(fixture.contains("1. "));
        assert!(fixture.contains("[p]ass"));
    }

    #[test]
    fn verdict_line_is_one_json_object() {
        let case: Case = catalog().into_iter().next().expect("first case");
        let line = verdict_line(&case, "pass", Some("ok"), "2026-12-21T00:00:00Z");
        let value: serde_json::Value = serde_json::from_str(&line).expect("valid JSON");
        assert_eq!(value["version"], "1");
        assert_eq!(value["case_id"], "connection");
        assert_eq!(value["status"], "pass");
        assert_eq!(value["note"], "ok");
    }

    #[test]
    fn code_mode_case_enables_codemode() {
        let case = catalog()
            .into_iter()
            .find(|case| case.id == "code_mode")
            .expect("code mode case");
        assert!(case_config(&case, "/bin/strudel-mcp").contains("\"codemode\": true"));
    }
}
