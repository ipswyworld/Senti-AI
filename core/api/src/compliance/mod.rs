pub mod watchlist;
pub mod evidence;
pub mod handlers;
pub mod retention;
pub mod onboarding;
pub mod case_management;

pub use handlers::{
    record_consent, get_user_consent, create_legal_hold,
    set_retention_policy, get_retention_policy,
};
pub use retention::{trigger_retention_sweep, list_governance_defaults};
pub use onboarding::{
    start_onboarding, mark_documents_submitted, assess_risk,
    get_onboarding, decide_onboarding,
};
pub use case_management::{
    create_case, list_cases, assign_case, add_case_note, list_case_notes, close_case,
};
pub use evidence::{
    upload_evidence, verify_evidence, list_case_evidence, list_expiring_evidence,
};
