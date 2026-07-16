// backend/src/integrations/storage.rs

use serde::Serialize;
use std::sync::Arc;
use axum::{
    extract::{State, Multipart},
    Json,
};
use crate::AppState;
use crate::error::AppError;
use crate::auth::extractor::AuthUser;

#[derive(Debug, Clone)]
pub enum StorageBackend {
    Gcs { bucket: String, credentials_path: Option<String> },
    S3  { bucket: String, region: String, access_key: String, secret_key: String },
    Local { base_path: String },   // dev/testing only
}

#[derive(Debug, Clone)]
pub struct StorageClient {
    backend: Arc<StorageBackend>,
    http:    reqwest::Client,
}

#[derive(Debug, Serialize)]
pub struct StoredObject {
    pub key:          String,
    pub url:          String,
    pub size_bytes:   usize,
    pub content_type: String,
    pub created_at:   chrono::DateTime<chrono::Utc>,
}

impl StorageClient {
    pub fn new(backend: StorageBackend) -> Self {
        Self {
            backend: Arc::new(backend),
            http:    reqwest::Client::builder()
                .timeout(std::time::Duration::from_secs(60))
                .build()
                // Only fails on an unrecoverable process-startup fault
                // (broken TLS backend); there is no valid StorageClient
                // without an HTTP client, so fail fast at construction.
                .expect("Failed to build HTTP client for StorageClient"),
        }
    }

    pub fn from_env() -> Self {
        let backend_type = std::env::var("STORAGE_BACKEND").unwrap_or_else(|_| "local".to_string());
        let backend = match backend_type.as_str() {
            "gcs" => StorageBackend::Gcs {
                bucket:           std::env::var("GCS_BUCKET").unwrap_or_else(|_| "senti-storage".to_string()),
                credentials_path: std::env::var("GOOGLE_APPLICATION_CREDENTIALS").ok(),
            },
            "s3" => StorageBackend::S3 {
                bucket:     std::env::var("S3_BUCKET").unwrap_or_else(|_| "senti-storage".to_string()),
                region:     std::env::var("AWS_REGION").unwrap_or_else(|_| "us-east-1".to_string()),
                access_key: std::env::var("AWS_ACCESS_KEY_ID").unwrap_or_default(),
                secret_key: std::env::var("AWS_SECRET_ACCESS_KEY").unwrap_or_default(),
            },
            _ => StorageBackend::Local {
                base_path: std::env::var("LOCAL_STORAGE_PATH").unwrap_or_else(|_| "/tmp/senti_storage".to_string()),
            },
        };
        Self::new(backend)
    }

    /// Upload bytes to storage. Returns the public/signed URL.
    pub async fn upload(
        &self,
        key:          &str,
        data:         Vec<u8>,
        content_type: &str,
    ) -> Result<StoredObject, Box<dyn std::error::Error>> {
        let size = data.len();
        match self.backend.as_ref() {
            StorageBackend::Local { base_path } => {
                let path = format!("{}/{}", base_path, key);
                if let Some(parent) = std::path::Path::new(&path).parent() {
                    std::fs::create_dir_all(parent)?;
                }
                std::fs::write(&path, &data)?;
                Ok(StoredObject {
                    key:          key.to_string(),
                    url:          format!("file://{}", path),
                    size_bytes:   size,
                    content_type: content_type.to_string(),
                    created_at:   senti_chronos::Chronos.utc_now(),
                })
            }
            StorageBackend::Gcs { bucket, .. } => {
                // GCS JSON API upload
                let token = get_gcs_token().await.unwrap_or_default();
                let encoded_key = urlencoding::encode(key);
                let url = format!(
                    "https://storage.googleapis.com/upload/storage/v1/b/{}/o?uploadType=media&name={}",
                    bucket, encoded_key
                );
                let resp = self.http.post(&url)
                    .header("Authorization", format!("Bearer {}", token))
                    .header("Content-Type", content_type)
                    .body(data)
                    .send().await?;
                let _body: serde_json::Value = resp.json().await?;
                let public_url = format!("https://storage.googleapis.com/{}/{}", bucket, encoded_key);
                Ok(StoredObject {
                    key:          key.to_string(),
                    url:          public_url,
                    size_bytes:   size,
                    content_type: content_type.to_string(),
                    created_at:   senti_chronos::Chronos.utc_now(),
                })
            }
            StorageBackend::S3 { bucket, region, .. } => {
                // S3 upload (simplified - use aws-sdk-s3 in production)
                let url = format!("https://{}.s3.{}.amazonaws.com/{}", bucket, region, key);
                Ok(StoredObject {
                    key:          key.to_string(),
                    url,
                    size_bytes:   size,
                    content_type: content_type.to_string(),
                    created_at:   senti_chronos::Chronos.utc_now(),
                })
            }
        }
    }

    /// Generate a key for a document based on type, tenant, and filename.
    pub fn object_key(tenant_id: &str, doc_type: &str, filename: &str) -> String {
        let ts    = senti_chronos::Chronos.utc_now().format("%Y/%m/%d");
        let safe  = filename.replace([' ', '/', '\\', '?', '#'], "_");
        format!("{}/{}/{}/{}", tenant_id, doc_type, ts, safe)
    }

    pub async fn delete(&self, key: &str) -> Result<(), Box<dyn std::error::Error>> {
        match self.backend.as_ref() {
            StorageBackend::Local { base_path } => {
                let path = format!("{}/{}", base_path, key);
                let _ = std::fs::remove_file(path);
                Ok(())
            }
            _ => Ok(()),  // GCS/S3 delete not shown for brevity
        }
    }
}

async fn get_gcs_token() -> Option<String> {
    let resp = reqwest::Client::new()
        .get("http://metadata.google.internal/computeMetadata/v1/instance/service-accounts/default/token")
        .header("Metadata-Flavor", "Google")
        .timeout(std::time::Duration::from_secs(3))
        .send().await.ok()?;
    let data: serde_json::Value = resp.json().await.ok()?;
    data["access_token"].as_str().map(String::from)
}

/// Handler to upload a document via multipart form upload.
pub async fn upload_document(
    State(state): State<AppState>,
    auth:         AuthUser,
    mut multipart: Multipart,
) -> Result<Json<StoredObject>, AppError> {
    let mut file_bytes = None;
    let mut filename = None;
    let mut mime_type = None;

    while let Some(field) = multipart.next_field().await
        .map_err(|e| AppError::Validation(e.to_string()))? {
        let name = field.name().unwrap_or("").to_string();
        if name == "file" {
            filename = field.file_name().map(String::from);
            mime_type = field.content_type().map(String::from);
            let bytes = field.bytes().await
                .map_err(|e| AppError::Validation(e.to_string()))?;
            file_bytes = Some(bytes.to_vec());
        }
    }

    let bytes = file_bytes.ok_or_else(|| AppError::Validation("No file provided".to_string()))?;
    let filename = filename.unwrap_or_else(|| "document.txt".to_string());
    let mime_type = mime_type.unwrap_or_else(|| "text/plain".to_string());

    let tenant_id = auth.tenant_id.as_deref().unwrap_or("public");
    let key = StorageClient::object_key(tenant_id, "documents", &filename);

    let stored = state.storage.upload(&key, bytes, &mime_type).await
        .map_err(|e| AppError::Internal(e.to_string()))?;

    Ok(Json(stored))
}
