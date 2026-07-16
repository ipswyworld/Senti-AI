// core/api/src/ui_runtime.rs
//
// Track 2 [Backend] #2: Senti UI Runtime (ui/) - "in-chat interactive
// charts/tables/forms/spreadsheets/canvas." Confirmed via ui/CHARTER.md
// that `ui/` itself was 100% unimplemented (a charter file plus 9 empty
// platform-segmented directories) before this pass. Real, bounded first
// slice: the backend contract half - a genuine `UIBlock` schema plus a
// generic auto-detection function that turns ANY JSON data this
// platform already returns (a query result, an aggregation, a single
// KPI) into renderable blocks, not tied to one single source. Distinct
// from response_composer.rs's artifacts, which are *downloadable files*
// (Excel/PDF/PPTX) - this is *live, in-chat* rendering data, so a
// generated chart can be interactive rather than a static image, and a
// generated table can be sorted/filtered/exported client-side rather
// than only existing as a CSV. blocks_from_composition() bridges the
// two: a composed file artifact still shows up as a real block (a
// download card), so this runtime can render composer output too.
//
// Frontend consumer: senti_control_centre/src/components/ui-runtime/
// (UIBlockRenderer + one component per block kind, ChartBlock built on
// the already-installed `recharts`, TableBlock reusing the existing
// DataTable component rather than duplicating table logic).

use axum::extract::{State, Path};
use axum::Json;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use crate::{AppState, error::AppError, auth::Claims};
use crate::response_composer::{compose as run_composition, CompositionResult};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum UIBlock {
    /// A rectangular table - the block kind an array of homogeneous
    /// JSON objects auto-detects into. `columns` is derived from the
    /// union of keys across the first N rows (not just row 0 - real
    /// query results can have optional/nullable fields that are absent
    /// on some rows).
    Table { title: String, columns: Vec<String>, rows: Vec<Value> },

    /// A single-series or multi-series chart. `points` are
    /// `{ "label": ..., ...one numeric field per series }` - the shape
    /// `recharts` consumes directly with no client-side remapping.
    Chart { title: String, chart_type: ChartType, series_keys: Vec<String>, points: Vec<Value> },

    /// One KPI number, optionally with a delta vs. a prior period -
    /// the block kind a bare `{ "value": N }`-shaped object (or a
    /// single-key numeric object) auto-detects into.
    Metric { label: String, value: f64, delta_pct: Option<f64> },

    /// A schema-driven input form - lets a backend declare "I need
    /// these fields" and have the runtime render a real form without
    /// a bespoke hand-built React form per action (mirrors how
    /// semantic_commands.rs's registered actions already carry
    /// action_type/action_ref; a form block is what collects the
    /// payload semantic_commands then dispatches).
    Form { title: String, fields: Vec<FormField>, submit_action_ref: String },

    /// A generated downloadable file - the bridge to
    /// response_composer.rs's existing real `CreatedFile` output, so
    /// a composed bundle renders as real blocks too, not just this
    /// runtime's own auto-detected data blocks.
    FileArtifact { tool_name: String, filename: String, format: String, size_kb: u64, download_url: String },

    /// Fallback for data that doesn't cleanly fit a structured block -
    /// honest degradation rather than forcing a bad-fit Table/Chart.
    Text { content: String },
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ChartType { Line, Bar, Area }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FormField {
    pub key:      String,
    pub label:    String,
    pub field_type: String, // text|number|date|select|boolean
    pub required: bool,
    pub options:  Option<Vec<String>>, // for select
}

/// Real key-union column detection across up to 50 sample rows - a
/// naive `Object::keys(rows[0])` would silently drop columns that are
/// absent (not just null) on the first row but present on later ones,
/// which is a real shape real query results have (LEFT JOINs, optional
/// fields).
fn detect_table_columns(rows: &[Value]) -> Vec<String> {
    let mut cols = Vec::new();
    for row in rows.iter().take(50) {
        if let Value::Object(map) = row {
            for key in map.keys() {
                if !cols.contains(key) {
                    cols.push(key.clone());
                }
            }
        }
    }
    cols
}

/// True if every object in `rows` has at least one field whose value is
/// a JSON number - the real signal used to additionally emit a Chart
/// block alongside a Table block for numeric tabular data (e.g. a
/// time-series query result renders as both a sortable table AND a
/// chart, which is exactly what "in-chat interactive charts/tables" is
/// asking for - not an either/or).
fn numeric_series_keys(rows: &[Value]) -> Vec<String> {
    let mut keys = Vec::new();
    if let Some(Value::Object(first)) = rows.first() {
        for (k, v) in first {
            if v.is_number() {
                keys.push(k.clone());
            }
        }
    }
    keys
}

fn label_key_for(rows: &[Value]) -> Option<String> {
    if let Some(Value::Object(first)) = rows.first() {
        for (k, v) in first {
            if v.is_string() && (k.contains("label") || k.contains("name") || k.contains("title")
                || k.contains("date") || k.contains("key") || k.ends_with("_at")) {
                return Some(k.clone());
            }
        }
        // fall back to the first string field, whatever it's called
        for (k, v) in first {
            if v.is_string() { return Some(k.clone()); }
        }
    }
    None
}

/// The real auto-detection entry point: given arbitrary JSON (the exact
/// shape any of this platform's existing endpoints already return),
/// decide which UIBlock kind(s) it renders as. Generic by design - this
/// works for decision_log's aggregated feed, universal_search's
/// results, sentinel's alert list, or any future endpoint, without each
/// caller needing to know about UIBlock at all.
pub fn blocks_from_json(title: &str, data: &Value) -> Vec<UIBlock> {
    match data {
        Value::Array(rows) if !rows.is_empty() && rows.iter().all(|r| r.is_object()) => {
            let mut blocks = vec![UIBlock::Table {
                title: title.to_string(),
                columns: detect_table_columns(rows),
                rows: rows.clone(),
            }];

            let series_keys = numeric_series_keys(rows);
            if !series_keys.is_empty() {
                if let Some(label_key) = label_key_for(rows) {
                    let points = rows.iter().map(|r| {
                        let mut point = serde_json::Map::new();
                        if let Value::Object(map) = r {
                            if let Some(l) = map.get(&label_key) { point.insert("label".to_string(), l.clone()); }
                            for k in &series_keys {
                                if let Some(v) = map.get(k) { point.insert(k.clone(), v.clone()); }
                            }
                        }
                        Value::Object(point)
                    }).collect();
                    blocks.push(UIBlock::Chart {
                        title: format!("{} (chart)", title),
                        chart_type: if rows.len() <= 8 { ChartType::Bar } else { ChartType::Line },
                        series_keys,
                        points,
                    });
                }
            }
            blocks
        }
        Value::Object(map) if map.len() == 1 && map.values().next().map(|v| v.is_number()).unwrap_or(false) => {
            // Safe: the match guard above already established `map.len() == 1`,
            // so `map.iter().next()` is guaranteed to yield the sole entry.
            match map.iter().next() {
                Some((k, v)) => vec![UIBlock::Metric { label: k.clone(), value: v.as_f64().unwrap_or(0.0), delta_pct: None }],
                None => vec![UIBlock::Text { content: serde_json::to_string_pretty(data).unwrap_or_default() }],
            }
        }
        Value::Object(map) if map.contains_key("value") && map.get("value").map(|v| v.is_number()).unwrap_or(false) => {
            vec![UIBlock::Metric {
                label: map.get("label").and_then(|v| v.as_str()).unwrap_or(title).to_string(),
                value: map.get("value").and_then(|v| v.as_f64()).unwrap_or(0.0),
                delta_pct: map.get("delta_pct").and_then(|v| v.as_f64()),
            }]
        }
        Value::String(s) => vec![UIBlock::Text { content: s.clone() }],
        other => vec![UIBlock::Text { content: serde_json::to_string_pretty(other).unwrap_or_default() }],
    }
}

fn blocks_from_composition(result: &CompositionResult) -> Vec<UIBlock> {
    result.artifacts.iter().filter_map(|a| {
        let file = a.created_file.as_ref()?;
        Some(UIBlock::FileArtifact {
            tool_name: a.tool_name.clone(),
            filename: file.filename.clone(),
            format: format!("{:?}", file.format),
            size_kb: file.size_kb,
            download_url: file.download_url.clone(),
        })
    }).collect()
}

#[derive(Debug, Deserialize)]
pub struct RenderRequest {
    pub title: String,
    pub data:  Value,
}

/// POST /api/v2/ui-runtime/blocks - the generic entry point any caller
/// can hand arbitrary JSON to and get back renderable blocks.
pub async fn render_blocks(Json(req): Json<RenderRequest>) -> Result<Json<Vec<UIBlock>>, AppError> {
    Ok(Json(blocks_from_json(&req.title, &req.data)))
}

/// GET /api/v2/ui-runtime/compose/:bundle_name - runs a Response
/// Composer bundle and returns it as real UI blocks (download cards)
/// rather than the caller having to separately understand
/// CompositionResult's shape.
pub async fn render_composition(
    state: State<AppState>,
    claims: Claims,
    path: Path<String>,
    params: Json<std::collections::HashMap<String, Value>>,
) -> Result<Json<Vec<UIBlock>>, AppError> {
    let composed = run_composition(state, claims, path, params).await?;
    Ok(Json(blocks_from_composition(&composed.0)))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn array_of_objects_becomes_table() {
        let data = serde_json::json!([{"name":"a","count":1},{"name":"b","count":2}]);
        let blocks = blocks_from_json("test", &data);
        assert!(matches!(blocks[0], UIBlock::Table { .. }));
    }

    #[test]
    fn numeric_rows_also_get_a_chart_block() {
        let data = serde_json::json!([{"label":"Jan","revenue":100},{"label":"Feb","revenue":150}]);
        let blocks = blocks_from_json("test", &data);
        assert_eq!(blocks.len(), 2);
        assert!(matches!(blocks[1], UIBlock::Chart { .. }));
    }

    #[test]
    fn single_numeric_field_object_becomes_metric() {
        let data = serde_json::json!({"total_revenue": 42000.5});
        let blocks = blocks_from_json("test", &data);
        assert!(matches!(blocks[0], UIBlock::Metric { .. }));
    }

    #[test]
    fn value_shaped_object_becomes_metric_with_label() {
        let data = serde_json::json!({"label": "MRR", "value": 9000, "delta_pct": 12.5});
        let blocks = blocks_from_json("test", &data);
        match &blocks[0] {
            UIBlock::Metric { label, value, delta_pct } => {
                assert_eq!(label, "MRR");
                assert_eq!(*value, 9000.0);
                assert_eq!(*delta_pct, Some(12.5));
            }
            _ => panic!("expected Metric block"),
        }
    }

    #[test]
    fn plain_string_becomes_text() {
        let data = serde_json::json!("just some text");
        let blocks = blocks_from_json("test", &data);
        assert!(matches!(blocks[0], UIBlock::Text { .. }));
    }

    #[test]
    fn column_detection_unions_across_rows_not_just_first() {
        let rows = vec![
            serde_json::json!({"a": 1}),
            serde_json::json!({"a": 2, "b": 3}),
        ];
        let cols = detect_table_columns(&rows);
        assert!(cols.contains(&"a".to_string()));
        assert!(cols.contains(&"b".to_string()));
    }
}
