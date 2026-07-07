#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PermissionSet {
    pub can_read_domains:  Vec<String>,
    pub can_write_domains: Vec<String>,
    pub can_call:          Vec<String>,    // capability IDs
    pub must_refuse:       Vec<RefusalRule>,
    pub must_escalate:     Vec<String>,    // capability IDs requiring approval
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct RefusalRule {
    pub id:      String,
    pub pattern: String,      // what triggers this rule
    pub reason:  String,      // what to tell the user
    pub law_ref: Option<String>, // e.g. "Tax Procedures Act 2015"
}

impl PermissionSet {
    pub fn can_call_capability(&self, cap_id: &str) -> bool {
        self.can_call.contains(&cap_id.to_string())
    }

    pub fn needs_escalation(&self, cap_id: &str) -> bool {
        self.must_escalate.contains(&cap_id.to_string())
    }
}
