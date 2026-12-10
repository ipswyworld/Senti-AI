/// Gateway configuration. Built by `Config::from_env()` *after* `secrets::load_boot_secrets()` has resolved every
/// secret from the configured provider (A-06: env / file / gcp / vault) into the process environment, so the secret
/// fields below hold provider values, not necessarily plain `.env` values. `Debug` is implemented by hand and redacts
/// every secret field.
#[derive(Clone)]
pub struct Config {
    pub env: String,
    /// Where secrets were loaded from at boot (`SECRETS_PROVIDER`, default `env`).
    pub secrets_provider: String,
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

impl std::fmt::Debug for Config {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        const REDACTED: &str = "<redacted>";
        f.debug_struct("Config")
            .field("env", &self.env)
            .field("secrets_provider", &self.secrets_provider)
            .field("jwt_secret", &REDACTED)
            .field("webauthn_rp_id", &self.webauthn_rp_id)
            .field("webauthn_origin", &self.webauthn_origin)
            .field("google_client_id", &self.google_client_id)
            .field("google_client_secret", &self.google_client_secret.as_ref().map(|_| REDACTED))
            .field("oidc_redirect_uri", &self.oidc_redirect_uri)
            .field("kafka_brokers", &self.kafka_brokers)
            .field("hash_salt", &REDACTED)
            .field("whatsapp_verify_token", &REDACTED)
            .field("whatsapp_token", &REDACTED)
            .field("whatsapp_phone_number_id", &self.whatsapp_phone_number_id)
            .finish()
    }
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
        let secrets_provider = std::env::var("SECRETS_PROVIDER")
            .ok()
            .filter(|v| !v.trim().is_empty())
            .map(|v| v.trim().to_ascii_lowercase())
            .unwrap_or_else(|| "env".to_string());

        Self {
            secrets_provider,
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn debug_redacts_secrets() {
        let c = Config {
            env: "development".into(),
            secrets_provider: "env".into(),
            jwt_secret: "jwt-value-should-not-print".into(), // secret-scan: allow (fake value; the test asserts Debug hides it)
            webauthn_rp_id: "localhost".into(),
            webauthn_origin: "http://localhost:8000".into(),
            google_client_id: None,
            google_client_secret: Some("google-secret-should-not-print".into()),
            oidc_redirect_uri: "http://localhost".into(),
            kafka_brokers: "localhost:9092".into(),
            hash_salt: "salt-should-not-print".into(),
            whatsapp_verify_token: "verify-should-not-print".into(),
            whatsapp_token: "token-should-not-print".into(),
            whatsapp_phone_number_id: "0000000000".into(),
        };
        let out = format!("{c:?}");
        assert!(!out.contains("should-not-print"), "{out}");
        assert!(out.contains("secrets_provider"));
    }
}
