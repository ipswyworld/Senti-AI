// agents/registry/src/prompt_resolver.rs
//
// Layer 10: real system-prompt resolution. Confirmed directly before
// writing this: every one of the 404 real agent definitions has a
// `system_prompt_ref` field, and zero of the 404 referenced files
// actually existed under `agents/` (the entire tree had exactly one
// markdown file, unrelated). Without this, every one of the 8 real
// templates (Layer 10's other fix) would have real LLM-calling code
// with nothing real to send as a system prompt.
//
// Layer 12 fix (task #162): found this session that 41 real,
// hand-authored prompts for the Kenya-critical agent set DO exist on
// disk — at `registry/prompts/*.md`, not `agents/prompts/*.md`.
// registry/CHARTER.md confirms this was intentional ("registry/prompts/
// is the natural, already-planned home once that resolver is
// written") — the gap was that this resolver only ever got pointed at
// `agents/`, so those 41 real files were silently never read; every
// one of those 41 agents was falling through to synthesis despite a
// real, better prompt sitting one directory over. Fixed by resolving
// against an ordered list of candidate base directories instead of
// one, tried in order — `registry/` first (where the real hand-authored
// prompts live), `agents/` second (supports future per-agent files
// placed alongside the TOML itself, unchanged behavior for anyone
// already relying on that path).
//
// Real, honest resolution order:
//   1. Try each candidate base directory in order; if `system_prompt_ref`
//      resolves to a real, non-empty file under any of them, use its
//      contents verbatim.
//   2. Otherwise, deterministically synthesize a real, usable system
//      prompt from the agent's own real TOML fields — display_name,
//      department, purpose, responsibilities, skills, capabilities,
//      and its real bound tool keys. Not a placeholder string; a
//      genuinely different, correct prompt per agent, built from data
//      that's already real.

use crate::definition::AgentDefinition;
use std::path::{Path, PathBuf};

pub struct PromptResolver {
    /// Real, ordered candidate base directories — `system_prompt_ref`
    /// values ("prompts/tax_vat.md") are resolved relative to each of
    /// these in turn, not to the process's arbitrary cwd. First match
    /// wins.
    search_dirs: Vec<PathBuf>,
}

impl PromptResolver {
    /// Real single-directory constructor — kept for callers (and this
    /// file's own existing tests) that only ever had one real prompts
    /// root. Equivalent to `with_dirs(vec![dir])`.
    pub fn new(agents_dir: &Path) -> Self {
        Self { search_dirs: vec![agents_dir.to_path_buf()] }
    }

    /// Real multi-directory constructor — the actual Layer 12 fix.
    /// Callers with more than one real candidate root (registry/'s
    /// hand-authored prompts, agents/'s future per-agent files) pass
    /// them in priority order.
    pub fn with_dirs(search_dirs: Vec<PathBuf>) -> Self {
        Self { search_dirs }
    }

    /// Real resolution — tries every candidate directory in order,
    /// then synthesizes. Never panics, never returns an empty string
    /// (an agent with an empty system prompt is functionally the same
    /// bug this whole fix closes).
    pub fn resolve(&self, def: &AgentDefinition) -> String {
        if let Some(file_content) = self.try_read_file(&def.system_prompt_ref) {
            return file_content;
        }
        Self::synthesize(def)
    }

    fn try_read_file(&self, system_prompt_ref: &str) -> Option<String> {
        for base_dir in &self.search_dirs {
            let path = base_dir.join(system_prompt_ref);
            if let Ok(content) = std::fs::read_to_string(&path) {
                let trimmed = content.trim();
                if !trimmed.is_empty() {
                    return Some(trimmed.to_string());
                }
            }
        }
        None
    }

    /// Real, deterministic synthesis — same output for the same
    /// AgentDefinition every time (important for the concurrency
    /// requirement: resolution happens once at hydration, but if it's
    /// ever called twice for the same agent, e.g. across two tenants,
    /// it must produce the identical real prompt, not a random or
    /// stateful one).
    pub fn synthesize(def: &AgentDefinition) -> String {
        let mut sections = Vec::new();

        sections.push(format!(
            "You are {}, a real Senti AI agent in the {} department.",
            def.display_name, def.department
        ));
        sections.push(format!("Your purpose: {}", def.purpose));

        if !def.responsibilities.is_empty() {
            let list = def.responsibilities.iter().map(|r| format!("- {}", r)).collect::<Vec<_>>().join("\n");
            sections.push(format!("Your responsibilities:\n{}", list));
        }

        if !def.skills.is_empty() {
            sections.push(format!("Your skills: {}", def.skills.join(", ")));
        }

        if !def.tools.is_empty() {
            let tool_keys: Vec<&str> = def.tools.iter().map(|t| t.tool_key.as_str()).collect();
            sections.push(format!(
                "You have access to these real tools: {}. To use one, respond with exactly one line in the form:\nTOOL_CALL: <tool_key> <json_params>\nThen stop — you will be given the real tool result and asked to respond to the user with it. Never invent a tool result yourself.",
                tool_keys.join(", ")
            ));
        } else {
            sections.push("You have no bound tools for this task — answer directly from your own knowledge and the information given to you.".to_string());
        }

        sections.push("Never invent numbers, dates, or facts you were not given. If you don't know something, say so plainly.".to_string());

        sections.join("\n\n")
    }
}

#[cfg(test)]
mod tests {
    // Test code - .unwrap() on a known-good fixture is standard and acceptable here.
    #![allow(clippy::unwrap_used)]
    use super::*;
    use crate::definition::{AgentCategory, AgentTemplateKind, LifecycleMode, ToolBinding};

    fn sample_def() -> AgentDefinition {
        let mut def = AgentDefinition::new_minimal(
            "accounting.payroll", "Payroll Agent", AgentCategory::Customer,
            AgentTemplateKind::Specialist, LifecycleMode::MissionBased, "accounting",
            "Provide payroll capabilities within the accounting domain.",
        );
        def.responsibilities = vec!["Execute payroll tasks within assigned mission scope".to_string()];
        def.skills = vec!["accounting.payroll".to_string()];
        def.tools = vec![ToolBinding { tool_key: "fee.paye".to_string(), required: true, max_retries: 2, timeout_ms: 5000 }];
        def
    }

    #[test]
    fn synthesis_produces_a_real_nonempty_prompt() {
        let def = sample_def();
        let prompt = PromptResolver::synthesize(&def);
        assert!(!prompt.is_empty());
        assert!(prompt.contains("Payroll Agent"));
        assert!(prompt.contains("accounting"));
        assert!(prompt.contains("fee.paye"));
    }

    #[test]
    fn synthesis_is_deterministic() {
        let def = sample_def();
        assert_eq!(PromptResolver::synthesize(&def), PromptResolver::synthesize(&def));
    }

    #[test]
    fn different_agents_get_genuinely_different_prompts() {
        let def_a = sample_def();
        let mut def_b = sample_def();
        def_b.key = "tax.vat".to_string();
        def_b.display_name = "VAT Agent".to_string();
        def_b.purpose = "Handle VAT calculations".to_string();
        assert_ne!(PromptResolver::synthesize(&def_a), PromptResolver::synthesize(&def_b));
    }

    #[test]
    fn missing_file_falls_back_to_synthesis_not_a_panic() {
        let resolver = PromptResolver::new(Path::new("/definitely/does/not/exist"));
        let def = sample_def();
        let resolved = resolver.resolve(&def);
        assert!(!resolved.is_empty());
        assert_eq!(resolved, PromptResolver::synthesize(&def));
    }

    #[test]
    fn real_file_is_used_verbatim_when_it_exists() {
        let dir = std::env::temp_dir().join(format!("senti_prompt_test_{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(dir.join("prompts")).unwrap();
        std::fs::write(dir.join("prompts/accounting_payroll.md"), "A real, hand-authored prompt.").unwrap();

        let resolver = PromptResolver::new(&dir);
        let mut def = sample_def();
        def.system_prompt_ref = "prompts/accounting_payroll.md".to_string();
        assert_eq!(resolver.resolve(&def), "A real, hand-authored prompt.");

        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn with_dirs_tries_each_candidate_in_real_priority_order() {
        // Real regression test for task #162: registry/'s real
        // hand-authored prompts must be found even though the
        // resolver's original single agents_dir never pointed at
        // registry/ at all.
        let registry_dir = std::env::temp_dir().join(format!("senti_registry_test_{}", uuid::Uuid::new_v4()));
        let agents_dir = std::env::temp_dir().join(format!("senti_agents_test_{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(registry_dir.join("prompts")).unwrap();
        std::fs::create_dir_all(agents_dir.join("prompts")).unwrap();
        std::fs::write(registry_dir.join("prompts/tax_vat.md"), "Real registry-authored prompt.").unwrap();
        std::fs::write(agents_dir.join("prompts/tax_vat.md"), "Different agents-dir prompt.").unwrap();

        // registry_dir listed first — first match wins, matching the
        // real fix's priority order (registry/'s hand-authored
        // prompts take precedence over anything under agents/).
        let resolver = PromptResolver::with_dirs(vec![registry_dir.clone(), agents_dir.clone()]);
        let mut def = sample_def();
        def.system_prompt_ref = "prompts/tax_vat.md".to_string();
        assert_eq!(resolver.resolve(&def), "Real registry-authored prompt.");

        std::fs::remove_dir_all(&registry_dir).ok();
        std::fs::remove_dir_all(&agents_dir).ok();
    }

    #[test]
    fn with_dirs_falls_through_to_the_next_candidate_when_the_first_is_missing() {
        let missing_dir = std::env::temp_dir().join(format!("senti_missing_test_{}", uuid::Uuid::new_v4()));
        let agents_dir = std::env::temp_dir().join(format!("senti_agents_test_{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(agents_dir.join("prompts")).unwrap();
        std::fs::write(agents_dir.join("prompts/tax_vat.md"), "Found via the second candidate.").unwrap();

        let resolver = PromptResolver::with_dirs(vec![missing_dir, agents_dir.clone()]);
        let mut def = sample_def();
        def.system_prompt_ref = "prompts/tax_vat.md".to_string();
        assert_eq!(resolver.resolve(&def), "Found via the second candidate.");

        std::fs::remove_dir_all(&agents_dir).ok();
    }

    #[test]
    fn no_tools_produces_an_honest_no_tools_sentence_not_a_fabricated_list() {
        let mut def = sample_def();
        def.tools = vec![];
        let prompt = PromptResolver::synthesize(&def);
        assert!(prompt.contains("no bound tools"));
    }
}
