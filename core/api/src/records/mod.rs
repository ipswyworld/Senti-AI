// core/api/src/records/mod.rs
//
// Phase 12: company records (versions, check-out, approval, retention, legal hold) and the knowledge vault, which is
// the same thing in its own space. Schema: migration 130. Decisions: rules.rs.
//
//   POST   /api/v2/records                      file a document (multipart: file, title, folder, space, confidential)
//   GET    /api/v2/records                      browse and search (q searches titles and the current version's text)
//   GET    /api/v2/records/:id                  one record with its versions and history
//   PATCH  /api/v2/records/:id                  rename, refile, link, change status
//   DELETE /api/v2/records/:id                  Admin; only when archived, past retention and not on hold
//   POST   /api/v2/records/:id/versions         add a version (multipart: file, note); refused while someone else has it
//   GET    /api/v2/records/:id/versions/:v/download
//   POST   /api/v2/records/:id/checkout | /release
//   POST   /api/v2/records/:id/hold             Admin: place or lift a legal hold
//
// Routes without a minimum in workspace_roles.rs are open to every member; confidential records are then limited
// here to managers and to the person who filed them, and answer "not found" to everyone else.

pub mod rules;

use axum::extract::{Multipart, Path, Query, State};
use axum::http::{header, HeaderValue};
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Deserialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use sqlx::postgres::PgRow;
use sqlx::Row;
use uuid::Uuid;

use crate::api::handlers::workspace_config::require_tenant;
use crate::auth::extractor::AuthUser;
use crate::error::AppError;
use crate::middleware::{require_workspace_role::member_role, workspace_roles};
use crate::AppState;

// Under the 10 MB request cap in api/middleware/validation.rs, which sees every upload first.
const MAX_FILE_BYTES: usize = 9 * 1024 * 1024;
/// Request limit for the upload routes: the file plus the form around it.
pub const MAX_UPLOAD_BODY: usize = MAX_FILE_BYTES + 64 * 1024;
const MAX_TEXT_CHARS: usize = 1_000_000;
const ALLOWED_MIMES: &[&str] = &[
    "application/pdf", "text/plain", "text/csv", "text/markdown", "image/png", "image/jpeg",
    "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
    "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
];

fn db(e: sqlx::Error) -> AppError {
    AppError::Internal(e.to_string())
}

fn not_found() -> AppError {
    AppError::NotFound("Record not found".into())
}

/// The caller, their workspace and whether they may see confidential records.
struct Caller {
    tenant: String,
    user: String,
    manager: bool,
}

async fn caller(state: &AppState, auth: &AuthUser) -> Result<Caller, AppError> {
    let tenant = require_tenant(auth)?.to_string();
    let role = member_role(&state.pg_owner, &auth.user_hash, &tenant)
        .await
        .map_err(db)?
        .ok_or_else(|| AppError::Forbidden("You are not a member of this workspace.".into()))?;
    Ok(Caller { tenant, user: auth.user_hash.clone(), manager: workspace_roles::allows(&role, workspace_roles::MANAGER) })
}

const COLUMNS: &str = "r.record_id, r.space, r.title, r.folder_path, r.document_type, r.department, r.financial_year, \
     r.status, r.confidential, r.current_version, r.owner_hash, r.checked_out_by, r.checked_out_at::TEXT AS checked_out_at, \
     r.retain_until::TEXT AS retain_until, r.legal_hold, r.legal_hold_note, r.linked_type, r.linked_id, r.extracted, \
     r.approved_by, r.approved_at::TEXT AS approved_at, r.created_at::TEXT AS created_at, r.updated_at::TEXT AS updated_at";

fn record_json(r: &PgRow, me: &str) -> Result<Value, sqlx::Error> {
    let out_by: Option<String> = r.try_get("checked_out_by")?;
    Ok(json!({
        "record_id": r.try_get::<Uuid, _>("record_id")?,
        "space": r.try_get::<String, _>("space")?,
        "title": r.try_get::<String, _>("title")?,
        "folder_path": r.try_get::<String, _>("folder_path")?,
        "document_type": r.try_get::<String, _>("document_type")?,
        "department": r.try_get::<Option<String>, _>("department")?,
        "financial_year": r.try_get::<Option<i32>, _>("financial_year")?,
        "status": r.try_get::<String, _>("status")?,
        "confidential": r.try_get::<bool, _>("confidential")?,
        "current_version": r.try_get::<i32, _>("current_version")?,
        "mine": r.try_get::<String, _>("owner_hash")? == me,
        "checked_out": out_by.is_some(),
        "checked_out_by_me": out_by.as_deref() == Some(me),
        "checked_out_at": r.try_get::<Option<String>, _>("checked_out_at")?,
        "retain_until": r.try_get::<Option<String>, _>("retain_until")?,
        "legal_hold": r.try_get::<bool, _>("legal_hold")?,
        "legal_hold_note": r.try_get::<Option<String>, _>("legal_hold_note")?,
        "linked_type": r.try_get::<Option<String>, _>("linked_type")?,
        "linked_id": r.try_get::<Option<Uuid>, _>("linked_id")?,
        "extracted": r.try_get::<Value, _>("extracted")?,
        "approved_at": r.try_get::<Option<String>, _>("approved_at")?,
        "created_at": r.try_get::<String, _>("created_at")?,
        "updated_at": r.try_get::<String, _>("updated_at")?,
    }))
}

/// The record's row if this caller may see it.
async fn visible(state: &AppState, c: &Caller, id: Uuid) -> Result<PgRow, AppError> {
    sqlx::query(&format!(
        "SELECT {COLUMNS} FROM records r WHERE r.tenant_id = $1 AND r.record_id = $2 AND (NOT r.confidential OR $3 OR r.owner_hash = $4)"
    ))
    .bind(&c.tenant)
    .bind(id)
    .bind(c.manager)
    .bind(&c.user)
    .fetch_optional(&state.pg)
    .await
    .map_err(db)?
    .ok_or_else(not_found)
}

async fn log<'e>(ex: impl sqlx::PgExecutor<'e>, c: &Caller, id: Uuid, action: &str, detail: Value) -> Result<(), AppError> {
    sqlx::query("INSERT INTO record_events (record_id, tenant_id, action, detail, actor) VALUES ($1, $2, $3, $4, $5)")
        .bind(id)
        .bind(&c.tenant)
        .bind(action)
        .bind(detail)
        .bind(&c.user)
        .execute(ex)
        .await
        .map_err(db)?;
    Ok(())
}

// ── uploads ───────────────────────────────────────────────────

#[derive(Default)]
struct Upload {
    data: Vec<u8>,
    filename: String,
    mime: String,
    fields: std::collections::HashMap<String, String>,
}

impl Upload {
    fn field(&self, name: &str) -> Option<&str> {
        self.fields.get(name).map(|s| s.trim()).filter(|s| !s.is_empty())
    }
}

async fn read_upload(mut form: Multipart) -> Result<Upload, AppError> {
    let bad = |e: axum::extract::multipart::MultipartError| AppError::Validation(e.to_string());
    let mut up = Upload::default();
    while let Some(field) = form.next_field().await.map_err(bad)? {
        let name = field.name().unwrap_or_default().to_string();
        if name == "file" {
            up.filename = field.file_name().unwrap_or("record").chars().take(200).collect();
            up.mime = field.content_type().unwrap_or_default().split(';').next().unwrap_or_default().trim().to_string();
            up.data = field.bytes().await.map_err(bad)?.to_vec();
        } else {
            let value = field.text().await.map_err(bad)?;
            up.fields.insert(name, value.chars().take(2000).collect());
        }
    }
    if up.data.is_empty() {
        return Err(AppError::Validation("Choose a file to upload.".into()));
    }
    if up.data.len() > MAX_FILE_BYTES {
        return Err(AppError::Validation("Files can be up to 9 MB.".into()));
    }
    if !ALLOWED_MIMES.contains(&up.mime.as_str()) {
        return Err(AppError::Validation("Use a PDF, Word, Excel, text, CSV, PNG or JPEG file.".into()));
    }
    crate::integrations::storage::reject_malware(&up.filename, &up.data).await?;
    Ok(up)
}

struct Stored {
    key: String,
    bucket: Option<String>,
    sha256: String,
    text: Option<String>,
}

async fn store(state: &AppState, tenant: &str, record_id: Uuid, up: &Upload) -> Result<Stored, AppError> {
    let region = senti_core::data_residency::resolve_for_tenant(&state.pg, tenant).await;
    let bucket = (region.storage_bucket != "unprovisioned").then(|| region.storage_bucket.to_string());
    let key = format!("{tenant}/records/{record_id}/{}", Uuid::new_v4());
    state
        .storage
        .upload_to_bucket(&key, up.data.clone(), &up.mime, bucket.as_deref())
        .await
        .map_err(|e| AppError::Internal(format!("could not store the file: {e}")))?;
    let text = crate::api::handlers::documents::extract_text(&up.data, &up.mime)
        // The extractor answers "[...]" notes for formats it cannot read; those are not the document's text.
        .filter(|t| !t.starts_with('['))
        // Postgres text cannot hold NUL.
        .map(|t| t.chars().filter(|c| *c != '\0').take(MAX_TEXT_CHARS).collect());
    Ok(Stored { key, bucket, sha256: hex::encode(Sha256::digest(&up.data)), text })
}

async fn insert_version<'e>(
    ex: impl sqlx::PgExecutor<'e>,
    c: &Caller,
    id: Uuid,
    version: i32,
    up: &Upload,
    s: &Stored,
) -> Result<(), AppError> {
    sqlx::query(
        "INSERT INTO record_versions (record_id, version, tenant_id, filename, mime_type, size_bytes, sha256, storage_key,
                                      storage_bucket, text_content, note, uploaded_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)",
    )
    .bind(id)
    .bind(version)
    .bind(&c.tenant)
    .bind(&up.filename)
    .bind(&up.mime)
    .bind(up.data.len() as i64)
    .bind(&s.sha256)
    .bind(&s.key)
    .bind(&s.bucket)
    .bind(&s.text)
    .bind(up.field("note"))
    .bind(&c.user)
    .execute(ex)
    .await
    .map_err(db)?;
    Ok(())
}

/// The one record in the books with this reference. None when there is no match or more than one.
async fn find_link(state: &AppState, tenant: &str, f: &rules::Filing) -> Result<Option<(&'static str, Uuid)>, AppError> {
    let Some(reference) = f.reference.as_deref() else { return Ok(None) };
    let rows = sqlx::query(
        "SELECT 'sales_invoice' AS kind, invoice_id AS id FROM sales_invoices WHERE tenant_id = $1 AND UPPER(invoice_number) = UPPER($2)
         UNION ALL
         SELECT 'supplier_invoice', invoice_id FROM supplier_invoices WHERE tenant_id = $1 AND UPPER(invoice_number) = UPPER($2)
         UNION ALL
         SELECT 'purchase_order', po_id FROM purchase_orders WHERE tenant_id = $1 AND UPPER(po_number) = UPPER($2)
         LIMIT 2",
    )
    .bind(tenant)
    .bind(reference)
    .fetch_all(&state.pg)
    .await
    .map_err(db)?;
    let [row] = rows.as_slice() else { return Ok(None) };
    let kind: String = row.try_get("kind").map_err(db)?;
    let id: Uuid = row.try_get("id").map_err(db)?;
    Ok(["sales_invoice", "supplier_invoice", "purchase_order"].into_iter().find(|k| *k == kind).map(|k| (k, id)))
}

pub async fn create_record(State(state): State<AppState>, auth: AuthUser, form: Multipart) -> Result<Json<Value>, AppError> {
    let c = caller(&state, &auth).await?;
    let up = read_upload(form).await?;
    let space = match up.field("space").unwrap_or("operational") {
        s @ ("operational" | "knowledge") => s.to_string(),
        _ => return Err(AppError::Validation("space must be operational or knowledge.".into())),
    };
    if space == "knowledge" && !c.manager {
        return Err(AppError::Forbidden("Only a manager or higher can add to the knowledge vault.".into()));
    }
    let asked_folder = match up.field("folder") {
        Some(f) => Some(rules::folder(f).ok_or_else(|| AppError::Validation("That folder name cannot be used.".into()))?),
        None => None,
    };

    let id = Uuid::new_v4();
    let stored = store(&state, &c.tenant, id, &up).await?;
    let filing = rules::file_text(stored.text.as_deref().unwrap_or_default());
    let link = find_link(&state, &c.tenant, &filing).await?;
    let year: Option<i32> = filing.date.as_deref().and_then(|d| d.get(..4)).and_then(|y| y.parse().ok());
    let folder = asked_folder.unwrap_or_else(|| match (filing.document_type.as_str(), year) {
        ("other", _) => "/".into(),
        (kind, Some(y)) => format!("/{kind}/{y}"),
        (kind, None) => format!("/{kind}"),
    });
    let title: String = up.field("title").unwrap_or(&up.filename).chars().take(200).collect();

    let mut tx = state.pg.begin().await.map_err(db)?;
    sqlx::query(
        "INSERT INTO records (record_id, tenant_id, space, title, folder_path, document_type, department, financial_year,
                              confidential, owner_hash, linked_type, linked_id, extracted)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13)",
    )
    .bind(id)
    .bind(&c.tenant)
    .bind(&space)
    .bind(&title)
    .bind(&folder)
    .bind(&filing.document_type)
    .bind(up.field("department"))
    .bind(year)
    // Payroll holds people's pay, so it starts confidential even when nobody ticked the box.
    .bind(up.field("confidential") == Some("true") || filing.document_type == "payroll")
    .bind(&c.user)
    .bind(link.map(|l| l.0))
    .bind(link.map(|l| l.1))
    .bind(json!(filing))
    .execute(&mut *tx)
    .await
    .map_err(db)?;
    insert_version(&mut *tx, &c, id, 1, &up, &stored).await?;
    log(&mut *tx, &c, id, "filed", json!({ "filename": up.filename, "folder": folder })).await?;
    tx.commit().await.map_err(db)?;

    let row = visible(&state, &c, id).await?;
    Ok(Json(record_json(&row, &c.user).map_err(db)?))
}

pub async fn add_version(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    form: Multipart,
) -> Result<Json<Value>, AppError> {
    let c = caller(&state, &auth).await?;
    visible(&state, &c, id).await?;
    let up = read_upload(form).await?;
    let stored = store(&state, &c.tenant, id, &up).await?;

    let mut tx = state.pg.begin().await.map_err(db)?;
    // The row lock is what makes two simultaneous uploads get different version numbers.
    let row = sqlx::query("SELECT status, checked_out_by, current_version FROM records WHERE tenant_id = $1 AND record_id = $2 FOR UPDATE")
        .bind(&c.tenant)
        .bind(id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(db)?
        .ok_or_else(not_found)?;
    let holder: Option<String> = row.try_get("checked_out_by").map_err(db)?;
    if holder.is_some_and(|h| h != c.user) {
        return Err(AppError::Conflict("Someone else has this record checked out.".into()));
    }
    let status: String = row.try_get("status").map_err(db)?;
    if status == "archived" {
        return Err(AppError::Conflict("Restore this record from the archive before adding a version.".into()));
    }
    let version: i32 = row.try_get::<i32, _>("current_version").map_err(db)? + 1;
    insert_version(&mut *tx, &c, id, version, &up, &stored).await?;
    // An approval was for the previous contents, so new contents go back to draft.
    sqlx::query(
        "UPDATE records SET current_version = $3, status = 'draft', approved_by = NULL, approved_at = NULL,
                checked_out_by = NULL, checked_out_at = NULL, updated_at = NOW()
          WHERE tenant_id = $1 AND record_id = $2",
    )
    .bind(&c.tenant)
    .bind(id)
    .bind(version)
    .execute(&mut *tx)
    .await
    .map_err(db)?;
    log(&mut *tx, &c, id, "version_added", json!({ "version": version, "was": status })).await?;
    tx.commit().await.map_err(db)?;

    let row = visible(&state, &c, id).await?;
    Ok(Json(record_json(&row, &c.user).map_err(db)?))
}

// ── reading ───────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct ListQuery {
    pub space: Option<String>,
    pub folder: Option<String>,
    pub document_type: Option<String>,
    pub status: Option<String>,
    pub q: Option<String>,
    pub limit: Option<i64>,
}

pub async fn list_records(State(state): State<AppState>, auth: AuthUser, Query(q): Query<ListQuery>) -> Result<Json<Value>, AppError> {
    let c = caller(&state, &auth).await?;
    let folder = match q.folder.as_deref() {
        Some(f) => Some(rules::folder(f).ok_or_else(|| AppError::Validation("Unknown folder.".into()))?),
        None => None,
    };
    let space = q.space.as_deref().unwrap_or("operational");
    let search = q.q.as_deref().map(str::trim).filter(|s| !s.is_empty());
    // starts_with, not LIKE: a folder name may contain % or _.
    let rows = sqlx::query(&format!(
        "SELECT {COLUMNS} FROM records r
           JOIN record_versions v ON v.record_id = r.record_id AND v.version = r.current_version
          WHERE r.tenant_id = $1 AND r.space = $2 AND (NOT r.confidential OR $3 OR r.owner_hash = $4)
            AND ($5::TEXT IS NULL OR $5 = '/' OR r.folder_path = $5 OR starts_with(r.folder_path, $5 || '/'))
            AND ($6::TEXT IS NULL OR r.document_type = $6)
            AND (($7::TEXT IS NULL AND r.status <> 'archived') OR r.status = $7)
            AND ($8::TEXT IS NULL OR position(LOWER($8) IN LOWER(r.title)) > 0
                 OR to_tsvector('simple', left(COALESCE(v.text_content, ''), 200000)) @@ websearch_to_tsquery('simple', $8))
          ORDER BY r.updated_at DESC LIMIT $9"
    ))
    .bind(&c.tenant)
    .bind(space)
    .bind(c.manager)
    .bind(&c.user)
    .bind(&folder)
    .bind(q.document_type.as_deref())
    .bind(q.status.as_deref())
    .bind(search)
    .bind(q.limit.unwrap_or(100).clamp(1, 500))
    .fetch_all(&state.pg)
    .await
    .map_err(db)?;
    let records = rows.iter().map(|r| record_json(r, &c.user)).collect::<Result<Vec<_>, _>>().map_err(db)?;

    let folders: Vec<String> = sqlx::query_scalar(
        "SELECT DISTINCT folder_path FROM records r WHERE tenant_id = $1 AND space = $2 AND status <> 'archived'
            AND (NOT confidential OR $3 OR owner_hash = $4) ORDER BY folder_path LIMIT 500",
    )
    .bind(&c.tenant)
    .bind(space)
    .bind(c.manager)
    .bind(&c.user)
    .fetch_all(&state.pg)
    .await
    .map_err(db)?;
    Ok(Json(json!({ "records": records, "folders": folders })))
}

pub async fn get_record(State(state): State<AppState>, auth: AuthUser, Path(id): Path<Uuid>) -> Result<Json<Value>, AppError> {
    let c = caller(&state, &auth).await?;
    let mut out = record_json(&visible(&state, &c, id).await?, &c.user).map_err(db)?;
    let versions = sqlx::query(
        "SELECT version, filename, mime_type, size_bytes, sha256, note, created_at::TEXT AS created_at
           FROM record_versions WHERE tenant_id = $1 AND record_id = $2 ORDER BY version DESC",
    )
    .bind(&c.tenant)
    .bind(id)
    .fetch_all(&state.pg)
    .await
    .map_err(db)?;
    let events = sqlx::query(
        "SELECT action, detail, occurred_at::TEXT AS at FROM record_events
          WHERE tenant_id = $1 AND record_id = $2 ORDER BY record_events.occurred_at DESC LIMIT 100",
    )
    .bind(&c.tenant)
    .bind(id)
    .fetch_all(&state.pg)
    .await
    .map_err(db)?;
    out["versions"] = versions
        .iter()
        .map(|r| {
            Ok(json!({ "version": r.try_get::<i32, _>("version")?, "filename": r.try_get::<String, _>("filename")?,
                       "mime_type": r.try_get::<String, _>("mime_type")?, "size_bytes": r.try_get::<i64, _>("size_bytes")?,
                       "sha256": r.try_get::<String, _>("sha256")?, "note": r.try_get::<Option<String>, _>("note")?,
                       "created_at": r.try_get::<String, _>("created_at")? }))
        })
        .collect::<Result<Vec<_>, sqlx::Error>>()
        .map_err(db)?
        .into();
    out["history"] = events
        .iter()
        .map(|r| {
            Ok(json!({ "action": r.try_get::<String, _>("action")?, "detail": r.try_get::<Value, _>("detail")?,
                       "at": r.try_get::<String, _>("at")? }))
        })
        .collect::<Result<Vec<_>, sqlx::Error>>()
        .map_err(db)?
        .into();
    Ok(Json(out))
}

pub async fn download_version(
    State(state): State<AppState>,
    auth: AuthUser,
    Path((id, version)): Path<(Uuid, i32)>,
) -> Result<Response, AppError> {
    let c = caller(&state, &auth).await?;
    visible(&state, &c, id).await?;
    let row = sqlx::query(
        "SELECT filename, mime_type, sha256, storage_key, storage_bucket FROM record_versions
          WHERE tenant_id = $1 AND record_id = $2 AND version = $3",
    )
    .bind(&c.tenant)
    .bind(id)
    .bind(version)
    .fetch_optional(&state.pg)
    .await
    .map_err(db)?
    .ok_or_else(not_found)?;
    let get = |col: &str| row.try_get::<String, _>(col).map_err(db);
    let bucket: Option<String> = row.try_get("storage_bucket").map_err(db)?;
    let data = state
        .storage
        .download(&get("storage_key")?, bucket.as_deref())
        .await
        .map_err(|e| AppError::Internal(format!("could not read the stored file: {e}")))?;
    if hex::encode(Sha256::digest(&data)) != get("sha256")? {
        tracing::error!(record_id = %id, version, "records: stored file does not match its recorded hash");
        return Err(AppError::Internal("The stored file no longer matches what was filed.".into()));
    }
    log(&state.pg, &c, id, "downloaded", json!({ "version": version })).await?;

    let disposition = format!("attachment; filename=\"{}\"", rules::header_filename(&get("filename")?));
    let value = |s: &str| HeaderValue::from_str(s).map_err(|e| AppError::Internal(e.to_string()));
    Ok((
        [
            (header::CONTENT_TYPE, value(&get("mime_type")?)?),
            (header::CONTENT_DISPOSITION, value(&disposition)?),
            (header::CACHE_CONTROL, HeaderValue::from_static("private, no-store")),
        ],
        data,
    )
        .into_response())
}

// ── changing ──────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct UpdateRecord {
    pub title: Option<String>,
    pub folder: Option<String>,
    pub document_type: Option<String>,
    pub department: Option<String>,
    pub financial_year: Option<i32>,
    pub confidential: Option<bool>,
    pub retain_until: Option<chrono::NaiveDate>,
    pub status: Option<String>,
}

pub async fn update_record(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateRecord>,
) -> Result<Json<Value>, AppError> {
    let c = caller(&state, &auth).await?;
    let row = visible(&state, &c, id).await?;
    let mine = row.try_get::<String, _>("owner_hash").map_err(db)? == c.user;
    if !c.manager && !mine {
        return Err(AppError::Forbidden("Only the person who filed this record or a manager can change it.".into()));
    }
    if (req.retain_until.is_some() || req.confidential == Some(false)) && !c.manager {
        return Err(AppError::Forbidden("Only a manager can change retention or make a record visible to everyone.".into()));
    }
    let folder = match req.folder.as_deref() {
        Some(f) => Some(rules::folder(f).ok_or_else(|| AppError::Validation("That folder name cannot be used.".into()))?),
        None => None,
    };
    if let Some(t) = req.document_type.as_deref() {
        if !rules::DOCUMENT_TYPES.contains(&t) {
            return Err(AppError::Validation(format!("Unknown document type '{t}'.")));
        }
    }
    let title = req.title.as_deref().map(str::trim);
    if title.is_some_and(|t| t.is_empty() || t.chars().count() > 200) {
        return Err(AppError::Validation("A title is needed, up to 200 characters.".into()));
    }

    let from: String = row.try_get("status").map_err(db)?;
    let to = req.status.as_deref().filter(|s| *s != from);
    if let Some(to) = to {
        if !rules::can_move(&from, to) {
            return Err(AppError::Conflict(format!("A record cannot go from {from} to {to}.")));
        }
        if to == "approved" {
            approve_check(&state, &c, id).await?;
        }
        if to == "archived" && !c.manager {
            return Err(AppError::Forbidden("Only a manager can archive a record.".into()));
        }
    }

    let version: i32 = row.try_get("current_version").map_err(db)?;
    let mut tx = state.pg.begin().await.map_err(db)?;
    // Conditional on the status and version just checked: a version added meanwhile must not inherit this approval.
    let done = sqlx::query(
        "UPDATE records SET title = COALESCE($5, title), folder_path = COALESCE($6, folder_path),
                document_type = COALESCE($7, document_type), department = COALESCE($8, department),
                financial_year = COALESCE($9, financial_year), confidential = COALESCE($10, confidential),
                retain_until = COALESCE($11, retain_until), status = COALESCE($12, status),
                approved_by = CASE WHEN $12 = 'approved' THEN $13 WHEN $12 IN ('draft','review') THEN NULL ELSE approved_by END,
                approved_at = CASE WHEN $12 = 'approved' THEN NOW() WHEN $12 IN ('draft','review') THEN NULL ELSE approved_at END,
                updated_at = NOW()
          WHERE tenant_id = $1 AND record_id = $2 AND status = $3 AND current_version = $4",
    )
    .bind(&c.tenant)
    .bind(id)
    .bind(&from)
    .bind(version)
    .bind(title)
    .bind(&folder)
    .bind(req.document_type.as_deref())
    .bind(req.department.as_deref())
    .bind(req.financial_year)
    .bind(req.confidential)
    .bind(req.retain_until)
    .bind(to)
    .bind(&c.user)
    .execute(&mut *tx)
    .await
    .map_err(db)?;
    if done.rows_affected() == 0 {
        return Err(AppError::Conflict("This record changed while you were editing it. Refresh and try again.".into()));
    }
    let action = if to.is_some() { "status_changed" } else { "details_changed" };
    log(&mut *tx, &c, id, action, json!({ "from": from, "to": to, "title": title, "folder": folder, "retain_until": req.retain_until })).await?;
    tx.commit().await.map_err(db)?;

    let row = visible(&state, &c, id).await?;
    Ok(Json(record_json(&row, &c.user).map_err(db)?))
}

/// Approval needs a manager who did not upload the version being approved, unless there is no other member.
async fn approve_check(state: &AppState, c: &Caller, id: Uuid) -> Result<(), AppError> {
    if !c.manager {
        return Err(AppError::Forbidden("Only a manager or higher can approve a record.".into()));
    }
    let row = sqlx::query(
        "SELECT v.uploaded_by, (SELECT COUNT(*) FROM tenant_members m WHERE m.tenant_id = r.tenant_id) AS members
           FROM records r JOIN record_versions v ON v.record_id = r.record_id AND v.version = r.current_version
          WHERE r.tenant_id = $1 AND r.record_id = $2",
    )
    .bind(&c.tenant)
    .bind(id)
    .fetch_one(&state.pg_owner)
    .await
    .map_err(db)?;
    let by: String = row.try_get("uploaded_by").map_err(db)?;
    let members: i64 = row.try_get("members").map_err(db)?;
    if by == c.user && members > 1 {
        return Err(AppError::Forbidden("Someone other than the person who uploaded this version must approve it.".into()));
    }
    Ok(())
}

pub async fn checkout(State(state): State<AppState>, auth: AuthUser, Path(id): Path<Uuid>) -> Result<Json<Value>, AppError> {
    let c = caller(&state, &auth).await?;
    visible(&state, &c, id).await?;
    let done = sqlx::query(
        "UPDATE records SET checked_out_by = $3, checked_out_at = NOW()
          WHERE tenant_id = $1 AND record_id = $2 AND status <> 'archived' AND (checked_out_by IS NULL OR checked_out_by = $3)",
    )
    .bind(&c.tenant)
    .bind(id)
    .bind(&c.user)
    .execute(&state.pg)
    .await
    .map_err(db)?;
    if done.rows_affected() == 0 {
        return Err(AppError::Conflict("This record is archived or someone else has it checked out.".into()));
    }
    log(&state.pg, &c, id, "checked_out", json!({})).await?;
    Ok(Json(json!({ "record_id": id, "checked_out": true })))
}

/// Give a record back without a new version. A manager can release someone else's check-out.
pub async fn release(State(state): State<AppState>, auth: AuthUser, Path(id): Path<Uuid>) -> Result<Json<Value>, AppError> {
    let c = caller(&state, &auth).await?;
    visible(&state, &c, id).await?;
    let done = sqlx::query(
        "UPDATE records SET checked_out_by = NULL, checked_out_at = NULL
          WHERE tenant_id = $1 AND record_id = $2 AND checked_out_by IS NOT NULL AND ($3 OR checked_out_by = $4)",
    )
    .bind(&c.tenant)
    .bind(id)
    .bind(c.manager)
    .bind(&c.user)
    .execute(&state.pg)
    .await
    .map_err(db)?;
    if done.rows_affected() == 0 {
        return Err(AppError::Conflict("This record is not checked out by you.".into()));
    }
    log(&state.pg, &c, id, "released", json!({})).await?;
    Ok(Json(json!({ "record_id": id, "checked_out": false })))
}

#[derive(Debug, Deserialize)]
pub struct Hold {
    pub on: bool,
    pub note: String,
}

pub async fn set_hold(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<Hold>,
) -> Result<Json<Value>, AppError> {
    let c = caller(&state, &auth).await?;
    visible(&state, &c, id).await?;
    let note = req.note.trim();
    if note.is_empty() {
        return Err(AppError::Validation("Say why the hold is being placed or lifted.".into()));
    }
    sqlx::query("UPDATE records SET legal_hold = $3, legal_hold_note = $4, updated_at = NOW() WHERE tenant_id = $1 AND record_id = $2")
        .bind(&c.tenant)
        .bind(id)
        .bind(req.on)
        .bind(note)
        .execute(&state.pg)
        .await
        .map_err(db)?;
    log(&state.pg, &c, id, if req.on { "hold_placed" } else { "hold_lifted" }, json!({ "note": note })).await?;
    Ok(Json(json!({ "record_id": id, "legal_hold": req.on })))
}

pub async fn delete_record(State(state): State<AppState>, auth: AuthUser, Path(id): Path<Uuid>) -> Result<Json<Value>, AppError> {
    let c = caller(&state, &auth).await?;
    visible(&state, &c, id).await?;
    let mut tx = state.pg.begin().await.map_err(db)?;
    let row = sqlx::query("SELECT title, status, legal_hold, retain_until FROM records WHERE tenant_id = $1 AND record_id = $2 FOR UPDATE")
        .bind(&c.tenant)
        .bind(id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(db)?
        .ok_or_else(not_found)?;
    // A workspace-wide hold (compliance module) covers records too, unless it names other entity types.
    let workspace_hold: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM legal_holds WHERE tenant_id = $1 AND status = 'active'
                          AND (scope->'entity_types' IS NULL OR scope->'entity_types' ? 'records'))",
    )
    .bind(&c.tenant)
    .fetch_one(&state.pg_owner)
    .await
    .map_err(db)?;
    let status: String = row.try_get("status").map_err(db)?;
    let hold: bool = row.try_get("legal_hold").map_err(db)?;
    let until: Option<chrono::NaiveDate> = row.try_get("retain_until").map_err(db)?;
    if let Some(why) = rules::delete_blocker(&status, hold || workspace_hold, until, chrono::Utc::now().date_naive()) {
        return Err(AppError::Conflict(why));
    }
    let files = sqlx::query("SELECT storage_key, storage_bucket FROM record_versions WHERE tenant_id = $1 AND record_id = $2")
        .bind(&c.tenant)
        .bind(id)
        .fetch_all(&mut *tx)
        .await
        .map_err(db)?;
    sqlx::query("DELETE FROM records WHERE tenant_id = $1 AND record_id = $2")
        .bind(&c.tenant)
        .bind(id)
        .execute(&mut *tx)
        .await
        .map_err(db)?;
    let title: String = row.try_get("title").map_err(db)?;
    log(&mut *tx, &c, id, "deleted", json!({ "title": title, "versions": files.len() })).await?;
    tx.commit().await.map_err(db)?;

    // After the commit: a leftover file is recoverable, a record pointing at nothing is not.
    for f in &files {
        let key: String = f.try_get("storage_key").map_err(db)?;
        let bucket: Option<String> = f.try_get("storage_bucket").map_err(db)?;
        if let Err(e) = state.storage.delete_from_bucket(&key, bucket.as_deref()).await.map_err(|e| e.to_string()) {
            tracing::error!(record_id = %id, "records: could not delete a stored file: {e}");
        }
    }
    Ok(Json(json!({ "record_id": id, "deleted": true })))
}
