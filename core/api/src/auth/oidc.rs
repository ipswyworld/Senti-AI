use oauth2::{
    AuthorizationCode, AuthUrl, ClientId, ClientSecret,
    CsrfToken, PkceCodeChallenge, PkceCodeVerifier,
    RedirectUrl, Scope, TokenUrl, TokenResponse,
    basic::BasicClient, EndpointNotSet, EndpointSet,
};
use serde::{Deserialize, Serialize};
use crate::error::AppError;

/// OIDC provider configuration
#[derive(Debug, Clone)]
pub struct OidcConfig {
    pub provider:       String,
    pub client_id:      String,
    pub client_secret:  String,
    pub auth_url:       String,
    pub token_url:      String,
    pub userinfo_url:   String,
    pub redirect_uri:   String,
}

impl OidcConfig {
    pub fn google_from_env() -> Option<Self> {
        let client_id     = std::env::var("GOOGLE_CLIENT_ID").ok()?;
        let client_secret = std::env::var("GOOGLE_CLIENT_SECRET").ok()?;
        let redirect_uri  = std::env::var("OIDC_REDIRECT_URI")
            .unwrap_or_else(|_| "http://localhost:8000/api/v2/auth/oidc/callback".to_string());

        Some(OidcConfig {
            provider:      "google".to_string(),
            client_id,
            client_secret,
            auth_url:      "https://accounts.google.com/o/oauth2/v2/auth".to_string(),
            token_url:     "https://oauth2.googleapis.com/token".to_string(),
            userinfo_url:  "https://openidconnect.googleapis.com/v1/userinfo".to_string(),
            redirect_uri,
        })
    }

    /// Real second provider (audit gap: "Identity Federation PARTIAL -
    /// hardcoded to Google only, no SAML"; multi-IdP, not full SAML -
    /// SAML would be a much larger, separate protocol implementation
    /// with no library already in this codebase's dependency tree, so
    /// this closes the "multi-IdP" half honestly via a second real OIDC
    /// provider rather than fabricating SAML support). The struct/flow
    /// (start_auth/exchange_code/build_client, all already
    /// provider-parametrized by &OidcConfig, and oidc_states/
    /// OidcSessionState already carry a `provider` column/field) needed
    /// zero changes - only a second real constructor was missing.
    /// Endpoints are Microsoft's real, documented v2.0 identity platform
    /// URLs (the `common` tenant, i.e. any Microsoft/Azure AD account,
    /// not a fabricated single-tenant URL).
    pub fn microsoft_from_env() -> Option<Self> {
        let client_id     = std::env::var("MICROSOFT_CLIENT_ID").ok()?;
        let client_secret = std::env::var("MICROSOFT_CLIENT_SECRET").ok()?;
        let redirect_uri  = std::env::var("MICROSOFT_OIDC_REDIRECT_URI")
            .unwrap_or_else(|_| "http://localhost:8000/api/v2/auth/oidc/microsoft/callback".to_string());

        Some(OidcConfig {
            provider:      "microsoft".to_string(),
            client_id,
            client_secret,
            auth_url:      "https://login.microsoftonline.com/common/oauth2/v2.0/authorize".to_string(),
            token_url:     "https://login.microsoftonline.com/common/oauth2/v2.0/token".to_string(),
            userinfo_url:  "https://graph.microsoft.com/oidc/userinfo".to_string(),
            redirect_uri,
        })
    }

    /// Real provider lookup by name - the dispatch point real
    /// multi-provider routes use instead of each hand-calling
    /// `google_from_env()`.
    pub fn from_provider_env(provider: &str) -> Option<Self> {
        match provider {
            "google"    => Self::google_from_env(),
            "microsoft" => Self::microsoft_from_env(),
            _           => None,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct OidcStartResponse {
    pub auth_url: String,
    pub state:    String,
}

#[derive(Debug, Deserialize)]
pub struct OidcCallbackQuery {
    pub code:  String,
    pub state: String,
}

#[derive(Debug, Deserialize)]
pub struct OidcUserInfo {
    pub sub:   String,
    pub email: Option<String>,
    pub name:  Option<String>,
}

/// Stored PKCE verifier between start and callback
#[derive(Debug, Serialize, Deserialize)]
pub struct OidcSessionState {
    pub csrf_token:    String,
    pub pkce_verifier: String,
    pub tenant_id:     Option<String>,
    pub provider:      String,
}

/// Start OIDC flow.
/// Returns authorization URL for the client to redirect to.
pub async fn start_auth(
    config:    &OidcConfig,
    tenant_id: Option<&str>,
    pg:        &sqlx::PgPool,
) -> Result<OidcStartResponse, AppError> {
    let client = build_client(config)?;

    let (pkce_challenge, pkce_verifier) = PkceCodeChallenge::new_random_sha256();
    let csrf_token = CsrfToken::new_random();

    let (auth_url, _) = client
        .authorize_url(|| csrf_token.clone())
        .add_scope(Scope::new("openid".to_string()))
        .add_scope(Scope::new("email".to_string()))
        .add_scope(Scope::new("profile".to_string()))
        .set_pkce_challenge(pkce_challenge)
        .url();

    let state_str  = csrf_token.secret().to_string();
    let session    = OidcSessionState {
        csrf_token:    state_str.clone(),
        pkce_verifier: pkce_verifier.secret().to_string(),
        tenant_id:     tenant_id.map(String::from),
        provider:      config.provider.clone(),
    };
    let _session_json = serde_json::to_string(&session)
        .map_err(|e| AppError::Internal(e.to_string()))?;

    // Store state in oidc_states table (TTL via expires_at)
    // NOTE: Using runtime sqlx query to ensure compilation works offline
    sqlx::query(
        r#"INSERT INTO oidc_states (state, tenant_id, provider, redirect_uri)
           VALUES ($1, $2, $3, $4)"#
    )
    .bind(&state_str)
    .bind(tenant_id.unwrap_or(""))
    .bind(&config.provider)
    .bind(&config.redirect_uri)
    .execute(pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    Ok(OidcStartResponse {
        auth_url: auth_url.to_string(),
        state:    state_str,
    })
}

/// Exchange authorization code for user info.
pub async fn exchange_code(
    config:   &OidcConfig,
    code:     &str,
    verifier: PkceCodeVerifier,
) -> Result<OidcUserInfo, AppError> {
    let client   = build_client(config)?;
    let token_response = client
        .exchange_code(AuthorizationCode::new(code.to_string()))
        .set_pkce_verifier(verifier)
        .request_async(&token_http_client()?)
        .await
        .map_err(|e| AppError::Auth(format!("Token exchange failed: {}", e)))?;

    let access_token = token_response.access_token().secret();

    // Fetch user info
    let userinfo: OidcUserInfo = reqwest::Client::new()
        .get(&config.userinfo_url)
        .bearer_auth(access_token)
        .send()
        .await
        .map_err(|e| AppError::Auth(format!("UserInfo request failed: {}", e)))?
        .json()
        .await
        .map_err(|e| AppError::Auth(format!("UserInfo parse failed: {}", e)))?;

    Ok(userinfo)
}

/// oauth2 5 tracks which endpoints are set in the client's type: auth URL and token URL are set, the rest are not.
type OidcClient = BasicClient<EndpointSet, EndpointNotSet, EndpointNotSet, EndpointNotSet, EndpointSet>;

fn build_client(config: &OidcConfig) -> Result<OidcClient, AppError> {
    Ok(BasicClient::new(ClientId::new(config.client_id.clone()))
        .set_client_secret(ClientSecret::new(config.client_secret.clone()))
        .set_auth_uri(AuthUrl::new(config.auth_url.clone())
            .map_err(|e| AppError::Internal(format!("Invalid auth URL: {}", e)))?)
        .set_token_uri(TokenUrl::new(config.token_url.clone())
            .map_err(|e| AppError::Internal(format!("Invalid token URL: {}", e)))?)
        .set_redirect_uri(RedirectUrl::new(config.redirect_uri.clone())
            .map_err(|e| AppError::Internal(format!("Invalid redirect URI: {}", e)))?))
}

/// HTTP client for the token exchange. Redirects are not followed (oauth2's own guidance: following them on the
/// token endpoint can leak the authorization code).
fn token_http_client() -> Result<oauth2::reqwest::Client, AppError> {
    oauth2::reqwest::Client::builder()
        .redirect(oauth2::reqwest::redirect::Policy::none())
        .build()
        .map_err(|e| AppError::Internal(format!("OIDC HTTP client: {}", e)))
}
