use jsonwebtoken::{encode, decode, Header, Validation, EncodingKey, DecodingKey};
use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use crate::error::AppError;

/// Expiry by tier
const PERSONAL_EXPIRY_SECS:      i64 = 86_400;    // 24h
const BUSINESS_EXPIRY_SECS:      i64 = 28_800;    // 8h
const INSTITUTIONAL_EXPIRY_SECS: i64 = 14_400;    // 4h
const STAFF_EXPIRY_SECS:         i64 = 28_800;    // 8h - one work session

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Claims {
    pub sub:        String,          // user_hash (personal/business/institutional) or staff_id (staff)
    pub tier:       String,          // personal | business | institutional | staff
    pub mode:       String,          // same as tier unless elevated
    pub tenant_id:  Option<String>,
    pub exp:        i64,
    pub iat:        i64,
    pub jti:        String,          // unique token id (for revocation)
    /// Real gap closed: staff/admin authentication for Control Centre
    /// previously didn't exist at all (Login.tsx posted email/password
    /// to the personal-phone-login endpoint, which structurally can't
    /// issue a staff token). `role` carries the specific role key from
    /// roles.ts's catalog (e.g. "cto", "sre", "superadmin") for
    /// fine-grained authorization checks on /api/v2/admin/* - `tier`
    /// alone ("staff") only says "this is some staff account", not
    /// which one. `#[serde(default)]` keeps every pre-existing token
    /// (personal/business/institutional, none of which ever had this
    /// field) deserializing correctly as `None`.
    #[serde(default)]
    pub role:       Option<String>,
    /// Real gap closed: branch-scoped RBAC (task #211) - previously no
    /// branch concept existed anywhere in this codebase (confirmed by
    /// grep before writing this). Mirrors `role`'s exact same additive
    /// pattern: `#[serde(default)]` keeps every pre-existing token
    /// (none of which ever had this field) deserializing correctly as
    /// `None`. Sourced from staff_accounts.branch_id at staff login
    /// (see auth/staff.rs::staff_login) - `None` means "unscoped", i.e.
    /// this staff member sees all branches (same convention as a NULL
    /// branch_id on staff_accounts itself). Always `None` for
    /// personal/business/institutional tokens - branches are a
    /// tenant subdivision and those tiers don't carry a branch
    /// assignment the way staff do.
    #[serde(default)]
    pub branch_id:  Option<String>,
}

impl Claims {
    /// The key this caller's rows are filed under: the workspace, or a key of their own for a customer without one.
    /// Every personal user used to share the literal "personal", so they could reach each other's rows. Staff also
    /// have no tenant and do work on shared rows, so they keep that key.
    pub fn tenant_key(&self) -> String {
        match self.tenant_id.as_deref() {
            Some(t) if !t.is_empty() => t.to_string(),
            _ if self.tier == "staff" => "personal".to_string(),
            _ => format!("personal:{}", self.sub),
        }
    }

    pub fn new_personal(user_hash: &str) -> Self {
        let now = senti_chronos::Chronos.utc_now().timestamp();
        Self {
            sub:       user_hash.to_string(),
            tier:      "personal".to_string(),
            mode:      "personal".to_string(),
            tenant_id: None,
            exp:       now + PERSONAL_EXPIRY_SECS,
            iat:       now,
            jti:       uuid::Uuid::new_v4().to_string(),
            role:      None,
            branch_id: None,
        }
    }

    pub fn new_business(user_hash: &str, tenant_id: &str) -> Self {
        let now = senti_chronos::Chronos.utc_now().timestamp();
        Self {
            sub:       user_hash.to_string(),
            tier:      "business".to_string(),
            mode:      "business".to_string(),
            tenant_id: Some(tenant_id.to_string()),
            exp:       now + BUSINESS_EXPIRY_SECS,
            iat:       now,
            jti:       uuid::Uuid::new_v4().to_string(),
            role:      None,
            branch_id: None,
        }
    }

    pub fn new_institutional(user_hash: &str, tenant_id: &str) -> Self {
        let now = senti_chronos::Chronos.utc_now().timestamp();
        Self {
            sub:       user_hash.to_string(),
            tier:      "institutional".to_string(),
            mode:      "institutional".to_string(),
            tenant_id: Some(tenant_id.to_string()),
            exp:       now + INSTITUTIONAL_EXPIRY_SECS,
            iat:       now,
            jti:       uuid::Uuid::new_v4().to_string(),
            role:      None,
            branch_id: None,
        }
    }

    /// Real staff/admin auth path for Control Centre - previously did
    /// not exist at all (see auth/staff.rs's module doc for the full
    /// finding: Login.tsx posted email/password to the personal-phone-
    /// login endpoint, which can't structurally issue this).
    pub fn new_staff(staff_id: &str, role: &str) -> Self {
        let now = senti_chronos::Chronos.utc_now().timestamp();
        Self {
            sub:       staff_id.to_string(),
            tier:      "staff".to_string(),
            mode:      "staff".to_string(),
            tenant_id: None,
            exp:       now + STAFF_EXPIRY_SECS,
            iat:       now,
            jti:       uuid::Uuid::new_v4().to_string(),
            role:      Some(role.to_string()),
            branch_id: None,
        }
    }

    pub fn is_expired(&self) -> bool {
        senti_chronos::Chronos.utc_now().timestamp() > self.exp
    }

    pub fn expires_in_secs(&self) -> i64 {
        let exp_datetime = DateTime::<Utc>::from_timestamp(self.exp, 0)
            .unwrap_or_else(|| senti_chronos::Chronos.utc_now());
        senti_chronos::Chronos.seconds_until(exp_datetime)
    }
}

pub fn sign(claims: &Claims, secret: &str) -> Result<String, AppError> {
    encode(
        &Header::default(),
        claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
    .map_err(|e| AppError::Auth(format!("Token sign failed: {}", e)))
}

pub fn verify(token: &str, secret: &str) -> Result<Claims, AppError> {
    let mut validation = Validation::default();
    validation.validate_exp = true;

    decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret.as_bytes()),
        &validation,
    )
    .map(|data| data.claims)
    .map_err(|e| match e.kind() {
        jsonwebtoken::errors::ErrorKind::ExpiredSignature =>
            AppError::Auth("Token expired".to_string()),
        jsonwebtoken::errors::ErrorKind::InvalidSignature =>
            AppError::Auth("Invalid token signature".to_string()),
        _ =>
            AppError::Auth(format!("Token invalid: {}", e)),
    })
}

pub fn extract_from_header(header_value: &str) -> Option<&str> {
    header_value.strip_prefix("Bearer ")
}

#[cfg(test)]
mod tenant_key_tests {
    use super::Claims;

    #[test]
    fn personal_users_never_share_a_key_and_workspaces_keep_theirs() {
        let (a, b) = (Claims::new_personal("user-a"), Claims::new_personal("user-b"));
        assert_ne!(a.tenant_key(), b.tenant_key());
        assert_ne!(a.tenant_key(), "personal");
        assert_eq!(Claims::new_business("user-a", "tenant-1").tenant_key(), "tenant-1");
        let staff = Claims { tier: "staff".to_string(), ..a };
        assert_eq!(staff.tenant_key(), "personal");
    }
}
