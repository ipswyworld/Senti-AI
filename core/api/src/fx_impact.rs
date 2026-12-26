// core/api/src/fx_impact.rs
//
// O-4: what an exchange-rate move does to this workspace, in shillings.
//   GET /api/v2/business/fx-impact?currency=USD&new_rate=135.5[&old_rate=129]
//
// Follows the workspace's own world model: the fx_rate entity, everything marked `exposed_to` it, and for a business
// marked as exposed, what it owns and owes in that currency. Same rules as reasoning_engine/fx_impact.py: exact
// decimals, and anything that cannot be priced is listed with the reason, never guessed.

use axum::extract::{Query, State};
use axum::Json;
use rust_decimal::{Decimal, RoundingStrategy};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::Row;
use std::str::FromStr;

use crate::api::handlers::workspace_config::require_tenant;
use crate::auth::extractor::AuthUser;
use crate::error::AppError;
use crate::AppState;

#[derive(Debug, Deserialize)]
pub struct FxQuery {
    pub currency: String,
    pub new_rate: String,
    pub old_rate: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct Exposure {
    pub name: String,
    pub entity_type: String,
    pub side: &'static str,
    pub amount: String,
    pub impact_kes: String,
    pub via: String,
}

#[derive(Debug, Serialize)]
pub struct Skipped {
    pub name: String,
    pub reason: String,
}

#[derive(Debug, Serialize)]
pub struct FxImpact {
    pub currency: String,
    pub old_rate: String,
    pub new_rate: String,
    pub pct_move: String,
    pub net_impact_kes: String,
    pub exposures: Vec<Exposure>,
    pub skipped: Vec<Skipped>,
}

fn two_dp(d: Decimal) -> Decimal {
    let mut r = d.round_dp_with_strategy(2, RoundingStrategy::MidpointAwayFromZero);
    r.rescale(2);
    // A loan with no movement must read 0.00, not -0.00.
    if r.is_zero() { Decimal::new(0, 2) } else { r }
}

fn number(v: &str) -> Option<Decimal> {
    Decimal::from_str(v.replace(',', "").trim()).ok()
}

fn json_number(v: Option<&Value>) -> Option<Decimal> {
    match v? {
        Value::String(s) => number(s),
        Value::Number(n) => number(&n.to_string()),
        _ => None,
    }
}

fn side(entity_type: &str) -> Option<&'static str> {
    match entity_type {
        "liability" | "loan" | "tax_obligation" => Some("liability"),
        "asset" | "inventory_item" | "account" => Some("asset"),
        _ => None,
    }
}

/// The amount held and its side, or why this entity cannot be priced in `currency`.
fn price(entity_type: &str, props: &Value, currency: &str) -> Result<(Decimal, &'static str), String> {
    let side = side(entity_type).ok_or_else(|| format!("a {} is neither an asset nor a liability", entity_type.replace('_', " ")))?;
    let amount = json_number(props.get("amount").or_else(|| props.get("value"))).ok_or("no amount recorded")?;
    match props.get("currency").and_then(Value::as_str).map(str::trim).filter(|c| !c.is_empty()) {
        None => Err("no currency recorded".into()),
        Some(c) if !c.eq_ignore_ascii_case(currency) => Err(format!("it is in {}, not {currency}", c.to_uppercase())),
        Some(_) => Ok((amount, side)),
    }
}

/// Assets gain when the foreign currency strengthens; what is owed in it costs more.
fn impact(amount: Decimal, old: Decimal, new: Decimal, side: &str) -> Option<Decimal> {
    let delta = amount.checked_mul(new - old)?;
    Some(two_dp(if side == "asset" { delta } else { -delta }))
}

pub async fn fx_impact(State(state): State<AppState>, auth: AuthUser, Query(q): Query<FxQuery>) -> Result<Json<FxImpact>, AppError> {
    let tenant = require_tenant(&auth)?.to_string();
    let db = |e: sqlx::Error| AppError::Internal(e.to_string());
    let currency = q.currency.trim().to_uppercase();
    if currency.len() != 3 || !currency.chars().all(|c| c.is_ascii_uppercase()) || currency == "KES" {
        return Err(AppError::Validation("Give a foreign currency code such as USD.".into()));
    }
    // An upper bound keeps the arithmetic below inside what Decimal can hold.
    let rate = |v: &str| number(v).filter(|r| *r > Decimal::ZERO && *r < Decimal::from(1_000_000));
    let new = rate(&q.new_rate).ok_or_else(|| AppError::Validation("The new rate must be a positive number.".into()))?;

    let fx = sqlx::query(
        "SELECT entity_id, properties FROM kg_entities WHERE tenant_id = $1 AND entity_type = 'fx_rate'
            AND properties->>'base_currency' = $2 AND properties->>'quote_currency' = 'KES'
          ORDER BY updated_at DESC LIMIT 1",
    )
    .bind(&tenant)
    .bind(&currency)
    .fetch_optional(&state.pg)
    .await
    .map_err(db)?
    .ok_or_else(|| AppError::NotFound(format!("No {currency}/KES rate is recorded for this workspace, so nothing can be exposed to it.")))?;
    let fx_id: uuid::Uuid = fx.try_get("entity_id").map_err(db)?;
    let fx_props: Value = fx.try_get("properties").map_err(db)?;
    let old = match q.old_rate.as_deref() {
        Some(v) => rate(v),
        None => json_number(fx_props.get("rate")).filter(|r| *r > Decimal::ZERO && *r < Decimal::from(1_000_000)),
    }
    .ok_or_else(|| AppError::Validation("The old rate is missing or not a positive number.".into()))?;

    let rows = sqlx::query(
        "WITH direct AS (
             SELECT e.entity_id, e.entity_type, e.name, e.properties FROM kg_relationships r
               JOIN kg_entities e ON e.entity_id = r.from_entity_id AND e.tenant_id = r.tenant_id
              WHERE r.tenant_id = $1 AND r.relationship_type = 'exposed_to' AND r.to_entity_id = $2)
         SELECT DISTINCT ON (entity_id) entity_id, entity_type, name, properties, via FROM (
             SELECT entity_id, entity_type, name, properties, 'directly exposed' AS via, 0 AS ord FROM direct WHERE entity_type <> 'business'
             UNION ALL
             SELECT a.entity_id, a.entity_type, a.name, a.properties, 'owned by ' || d.name, 1 FROM direct d
               JOIN kg_relationships r ON r.tenant_id = $1 AND r.from_entity_id = d.entity_id AND r.relationship_type = 'owns'
               JOIN kg_entities a ON a.entity_id = r.to_entity_id AND a.tenant_id = $1
              WHERE d.entity_type = 'business'
             UNION ALL
             SELECT l.entity_id, l.entity_type, l.name, l.properties, 'owed by ' || d.name, 2 FROM direct d
               JOIN kg_relationships r ON r.tenant_id = $1 AND r.to_entity_id = d.entity_id AND r.relationship_type = 'liability_of'
               JOIN kg_entities l ON l.entity_id = r.from_entity_id AND l.tenant_id = $1
              WHERE d.entity_type = 'business') x
         ORDER BY entity_id, ord",
    )
    .bind(&tenant)
    .bind(fx_id)
    .fetch_all(&state.pg)
    .await
    .map_err(db)?;

    let mut net = Decimal::ZERO;
    let mut priced: Vec<(Decimal, Exposure)> = Vec::new();
    let mut skipped = Vec::new();
    for r in &rows {
        let name: String = r.try_get("name").map_err(db)?;
        let entity_type: String = r.try_get("entity_type").map_err(db)?;
        let props: Value = r.try_get("properties").map_err(db)?;
        let result = price(&entity_type, &props, &currency)
            .and_then(|(a, s)| impact(a, old, new, s).map(|i| (a, s, i)).ok_or_else(|| "the amount is too large to price".to_string()));
        match result {
            Ok((amount, side, kes)) => {
                net += kes;
                let via: String = r.try_get("via").map_err(db)?;
                priced.push((kes, Exposure { name, entity_type, side, amount: two_dp(amount).to_string(), impact_kes: kes.to_string(), via }));
            }
            Err(reason) => skipped.push(Skipped { name, reason }),
        }
    }
    priced.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(Json(FxImpact {
        currency,
        old_rate: old.to_string(),
        new_rate: new.to_string(),
        pct_move: two_dp((new - old) / old * Decimal::from(100)).to_string(),
        net_impact_kes: two_dp(net).to_string(),
        exposures: priced.into_iter().map(|(_, e)| e).collect(),
        skipped,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn d(s: &str) -> Decimal {
        number(s).unwrap_or_default()
    }

    #[test]
    fn an_asset_gains_and_a_loan_costs_more() {
        assert_eq!(impact(d("10,000"), d("129"), d("135.5"), "asset"), Some(d("65000.00")));
        assert_eq!(impact(d("10000"), d("129"), d("135.5"), "liability"), Some(d("-65000.00")));
    }

    #[test]
    fn half_a_cent_rounds_away_from_zero() {
        assert_eq!(impact(d("1"), d("1"), d("1.005"), "asset"), Some(d("0.01")));
        assert_eq!(impact(d("1"), d("1"), d("1.005"), "liability"), Some(d("-0.01")));
    }

    #[test]
    fn unpriceable_entities_say_why() {
        assert!(price("loan", &json!({ "amount": 5, "currency": "usd" }), "USD").is_ok());
        assert!(price("loan", &json!({ "currency": "USD" }), "USD").is_err_and(|e| e.contains("amount")));
        assert!(price("loan", &json!({ "amount": 5 }), "USD").is_err_and(|e| e.contains("currency")));
        assert!(price("loan", &json!({ "amount": 5, "currency": "EUR" }), "USD").is_err_and(|e| e.contains("EUR")));
        assert!(price("customer", &json!({ "amount": 5, "currency": "USD" }), "USD").is_err());
    }
}
