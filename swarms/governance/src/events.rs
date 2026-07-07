// swarms/governance/src/events.rs
// GovernanceEvent enum definition matching specification

use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum GovernanceEvent {
    AuthenticationSucceeded,
    AuthenticationFailed,
    AuthorizationGranted,
    AuthorizationDenied,
    PolicyValidated,
    PolicyRejected,
    ApprovalRequested,
    ApprovalGranted,
    ApprovalRejected,
    BudgetExceeded,
    QuotaExceeded,
    CompliancePassed,
    ComplianceFailed,
    AuditRecorded,
}
