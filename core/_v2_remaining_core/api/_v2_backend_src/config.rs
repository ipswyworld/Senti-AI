#[derive(Clone, Debug)]
pub struct Config {
    pub env: String,
    pub jwt_secret: String,

    // WebAuthn
    pub webauthn_rp_id:     String,
    pub webauthn_origin:    String,

    // OIDC (optional — not required for personal tier)
    pub google_client_id:     Option<String>,
    pub google_client_secret: Option<String>,
    pub oidc_redirect_uri:    String,

    pub kafka_brokers: String,
    pub hash_salt: String,

    // WhatsApp Cloud API
    pub whatsapp_verify_token: String,
    pub whatsapp_token:        String,
    pub whatsapp_phone_number_id: String,
}

impl Config {
    pub fn from_env() -> Self {
        Self {
            env: std::env::var("APP_ENV").unwrap_or_else(|_| "development".to_string()),
            jwt_secret: std::env::var("JWT_SECRET").unwrap_or_else(|_| "senti_jwt_secret_dev_32_bytes_long_!!!".to_string()),
            webauthn_rp_id:  std::env::var("WEBAUTHN_RP_ID")
                .unwrap_or_else(|_| "localhost".to_string()),
            webauthn_origin: std::env::var("WEBAUTHN_ORIGIN")
                .unwrap_or_else(|_| "http://localhost:8000".to_string()),
            google_client_id:     std::env::var("GOOGLE_CLIENT_ID").ok(),
            google_client_secret: std::env::var("GOOGLE_CLIENT_SECRET").ok(),
            oidc_redirect_uri: std::env::var("OIDC_REDIRECT_URI")
                .unwrap_or_else(|_| "http://localhost:8000/api/v2/auth/oidc/callback".to_string()),
            kafka_brokers: std::env::var("KAFKA_BROKERS")
                .unwrap_or_else(|_| "localhost:9092".to_string()),
            hash_salt: std::env::var("HASH_SALT")
                .unwrap_or_else(|_| "senti_default_salt_for_dev_purposes_!!!".to_string()),
            whatsapp_verify_token: std::env::var("WHATSAPP_VERIFY_TOKEN")
                .unwrap_or_else(|_| "senti_whatsapp_verify_token_dev_!!!".to_string()),
            whatsapp_token: std::env::var("WHATSAPP_TOKEN")
                .unwrap_or_else(|_| "senti_whatsapp_token_dev_!!!".to_string()),
            whatsapp_phone_number_id: std::env::var("WHATSAPP_PHONE_NUMBER_ID")
                .unwrap_or_else(|_| "senti_whatsapp_phone_number_id_dev_!!!".to_string()),
        }
    }
}
