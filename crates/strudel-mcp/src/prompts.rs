//! Pure, deterministic prompt text for the tool-grounded workflow library.
//!
//! Every prompt routes the agent through the server's tools and resources
//! instead of relying on pretrained Strudel knowledge.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct CodeArgs {
    #[schemars(description = "Strudel source code to work with")]
    pub code: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct IdeaArgs {
    #[schemars(description = "Musical idea in plain language")]
    pub idea: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct NotationArgs {
    #[schemars(description = "Mini-notation expression to explore")]
    pub notation: String,
}

/// `explain_strudel_code` text.
pub fn explain_code(args: &CodeArgs) -> String {
    format!(
        "Explain this Strudel source:\n\n{}\n\nWorkflow:\n\
         1. Call strudel_inspect and describe the returned CST structure.\n\
         2. For unfamiliar names, call strudel_lookup before explaining them.\n\
         3. Call strudel_diagnostics when inspection reports errors.\n\
         4. Cite the documentation IDs you found. Do not execute the code or \
         guess API names from memory.",
        args.code
    )
}

/// `debug_strudel_pattern` text.
pub fn debug_pattern(args: &CodeArgs) -> String {
    format!(
        "Debug this Strudel pattern:\n\n{}\n\nWorkflow:\n\
         1. Call strudel_inspect, then strudel_validate.\n\
         2. Treat grammar coverage fields as limits, not as proof that the \
         pattern is invalid.\n\
         3. For each diagnostic, call strudel_lookup on the named function or \
         method before proposing a change.\n\
         4. Propose the smallest edit that removes a diagnostic. Do not execute \
         the pattern and do not invent functions.",
        args.code
    )
}

/// `create_strudel_pattern` text.
pub fn create_pattern(args: &IdeaArgs) -> String {
    format!(
        "Create a Strudel pattern for this idea: {}\n\nWorkflow:\n\
         1. Call strudel_lookup for the functions, methods and concepts the \
         idea needs.\n\
         2. Read strudel://atlas/examples and call strudel_find_examples.\n\
         3. Write the pattern using only names confirmed by those calls.\n\
         4. Call strudel_validate, then strudel_format on the result.\n\
         5. Report which documentation entries support each part. Do not claim \
         the pattern was played or evaluated.",
        args.idea
    )
}

/// `optimize_strudel_expression` text.
pub fn optimize_expression(args: &CodeArgs) -> String {
    format!(
        "Suggest a clearer equivalent for this Strudel expression:\n\n{}\n\nWorkflow:\n\
         1. Call strudel_inspect to identify the current structure.\n\
         2. Call strudel_diagnostics and strudel_lookup before simplifying.\n\
         3. Preserve observable structure; do not change pattern meaning based \
         on assumptions about the runtime.\n\
         4. Call strudel_format on your candidate and compare it with the \
         original structure. Do not execute either version.",
        args.code
    )
}

/// `translate_musical_idea` text.
pub fn translate_idea(args: &IdeaArgs) -> String {
    format!(
        "Translate this musical idea into Strudel: {}\n\nWorkflow:\n\
         1. Call strudel_lookup for matching concepts, functions and examples.\n\
         2. Read strudel://atlas/concepts and strudel://atlas/examples.\n\
         3. Draft a pattern and call strudel_validate plus strudel_format.\n\
         4. Explain the translation using the documentation you retrieved. \
         Do not claim runtime behavior that the tools did not report.",
        args.idea
    )
}

/// `explore_mini_notation` text.
pub fn explore_mini_notation(args: &NotationArgs) -> String {
    format!(
        "Explore this mini-notation expression: {}\n\nWorkflow:\n\
         1. Call strudel_parse_mini and strudel_pattern_structure on the \
         expression.\n\
         2. State the syntax-only structure, node counts and any diagnostics.\n\
         3. Read strudel://atlas/mini-notation and call strudel_lookup for each \
         operator symbol you find.\n\
         4. Report structure and operator meanings only. The server does not \
         evaluate pitches, samples, randomness or event timing. Do not claim \
         those outcomes.",
        args.notation
    )
}

/// `evolve_live_pattern` text for iterative live-coding edits.
pub fn evolve_live_pattern(args: &CodeArgs) -> String {
    format!(
        "Suggest a small, safe evolution of this live Strudel pattern:\n\n{}\n\nWorkflow:\n\
         1. Call strudel_inspect, strudel_validate and strudel_diagnostics; \
         fix existing diagnostics before changing the musical idea.\n\
         2. Call strudel_pattern_structure on any mini-notation strings to \
         understand the current syntax structure.\n\
         3. Call strudel_find_examples and read strudel://atlas/guides before \
         proposing an edit; cite the documentation IDs that support it.\n\
         4. Call strudel_validate and strudel_format (with a UTF-16 range when \
         editing a selection) on the candidate.\n\
         5. Present the smallest diff. Do not execute or audition the pattern \
         and do not claim runtime behavior.",
        args.code
    )
}

/// `explain_guide_concept` text for working from official Strudel guides.
pub fn explain_guide_concept(args: &IdeaArgs) -> String {
    format!(
        "Explain this Strudel guide topic and relate it to code: {}\n\nWorkflow:\n\
         1. Call strudel_lookup with category \"guide\" and read \
         strudel://atlas/guides for matching titles.\n\
         2. Call strudel_api_metadata on the chosen guide ID to retrieve full \
         prose, examples, sources and attribution.\n\
         3. For any example code, call strudel_inspect (or \
         strudel_parse_mini for a mini-notation string) to confirm structure.\n\
         4. Quote only bounded prose from the guide, cite its source URL and \
         attribution, and mark claims as documentation-derived. Do not execute \
         the code.",
        args.idea
    )
}

/// `diagnose_live_context` text for opt-in editor context workflows.
pub fn diagnose_live_context(args: &IdeaArgs) -> String {
    format!(
        "Using the live editor context, help with this request: {}\n\nWorkflow:\n\
         1. Read strudel://session/buffer and strudel://session/selection for \
         the active URI, cursor, selection and bounded pattern excerpt.\n\
         2. Read strudel://session/diagnostics for editor-reported issues.\n\
         3. Call strudel_inspect or strudel_parse_mini on the excerpt, and \
         strudel_validate/strudel_diagnostics on a complete source if available.\n\
         4. Call strudel_lookup or strudel_api_metadata before citing a name, \
         and strudel_complete when suggesting a replacement.\n\
         5. Propose the smallest edit and use strudel_format with a UTF-16 \
         range when targeting a selection. Do not execute or audition code, \
         and do not claim runtime behavior.",
        args.idea
    )
}

#[cfg(test)]
mod tests {
    use super::{
        CodeArgs, IdeaArgs, NotationArgs, create_pattern, debug_pattern, diagnose_live_context,
        evolve_live_pattern, explain_code, explain_guide_concept, explore_mini_notation,
        optimize_expression, translate_idea,
    };

    fn code_args() -> CodeArgs {
        CodeArgs {
            code: "s(\"bd sd\")".to_owned(),
        }
    }

    #[test]
    fn every_prompt_names_at_least_one_tool() {
        let prompts = [
            explain_code(&code_args()),
            debug_pattern(&code_args()),
            create_pattern(&IdeaArgs {
                idea: "a bassline".to_owned(),
            }),
            optimize_expression(&code_args()),
            translate_idea(&IdeaArgs {
                idea: "a fill".to_owned(),
            }),
            explore_mini_notation(&NotationArgs {
                notation: "bd sd".to_owned(),
            }),
            evolve_live_pattern(&code_args()),
            explain_guide_concept(&IdeaArgs {
                idea: "polymeter".to_owned(),
            }),
            diagnose_live_context(&IdeaArgs {
                idea: "fix the pattern under my cursor".to_owned(),
            }),
        ];
        assert_eq!(prompts.len(), 9);
        for prompt in prompts {
            assert!(prompt.contains("strudel_"), "prompt is not tool-grounded");
            assert!(prompt.contains("Do not execute") || prompt.contains("Do not claim"));
        }
    }

    #[test]
    fn mini_notation_prompt_points_at_the_resource() {
        let prompt = explore_mini_notation(&NotationArgs {
            notation: "bd [hh hh]".to_owned(),
        });
        assert!(prompt.contains("strudel://atlas/mini-notation"));
        assert!(prompt.contains("strudel_parse_mini"));
        assert!(prompt.contains("does not evaluate"));
    }

    #[test]
    fn live_coding_prompts_use_new_tools_and_guides() {
        let evolve = evolve_live_pattern(&code_args());
        let guide = explain_guide_concept(&IdeaArgs {
            idea: "polymeter".to_owned(),
        });
        assert!(evolve.contains("strudel_pattern_structure"));
        assert!(evolve.contains("strudel_find_examples"));
        assert!(evolve.contains("strudel_format"));
        assert!(guide.contains("strudel://atlas/guides"));
        assert!(guide.contains("strudel_api_metadata"));
        assert!(guide.contains("attribution"));
        let live = diagnose_live_context(&IdeaArgs {
            idea: "tighten the rhythm".to_owned(),
        });
        assert!(live.contains("strudel://session/buffer"));
        assert!(live.contains("strudel://session/selection"));
        assert!(live.contains("strudel://session/diagnostics"));
        assert!(live.contains("strudel_complete"));
    }

    #[test]
    fn creation_prompts_use_atlas_resources() {
        let create = create_pattern(&IdeaArgs {
            idea: "a kick pattern".to_owned(),
        });
        let translate = translate_idea(&IdeaArgs {
            idea: "a snare fill".to_owned(),
        });
        assert!(create.contains("strudel://atlas/examples"));
        assert!(translate.contains("strudel://atlas/concepts"));
        assert!(create.contains("strudel_validate"));
        assert!(translate.contains("strudel_format"));
    }
}
