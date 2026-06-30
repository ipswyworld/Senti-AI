use semver::Version;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SystemIdentity {
    pub version:      String,
    pub product_line: String,   // "senti_ai" | "senti_business"
    pub environment:  String,   // "dev" | "staging" | "production"
    pub deployment_id:String,
}

impl SystemIdentity {
    pub fn current() -> Self {
        Self {
            version:       "2.0.0".to_string(),
            product_line:  "senti_ai".to_string(),
            environment:   std::env::var("SENTI_ENV")
                               .unwrap_or_else(|_| "dev".to_string()),
            deployment_id: std::env::var("DEPLOYMENT_ID")
                               .unwrap_or_else(|_| "local".to_string()),
        }
    }
}
