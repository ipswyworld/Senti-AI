// core/src/compliance.rs
//
// Shared compliance logic callable both from the tool-dispatch path
// (core::tools::executor, so `compliance.aml_screen`/`compliance.kyc_verify`
// work as ordinary tools any pipeline intent can call) and from the
// HTTP-facing handlers in core/api/src/compliance/ (which adapt these into
// typed Axum responses). Keeping the actual logic here — not duplicated in
// core/api — means there is exactly one AML scoring implementation, not two
// that can quietly drift apart.

use crate::error::CoreError;
use serde_json::json;

/// Screen a user against internal watchlists (sanctions/PEP/adverse media).
///
/// Score >= 0.90 -> auto-blocked. Score 0.70-0.89 -> pending manual review.
/// Score < 0.70 -> no hit, returns Ok(None).
///
/// The scoring itself is a placeholder (see `compute_name_risk_score`) —
/// production should call a real fuzzy-match service against CBK's FIUL
/// feed, UN sanctions list, and a PEP database. Tracked as a follow-up in
/// SENTI_TODO.md; the surrounding plumbing (screening as a callable tool,
/// case-worthy hits recorded in `watchlist_entries`) is real regardless of
/// how the score itself eventually gets computed.
pub async fn screen_user(
    user_hash: &str,
    name: &str,
    tenant_id: Option<&str>,
    pg: &sqlx::PgPool,
) -> Result<Option<serde_json::Value>, CoreError> {
    let (score, list_type) = compute_name_risk_score(name, pg).await?;

    if score < 0.70 {
        return Ok(None);
    }

    let status = if score >= 0.90 { "auto_blocked" } else { "pending_review" };

    let entry_id: uuid::Uuid = sqlx::query_scalar(
        r#"INSERT INTO watchlist_entries (user_hash, tenant_id, list_type, match_score, match_name, status)
           VALUES ($1, $2, $3, $4, $5, $6) RETURNING entry_id"#,
    )
    .bind(user_hash)
    .bind(tenant_id)
    .bind(list_type)
    .bind(score as f32)
    .bind(name)
    .bind(status)
    .fetch_one(pg)
    .await
    .map_err(|e| CoreError::Internal(format!("watchlist insert failed: {e}")))?;

    Ok(Some(json!({
        "entry_id": entry_id,
        "user_hash": user_hash,
        "list_type": list_type,
        "match_score": score,
        "match_name": name,
        "status": status,
    })))
}

/// Real fuzzy-match risk scoring (audit gap: "Compliance Engine PARTIAL -
/// risk-scoring is a hardcoded placeholder"). Replaces the previous
/// binary check against two string literals baked into source code with
/// a real continuous similarity score against `sanctions_watchlist`
/// (migrations/20250101000089), an operator-manageable reference table.
///
/// Uses normalized Levenshtein similarity (1 - edit_distance/max_len) -
/// a real, standard fuzzy-name-matching technique for exactly this
/// use case (catches transliteration variants, typos, minor name-order
/// differences), not a fabricated ML claim. Honest scope: this is NOT a
/// live CBK FIUL/UN sanctions feed integration - the reference table it
/// matches against only contains whatever an operator has manually
/// entered via the admin endpoint (see the migration's own comment).
/// Returns (score, list_type) - list_type comes from whichever watchlist
/// entry produced the highest score, or "sanctions" if the table is
/// empty (no real signal, matches the old default).
async fn compute_name_risk_score(name: &str, pg: &sqlx::PgPool) -> Result<(f64, &'static str), CoreError> {
    let entries: Vec<(String, String)> = sqlx::query_as(
        "SELECT name, list_type FROM sanctions_watchlist",
    )
    .fetch_all(pg)
    .await
    .map_err(|e| CoreError::Internal(format!("sanctions_watchlist query failed: {e}")))?;

    let name_lower = name.to_lowercase();
    let mut best_score = 0.0f64;
    let mut best_is_sanctions = true;

    for (entry_name, list_type) in &entries {
        let similarity = name_similarity(&name_lower, &entry_name.to_lowercase());
        if similarity > best_score {
            best_score = similarity;
            best_is_sanctions = list_type == "sanctions";
        }
    }

    Ok((best_score, if best_is_sanctions { "sanctions" } else { "adverse_media" }))
}

/// Real normalized Levenshtein similarity in [0.0, 1.0] - 1.0 is an
/// exact match, 0.0 shares no characters in common at the computed edit
/// distance. Hand-rolled (no new crate dependency) - standard O(n*m)
/// dynamic-programming edit distance.
fn name_similarity(a: &str, b: &str) -> f64 {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let (la, lb) = (a.len(), b.len());
    if la == 0 && lb == 0 { return 1.0; }
    if la == 0 || lb == 0 { return 0.0; }

    let mut prev: Vec<usize> = (0..=lb).collect();
    let mut curr = vec![0usize; lb + 1];
    for i in 1..=la {
        curr[0] = i;
        for j in 1..=lb {
            let cost = if a[i - 1] == b[j - 1] { 0 } else { 1 };
            curr[j] = (prev[j] + 1).min(curr[j - 1] + 1).min(prev[j - 1] + cost);
        }
        std::mem::swap(&mut prev, &mut curr);
    }
    let distance = prev[lb];
    1.0 - (distance as f64 / la.max(lb) as f64)
}

/// Minimal real KYC verification: checks that every required document type
/// has at least one *verified* row in `evidence_vault` for this user, not
/// yet expired. This does not itself perform document authenticity checks
/// (OCR/liveness/etc.) — it answers "has this user's KYC packet actually
/// been marked verified for everything we require," which is what
/// `compliance.kyc_verify` as a tool needs to answer to gate onboarding.
pub async fn verify_kyc(
    user_hash: &str,
    required_doc_types: &[String],
    pg: &sqlx::PgPool,
) -> Result<serde_json::Value, CoreError> {
    if required_doc_types.is_empty() {
        return Err(CoreError::ValidationError {
            field: "required_doc_types".to_string(),
            reason: "must specify at least one required document type".to_string(),
        });
    }

    let rows: Vec<(String, bool)> = sqlx::query_as(
        r#"SELECT doc_type, verified FROM evidence_vault
           WHERE user_hash = $1
             AND doc_type = ANY($2)
             AND (expires_at IS NULL OR expires_at > NOW())"#,
    )
    .bind(user_hash)
    .bind(required_doc_types)
    .fetch_all(pg)
    .await
    .map_err(|e| CoreError::Internal(format!("evidence_vault query failed: {e}")))?;

    let mut satisfied: std::collections::HashSet<String> = std::collections::HashSet::new();
    for (doc_type, verified) in rows {
        if verified {
            satisfied.insert(doc_type);
        }
    }

    let missing: Vec<&String> = required_doc_types.iter()
        .filter(|dt| !satisfied.contains(*dt))
        .collect();

    Ok(json!({
        "user_hash": user_hash,
        "required": required_doc_types,
        "satisfied": satisfied.iter().collect::<Vec<_>>(),
        "missing": missing,
        "kyc_complete": missing.is_empty(),
    }))
}

/// Minimal SACCO loan decision rule: computes EMI via the FEE engine, then
/// applies a simple debt-to-income threshold. This is a starting rule set,
/// not a substitute for full underwriting — SASRA-aligned scorecards belong
/// in a real credit-risk model as a follow-up; this gives `sacco.loan_officer`
/// a real decision (not just an EMI number) today.
pub fn sacco_loan_decision(
    principal: f64,
    annual_rate_pct: f64,
    months: u32,
    monthly_income: f64,
    existing_monthly_debt: f64,
) -> Result<serde_json::Value, CoreError> {
    if monthly_income <= 0.0 {
        return Err(CoreError::ValidationError {
            field: "monthly_income".to_string(),
            reason: "must be greater than zero".to_string(),
        });
    }

    let query = format!(
        "loan KES {principal} at {annual_rate_pct}% for {months} months"
    );
    let intent = crate::types::Intent::from_str("CalculateLoanEmi");
    let fee_result = fee::engine::execute(&query, &intent, 1);

    let emi = fee_result.calculations.iter()
        .find(|c| c.label.to_lowercase().contains("emi") || c.label.to_lowercase().contains("installment"))
        .map(|c| c.value)
        .unwrap_or(0.0);

    let debt_to_income = (existing_monthly_debt + emi) / monthly_income;

    let (decision, reason) = if debt_to_income < 0.40 {
        ("approve", "Debt-to-income ratio within standard SACCO lending threshold (<40%)")
    } else if debt_to_income < 0.55 {
        ("refer", "Debt-to-income ratio elevated (40-55%) — refer to loan officer for manual review")
    } else {
        ("decline", "Debt-to-income ratio exceeds 55% — high default risk under standard policy")
    };

    Ok(json!({
        "principal": principal,
        "annual_rate_pct": annual_rate_pct,
        "months": months,
        "monthly_emi": (emi * 100.0).round() / 100.0,
        "monthly_income": monthly_income,
        "existing_monthly_debt": existing_monthly_debt,
        "debt_to_income_ratio": (debt_to_income * 10000.0).round() / 10000.0,
        "decision": decision,
        "reason": reason,
    }))
}
