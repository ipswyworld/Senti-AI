//! Tool tiers (MASTER_WORK_QUEUE W12): what a tool can do to the world.
//!
//!   ReadOnly     looks something up (a regulation, a balance, a payment's status). Changes nothing.
//!   Calculation  computes, or produces something inside Senti (a figure, a schedule, a report file, an internal
//!                record). No effect outside the platform.
//!   Action       changes state outside the platform or moves money: a payment, a filing, a dispatched invoice, an
//!                external (MCP) call. Every tool with `SideEffect::External`, and every money-moving tool however
//!                it is registered.
//!
//! The rule for Action tools is the money rule, widened (W5): an agent never runs one on its own. The approval gate
//! (core/api/src/agent_governance.rs) holds every Action call for a second person, and the executor backstop
//! (executor.rs) refuses an Action tool from any caller that is not an approved agent action. An agent must also
//! DECLARE that it acts: `can_act` for Action tools, `can_transact` for money-moving ones. An agent bound to an
//! Action tool without the capability is refused that tool outright (the gate denies it; nothing is queued).
//!
//! There is deliberately no `can_approve`: approving is a person's job (maker-checker), never an agent's.
//!
//! An unknown tool key is treated as Action (fail closed): a false positive costs one approval click, a false
//! negative could cost money.

use super::money;
use super::registry::TOOL_REGISTRY;
use super::schema::{SideEffect, ToolCategory, ToolSchema};

/// The agent capability that allows a definition to use Action-tier tools (held for approval every time).
pub const CAN_ACT: &str = "can_act";
/// The agent capability that allows a definition to use money-moving tools (held for approval every time).
pub const CAN_TRANSACT: &str = "can_transact";

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ToolTier {
    ReadOnly,
    Calculation,
    Action,
}

impl ToolTier {
    pub fn as_str(self) -> &'static str {
        match self {
            ToolTier::ReadOnly => "read_only",
            ToolTier::Calculation => "calculation",
            ToolTier::Action => "action",
        }
    }
}

const LOOKUP_SUFFIXES: &[&str] = &["_status", ".status", "_query", "_balance", "_transactions", "_lookup", "_verify"];

/// The tier of a tool from its registered schema (pure: no registry lookup).
pub fn tier_for_schema(tool_key: &str, schema: &ToolSchema) -> ToolTier {
    if money::needs_approved_agent_path(tool_key) {
        return ToolTier::Action;
    }
    match schema.side_effects {
        SideEffect::External => ToolTier::Action,
        SideEffect::CreatesFile | SideEffect::WritesMemory => ToolTier::Calculation,
        SideEffect::ReadOnly => {
            let k = tool_key.to_ascii_lowercase();
            if matches!(schema.category, ToolCategory::Knowledge | ToolCategory::Document)
                || LOOKUP_SUFFIXES.iter().any(|s| k.ends_with(s))
            {
                ToolTier::ReadOnly
            } else {
                ToolTier::Calculation
            }
        }
    }
}

/// The tier of a registered tool. Unknown tools are Action (fail closed).
pub fn tier_of(tool_key: &str) -> ToolTier {
    if money::needs_approved_agent_path(tool_key) {
        return ToolTier::Action;
    }
    match TOOL_REGISTRY.get(tool_key) {
        Some(def) => tier_for_schema(tool_key, &def.schema),
        None => ToolTier::Action,
    }
}

/// True when the tool is a REGISTERED Action-tier tool or moves money: the executor refuses it unless the call comes
/// through an agent (whose gate has held it for approval). Unknown tools are not covered here because the executor
/// rejects them anyway.
pub fn needs_approved_agent_path(tool_key: &str) -> bool {
    money::needs_approved_agent_path(tool_key)
        || TOOL_REGISTRY.get(tool_key).map(|d| matches!(d.schema.side_effects, SideEffect::External)).unwrap_or(false)
}

/// The capability an agent must declare to use this tool at all, if any.
pub fn required_capability(tool_key: &str) -> Option<&'static str> {
    if money::needs_approved_agent_path(tool_key) {
        Some(CAN_TRANSACT)
    } else if tier_of(tool_key) == ToolTier::Action {
        Some(CAN_ACT)
    } else {
        None
    }
}

/// Why an agent with these capabilities may NOT use this tool, or None if it may (subject to approval for Action).
pub fn capability_problem(tool_key: &str, capabilities: &[String]) -> Option<String> {
    let needed = required_capability(tool_key)?;
    if capabilities.iter().any(|c| c == needed) {
        None
    } else {
        Some(format!("'{tool_key}' is an action tool and this agent does not declare '{needed}'"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn caps(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn registered_tools_fall_into_the_expected_tiers() {
        assert_eq!(tier_of("payments.mpesa_stk_push"), ToolTier::Action);
        assert_eq!(tier_of("payments.mpesa_status"), ToolTier::ReadOnly);
        assert_eq!(tier_of("banking.open_banking_balance"), ToolTier::ReadOnly);
        assert_eq!(tier_of("know.tax_rate_lookup"), ToolTier::ReadOnly);
        assert_eq!(tier_of("fee.vat"), ToolTier::Calculation);
        assert_eq!(tier_of("agent.tax_filing"), ToolTier::Calculation);
        assert_eq!(tier_of("compliance.aml_screen"), ToolTier::Calculation, "writes an internal record only");
    }

    #[test]
    fn unknown_and_money_shaped_tools_are_action_fail_closed() {
        assert_eq!(tier_of("nobody.registered_this"), ToolTier::Action);
        assert_eq!(tier_of("bank.transfer"), ToolTier::Action);
        assert_eq!(required_capability("bank.transfer"), Some(CAN_TRANSACT));
        assert_eq!(required_capability("nobody.registered_this"), Some(CAN_ACT));
        assert_eq!(required_capability("fee.vat"), None);
    }

    #[test]
    fn external_side_effects_are_action_even_when_they_do_not_look_like_money() {
        let mut schema = TOOL_REGISTRY.get("fee.vat").map(|d| d.schema.clone()).expect("fee.vat registered");
        schema.side_effects = SideEffect::External;
        assert_eq!(tier_for_schema("kra.file_vat_return", &schema), ToolTier::Action);
    }

    #[test]
    fn an_agent_needs_the_matching_capability_for_action_tools_only() {
        assert!(capability_problem("fee.vat", &[]).is_none());
        assert!(capability_problem("payments.mpesa_status", &[]).is_none());
        assert!(capability_problem("payments.mpesa_stk_push", &caps(&["can_reason", "can_use_tools"])).is_some());
        assert!(capability_problem("payments.mpesa_stk_push", &caps(&[CAN_ACT])).is_some(), "acting is not transacting");
        assert!(capability_problem("payments.mpesa_stk_push", &caps(&[CAN_TRANSACT])).is_none());
    }

    #[test]
    fn the_executor_backstop_covers_registered_action_tools() {
        assert!(needs_approved_agent_path("payments.mpesa_stk_push"));
        assert!(!needs_approved_agent_path("payments.mpesa_status"));
        assert!(!needs_approved_agent_path("fee.vat"));
    }
}
