// core/src/mcp_client/contract.rs
//
// O-6: the data contract of an MCP connection (migration 131), checked before anything is sent to the server.
// A connection without a contract is allowed with a warning until MCP_REQUIRE_CONTRACT=1.

use serde_json::{json, Value};
use sqlx::Row;
use uuid::Uuid;

/// Argument fields that the contract does not list, as dotted paths. Listing "customer" allows everything under it;
/// listing "customer.name" allows only that. Array positions are not part of the path.
pub fn fields_outside(arguments: &Value, allowed: &[String]) -> Vec<String> {
    fn walk(v: &Value, path: &str, allowed: &[String], out: &mut Vec<String>) {
        if !path.is_empty() && allowed.iter().any(|a| a == path) {
            return;
        }
        match v {
            Value::Object(map) if !map.is_empty() => {
                for (k, child) in map {
                    let p = if path.is_empty() { k.clone() } else { format!("{path}.{k}") };
                    walk(child, &p, allowed, out);
                }
            }
            Value::Array(items) if items.iter().any(|i| i.is_object() || i.is_array()) => {
                for i in items {
                    walk(i, path, allowed, out);
                }
            }
            // A bare value where an object was expected has no field name to check against, so it is refused.
            Value::Null if path.is_empty() => {}
            Value::Object(_) if path.is_empty() => {}
            _ => out.push(if path.is_empty() { "(value)".into() } else { path.to_string() }),
        }
    }
    let mut out = Vec::new();
    walk(arguments, "", allowed, &mut out);
    out.sort();
    out.dedup();
    out
}

/// Ok with the terms to send along (None when there is no contract), or Err with the reason not to call.
pub async fn check(connection_id: Uuid, arguments: &Value, pg: &sqlx::PgPool) -> Result<Option<Value>, String> {
    let row = sqlx::query(
        "SELECT purpose, allowed_fields, retention_days, processing_location, model_training
           FROM mcp_data_contracts WHERE connection_id = $1",
    )
    .bind(connection_id)
    .fetch_optional(pg)
    .await
    .map_err(|e| format!("could not read the data contract: {e}"))?;

    let Some(row) = row else {
        if std::env::var("MCP_REQUIRE_CONTRACT").is_ok_and(|v| v == "1" || v == "true") {
            return Err("This connection has no data contract, so nothing can be sent to it.".into());
        }
        tracing::warn!(%connection_id, "MCP call to a connection without a data contract");
        return Ok(None);
    };
    let bad = |e: sqlx::Error| format!("could not read the data contract: {e}");
    let allowed: Vec<String> = row.try_get("allowed_fields").map_err(bad)?;
    let outside = fields_outside(arguments, &allowed);
    if !outside.is_empty() {
        return Err(format!("The data contract does not allow sending: {}.", outside.join(", ")));
    }
    Ok(Some(json!({
        "purpose": row.try_get::<String, _>("purpose").map_err(bad)?,
        "retention_days": row.try_get::<i32, _>("retention_days").map_err(bad)?,
        "processing_location": row.try_get::<String, _>("processing_location").map_err(bad)?,
        "model_training": row.try_get::<String, _>("model_training").map_err(bad)?,
    })))
}

#[cfg(test)]
mod tests {
    use super::fields_outside;
    use serde_json::json;

    fn allow(f: &[&str]) -> Vec<String> {
        f.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn listed_fields_pass_and_others_are_named() {
        let args = json!({ "invoice": "A1", "customer": { "name": "Jane", "pin": "A00" } });
        assert_eq!(fields_outside(&args, &allow(&["invoice", "customer.name"])), vec!["customer.pin"]);
        assert!(fields_outside(&args, &allow(&["invoice", "customer"])).is_empty());
    }

    #[test]
    fn arrays_do_not_hide_fields() {
        let args = json!({ "rows": [{ "id": 1 }, { "id": 2, "salary": 5 }] });
        assert_eq!(fields_outside(&args, &allow(&["rows.id"])), vec!["rows.salary"]);
    }

    #[test]
    fn a_shared_prefix_is_not_permission() {
        assert_eq!(fields_outside(&json!({ "customer_pin": 1 }), &allow(&["customer"])), vec!["customer_pin"]);
    }

    #[test]
    fn empty_and_bare_values() {
        assert!(fields_outside(&json!({}), &[]).is_empty());
        assert!(fields_outside(&json!(null), &[]).is_empty());
        assert_eq!(fields_outside(&json!("secret"), &[]), vec!["(value)"]);
    }
}
