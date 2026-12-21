//! Pure, deterministic prompt text for the Phase 5 workflow library.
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
         2. Read relevant examples from strudel://atlas/examples.\n\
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
         1. Put the expression in a Strudel string and call strudel_inspect.\n\
         2. Read the mini_notation nodes from the structured result.\n\
         3. Read strudel://atlas/mini-notation and call strudel_lookup for each \
         operator symbol you find.\n\
         4. Report structure and operator meanings only. The server does not \
         evaluate pitches, samples, randomness or event timing. Do not claim \
         those outcomes.",
        args.notation
    )
}

#[cfg(test)]
mod tests {
    use super::{
        CodeArgs, IdeaArgs, NotationArgs, create_pattern, debug_pattern, explain_code,
        explore_mini_notation, optimize_expression, translate_idea,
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
        ];
        assert_eq!(prompts.len(), 6);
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
        assert!(prompt.contains("mini_notation"));
        assert!(prompt.contains("does not evaluate"));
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
