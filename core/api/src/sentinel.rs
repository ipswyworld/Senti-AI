// core/api/src/sentinel.rs
//
// Track 2 Wave 3.23: Senti Sentinel — monitoring/detections slice.
// Rule engine (proactive periodic scans, distinct from Track 1's
// reactive compliance.aml_screen) + a light Graph engine check reusing
// World Model's ownership-chain inference. Every hit auto-opens a
// compliance case via Track 1's case_management, closing the loop
// between detection and investigation the same way watchlist hits
// already do.

use axum::extract::State;
use axum::Json;
use uuid::Uuid;
use crate::{AppState, error::AppError, auth::Claims};
use crate::compliance::case_management::create_case_internal;
use crate::adapters::currency_client;

// pub(crate): sentinel_simulation.rs (the Simulation Engine) needs these
// same thresholds to generate synthetic scenarios that actually cross
// them.
pub(crate) const LARGE_TRANSACTION_THRESHOLD_KES: f64 = 1_000_000.0;
const RAPID_SUCCESSION_WINDOW_MINUTES: i64 = 10;
pub(crate) const RAPID_SUCCESSION_MIN_COUNT: i64 = 5;
// Behavioral Engine: a subject needs at least this many transactions in
// their own 90-day baseline window before "deviates from their own
// history" is a meaningful statement at all — one or two transactions
// don't establish a baseline.
const BEHAVIORAL_BASELINE_MIN_TXN_COUNT: i64 = 5;
const BEHAVIORAL_DEVIATION_MULTIPLIER: f64 = 3.0;

#[derive(Debug, serde::Serialize)]
pub struct DetectionHit {
    pub detection_id: Uuid,
    pub rule_name:     String,
    pub subject_ref:   String,
    pub severity:      String,
    pub case_id:        Option<Uuid>,
    /// Risk Engine + Typology Engine outputs, computed for every hit
    /// regardless of which rule/graph/behavioral source produced it.
    pub risk_score:     f64,
    pub typologies:     Vec<String>,
}

/// Rule: a single completed transaction above a fixed KES threshold — the
/// simplest possible AML rule, but a real, commonly-mandated one
/// (large-cash-transaction reporting requirements exist across most
/// AML frameworks, POCAMLA included).
///
/// Track 3 Wave 3.3 fix: `payment_link_transactions.currency` is a real,
/// non-KES-only column — comparing a raw non-KES amount directly against
/// a KES threshold in SQL (the original version of this query) would
/// both miss genuinely large foreign-currency transactions and
/// mis-flag small ones, once anything other than KES actually flows
/// through this table. The threshold comparison now happens in Rust
/// after converting every non-KES amount via currency_worker
/// (`adapters::currency_client`), and the SQL side only bounds the scan
/// to a recent window instead of pre-filtering by amount (this is a
/// periodic sweep, re-run frequently, not a per-transaction hot path).
async fn detect_large_transactions(tenant_id: &str, pg: &sqlx::PgPool) -> Result<Vec<(String, serde_json::Value)>, AppError> {
    // Re-scans every completed transaction from the last 24h on each run
    // — dedup against re-flagging the same one repeatedly is handled by
    // run_detections' own 24h check against sentinel_detections, rather
    // than needing a marker column/function on payment_link_transactions
    // itself. The 24h window here just bounds how much has to be
    // converted/scanned per run.
    let rows = sqlx::query!(
        r#"SELECT txn_id, payer_phone, amount::FLOAT8 as "amount!: f64", currency
           FROM payment_link_transactions
           WHERE tenant_id = $1 AND status = 'completed' AND is_simulated = FALSE
             AND created_at > NOW() - INTERVAL '24 hours'"#,
        tenant_id,
    )
    .fetch_all(pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    let mut hits = Vec::new();
    for r in rows {
        let kes_amount = currency_client::convert_to_kes(r.amount, &r.currency).await
            // A single conversion failure (e.g. the currency worker being
            // briefly unreachable, or an exotic unrecognized currency
            // code) shouldn't take down the whole sweep — skip that one
            // row rather than erroring the entire detection run.
            .unwrap_or(if r.currency.eq_ignore_ascii_case("KES") { r.amount } else { 0.0 });

        if kes_amount > LARGE_TRANSACTION_THRESHOLD_KES {
            let subject = r.payer_phone.clone().unwrap_or_else(|| r.txn_id.to_string());
            hits.push((subject, serde_json::json!({
                "txn_id": r.txn_id, "original_amount": r.amount, "original_currency": r.currency, "kes_equivalent": kes_amount,
            })));
        }
    }
    Ok(hits)
}

/// Rule: many completed transactions from the same payer in a short
/// window — a classic structuring/smurfing indicator (splitting a large
/// transaction into many smaller ones to stay under reporting thresholds).
async fn detect_rapid_succession(tenant_id: &str, pg: &sqlx::PgPool) -> Result<Vec<(String, serde_json::Value)>, AppError> {
    let rows = sqlx::query!(
        r#"SELECT payer_phone, COUNT(*) as "txn_count!", SUM(amount)::FLOAT8 as total_amount
           FROM payment_link_transactions
           WHERE tenant_id = $1 AND status = 'completed' AND is_simulated = FALSE
             AND payer_phone IS NOT NULL
             AND created_at > NOW() - ($2 || ' minutes')::INTERVAL
           GROUP BY payer_phone
           HAVING COUNT(*) >= $3"#,
        tenant_id, RAPID_SUCCESSION_WINDOW_MINUTES.to_string(), RAPID_SUCCESSION_MIN_COUNT,
    )
    .fetch_all(pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(rows.into_iter().filter_map(|r| {
        r.payer_phone.map(|phone| (phone, serde_json::json!({
            "txn_count": r.txn_count, "total_amount": r.total_amount, "window_minutes": RAPID_SUCCESSION_WINDOW_MINUTES,
        })))
    }).collect())
}

/// Graph-engine check: does a subject entity in the Knowledge Graph share
/// an ownership/control chain with an entity that already has an open
/// compliance case? Reuses World Model's transitive-closure inference
/// (Wave 3.18) rather than a separate graph traversal implementation.
async fn detect_shared_ownership_with_flagged(tenant_id: &str, pg: &sqlx::PgPool) -> Result<Vec<(String, serde_json::Value)>, AppError> {
    // Entities with an open compliance case, identified via subject_ref
    // matching a kg_entities canonical_key or name.
    let flagged = sqlx::query!(
        r#"SELECT DISTINCT cc.subject_ref, e.entity_id
           FROM compliance_cases cc
           JOIN kg_entities e ON e.tenant_id = cc.tenant_id AND (e.canonical_key = cc.subject_ref OR e.name = cc.subject_ref)
           WHERE cc.tenant_id = $1 AND cc.status IN ('open', 'investigating', 'escalated')"#,
        tenant_id,
    )
    .fetch_all(pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    let mut hits = Vec::new();
    for f in flagged {
        // Anything with an incoming "owns"/"controls" edge to this
        // already-flagged entity is a shared-ownership hit.
        let related = sqlx::query!(
            r#"SELECT e.canonical_key, e.name FROM kg_relationships r
               JOIN kg_entities e ON e.entity_id = r.from_entity_id
               WHERE r.tenant_id = $1 AND r.to_entity_id = $2
                 AND r.relationship_type IN ('owns', 'controls')"#,
            tenant_id, f.entity_id,
        ).fetch_all(pg).await.map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

        for r in related {
            let subject = r.canonical_key.unwrap_or(r.name);
            hits.push((subject, serde_json::json!({ "shared_ownership_with": f.subject_ref })));
        }
    }
    Ok(hits)
}

/// Behavioral Engine: flags a subject whose transactions in the last 24h
/// deviate sharply from their OWN historical baseline — distinct from
/// `detect_large_transactions`'s fixed platform-wide threshold. A KES
/// 50,000 transaction is unremarkable for a business that regularly moves
/// KES 500,000/week, but could be a 10x deviation for a subject whose
/// normal transaction size is KES 5,000 — exactly the kind of account-
/// takeover/social-engineering pattern a fixed threshold structurally
/// cannot catch.
async fn detect_behavioral_deviation(tenant_id: &str, pg: &sqlx::PgPool) -> Result<Vec<(String, serde_json::Value)>, AppError> {
    let rows = sqlx::query!(
        r#"WITH baseline AS (
             SELECT payer_phone,
                    AVG(amount::FLOAT8) as baseline_avg,
                    COUNT(*) as baseline_count
             FROM payment_link_transactions
             WHERE tenant_id = $1 AND status = 'completed' AND is_simulated = FALSE AND payer_phone IS NOT NULL
               AND created_at BETWEEN NOW() - INTERVAL '90 days' AND NOW() - INTERVAL '24 hours'
             GROUP BY payer_phone
             HAVING COUNT(*) >= $2
           ),
           recent AS (
             SELECT txn_id, payer_phone, amount::FLOAT8 as amt
             FROM payment_link_transactions
             WHERE tenant_id = $1 AND status = 'completed' AND is_simulated = FALSE AND payer_phone IS NOT NULL
               AND created_at > NOW() - INTERVAL '24 hours'
           )
           SELECT r.txn_id, r.payer_phone as "payer_phone!", r.amt as "amount!: f64", b.baseline_avg as "baseline_avg!: f64", b.baseline_count as "baseline_count!"
           FROM recent r
           JOIN baseline b ON b.payer_phone = r.payer_phone
           WHERE r.amt > b.baseline_avg * $3"#,
        tenant_id, BEHAVIORAL_BASELINE_MIN_TXN_COUNT, BEHAVIORAL_DEVIATION_MULTIPLIER,
    )
    .fetch_all(pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    Ok(rows.into_iter().map(|r| (r.payer_phone, serde_json::json!({
        "txn_id": r.txn_id, "amount": r.amount, "own_baseline_avg": r.baseline_avg,
        "baseline_txn_count": r.baseline_count, "deviation_multiple": r.amount / r.baseline_avg,
    }))).collect())
}

/// Risk Engine: a composite 0-100 score for a subject, combining the
/// CDD/EDD onboarding assessment (Track 1), how many Sentinel detections
/// they've accumulated recently, and whether they have an open compliance
/// case — rather than treating every detection as equally risky
/// regardless of who it's about.
async fn compute_risk_score(tenant_id: &str, subject_ref: &str, pg: &sqlx::PgPool) -> f64 {
    // Base: most recent CDD/EDD risk_score (0.000-1.000) for this
    // subject, if they've been onboarded at all. `customer_ref` is the
    // same user_hash/external-id space `subject_ref` lives in (see
    // compliance_cases.subject_ref's own comment).
    let cdd_risk: Option<f64> = sqlx::query_scalar(
        r#"SELECT a.risk_score::FLOAT8 FROM cdd_edd_assessments a
           JOIN customer_onboarding o ON o.onboarding_id = a.onboarding_id
           WHERE a.tenant_id = $1 AND o.customer_ref = $2
           ORDER BY a.assessed_at DESC LIMIT 1"#,
    ).bind(tenant_id).bind(subject_ref).fetch_optional(pg).await.ok().flatten();

    let detection_count: i64 = sqlx::query_scalar(
        r#"SELECT COUNT(*) FROM sentinel_detections
           WHERE tenant_id = $1 AND subject_ref = $2 AND detected_at > NOW() - INTERVAL '90 days'"#,
    ).bind(tenant_id).bind(subject_ref).fetch_one(pg).await.unwrap_or(0);

    let has_open_case: bool = sqlx::query_scalar(
        r#"SELECT EXISTS(SELECT 1 FROM compliance_cases WHERE tenant_id = $1 AND subject_ref = $2
             AND status IN ('open', 'investigating', 'escalated'))"#,
    ).bind(tenant_id).bind(subject_ref).fetch_one(pg).await.unwrap_or(false);

    // Weighted-sum onto a 0-100 scale: CDD/EDD base risk contributes up
    // to 50 points, prior-detection frequency up to 30 (capped — a
    // subject with 20 prior detections isn't 4x riskier than one with 5,
    // diminishing returns via a cap rather than an unbounded multiply),
    // an open case adds a flat 20.
    let cdd_component = cdd_risk.unwrap_or(0.0) * 50.0;
    let detection_component = (detection_count as f64 * 6.0).min(30.0);
    let case_component = if has_open_case { 20.0 } else { 0.0 };

    (cdd_component + detection_component + case_component).min(100.0)
}

/// Typology Engine: classifies which named AML typology a set of
/// co-occurring rule hits looks like, rather than leaving an investigator
/// to infer it from raw rule names. Deliberately simple co-occurrence
/// heuristics, not a trained classifier — a real first slice, not the
/// GNN/sequence-transformer models the full Sentinel vision calls for
/// (out of scope for this pass).
fn classify_typology(rule_names: &[&str]) -> Vec<String> {
    let mut typologies = Vec::new();
    let has = |name: &str| rule_names.contains(&name);

    if has("rapid_succession") && has("large_transaction") {
        typologies.push("structuring".to_string());
    }
    if has("shared_ownership_with_flagged") && has("rapid_succession") {
        typologies.push("mule_account_suspected".to_string());
    }
    if has("shared_ownership_with_flagged") && !has("rapid_succession") {
        typologies.push("layering_via_related_entity".to_string());
    }
    if has("behavioral_deviation") && has("large_transaction") {
        typologies.push("account_takeover_suspected".to_string());
    }
    if typologies.is_empty() {
        typologies.push("unclassified".to_string());
    }
    typologies
}

/// Run every rule + the graph check, auto-opening a compliance case for
/// each hit that doesn't already have one open for the same
/// (rule_name, subject_ref) pair in the last 24h (avoids re-opening a
/// duplicate case every time the sweep re-runs and finds the same
/// still-unresolved pattern).
pub async fn run_detections(
    State(state): State<AppState>,
    claims: Claims,
) -> Result<Json<Vec<DetectionHit>>, AppError> {
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());
    Ok(Json(run_detections_for_tenant(&tenant_id, &state.pg).await?))
}

/// The detection sweep itself, callable without a request: the HTTP handler above and the Countercheck Engine's fraud
/// checker (countercheck/checks.rs), which runs Sentinel first and then queues its open high-severity hits.
pub(crate) async fn run_detections_for_tenant(tenant_id: &str, pg: &sqlx::PgPool) -> Result<Vec<DetectionHit>, AppError> {
    let tenant_id = tenant_id.to_string();
    let mut hits = Vec::new();

    let rule_results: Vec<(&str, &str, Vec<(String, serde_json::Value)>)> = vec![
        ("large_transaction", "high", detect_large_transactions(&tenant_id, pg).await?),
        ("rapid_succession", "high", detect_rapid_succession(&tenant_id, pg).await?),
        ("shared_ownership_with_flagged", "critical", detect_shared_ownership_with_flagged(&tenant_id, pg).await?),
        ("behavioral_deviation", "medium", detect_behavioral_deviation(&tenant_id, pg).await?),
    ];

    // Typology Engine needs, per subject, every rule name that fired for
    // them THIS run (co-occurrence across sources) — flatten first, then
    // group, rather than classifying each hit against only its own single
    // rule name in isolation.
    let mut rules_by_subject: std::collections::HashMap<String, Vec<&str>> = std::collections::HashMap::new();
    for (rule_name, _severity, results) in &rule_results {
        for (subject_ref, _details) in results {
            rules_by_subject.entry(subject_ref.clone()).or_default().push(rule_name);
        }
    }

    for (rule_name, severity, results) in rule_results {
        for (subject_ref, details) in results {
            let recent = sqlx::query_scalar!(
                r#"SELECT EXISTS(SELECT 1 FROM sentinel_detections
                     WHERE tenant_id = $1 AND rule_name = $2 AND subject_ref = $3
                       AND detected_at > NOW() - INTERVAL '24 hours')"#,
                tenant_id, rule_name, subject_ref,
            ).fetch_one(pg).await.map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

            if recent.unwrap_or(false) {
                continue;
            }

            let case_id = create_case_internal(pg, &tenant_id, &subject_ref, "aml", Some(rule_name))
                .await
                .ok(); // best-effort — a case-creation failure shouldn't hide the detection itself

            // Risk Engine + Typology Engine, computed once per hit and
            // folded into the stored `details` so an investigator sees
            // them without a separate lookup.
            let risk_score = compute_risk_score(&tenant_id, &subject_ref, pg).await;
            let empty_rules: Vec<&str> = Vec::new();
            let fired_rules = rules_by_subject.get(&subject_ref).unwrap_or(&empty_rules);
            let typologies = classify_typology(fired_rules);

            let mut enriched_details = details.clone();
            if let serde_json::Value::Object(ref mut map) = enriched_details {
                map.insert("risk_score".to_string(), serde_json::json!(risk_score));
                map.insert("typologies".to_string(), serde_json::json!(typologies));
            }

            let detection_id = Uuid::new_v4();
            sqlx::query!(
                r#"INSERT INTO sentinel_detections (detection_id, tenant_id, rule_name, subject_ref, severity, details, case_id)
                   VALUES ($1, $2, $3, $4, $5, $6, $7)"#,
                detection_id, tenant_id, rule_name, subject_ref, severity, enriched_details, case_id,
            ).execute(pg).await.map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

            hits.push(DetectionHit {
                detection_id, rule_name: rule_name.to_string(), subject_ref, severity: severity.to_string(),
                case_id, risk_score, typologies,
            });
        }
    }

    Ok(hits)
}
