//! Boot-time secret loading (A-06): the gateway loads its secrets from a secret manager instead of a plain `.env`.
//!
//! `SECRETS_PROVIDER` picks where secrets come from:
//!
//! | value   | source |
//! |---------|--------|
//! | `env`   | process environment (and `.env` via dotenvy). The default, and the behaviour before A-06. |
//! | `file`  | one file per secret in `SECRETS_DIR` (default `/run/secrets`): Docker / Kubernetes secrets. |
//! | `gcp`   | Google Secret Manager REST API, authenticated with the GCE/GKE metadata-server token. |
//! | `vault` | HashiCorp Vault KV v2, authenticated with `VAULT_TOKEN` or Kubernetes auth. |
//!
//! Whatever the provider, `<NAME>_FILE` (the Docker secrets convention) always works: when set, the secret is read
//! from that path and wins over every other source.
//!
//! Loading happens once, at the very top of `main`, before `Config::from_env()` or anything else reads a secret. The
//! resolved values are written into the process environment, so every existing `std::env::var("JWT_SECRET")` style
//! read in the crate picks them up unchanged. Secret values are never logged; the boot report holds names only.
//!
//! Production rules (`APP_ENV=production`):
//! - `SECRETS_PROVIDER=env` is refused unless `ALLOW_ENV_SECRETS=1` is set explicitly (for platforms that inject
//!   secret-manager values as environment variables, such as Cloud Run secret env mounts).
//! - With a vault provider, a required secret that only exists in the plain environment is refused too, unless
//!   `ALLOW_ENV_SECRETS=1`.
//! - A required secret that is missing everywhere is fatal.
//! - A secret whose value is a known placeholder from `.env.example` (`your_..._here`, `change_me...`) is fatal.
//!   Outside production these only produce warnings.

mod remote;

use std::collections::{BTreeMap, HashMap};
use std::fmt;
use std::path::{Path, PathBuf};

/// Every secret the gateway (and the services sharing its environment) reads. Only these names are fetched from a
/// provider; `SECRETS_EXTRA_NAMES` (comma separated) adds more without a code change.
pub const SECRET_NAMES: &[&str] = &[
    "JWT_SECRET",
    "HASH_SALT",
    "CSRF_SECRET",
    "MASTER_ENCRYPTION_KEY",
    "MASTER_ENCRYPTION_KEY_ENCRYPTED",
    "DATABASE_URL",
    "DATABASE_URL_APP",
    "DATABASE_URL_REPLICA",
    "REDIS_URL",
    "REDIS_PASSWORD",
    "POSTGRES_PASSWORD",
    "CLICKHOUSE_PASSWORD",
    "LEDGER_SERVICE_ACCOUNT_KEY",
    "WHATSAPP_TOKEN",
    "WHATSAPP_VERIFY_TOKEN",
    "GOOGLE_CLIENT_SECRET",
    "ANTHROPIC_API_KEY",
    "CBK_API_KEY",
    "MPESA_CONSUMER_KEY",
    "MPESA_CONSUMER_SECRET",
    "MPESA_PASSKEY",
    "MPESA_CALLBACK_SECRET",
    "MOMO_CALLBACK_SECRET",
    "KCB_BUNI_CONSUMER_KEY",
    "KCB_BUNI_CONSUMER_SECRET",
    "TWELVEDATA_API_KEY",
    "TWELVEDATA_WS_API_KEY",
];

/// Secrets the gateway cannot run without in production. Matches what `Config::from_env` and the boot sequence
/// already refuse to start without (`require_secret_in_prod`), plus the CSRF and master encryption keys.
pub const REQUIRED_IN_PRODUCTION: &[&str] = &[
    "JWT_SECRET",
    "HASH_SALT",
    "CSRF_SECRET",
    "DATABASE_URL",
    "WHATSAPP_TOKEN",
    "WHATSAPP_VERIFY_TOKEN",
];

/// Exact placeholder values seen in `.env.example`, code defaults and docs (compared case-insensitively).
const PLACEHOLDER_VALUES: &[&str] = &[
    "changeme",
    "change_me",
    "change-me",
    "change_me_csrf_secret",
    "replace_me",
    "replaceme",
    "todo",
    "xxx",
    "placeholder",
    "secret",
    "password",
    "senti_dev_password",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Provider {
    Env,
    File,
    Gcp,
    Vault,
}

impl Provider {
    pub fn parse(raw: &str) -> Result<Self, SecretsError> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "" | "env" => Ok(Self::Env),
            "file" | "files" | "docker" => Ok(Self::File),
            "gcp" | "gsm" | "google" => Ok(Self::Gcp),
            "vault" | "hashicorp" => Ok(Self::Vault),
            other => Err(SecretsError(format!(
                "SECRETS_PROVIDER `{other}` is not supported (use env, file, gcp or vault)"
            ))),
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Env => "env",
            Self::File => "file",
            Self::Gcp => "gcp",
            Self::Vault => "vault",
        }
    }
}

/// A boot failure. The message names secrets, never their values.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SecretsError(pub String);

impl fmt::Display for SecretsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "secret loading failed: {}", self.0)
    }
}

impl std::error::Error for SecretsError {}

/// Where a resolved secret came from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Source {
    /// `<NAME>_FILE` pointed at a file.
    FileVar,
    /// The selected provider (file dir, gcp or vault).
    Provider,
    /// The plain process environment / `.env`.
    Env,
}

#[derive(Clone, Debug)]
pub struct BootSettings {
    pub app_env: String,
    pub provider: Provider,
    pub allow_env_secrets: bool,
    pub secrets_dir: PathBuf,
    pub names: Vec<String>,
}

impl BootSettings {
    pub fn from_lookup(get: &dyn Fn(&str) -> Option<String>) -> Result<Self, SecretsError> {
        let app_env = get("APP_ENV").filter(|v| !v.is_empty()).unwrap_or_else(|| "development".to_string());
        let provider = Provider::parse(&get("SECRETS_PROVIDER").unwrap_or_default())?;
        let allow_env_secrets = get("ALLOW_ENV_SECRETS")
            .map(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "1" | "true" | "yes"))
            .unwrap_or(false);
        let secrets_dir = get("SECRETS_DIR")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("/run/secrets"));
        let mut names: Vec<String> = SECRET_NAMES.iter().map(|s| s.to_string()).collect();
        if let Some(extra) = get("SECRETS_EXTRA_NAMES") {
            for n in extra.split(',').map(str::trim).filter(|n| !n.is_empty()) {
                if !names.iter().any(|existing| existing == n) {
                    names.push(n.to_string());
                }
            }
        }
        Ok(Self { app_env, provider, allow_env_secrets, secrets_dir, names })
    }

    pub fn is_production(&self) -> bool {
        self.app_env.eq_ignore_ascii_case("production") || self.app_env.eq_ignore_ascii_case("prod")
    }
}

/// Refuse `SECRETS_PROVIDER=env` in production unless explicitly overridden.
pub fn check_production_guard(settings: &BootSettings) -> Result<(), SecretsError> {
    if settings.is_production() && settings.provider == Provider::Env && !settings.allow_env_secrets {
        return Err(SecretsError(
            "APP_ENV=production with SECRETS_PROVIDER=env (the default): production secrets must come from a secret \
             manager. Set SECRETS_PROVIDER to file, gcp or vault, or set ALLOW_ENV_SECRETS=1 if your platform \
             injects secret-manager values as environment variables."
                .to_string(),
        ));
    }
    Ok(())
}

/// True for values that are obviously the template text from `.env.example` or a well-known default, never a real
/// secret.
pub fn is_placeholder(value: &str) -> bool {
    let v = value.trim().to_ascii_lowercase();
    if v.is_empty() {
        return false;
    }
    if PLACEHOLDER_VALUES.iter().any(|p| *p == v) {
        return true;
    }
    // `.env.example` style: your_jwt_secret_32_chars_or_more_here, ...:your_postgres_password_here@...
    if v.contains("your_") && (v.contains("_here") || v.contains("_or_more")) {
        return true;
    }
    v.starts_with("change_me") || v.starts_with("changeme") || v.starts_with("replace_me") || v.contains("<your")
}

/// Read a secret file, stripping one trailing newline (`echo value > file` and editors add one).
pub fn read_secret_file(path: &Path) -> std::io::Result<String> {
    let raw = std::fs::read_to_string(path)?;
    Ok(raw.strip_suffix("\r\n").or_else(|| raw.strip_suffix('\n')).unwrap_or(&raw).to_string())
}

/// `<NAME>_FILE` overrides. A `_FILE` variable that points at an unreadable file is a misconfiguration and fails.
pub fn read_file_var_overrides(
    names: &[String],
    get: &dyn Fn(&str) -> Option<String>,
) -> Result<HashMap<String, String>, SecretsError> {
    let mut out = HashMap::new();
    for name in names {
        let var = format!("{name}_FILE");
        if let Some(path) = get(&var).filter(|p| !p.trim().is_empty()) {
            let value = read_secret_file(Path::new(path.trim()))
                .map_err(|e| SecretsError(format!("{var} is set but the file cannot be read ({})", e.kind())))?;
            out.insert(name.clone(), value);
        }
    }
    Ok(out)
}

/// File provider: `<dir>/<NAME>` or `<dir>/<name>` (lowercase), missing files are simply absent.
pub fn read_secrets_dir(names: &[String], dir: &Path) -> HashMap<String, String> {
    let mut out = HashMap::new();
    for name in names {
        for candidate in [dir.join(name), dir.join(name.to_ascii_lowercase())] {
            if candidate.is_file() {
                if let Ok(value) = read_secret_file(&candidate) {
                    out.insert(name.clone(), value);
                    break;
                }
            }
        }
    }
    out
}

/// One secret's resolution.
#[derive(Clone, Debug)]
pub struct Resolved {
    pub name: String,
    pub value: String,
    pub source: Source,
}

/// What boot loading did, names only. Logged once tracing is up.
#[derive(Clone, Debug, Default)]
pub struct BootReport {
    pub provider: String,
    pub app_env: String,
    pub by_source: BTreeMap<String, Vec<String>>,
    pub warnings: Vec<String>,
}

impl BootReport {
    pub fn log(&self) {
        tracing::info!(provider = %self.provider, app_env = %self.app_env, "secrets loaded at boot");
        for (source, names) in &self.by_source {
            tracing::info!(source = %source, secrets = %names.join(","), "secret sources");
        }
        for w in &self.warnings {
            tracing::warn!("{w}");
        }
    }
}

/// Decide each secret's value from the `_FILE` overrides, the provider's values and the plain environment, and apply
/// the production rules. Pure: no I/O, so it is unit tested directly.
pub fn resolve(
    settings: &BootSettings,
    get_env: &dyn Fn(&str) -> Option<String>,
    file_vars: &HashMap<String, String>,
    provider_values: &HashMap<String, String>,
) -> Result<(Vec<Resolved>, Vec<String>), SecretsError> {
    check_production_guard(settings)?;
    let prod = settings.is_production();
    let mut resolved = Vec::new();
    let mut warnings = Vec::new();
    let mut errors = Vec::new();
    let mut env_fallbacks: Vec<String> = Vec::new();

    for name in &settings.names {
        let picked = if let Some(v) = file_vars.get(name) {
            Some((v.clone(), Source::FileVar))
        } else if let Some(v) = provider_values.get(name).filter(|v| !v.is_empty()) {
            Some((v.clone(), Source::Provider))
        } else {
            get_env(name).filter(|v| !v.is_empty()).map(|v| (v, Source::Env))
        };

        let required = prod && REQUIRED_IN_PRODUCTION.contains(&name.as_str());
        match picked {
            None => {
                if required {
                    errors.push(format!("required secret {name} is missing from provider {}", settings.provider.as_str()));
                }
            }
            Some((value, source)) => {
                if is_placeholder(&value) {
                    if prod {
                        errors.push(format!("{name} holds a placeholder value from .env.example, not a real secret"));
                    } else {
                        warnings.push(format!("{name} holds a placeholder value (refused in production)"));
                    }
                }
                if source == Source::Env && settings.provider != Provider::Env {
                    if required && !settings.allow_env_secrets {
                        errors.push(format!(
                            "required secret {name} is not in provider {} and only exists as a plain environment \
                             variable (set ALLOW_ENV_SECRETS=1 to accept that)",
                            settings.provider.as_str()
                        ));
                    } else {
                        env_fallbacks.push(name.clone());
                    }
                }
                resolved.push(Resolved { name: name.clone(), value, source });
            }
        }
    }

    if !env_fallbacks.is_empty() {
        warnings.push(format!(
            "not found in provider {}, using the environment value: {}",
            settings.provider.as_str(),
            env_fallbacks.join(",")
        ));
    }

    if errors.is_empty() {
        Ok((resolved, warnings))
    } else {
        Err(SecretsError(errors.join("; ")))
    }
}

fn source_label(source: &Source, provider: Provider) -> String {
    match source {
        Source::FileVar => "_FILE".to_string(),
        Source::Provider => provider.as_str().to_string(),
        Source::Env => "env".to_string(),
    }
}

/// Load every secret at boot and write the resolved values into the process environment. Call this first thing in
/// `main`, right after `dotenvy::dotenv()`, before anything reads configuration.
pub async fn load_boot_secrets() -> Result<BootReport, SecretsError> {
    let get_env = |k: &str| std::env::var(k).ok();
    let settings = BootSettings::from_lookup(&get_env)?;
    check_production_guard(&settings)?;

    let file_vars = read_file_var_overrides(&settings.names, &get_env)?;
    let mut warnings = Vec::new();

    let provider_values: HashMap<String, String> = match settings.provider {
        Provider::Env => HashMap::new(),
        Provider::File => read_secrets_dir(&settings.names, &settings.secrets_dir),
        Provider::Gcp | Provider::Vault => {
            // Secrets already supplied through `_FILE` are not fetched again.
            let wanted: Vec<String> = settings.names.iter().filter(|n| !file_vars.contains_key(*n)).cloned().collect();
            let fetched = match settings.provider {
                Provider::Gcp => remote::fetch_gcp(&wanted, &get_env).await,
                _ => remote::fetch_vault(&wanted, &get_env).await,
            };
            match fetched {
                Ok(values) => values,
                Err(e) if settings.is_production() => return Err(e),
                Err(e) => {
                    warnings.push(format!("{e}; falling back to environment variables (development only)"));
                    HashMap::new()
                }
            }
        }
    };

    let (resolved, mut more_warnings) = resolve(&settings, &get_env, &file_vars, &provider_values)?;
    warnings.append(&mut more_warnings);

    let mut report = BootReport {
        provider: settings.provider.as_str().to_string(),
        app_env: settings.app_env.clone(),
        ..Default::default()
    };
    for r in resolved {
        if r.source != Source::Env {
            // Single call site at the very top of main, before the server, pools or background tasks start, so no
            // other thread is reading the environment concurrently.
            std::env::set_var(&r.name, &r.value);
        }
        report.by_source.entry(source_label(&r.source, settings.provider)).or_default().push(r.name);
    }
    report.warnings = warnings;
    Ok(report)
}

/// Redact the password in a connection URL (`scheme://user:password@host/...`) for logging.
pub fn redact_url(url: &str) -> String {
    if let Some(scheme_end) = url.find("://") {
        let rest = &url[scheme_end + 3..];
        if let Some(at) = rest.find('@') {
            let creds = &rest[..at];
            let user = creds.split(':').next().unwrap_or("");
            return format!("{}://{}:***@{}", &url[..scheme_end], user, &rest[at + 1..]);
        }
    }
    url.to_string()
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn lookup(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
        let map: HashMap<String, String> = pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
        move |k: &str| map.get(k).cloned()
    }

    fn settings(pairs: &[(&str, &str)]) -> BootSettings {
        BootSettings::from_lookup(&lookup(pairs)).unwrap()
    }

    fn temp_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("senti_secrets_test_{tag}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn all_required_env() -> Vec<(&'static str, &'static str)> {
        vec![
            ("JWT_SECRET", "a8f3c1d9e7b6a5f4c3d2e1f0a9b8c7d6"),
            ("HASH_SALT", "k2j3h4g5f6d7s8a9"),
            ("CSRF_SECRET", "q1w2e3r4t5y6u7i8o9p0"),
            ("DATABASE_URL", "postgres://senti:Zx9vB2nQ@db:5432/senti"),
            ("WHATSAPP_TOKEN", "EAAG1234567890abcdef"),
            ("WHATSAPP_VERIFY_TOKEN", "verify-8d7f6e5d4c"),
        ]
    }

    #[test]
    fn provider_selection_defaults_to_env_and_parses_aliases() {
        assert_eq!(settings(&[]).provider, Provider::Env);
        assert_eq!(settings(&[("SECRETS_PROVIDER", "")]).provider, Provider::Env);
        assert_eq!(settings(&[("SECRETS_PROVIDER", "FILE")]).provider, Provider::File);
        assert_eq!(settings(&[("SECRETS_PROVIDER", "gcp")]).provider, Provider::Gcp);
        assert_eq!(settings(&[("SECRETS_PROVIDER", "vault")]).provider, Provider::Vault);
        assert!(BootSettings::from_lookup(&lookup(&[("SECRETS_PROVIDER", "aws")])).is_err());
        assert_eq!(settings(&[]).app_env, "development");
        assert_eq!(settings(&[]).secrets_dir, PathBuf::from("/run/secrets"));
    }

    #[test]
    fn extra_names_are_added_once() {
        let s = settings(&[("SECRETS_EXTRA_NAMES", "SENDGRID_API_KEY, JWT_SECRET ,,")]);
        assert!(s.names.iter().any(|n| n == "SENDGRID_API_KEY"));
        assert_eq!(s.names.iter().filter(|n| *n == "JWT_SECRET").count(), 1);
    }

    #[test]
    fn production_guard_refuses_env_provider_without_override() {
        let s = settings(&[("APP_ENV", "production")]);
        assert!(check_production_guard(&s).is_err());
        let s = settings(&[("APP_ENV", "production"), ("ALLOW_ENV_SECRETS", "1")]);
        assert!(check_production_guard(&s).is_ok());
        let s = settings(&[("APP_ENV", "production"), ("SECRETS_PROVIDER", "file")]);
        assert!(check_production_guard(&s).is_ok());
        // Development and testing (CI) keep the env default.
        assert!(check_production_guard(&settings(&[])).is_ok());
        assert!(check_production_guard(&settings(&[("APP_ENV", "testing")])).is_ok());
    }

    #[test]
    fn placeholder_detection() {
        for p in [
            "your_jwt_secret_32_chars_or_more_here",
            "your_ledger_service_account_key_here",
            "postgres://senti:your_postgres_password_here@127.0.0.1:5432/senti_db",
            "change_me_csrf_secret",
            "CHANGEME",
            "senti_dev_password",
        ] {
            assert!(is_placeholder(p), "{p} should be a placeholder");
        }
        for real in ["a8f3c1d9e7b6a5f4c3d2e1f0a9b8c7d6", "postgres://senti:Zx9vB2nQ@db:5432/senti", "", "yourself"] {
            assert!(!is_placeholder(real), "{real} should not be a placeholder");
        }
    }

    #[test]
    fn placeholder_is_fatal_in_production_and_a_warning_elsewhere() {
        let mut env = all_required_env();
        env.push(("LEDGER_SERVICE_ACCOUNT_KEY", "your_ledger_service_account_key_here"));
        env.push(("APP_ENV", "production"));
        env.push(("ALLOW_ENV_SECRETS", "1"));
        let get = lookup(&env);
        let s = BootSettings::from_lookup(&get).unwrap();
        let err = resolve(&s, &get, &HashMap::new(), &HashMap::new()).unwrap_err();
        assert!(err.0.contains("LEDGER_SERVICE_ACCOUNT_KEY"));
        assert!(!err.0.contains("your_ledger"), "error must not echo the value");

        let env_dev: Vec<_> = env.iter().filter(|(k, _)| *k != "APP_ENV").cloned().collect();
        let get = lookup(&env_dev);
        let s = BootSettings::from_lookup(&get).unwrap();
        let (_, warnings) = resolve(&s, &get, &HashMap::new(), &HashMap::new()).unwrap();
        assert!(warnings.iter().any(|w| w.contains("LEDGER_SERVICE_ACCOUNT_KEY")));
    }

    #[test]
    fn missing_required_secret_is_fatal_only_in_production() {
        let get = lookup(&[("APP_ENV", "production"), ("SECRETS_PROVIDER", "file")]);
        let s = BootSettings::from_lookup(&get).unwrap();
        let err = resolve(&s, &get, &HashMap::new(), &HashMap::new()).unwrap_err();
        assert!(err.0.contains("JWT_SECRET") && err.0.contains("DATABASE_URL"));

        let get = lookup(&[("SECRETS_PROVIDER", "file")]);
        let s = BootSettings::from_lookup(&get).unwrap();
        assert!(resolve(&s, &get, &HashMap::new(), &HashMap::new()).is_ok());
    }

    #[test]
    fn production_with_vault_refuses_env_only_required_secret() {
        let mut env = all_required_env();
        env.push(("APP_ENV", "production"));
        env.push(("SECRETS_PROVIDER", "vault"));
        let get = lookup(&env);
        let s = BootSettings::from_lookup(&get).unwrap();
        // Provider returns everything except JWT_SECRET.
        let provider: HashMap<String, String> = all_required_env()
            .into_iter()
            .filter(|(k, _)| *k != "JWT_SECRET")
            .map(|(k, v)| (k.to_string(), format!("{v}-vault")))
            .collect();
        let err = resolve(&s, &get, &HashMap::new(), &provider).unwrap_err();
        assert!(err.0.contains("JWT_SECRET"));

        let mut env_ok = env.clone();
        env_ok.push(("ALLOW_ENV_SECRETS", "1"));
        let get = lookup(&env_ok);
        let s = BootSettings::from_lookup(&get).unwrap();
        let (resolved, _) = resolve(&s, &get, &HashMap::new(), &provider).unwrap();
        let jwt = resolved.iter().find(|r| r.name == "JWT_SECRET").unwrap();
        assert_eq!(jwt.source, Source::Env);
        let db = resolved.iter().find(|r| r.name == "DATABASE_URL").unwrap();
        assert_eq!(db.source, Source::Provider);
        assert!(db.value.ends_with("-vault"));
    }

    #[test]
    fn precedence_file_var_then_provider_then_env() {
        let get = lookup(&[("SECRETS_PROVIDER", "vault"), ("JWT_SECRET", "from-env-1234567890")]);
        let s = BootSettings::from_lookup(&get).unwrap();
        let provider: HashMap<String, String> = [("JWT_SECRET".to_string(), "from-vault-123456".to_string())].into();
        let (r, _) = resolve(&s, &get, &HashMap::new(), &provider).unwrap();
        assert_eq!(r.iter().find(|r| r.name == "JWT_SECRET").unwrap().value, "from-vault-123456");

        let file_vars: HashMap<String, String> = [("JWT_SECRET".to_string(), "from-file-123456".to_string())].into();
        let (r, _) = resolve(&s, &get, &file_vars, &provider).unwrap();
        let jwt = r.iter().find(|r| r.name == "JWT_SECRET").unwrap();
        assert_eq!(jwt.value, "from-file-123456");
        assert_eq!(jwt.source, Source::FileVar);
    }

    #[test]
    fn file_provider_reads_secrets_dir_and_file_vars() {
        let dir = temp_dir("dir");
        std::fs::write(dir.join("JWT_SECRET"), "jwt-from-docker-secret\n").unwrap();
        std::fs::write(dir.join("hash_salt"), "salt-lowercase-file\r\n").unwrap();
        let names: Vec<String> = ["JWT_SECRET", "HASH_SALT", "CSRF_SECRET"].iter().map(|s| s.to_string()).collect();
        let found = read_secrets_dir(&names, &dir);
        assert_eq!(found.get("JWT_SECRET").unwrap(), "jwt-from-docker-secret");
        assert_eq!(found.get("HASH_SALT").unwrap(), "salt-lowercase-file");
        assert!(!found.contains_key("CSRF_SECRET"));

        let custom = dir.join("custom_csrf");
        std::fs::write(&custom, "csrf-from-file-var").unwrap();
        let custom_str = custom.to_string_lossy().to_string();
        let get = lookup(&[("CSRF_SECRET_FILE", custom_str.as_str())]);
        let vars = read_file_var_overrides(&names, &get).unwrap();
        assert_eq!(vars.get("CSRF_SECRET").unwrap(), "csrf-from-file-var");

        let missing = dir.join("does_not_exist").to_string_lossy().to_string();
        let get = lookup(&[("JWT_SECRET_FILE", missing.as_str())]);
        let err = read_file_var_overrides(&names, &get).unwrap_err();
        assert!(err.0.contains("JWT_SECRET_FILE"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn file_provider_end_to_end_in_production() {
        let dir = temp_dir("prod");
        for (k, v) in all_required_env() {
            std::fs::write(dir.join(k), v).unwrap();
        }
        let dir_str = dir.to_string_lossy().to_string();
        let get = lookup(&[("APP_ENV", "production"), ("SECRETS_PROVIDER", "file"), ("SECRETS_DIR", dir_str.as_str())]);
        let s = BootSettings::from_lookup(&get).unwrap();
        let provider = read_secrets_dir(&s.names, &s.secrets_dir);
        let (resolved, _) = resolve(&s, &get, &HashMap::new(), &provider).unwrap();
        assert_eq!(resolved.len(), all_required_env().len());
        assert!(resolved.iter().all(|r| r.source == Source::Provider));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn redact_url_hides_password() {
        assert_eq!(redact_url("postgres://senti:hunter2@db:5432/x"), "postgres://senti:***@db:5432/x");
        assert_eq!(redact_url("postgres://db:5432/x"), "postgres://db:5432/x");
    }
}
