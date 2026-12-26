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
        self.upload_to_bucket(key, data, content_type, None).await
    }

    /// Real per-tenant region routing (task #299): `bucket_override`, when
    /// `Some` and the GCS backend is active, writes to that bucket
    /// instead of the single global `GCS_BUCKET` env default - the live
    /// call site (documents::upload_document) resolves this from the
    /// requesting tenant's actual region via
    /// senti_core::data_residency::resolve_for_tenant(), so a tenant's
    /// documents land in their own region's real bucket rather than
    /// always the platform-wide default. `None` (the plain `upload()`
    /// path) preserves the exact prior single-bucket behavior - this is
    /// additive, not a breaking change to any existing caller.
    pub async fn upload_to_bucket(
        &self,
        key:            &str,
        data:           Vec<u8>,
        content_type:   &str,
        bucket_override: Option<&str>,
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
            StorageBackend::Gcs { bucket: default_bucket, .. } => {
                let bucket = bucket_override.unwrap_or(default_bucket);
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
                // A refused upload used to be reported as stored.
                if !resp.status().is_success() {
                    return Err(format!("GCS upload failed ({})", resp.status()).into());
                }
                let public_url = format!("https://storage.googleapis.com/{}/{}", bucket, encoded_key);
                Ok(StoredObject {
                    key:          key.to_string(),
                    url:          public_url,
                    size_bytes:   size,
                    content_type: content_type.to_string(),
                    created_at:   senti_chronos::Chronos.utc_now(),
                })
            }
            StorageBackend::S3 { bucket, region, access_key, secret_key } => {
                // Real S3 upload via a hand-rolled AWS SigV4-signed PUT -
                // previously this branch only built a URL string and
                // never sent a request at all (the object was never
                // actually written to S3, just claimed to be). No
                // aws-sdk-s3 dependency needed: sha2/hmac are already in
                // Cargo.toml, and SigV4 is a documented, deterministic
                // algorithm - same "hand-rolled real HTTP integration"
                // pattern this file already uses for GCS above (raw
                // reqwest + metadata-server auth, not a cloud SDK crate).
                let url = format!("https://{}.s3.{}.amazonaws.com/{}", bucket, region, key);
                let headers = sign_s3_request(
                    "PUT", region, bucket, key, &data, Some(content_type), access_key, secret_key,
                )?;

                let mut req = self.http.put(&url).body(data.clone());
                for (name, value) in headers {
                    req = req.header(name, value);
                }
                let resp = req.send().await?;
                if !resp.status().is_success() {
                    let status = resp.status();
                    let body = resp.text().await.unwrap_or_default();
                    return Err(format!("S3 upload failed ({status}): {body}").into());
                }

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
        // The random part keeps two files with the same name on the same day from overwriting each other.
        format!("{}/{}/{}/{}-{}", tenant_id, doc_type, ts, uuid::Uuid::new_v4().simple(), safe)
    }

    /// Read an object back. `bucket_override` must be the one it was uploaded with.
    pub async fn download(&self, key: &str, bucket_override: Option<&str>) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
        let resp = match self.backend.as_ref() {
            StorageBackend::Local { base_path } => return Ok(tokio::fs::read(format!("{base_path}/{key}")).await?),
            StorageBackend::Gcs { bucket, .. } => {
                let bucket = bucket_override.unwrap_or(bucket);
                let token = get_gcs_token().await.unwrap_or_default();
                let url = format!(
                    "https://storage.googleapis.com/storage/v1/b/{bucket}/o/{}?alt=media",
                    urlencoding::encode(key)
                );
                self.http.get(&url).header("Authorization", format!("Bearer {token}")).send().await?
            }
            StorageBackend::S3 { bucket, region, access_key, secret_key } => {
                let mut req = self.http.get(format!("https://{bucket}.s3.{region}.amazonaws.com/{key}"));
                for (name, value) in sign_s3_request("GET", region, bucket, key, b"", None, access_key, secret_key)? {
                    req = req.header(name, value);
                }
                req.send().await?
            }
        };
        if !resp.status().is_success() {
            return Err(format!("storage download failed ({})", resp.status()).into());
        }
        Ok(resp.bytes().await?.to_vec())
    }

    pub async fn delete(&self, key: &str) -> Result<(), Box<dyn std::error::Error>> {
        self.delete_from_bucket(key, None).await
    }

    pub async fn delete_from_bucket(&self, key: &str, bucket_override: Option<&str>) -> Result<(), Box<dyn std::error::Error>> {
        match self.backend.as_ref() {
            StorageBackend::Local { base_path } => {
                let path = format!("{}/{}", base_path, key);
                let _ = std::fs::remove_file(path);
                Ok(())
            }
            StorageBackend::Gcs { bucket, .. } => {
                let bucket = bucket_override.unwrap_or(bucket);
                let token = get_gcs_token().await.unwrap_or_default();
                let encoded_key = urlencoding::encode(key);
                let url = format!("https://storage.googleapis.com/storage/v1/b/{bucket}/o/{encoded_key}");
                let resp = self.http.delete(&url)
                    .header("Authorization", format!("Bearer {token}"))
                    .send().await?;
                if !resp.status().is_success() && resp.status().as_u16() != 404 {
                    return Err(format!("GCS delete failed ({})", resp.status()).into());
                }
                Ok(())
            }
            StorageBackend::S3 { bucket, region, access_key, secret_key } => {
                let url = format!("https://{}.s3.{}.amazonaws.com/{}", bucket, region, key);
                let headers = sign_s3_request("DELETE", region, bucket, key, b"", None, access_key, secret_key)?;
                let mut req = self.http.delete(&url);
                for (name, value) in headers {
                    req = req.header(name, value);
                }
                let resp = req.send().await?;
                if !resp.status().is_success() && resp.status().as_u16() != 404 {
                    return Err(format!("S3 delete failed ({})", resp.status()).into());
                }
                Ok(())
            }
        }
    }
}

/// Real AWS Signature Version 4 for a single-chunk S3 request (PUT or
/// DELETE). Implements the documented algorithm directly (canonical
/// request -> string to sign -> derived signing key -> HMAC signature)
/// rather than pulling in aws-sdk-s3 for two call sites. Returns the
/// header set to attach to the request, in order. `content_type` is
/// `None` for DELETE (S3 doesn't sign/require it there).
fn sign_s3_request(
    method: &str,
    region: &str,
    bucket: &str,
    key: &str,
    data: &[u8],
    content_type: Option<&str>,
    access_key: &str,
    secret_key: &str,
) -> Result<Vec<(String, String)>, Box<dyn std::error::Error>> {
    use hmac::{Hmac, Mac};
    use sha2::{Digest, Sha256};
    type HmacSha256 = Hmac<Sha256>;

    let now = chrono::Utc::now();
    let amz_date = now.format("%Y%m%dT%H%M%SZ").to_string();
    let date_stamp = now.format("%Y%m%d").to_string();
    let host = format!("{bucket}.s3.{region}.amazonaws.com");
    let payload_hash = hex::encode(Sha256::digest(data));

    // Canonical request - S3 requires the object key path-encoded, but
    // NOT the '/' separators themselves.
    let canonical_uri = format!("/{}", key.split('/').map(urlencoding::encode).collect::<Vec<_>>().join("/"));
    let (canonical_headers, signed_headers) = match content_type {
        Some(ct) => (
            format!("content-type:{ct}\nhost:{host}\nx-amz-content-sha256:{payload_hash}\nx-amz-date:{amz_date}\n"),
            "content-type;host;x-amz-content-sha256;x-amz-date",
        ),
        None => (
            format!("host:{host}\nx-amz-content-sha256:{payload_hash}\nx-amz-date:{amz_date}\n"),
            "host;x-amz-content-sha256;x-amz-date",
        ),
    };
    let canonical_request = format!(
        "{method}\n{canonical_uri}\n\n{canonical_headers}\n{signed_headers}\n{payload_hash}"
    );

    let credential_scope = format!("{date_stamp}/{region}/s3/aws4_request");
    let string_to_sign = format!(
        "AWS4-HMAC-SHA256\n{amz_date}\n{credential_scope}\n{}",
        hex::encode(Sha256::digest(canonical_request.as_bytes())),
    );

    let hmac_bytes = |key: &[u8], msg: &str| -> Result<Vec<u8>, Box<dyn std::error::Error>> {
        let mut mac = HmacSha256::new_from_slice(key)?;
        mac.update(msg.as_bytes());
        Ok(mac.finalize().into_bytes().to_vec())
    };

    let k_date = hmac_bytes(format!("AWS4{secret_key}").as_bytes(), &date_stamp)?;
    let k_region = hmac_bytes(&k_date, region)?;
    let k_service = hmac_bytes(&k_region, "s3")?;
    let k_signing = hmac_bytes(&k_service, "aws4_request")?;
    let signature = hex::encode(hmac_bytes(&k_signing, &string_to_sign)?);

    let authorization = format!(
        "AWS4-HMAC-SHA256 Credential={access_key}/{credential_scope}, SignedHeaders={signed_headers}, Signature={signature}"
    );

    let mut headers = vec![("Host".to_string(), host)];
    if let Some(ct) = content_type {
        headers.push(("Content-Type".to_string(), ct.to_string()));
    }
    headers.push(("X-Amz-Content-Sha256".to_string(), payload_hash));
    headers.push(("X-Amz-Date".to_string(), amz_date));
    headers.push(("Authorization".to_string(), authorization));
    Ok(headers)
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

/// Scan an upload before it is stored. Errs when it is infected.
pub async fn reject_malware(filename: &str, bytes: &[u8]) -> Result<(), AppError> {
    // Real Malware Scanner (task #317) - scans every upload via clamd's
    // real INSTREAM protocol before it's ever written to storage.
    // Fails OPEN (logs a warning, lets the upload proceed) when clamd
    // itself is unreachable - the honest tradeoff: failing closed would
    // mean a clamd outage takes down every document upload platform-
    // wide, which is a worse availability regression than temporarily
    // running unscanned. Fails CLOSED (rejects the upload) on an actual
    // detected infection - the one case where "no scan available" and
    // "scanned and infected" must never be treated the same.
    let clamd_addr = std::env::var("CLAMD_ADDR").unwrap_or_else(|_| "clamav:3310".to_string());
    match crate::integrations::malware_scan::scan_bytes(&clamd_addr, bytes).await {
        crate::integrations::malware_scan::ScanResult::Infected(virus_name) => {
            tracing::warn!(filename = %filename, virus = %virus_name, "Upload rejected: malware detected");
            return Err(AppError::Validation(format!("File rejected: malware detected ({virus_name})")));
        }
        crate::integrations::malware_scan::ScanResult::Clean => {}
        crate::integrations::malware_scan::ScanResult::Unavailable(reason) => {
            tracing::warn!(reason = %reason, "Malware scan unavailable - proceeding unscanned (fail-open)");
        }
    }
    Ok(())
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

    reject_malware(&filename, &bytes).await?;

    let tenant_id = auth.tenant_id.as_deref().unwrap_or("public");
    let key = StorageClient::object_key(tenant_id, "documents", &filename);

    // Real live region routing (task #299): resolve this tenant's actual
    // stored region and, when it's a real provisioned bucket (not the
    // "unprovisioned" placeholder), write there instead of the single
    // global default - honest no-op for every tenant still on the one
    // live region (africa-east), real per-region routing the moment a
    // second region is actually provisioned.
    let region_endpoints = senti_core::data_residency::resolve_for_tenant(&state.pg, tenant_id).await;
    let bucket_override = if region_endpoints.storage_bucket != "unprovisioned" {
        Some(region_endpoints.storage_bucket.as_str())
    } else {
        None
    };

    let stored = state.storage.upload_to_bucket(&key, bytes, &mime_type, bucket_override).await
        .map_err(|e| AppError::Internal(e.to_string()))?;

    Ok(Json(stored))
}
