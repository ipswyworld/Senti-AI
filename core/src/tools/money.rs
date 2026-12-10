//! Which tools move money (P0-3).
//!
//! One definition shared by the agent approval gate (core/api/src/agent_governance.rs) and the tool executor's
//! backstop (executor.rs), so the two cannot disagree about what needs a human.

/// Tools that move money or send it out of the platform. Matched on the tool key, deliberately broad: a false
/// positive costs one approval click, a false negative costs money.
pub fn moves_money(tool_key: &str) -> bool {
    let k = tool_key.to_ascii_lowercase();
    k.starts_with("payments.")
        || ["transfer", "disburse", "payout", "stk_push", "send_money", "remit"].iter().any(|w| k.contains(w))
}

/// Money-namespace tools that only read (a payment's status). The agent gate still holds them (it holds every
/// `payments.*` on purpose); the executor backstop lets them through because they cannot move money.
pub fn is_read_only_payment(tool_key: &str) -> bool {
    let k = tool_key.to_ascii_lowercase();
    k.starts_with("payments.") && (k.ends_with("_status") || k.ends_with(".status") || k.ends_with("_query"))
}

/// True when the executor must refuse this tool unless it arrives through an approved agent action.
pub fn needs_approved_agent_path(tool_key: &str) -> bool {
    moves_money(tool_key) && !is_read_only_payment(tool_key)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn money_tools_are_recognised_and_status_lookups_are_not_blocked() {
        for k in ["payments.mpesa_stk_push", "bank.transfer", "banking.disburse_loan", "sacco.payout_dividends", "payments.refund"] {
            assert!(needs_approved_agent_path(k), "{k}");
        }
        assert!(moves_money("payments.mpesa_status"));
        assert!(!needs_approved_agent_path("payments.mpesa_status"));
        for k in ["fee.vat", "fee.paye", "gen.excel_paye_schedule"] {
            assert!(!needs_approved_agent_path(k), "{k}");
        }
    }

    #[tokio::test]
    async fn the_executor_refuses_money_tools_from_non_agent_callers() {
        use crate::error::CoreError;
        use crate::tools::executor::ToolExecutor;
        use crate::tools::schema::{ToolCaller, ToolInput};
        use std::collections::HashMap;

        for caller in [ToolCaller::User, ToolCaller::Reasoner] {
            let input = ToolInput { tool_name: "payments.mpesa_stk_push".into(), params: HashMap::new(), caller };
            match ToolExecutor::execute(input, None).await {
                Err(CoreError::PermissionDenied(m)) => assert!(m.contains("approved")),
                other => panic!("expected PermissionDenied, got {other:?}"),
            }
        }
        // An agent call is not refused by this guard (it got here through the approval gate); it fails later on
        // missing parameters instead.
        let agent = ToolInput {
            tool_name: "payments.mpesa_stk_push".into(),
            params: HashMap::new(),
            caller: ToolCaller::Agent { agent_id: "banking.payment".into(), step: 0 },
        };
        assert!(!matches!(ToolExecutor::execute(agent, None).await, Err(CoreError::PermissionDenied(_))));
    }
}
