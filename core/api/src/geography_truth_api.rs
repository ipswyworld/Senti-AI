// core/api/src/geography_truth_api.rs
//
// Track 3 Wave 3.2: thin, DB-free read surface over
// `senti_geography_truth` — mirrors how Chronos's pure crate gets a thin
// `core/api` wrapper only where a network-facing endpoint is actually
// needed. No persistence here; `senti_geography_truth` itself has no DB
// dependency, so these handlers are the entire wrapper.

use axum::extract::Path;
use axum::Json;
use crate::{auth::Claims, error::AppError};

pub async fn lookup_country(
    _claims: Claims,
    Path(iso_code): Path<String>,
) -> Result<Json<senti_geography_truth::CountryProfile>, AppError> {
    senti_geography_truth::lookup(&iso_code)
        .map(Json)
        .ok_or_else(|| AppError::NotFound(format!("No geography profile for ISO code '{}'", iso_code)))
}

pub async fn list_countries(
    _claims: Claims,
) -> Json<Vec<senti_geography_truth::CountryProfile>> {
    Json(senti_geography_truth::known_countries())
}
