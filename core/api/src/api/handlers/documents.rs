use axum::{
    Json,
    extract::{State, Multipart},
};
use serde::Serialize; // touched to invalidate cache
use uuid::Uuid;
use crate::{AppState, error::AppError};
use crate::auth::extractor::AuthUser;

const MAX_FILE_BYTES:  usize = 10 * 1024 * 1024;  // 10 MB
const UPLOAD_BASE_DIR: &str  = "data/uploads";
const ALLOWED_MIMES: &[&str] = &[
    "text/plain", "text/csv",
    "application/pdf",
    "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
];

#[derive(Debug, Serialize)]
pub struct DocumentResponse {
    pub doc_id:         Uuid,
    pub filename:       String,
    pub mime_type:      String,
    pub size_bytes:     i64,
    pub status:         String,
    pub extracted_text: Option<String>,
}

pub async fn upload_document(
    State(state): State<AppState>,
    auth:        AuthUser,
    mut multipart: Multipart,
) -> Result<Json<DocumentResponse>, AppError> {
    // Only the first part is stored (the body returns on it), so this is an `if let`, not a loop.
    if let Some(field) = multipart.next_field().await
        .map_err(|e| AppError::Validation(e.to_string()))? {

        let filename = field.file_name()
            .unwrap_or("document.txt")
            .to_string();
        let content_type = field.content_type()
            .unwrap_or("application/octet-stream")
            .to_string();
        let data = field.bytes().await
            .map_err(|e| AppError::Validation(e.to_string()))?.to_vec();

        if data.len() > MAX_FILE_BYTES {
            return Err(AppError::Validation(
                format!("File exceeds 10MB limit ({} bytes)", data.len())
            ));
        }

        // Validate MIME type
        if !ALLOWED_MIMES.iter().any(|m| content_type.starts_with(m)) {
            return Err(AppError::Validation(format!(
                "File type '{}' not supported. Allowed: txt, csv, pdf, docx", content_type
            )));
        }

        // Generate storage key
        let own_folder = format!("personal-{}", auth.user_hash);
        let tenant_id = auth.tenant_id.as_deref().unwrap_or(&own_folder);
        let key = crate::integrations::storage::StorageClient::object_key(
            tenant_id,
            "uploads",
            &filename,
        );

        // Upload to GCS/S3/local
        let stored = state.storage.upload(&key, data.clone(), &content_type).await
            .map_err(|e| AppError::Internal(e.to_string()))?;

        // Extract text
        let extracted_text = extract_text(&data, &content_type);

        // Record in documents table
        let doc_id = Uuid::new_v4();
        sqlx::query(
            "INSERT INTO documents (doc_id, user_hash, thread_id, filename, mime_type, storage_path, extracted_text, size_bytes, status) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, 'ready')"
        )
        .bind(doc_id)
        .bind(&auth.user_hash)
        .bind(None::<Uuid>)
        .bind(&filename)
        .bind(&content_type)
        .bind(&stored.url)
        .bind(&extracted_text)
        .bind(data.len() as i64)
        .execute(&state.pg)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;

        tracing::info!(
            doc_id = %doc_id,
            user   = %format!("{}...", auth.user_hash.get(..8).unwrap_or(&auth.user_hash)),
            "Document uploaded to storage: {} ({} bytes)", filename, data.len()
        );

        return Ok(Json(DocumentResponse {
            doc_id,
            filename,
            mime_type:      content_type,
            size_bytes:     data.len() as i64,
            status:         "ready".to_string(),
            // chars, not a byte slice: slicing at byte 500 panics inside a multi-byte character
            extracted_text: extracted_text.map(|t| t.chars().take(500).collect::<String>()),
        }));
    }
    Err(AppError::Validation("No file in request".to_string()))
}

pub async fn list_documents(
    State(state): State<AppState>,
    auth:         AuthUser,
) -> Result<Json<Vec<DocumentResponse>>, AppError> {
    let rows = sqlx::query!(
        r#"SELECT doc_id, filename, mime_type, size_bytes, status, extracted_text
           FROM documents WHERE user_hash = $1
           ORDER BY created_at DESC LIMIT 20"#,
        auth.user_hash,
    )
    .fetch_all(&state.pg)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    let docs = rows.into_iter().map(|r| DocumentResponse {
        doc_id:         r.doc_id,
        filename:       r.filename,
        mime_type:      r.mime_type,
        size_bytes:     r.size_bytes,
        status:         r.status,
        extracted_text: r.extracted_text.map(|t| t.chars().take(200).collect()),
    }).collect();

    Ok(Json(docs))
}

pub(crate) fn extract_text(bytes: &[u8], mime: &str) -> Option<String> {
    match mime {
        m if m.starts_with("text/") => {
            Some(String::from_utf8_lossy(bytes).to_string())
        }
        "application/pdf" => {
            // Basic PDF text extraction (find text streams)
            // Production: use pdf-extract crate or Python pdfminer
            let content = String::from_utf8_lossy(bytes);
            let text: String = content
                .split("BT")
                .skip(1)
                .flat_map(|s| s.split("ET").next())
                .flat_map(|s| s.split("Tj"))
                .filter_map(|s| {
                    let inner = s.trim().strip_prefix('(')?
                        .strip_suffix(')')?;
                    Some(inner.to_string() + " ")
                })
                .collect();

            if text.trim().is_empty() {
                Some("[PDF: text extraction limited — install pdf-extract for full support]".to_string())
            } else {
                Some(text)
            }
        }
        _ => Some("[Binary document — text extraction not supported for this type]".to_string()),
    }
}
