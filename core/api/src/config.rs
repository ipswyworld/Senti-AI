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

/// Resolve a required secret from the environment.
///
/// - In production (`env == "production"`), the variable MUST be set. Refusing
///   to start with a hardcoded/default secret in production is a deliberate
///   safety gate, not an inconvenience — a committed default secret is a
///   secret that has already leaked.
/// - Outside production, an unset variable gets a freshly-generated,
///   process-local random value (never a fixed string), so local development
///   still works but two dev processes never accidentally share a secret,
///   and no default secret value ever ends up meaningfully reusable if
///   copy-pasted into a real deployment.
// The one deliberate panic in this crate: refusing to boot production without a secret must be fatal.
#[allow(clippy::panic)]
pub(crate) fn require_secret_in_prod(env: &str, var_name: &str, dev_default: impl FnOnce() -> String) -> String {
    match std::env::var(var_name) {
        Ok(v) if !v.is_empty() => v,
        _ => {
            if env == "production" {
                panic!(
                    "FATAL: required secret `{var_name}` is not set. Refusing to start in \
                     production without an explicitly configured secret. Set {var_name} in the \
                     environment (e.g. via your secrets manager) before starting this service."
                );
            }
            let generated = dev_default();
            tracing::warn!(
                "{var_name} not set — using a freshly generated development-only value (env={env}). \
                 This value is NOT stable across restarts and MUST NOT be used in production."
            );
            generated
        }
    }
}

/// Generate a random alphanumeric string for a development-only default secret.
/// Never used in production — see `require_secret_in_prod`.
pub(crate) fn random_dev_secret(len: usize) -> String {
    use rand::Rng;
    const CHARSET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
    let mut rng = rand::thread_rng();
    (0..len)
        .map(|_| {
            let idx = rng.gen_range(0..CHARSET.len());
            CHARSET[idx] as char
        })
        .collect()
}

impl Config {
    pub fn from_env() -> Self {
        let env = std::env::var("APP_ENV").unwrap_or_else(|_| "development".to_string());

        Self {
            jwt_secret: require_secret_in_prod(&env, "JWT_SECRET", || random_dev_secret(32)),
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
            hash_salt: require_secret_in_prod(&env, "HASH_SALT", || random_dev_secret(32)),
            whatsapp_verify_token: require_secret_in_prod(&env, "WHATSAPP_VERIFY_TOKEN", || random_dev_secret(24)),
            whatsapp_token: require_secret_in_prod(&env, "WHATSAPP_TOKEN", || random_dev_secret(24)),
            // Not a secret (a public-ish identifier, not a credential) — a plain dev default is fine,
            // but it's still worth NOT hardcoding a value that looks like it belongs to a real account.
            whatsapp_phone_number_id: std::env::var("WHATSAPP_PHONE_NUMBER_ID")
                .unwrap_or_else(|_| "0000000000".to_string()),
            env,
        }
    }
}
