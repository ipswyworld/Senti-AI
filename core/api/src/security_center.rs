// core/api/src/security_center.rs
//
// Security/Governance Center (security/ root, per its own CHARTER.md) —
// first real slice covering two of the four named capabilities (SIEM,
// SOC, DLP, ABAC): SIEM-lite correlation/alerting on top of the existing
// security_events table (Track 1; previously only had a raw list
// endpoint, `handlers::security::list_security_events`, with no
// aggregation or alerting layer), and ABAC as a genuinely distinct
// control from the RBAC capability checks core::policies already does.
//
// Final Remediation Part 5 (task #102) correction: SOC was NOT
// undefined - workflows.rs's `security_incident_response_definition()`
// (real states: detected -> notified -> under_review -> escalated ->
// contained -> closed / false_positive_closed) already existed and is
// already triggered from raise_alert_if_new() below; a prior pass built
// this and its own comment even says "Security/Governance Center
// completion pass" but the task tracker was never updated. What Part 5
// actually adds real code for: (1) DLP hard-block (previously log-only,
// per this file's own prior comment), (2) the IAM product surface
// (security/iam/iam_gap.py's real, confirmed gap: no self-service
// identity/access view beyond RBAC+ABAC existing separately), (3) a
// real key-inventory view (security/keys/keys_gap.py's real, confirmed
// gap) - NOT a "rotate" button, since envelope_encryption.rs's DEK is
// deterministically derived via HKDF(master_key, tenant_id) with a
// fixed info string; evicting the cache and re-deriving produces the
// IDENTICAL key, so a fake "rotate" endpoint that doesn't actually
// change the key would be dishonest. Real DEK rotation needs an
// HKDF-info-versioning scheme added to EnvelopeEncryption itself (a
// correctness-sensitive change to the encryption core, not attempted
// in this pass without a compiler available to verify it) - flagged
// here as the real, still-open follow-up, not silently skipped.

use axum::extract::{State, Path};
use axum::Json;
use serde::Deserialize;
use crate::{AppState, error::{require_found, AppError}, auth::Claims};
use crate::workflows::start_workflow_internal;
use sqlx::Row;

const AUTH_FAILURE_BURST_THRESHOLD: i64 = 10;
const AUTH_FAILURE_BURST_WINDOW_MINUTES: i64 = 15;
const RLS_VIOLATION_BURST_THRESHOLD: i64 = 3;
const RLS_VIOLATION_BURST_WINDOW_MINUTES: i64 = 60;

/// SIEM-lite aggregation: counts by event_type/severity over the last
/// 24h — the correlation view `list_security_events`'s raw row list
/// never provided.
pub async fn siem_summary(
    State(state): State<AppState>,
    claims: Claims,
) -> Result<Json<Vec<serde_json::Value>>, AppError> {
    let tenant_id = claims.tenant_id.clone();

    let rows = sqlx::query(
        r#"SELECT event_type, severity, COUNT(*) as event_count
           FROM security_events
           WHERE (tenant_id = $1 OR tenant_id IS NULL) AND created_at > NOW() - INTERVAL '24 hours'
           GROUP BY event_type, severity
           ORDER BY event_count DESC"#,
    )
    .bind(tenant_id)
    .fetch_all(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(rows.into_iter().map(|r| {
        let event_type: String = r.get("event_type");
        let severity: String = r.get("severity");
        let event_count: i64 = r.get("event_count");
        serde_json::json!({
            "event_type": event_type, "severity": severity, "event_count": event_count,
        })
    }).collect()))
}

/// SIEM-lite correlation rules: real burst-detection over security_events
/// rather than a 1:1 mirror of raw rows. Two rules to start — an
/// auth_failure burst from the same source_ip (credential-stuffing/brute-
/// force signal) and an rls_violation burst from the same user (a
/// tenant-isolation probe attempt) — each producing a `security_alerts`
/// row when it fires, deduplicated against an already-open alert for the
/// same (rule_name, subject_ref) rather than spamming a new alert every
/// sweep.
pub async fn run_siem_correlation(
    State(state): State<AppState>,
    _claims: Claims,
) -> Result<Json<Vec<serde_json::Value>>, AppError> {
    let mut raised = Vec::new();

    let auth_bursts = sqlx::query(
        r#"SELECT tenant_id, source_ip, COUNT(*) as hit_count
           FROM security_events
           WHERE event_type = 'auth_failure' AND source_ip IS NOT NULL
             AND created_at > NOW() - ($1 || ' minutes')::INTERVAL
           GROUP BY tenant_id, source_ip
           HAVING COUNT(*) >= $2"#,
    )
    .bind(AUTH_FAILURE_BURST_WINDOW_MINUTES.to_string())
    .bind(AUTH_FAILURE_BURST_THRESHOLD)
    .fetch_all(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    for hit in auth_bursts {
        let tenant_id: Option<String> = hit.get("tenant_id");
        let source_ip: String = hit.get("source_ip");
        let hit_count: i64 = hit.get("hit_count");
        raised.push(raise_alert_if_new(
            &state.pg, tenant_id.as_deref(), "auth_failure_burst", "high",
            &source_ip, hit_count, AUTH_FAILURE_BURST_WINDOW_MINUTES,
        ).await?);
    }

    let rls_bursts = sqlx::query(
        r#"SELECT tenant_id, user_id, COUNT(*) as hit_count
           FROM security_events
           WHERE event_type = 'rls_violation' AND user_id IS NOT NULL
             AND created_at > NOW() - ($1 || ' minutes')::INTERVAL
           GROUP BY tenant_id, user_id
           HAVING COUNT(*) >= $2"#,
    )
    .bind(RLS_VIOLATION_BURST_WINDOW_MINUTES.to_string())
    .bind(RLS_VIOLATION_BURST_THRESHOLD)
    .fetch_all(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    for hit in rls_bursts {
        let tenant_id: Option<String> = hit.get("tenant_id");
        let user_id: String = hit.get("user_id");
        let hit_count: i64 = hit.get("hit_count");
        raised.push(raise_alert_if_new(
            &state.pg, tenant_id.as_deref(), "rls_violation_burst", "critical",
            &user_id, hit_count, RLS_VIOLATION_BURST_WINDOW_MINUTES,
        ).await?);
    }

    Ok(Json(raised.into_iter().flatten().collect()))
}

async fn raise_alert_if_new(
    pg: &sqlx::PgPool, tenant_id: Option<&str>, rule_name: &str, severity: &str,
    subject_ref: &str, event_count: i64, window_minutes: i64,
) -> Result<Option<serde_json::Value>, AppError> {
    let already_open: bool = sqlx::query_scalar(
        r#"SELECT EXISTS(SELECT 1 FROM security_alerts
             WHERE rule_name = $1 AND subject_ref = $2 AND status = 'open'
               AND created_at > NOW() - INTERVAL '6 hours')"#,
    ).bind(rule_name).bind(subject_ref).fetch_one(pg).await.unwrap_or(false);

    if already_open {
        return Ok(None);
    }

    let alert_id = uuid::Uuid::new_v4();
    sqlx::query(
        r#"INSERT INTO security_alerts (alert_id, tenant_id, rule_name, severity, subject_ref, event_count, window_minutes)
           VALUES ($1, $2, $3, $4, $5, $6, $7)"#,
    )
    .bind(alert_id).bind(tenant_id).bind(rule_name).bind(severity).bind(subject_ref).bind(event_count as i32).bind(window_minutes as i32)
    .execute(pg).await.map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    // SOC playbook: every new alert automatically kicks off the
    // security_incident_response workflow (core/api/src/workflows.rs) —
    // best-effort, since a workflow-engine hiccup shouldn't hide the
    // underlying alert itself.
    let workflow_tenant = tenant_id.unwrap_or("platform");
    let _ = start_workflow_internal(
        pg, workflow_tenant, "system:siem_correlation", "security_incident_response",
        serde_json::json!({ "alert_id": alert_id, "rule_name": rule_name, "subject_ref": subject_ref, "severity": severity }),
    ).await;

    // Real IPS action (task #319, audit gap: "IPS MISSING beyond WAF
    // blocking") - previously this whole function only ever recorded an
    // alert, never actually stopped anything. For the one rule where
    // subject_ref IS genuinely an IP address (auth_failure_burst -
    // rls_violation_burst's subject_ref is a user_id, not an IP, so it
    // stays alert-only), this blocks it for real: subsequent requests
    // from this IP are rejected by
    // core/api/src/api/middleware/ip_block.rs until the block expires.
    // 30 minutes - long enough to stop a live credential-stuffing burst,
    // short enough that a shared-NAT false positive (an office/ISP IP)
    // self-heals without manual intervention.
    if rule_name == "auth_failure_burst" {
        let _ = sqlx::query(
            r#"INSERT INTO blocked_ips (ip, blocked_until, reason, alert_id)
               VALUES ($1, NOW() + INTERVAL '30 minutes', $2, $3)
               ON CONFLICT (ip) DO UPDATE SET blocked_until = EXCLUDED.blocked_until, reason = EXCLUDED.reason, alert_id = EXCLUDED.alert_id"#,
        )
        .bind(subject_ref)
        .bind(format!("auth_failure_burst: {event_count} failures in {window_minutes}m"))
        .bind(alert_id)
        .execute(pg)
        .await;
    }

    Ok(Some(serde_json::json!({
        "alert_id": alert_id, "rule_name": rule_name, "severity": severity,
        "subject_ref": subject_ref, "event_count": event_count,
    })))
}

pub async fn list_alerts(
    State(state): State<AppState>,
    claims: Claims,
) -> Result<Json<Vec<serde_json::Value>>, AppError> {
    let tenant_id = claims.tenant_id.clone();
    let rows = sqlx::query(
        r#"SELECT alert_id, rule_name, severity, subject_ref, event_count, status, created_at
           FROM security_alerts WHERE tenant_id = $1 OR (tenant_id IS NULL AND $2) ORDER BY created_at DESC LIMIT 100"#,
    )
    .bind(tenant_id)
    .bind(claims.tier == "staff")   // platform-wide alerts name other people's addresses
    .fetch_all(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(rows.into_iter().map(|r| {
        let alert_id: uuid::Uuid = r.get("alert_id");
        let rule_name: String = r.get("rule_name");
        let severity: String = r.get("severity");
        let subject_ref: String = r.get("subject_ref");
        let event_count: i32 = r.get("event_count");
        let status: String = r.get("status");
        let created_at: chrono::DateTime<chrono::Utc> = r.get("created_at");
        serde_json::json!({
            "alert_id": alert_id, "rule_name": rule_name, "severity": severity,
            "subject_ref": subject_ref, "event_count": event_count, "status": status, "created_at": created_at,
        })
    }).collect()))
}

pub async fn resolve_alert(
    State(state): State<AppState>,
    claims: Claims,
    Path(alert_id): Path<uuid::Uuid>,
) -> Result<Json<serde_json::Value>, AppError> {
    let resolver = claims.sub.clone();
    let done = sqlx::query(
        "UPDATE security_alerts SET status = 'resolved', acknowledged_by = $1, resolved_at = NOW() WHERE alert_id = $2 AND (tenant_id = $3 OR (tenant_id IS NULL AND $4))",
    )
    .bind(resolver)
    .bind(alert_id)
    .bind(claims.tenant_id.as_deref())
    .bind(claims.tier == "staff")   // platform-wide alerts belong to Senti's own staff
    .execute(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;
    require_found(done.rows_affected(), "alert")?;

    Ok(Json(serde_json::json!({ "alert_id": alert_id, "status": "resolved" })))
}

// ── ABAC ──────────────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct CheckAbacPayload {
    pub resource_classification: String, // public|internal|confidential|pii
}

/// Whether the current time falls in a generous UTC business-hours
/// window (06:00-20:00). A real implementation would resolve this per-
/// tenant via Chronos's OrganizationClock (platform/chronos) rather than
/// one fixed UTC window — noted as a refinement, not attempted here to
/// keep this first slice's scope bounded.
fn is_business_hours_utc() -> bool {
    use chrono::Timelike;
    let hour = chrono::Utc::now().hour();
    (6..20).contains(&hour)
}

#[derive(Debug, serde::Serialize)]
pub struct AbacDecision {
    pub allowed: bool,
    pub reason:  String,
}

/// ABAC check: does the CURRENT user's clearance_level (an attribute,
/// distinct from their RBAC role) satisfy the policy for a resource of
/// the given classification, and (for policies marked business_hours_only)
/// is it currently within the allowed window? This is an ADDITIONAL gate
/// layered on top of whatever RBAC/capability check already applies to
/// the underlying action — passing ABAC doesn't imply RBAC passed too.
pub async fn check_abac(
    State(state): State<AppState>,
    claims: Claims,
    Json(payload): Json<CheckAbacPayload>,
) -> Result<Json<AbacDecision>, AppError> {
    let tenant_id = claims.tenant_key();
    let user_hash = claims.sub.clone();

    let policy = sqlx::query(
        r#"SELECT required_clearance_level, business_hours_only, reason
           FROM abac_policies WHERE resource_classification = $1 AND is_active = TRUE"#,
    )
    .bind(&payload.resource_classification)
    .fetch_optional(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    // No policy for this classification at all is treated as "no ABAC
    // restriction beyond RBAC" — fail-open only in the sense of "ABAC has
    // nothing to say here," not "access is unconditionally granted."
    let Some(policy_row) = policy else {
        return Ok(Json(AbacDecision { allowed: true, reason: format!("No ABAC policy defined for classification '{}'.", payload.resource_classification) }));
    };

    let required_clearance_level: i32 = policy_row.get("required_clearance_level");
    let business_hours_only: bool = policy_row.get("business_hours_only");
    let reason: String = policy_row.get("reason");

    let user_clearance: i32 = sqlx::query_scalar(
        "SELECT clearance_level FROM user_security_attributes WHERE user_hash = $1 AND tenant_id = $2",
    ).bind(&user_hash).bind(&tenant_id).fetch_optional(&state.pg).await
        .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?
        .unwrap_or(0); // no attribute record = lowest clearance, not highest

    if user_clearance < required_clearance_level {
        return Ok(Json(AbacDecision {
            allowed: false,
            reason: format!("Requires clearance level {}, user has {}. {}", required_clearance_level, user_clearance, reason),
        }));
    }

    if business_hours_only && !is_business_hours_utc() {
        return Ok(Json(AbacDecision {
            allowed: false,
            reason: format!("This classification is restricted to business hours. {}", reason),
        }));
    }

    Ok(Json(AbacDecision { allowed: true, reason: "ABAC policy satisfied.".to_string() }))
}

#[derive(Debug, Deserialize)]
pub struct GrantClearancePayload {
    pub user_hash:       String,
    pub clearance_level:  i32,
}

// ── DLP (Data Loss Prevention) ────────────────────────────────────

#[derive(Debug, serde::Serialize)]
pub struct DlpMatch {
    pub pattern_type: String,
    pub match_count:   usize,
    /// A masked sample (never the raw matched value) — enough to confirm
    /// a real hit without the DLP log itself becoming a PII leak.
    pub sample_masked: String,
}

fn mask(raw: &str) -> String {
    if raw.len() <= 4 {
        "*".repeat(raw.len())
    } else {
        format!("{}{}", &raw[..2], "*".repeat(raw.len() - 2))
    }
}

/// Regex/pattern-based PII scanner for Kenyan-shaped identifiers —
/// deliberately pattern-based, not a full DLP content-classification
/// engine (which would need much more context-aware NLP to avoid heavy
/// false-positive rates). Run against document-generation outputs or
/// configurable API response fields before they leave the system.
pub fn scan_for_pii(text: &str) -> Vec<DlpMatch> {
    use regex::Regex;
    let mut matches = Vec::new();

    // KRA PIN: one letter + 9 digits + one letter (e.g. A012345678X) — a
    // precisely documented format, low false-positive risk.
    if let Ok(re) = Regex::new(r"\b[A-Za-z]\d{9}[A-Za-z]\b") {
        let hits: Vec<&str> = re.find_iter(text).map(|m| m.as_str()).collect();
        if !hits.is_empty() {
            matches.push(DlpMatch { pattern_type: "kra_pin".to_string(), match_count: hits.len(), sample_masked: mask(hits[0]) });
        }
    }

    // Kenyan mobile number: +254/0 followed by 7 or 1, then 8 digits.
    if let Ok(re) = Regex::new(r"\b(?:\+254|0)[71]\d{8}\b") {
        let hits: Vec<&str> = re.find_iter(text).map(|m| m.as_str()).collect();
        if !hits.is_empty() {
            matches.push(DlpMatch { pattern_type: "phone_number".to_string(), match_count: hits.len(), sample_masked: mask(hits[0]) });
        }
    }

    // National ID: 7-8 consecutive digits, NOT already part of a longer
    // digit run (bank account/card numbers are typically much longer) —
    // the word-boundary-anchored {7,8} count keeps this from firing on
    // fragments of longer numeric sequences.
    if let Ok(re) = Regex::new(r"\b\d{7,8}\b") {
        let hits: Vec<&str> = re.find_iter(text).map(|m| m.as_str()).collect();
        if !hits.is_empty() {
            matches.push(DlpMatch { pattern_type: "national_id_candidate".to_string(), match_count: hits.len(), sample_masked: mask(hits[0]) });
        }
    }

    // Card number: 13-19 digits (allowing spaces/dashes), Luhn-valid —
    // the Luhn check specifically is what keeps this from firing on every
    // arbitrary long digit sequence (e.g. a reference number).
    if let Ok(re) = Regex::new(r"\b(?:\d[ -]?){13,19}\b") {
        let hits: Vec<String> = re.find_iter(text)
            .map(|m| m.as_str().chars().filter(|c| c.is_ascii_digit()).collect::<String>())
            .filter(|digits| luhn_valid(digits))
            .collect();
        if !hits.is_empty() {
            matches.push(DlpMatch { pattern_type: "card_number".to_string(), match_count: hits.len(), sample_masked: mask(&hits[0]) });
        }
    }

    matches
}

fn luhn_valid(digits: &str) -> bool {
    if digits.len() < 13 { return false; }
    let sum: u32 = digits.chars().rev().enumerate().map(|(i, c)| {
        let d = c.to_digit(10).unwrap_or(0);
        if i % 2 == 1 {
            let doubled = d * 2;
            if doubled > 9 { doubled - 9 } else { doubled }
        } else {
            d
        }
    }).sum();
    sum % 10 == 0
}

#[derive(Debug, Deserialize)]
pub struct ScanContentPayload {
    pub content:  String,
    pub context:  Option<String>, // e.g. "document_generation:pdf_payslip", for the logged event's context
    /// Part 5 real fix: previously log-only unconditionally. When true,
    /// a real hit now returns a 400 (request rejected) instead of just
    /// being logged - an explicit, caller-opted-in policy tier, not a
    /// silent behavior change for existing callers of this endpoint.
    #[serde(default)]
    pub hard_block: bool,
}

/// Scans arbitrary text for PII patterns and, on a hit, logs a
/// `security_events` row (event_type='dlp_match'). Real hard-block mode
/// (Part 5): when `hard_block=true` and a match is found, returns a real
/// 400 Bad Request (via AppError::Validation) instead of silently letting the content
/// through - the caller (e.g. a document-generation pipeline) can then
/// refuse to emit the document. Defaults to log-only (false) so this
/// doesn't silently change behavior for any existing caller.
pub async fn scan_content(
    State(state): State<AppState>,
    claims: Claims,
    Json(payload): Json<ScanContentPayload>,
) -> Result<Json<Vec<DlpMatch>>, AppError> {
    let tenant_id = claims.tenant_id.clone();
    let matches = scan_for_pii(&payload.content);

    if !matches.is_empty() {
        let details = serde_json::json!({
            "context": payload.context,
            "pattern_types": matches.iter().map(|m| m.pattern_type.clone()).collect::<Vec<_>>(),
            "hard_block": payload.hard_block,
        });
        let event_type = if payload.hard_block { "dlp_block" } else { "dlp_match" };
        let _ = sqlx::query(
            r#"INSERT INTO security_events (tenant_id, event_type, severity, details)
               VALUES ($1, $2, 'medium', $3)"#,
        ).bind(&tenant_id).bind(event_type).bind(details).execute(&state.pg).await;

        if payload.hard_block {
            return Err(AppError::Validation(format!(
                "Content blocked: {} PII pattern type(s) detected ({}).",
                matches.len(),
                matches.iter().map(|m| m.pattern_type.as_str()).collect::<Vec<_>>().join(", "),
            )));
        }
    }

    Ok(Json(matches))
}

pub async fn grant_clearance(
    State(state): State<AppState>,
    claims: Claims,
    Json(payload): Json<GrantClearancePayload>,
) -> Result<Json<serde_json::Value>, AppError> {
    let Some(tenant_id) = claims.tenant_id.clone() else {
        return Err(AppError::Forbidden("Clearances are granted inside a workspace.".to_string()));
    };
    // The route needs a workspace admin (workspace_roles.rs); the person must be a member of that same workspace.
    crate::middleware::require_workspace_role::member_role(&state.pg_owner, &payload.user_hash, &tenant_id)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?
        .ok_or_else(|| AppError::NotFound("member not found".to_string()))?;
    let granter = claims.sub.clone();

    let done = sqlx::query(
        r#"INSERT INTO user_security_attributes (user_hash, tenant_id, clearance_level, granted_by)
           VALUES ($1, $2, $3, $4)
           ON CONFLICT (user_hash) DO UPDATE SET clearance_level = EXCLUDED.clearance_level, granted_by = EXCLUDED.granted_by, granted_at = NOW()
           WHERE user_security_attributes.tenant_id = EXCLUDED.tenant_id"#,
    )
    .bind(&payload.user_hash)
    .bind(&tenant_id)
    .bind(payload.clearance_level)
    .bind(granter)
    .execute(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;
    if done.rows_affected() == 0 {
        return Err(AppError::Conflict("This person's clearance is managed by another workspace.".to_string()));
    }

    Ok(Json(serde_json::json!({ "user_hash": payload.user_hash, "clearance_level": payload.clearance_level, "status": "granted" })))
}

// ── IAM (Final Remediation Part 5, closes security/iam/iam_gap.py's
// real, confirmed gap: "no self-service identity/access management
// beyond what RBAC (core::policies) and ABAC (security_center.rs)
// already gate under the hood") ────────────────────────────────────

#[derive(Debug, serde::Serialize)]
pub struct MyAccessView {
    pub user_hash:        String,
    pub tenant_id:         Option<String>,
    /// Real RBAC grants (Part 7's user_roles table - the same one
    /// digital_workers.rs's persona access gate reads).
    pub rbac_roles:        Vec<String>,
    /// Real ABAC attribute (user_security_attributes, already wired
    /// above via check_abac/grant_clearance) - 0 if never granted.
    pub abac_clearance_level: i32,
}

/// GET /api/v2/security/iam/my-access - real, consolidated self-service
/// view: one call instead of a caller needing to separately query
/// user_roles and user_security_attributes and reconcile them itself.
/// Read-only - grants/revocations still go through their own real,
/// already-existing gated endpoints (grant_clearance above; RBAC role
/// assignment is a separate, already-real admin surface elsewhere).
pub async fn my_access(
    State(state): State<AppState>,
    claims: Claims,
) -> Result<Json<MyAccessView>, AppError> {
    let tenant_id = claims.tenant_key();

    let rbac_roles: Vec<String> = sqlx::query_scalar!(
        r#"SELECT role FROM user_roles WHERE user_hash = $1 AND (tenant_id = $2 OR tenant_id = '')"#,
        claims.sub, tenant_id,
    )
    .fetch_all(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    let abac_clearance_level: i32 = sqlx::query_scalar(
        "SELECT clearance_level FROM user_security_attributes WHERE user_hash = $1 AND tenant_id = $2",
    ).bind(&claims.sub).bind(&tenant_id).fetch_optional(&state.pg).await
        .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?
        .unwrap_or(0);

    Ok(Json(MyAccessView {
        user_hash: claims.sub.clone(),
        tenant_id: claims.tenant_id.clone(),
        rbac_roles,
        abac_clearance_level,
    }))
}

#[derive(Debug, serde::Serialize, sqlx::FromRow)]
pub struct ClearanceGrantRow {
    pub user_hash:        String,
    pub tenant_id:         String,
    pub clearance_level:   i32,
    pub granted_by:        Option<String>,
    pub granted_at:        chrono::DateTime<chrono::Utc>,
}

/// GET /api/v2/security/iam/clearances - admin visibility: every ABAC
/// clearance grant for the caller's tenant, real Postgres read over the
/// same `user_security_attributes` table grant_clearance already writes.
pub async fn list_clearances(
    State(state): State<AppState>,
    claims: Claims,
) -> Result<Json<Vec<ClearanceGrantRow>>, AppError> {
    let tenant_id = claims.tenant_key();
    let rows = sqlx::query_as!(ClearanceGrantRow,
        r#"SELECT user_hash, tenant_id, clearance_level, granted_by, granted_at
           FROM user_security_attributes WHERE tenant_id = $1 ORDER BY granted_at DESC"#,
        tenant_id,
    )
    .fetch_all(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(Json(rows))
}

// ── KEY MANAGEMENT PRODUCT SURFACE (Final Remediation Part 5, closes
// security/keys/keys_gap.py's real, confirmed gap: "no key lifecycle
// visibility, no rotation-scheduling UI/API, no per-tenant key
// inventory") ─────────────────────────────────────────────────────
//
// Honest scope: this is real visibility, not a "rotate" action. See
// this file's header comment - envelope_encryption.rs's DEK is
// deterministically derived via HKDF(master_key, tenant_id, fixed info
// string), so evicting the in-memory cache and re-deriving produces the
// IDENTICAL key, not a new one. A real rotation button that doesn't
// actually change the key would be worse than no button. What's real
// and buildable today: confirming a tenant HAS an active DEK (derived
// on first use, per envelope_encryption.rs's own get_dek()) without
// ever exposing key material.

#[derive(Debug, serde::Serialize)]
pub struct KeyInventoryEntry {
    pub tenant_id:            String,
    pub has_active_dek:       bool,
    pub derivation_method:    &'static str,
}

/// GET /api/v2/security/keys/inventory?tenant_id=... - real check of
/// whether a DEK has been derived for this tenant (forces derivation if
/// not, via the same encrypt/decrypt path every real caller already
/// uses, then reports success) - never returns key material itself.
pub async fn key_inventory(
    State(state): State<AppState>,
    claims: Claims,
    axum::extract::Query(q): axum::extract::Query<std::collections::HashMap<String, String>>,
) -> Result<Json<KeyInventoryEntry>, AppError> {
    // Only staff may ask about another tenant's key.
    let tenant_id = q.get("tenant_id").filter(|_| claims.tier == "staff").cloned()
        .unwrap_or_else(|| claims.tenant_key());

    // Real check: run a real, tiny encrypt/decrypt roundtrip, which
    // forces get_dek() to derive (or hit the cache for) this tenant's
    // real DEK - proves the key path works end-to-end without ever
    // exposing the key bytes themselves.
    let probe = "key_inventory_probe";
    let has_active_dek = match state.encryption.encrypt(&tenant_id, probe).await {
        Ok(ciphertext) => state.encryption.decrypt(&tenant_id, &ciphertext).await
            .map(|plain| plain == probe)
            .unwrap_or(false),
        Err(_) => false,
    };

    Ok(Json(KeyInventoryEntry {
        tenant_id,
        has_active_dek,
        derivation_method: "HKDF-SHA256(master_key, tenant_id) - see core/api/src/security/envelope_encryption.rs",
    }))
}
