#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum OperatingMode {
    Personal,
    Business,
    Institutional,
}

impl OperatingMode {
    pub fn as_str(&self) -> &'static str {
        match self {
            OperatingMode::Personal      => "personal",
            OperatingMode::Business      => "business",
            OperatingMode::Institutional => "institutional",
        }
    }
}
