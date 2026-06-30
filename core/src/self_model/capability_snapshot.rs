#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CapabilitySnapshot {
    pub available: Vec<String>,   // capability IDs active for this request
    pub domains:   Vec<String>,   // domain names available
}

impl CapabilitySnapshot {
    pub fn has(&self, cap_id: &str) -> bool {
        self.available.contains(&cap_id.to_string())
    }

    pub fn has_domain(&self, domain: &str) -> bool {
        self.domains.contains(&domain.to_string())
    }
}
