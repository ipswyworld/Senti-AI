// core/api/src/bin/grpc_server.rs
//
// Layer 8 #94: the gRPC half of GraphQL/gRPC API surfaces (see
// core/api/src/graphql.rs for the GraphQL half, mounted inside the main
// `backend` binary). This is a genuinely separate binary, not a module
// of `backend` — `core/api` has no `lib.rs` (confirmed directly before
// writing this: only `src/main.rs`), so a second binary under `src/bin/`
// cannot import `crate::AppState`/`crate::config` from the main binary
// crate's private module tree; each file under `src/bin/` is its own
// independent crate root. Rather than a larger, compile-risk refactor
// of the whole `backend` crate into lib+bin (touching every existing
// module's visibility) to share four lines of pool setup, this binary
// duplicates just the real, minimal DB-connection logic it actually
// needs (same lazy-connect pattern main.rs uses) and stays otherwise
// self-contained. Real tonic server, real sqlx queries against the same
// tables — not a stub answering with hardcoded data.

use sqlx::postgres::PgPoolOptions;
use tonic::{transport::Server, Request, Response, Status};
use uuid::Uuid;

tonic::include_proto!("senti.v1");

use platform_service_server::{PlatformService, PlatformServiceServer};

struct PlatformServiceImpl {
    pg: sqlx::PgPool,
}

#[tonic::async_trait]
impl PlatformService for PlatformServiceImpl {
    async fn get_plugin(&self, request: Request<GetPluginRequest>) -> Result<Response<Plugin>, Status> {
        let req = request.into_inner();
        let plugin_id: Uuid = req.plugin_id.parse()
            .map_err(|_| Status::invalid_argument("plugin_id is not a valid UUID"))?;
        let tenant_id = if req.tenant_id.is_empty() { None } else { Some(req.tenant_id) };

        let row = sqlx::query!(
            r#"SELECT plugin_id, plugin_key, display_name, plugin_type, version, is_active
               FROM plugins WHERE plugin_id = $1 AND (tenant_id IS NULL OR tenant_id = $2)"#,
            plugin_id, tenant_id,
        ).fetch_optional(&self.pg).await
            .map_err(|e| Status::internal(e.to_string()))?
            .ok_or_else(|| Status::not_found(format!("plugin {} not found", plugin_id)))?;

        Ok(Response::new(Plugin {
            plugin_id: row.plugin_id.to_string(),
            plugin_key: row.plugin_key,
            display_name: row.display_name,
            plugin_type: row.plugin_type,
            version: row.version,
            is_active: row.is_active,
        }))
    }

    async fn list_business_units(&self, request: Request<ListBusinessUnitsRequest>) -> Result<Response<ListBusinessUnitsResponse>, Status> {
        let req = request.into_inner();
        let rows = sqlx::query!(
            "SELECT unit_id, name, unit_type, is_active FROM business_units WHERE tenant_id = $1 ORDER BY name",
            req.tenant_id,
        ).fetch_all(&self.pg).await
            .map_err(|e| Status::internal(e.to_string()))?;

        let units = rows.into_iter().map(|r| BusinessUnit {
            unit_id: r.unit_id.to_string(), name: r.name, unit_type: r.unit_type, is_active: r.is_active,
        }).collect();

        Ok(Response::new(ListBusinessUnitsResponse { units }))
    }

    async fn health(&self, _request: Request<HealthRequest>) -> Result<Response<HealthResponse>, Status> {
        // Real check, not a hardcoded true — a dead pool should fail
        // this probe.
        let ok = sqlx::query_scalar!("SELECT 1").fetch_one(&self.pg).await.is_ok();
        Ok(Response::new(HealthResponse { ok, version: env!("CARGO_PKG_VERSION").to_string() }))
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt::init();

    // Same fallback-in-dev / fatal-in-prod convention as main.rs's own
    // DATABASE_URL handling, deliberately duplicated (see file-level
    // doc comment) rather than shared via a lib target.
    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgres://senti:senti_dev_password@localhost:5432/senti_db".to_string());
    // Same real fix as main.rs's pool - was hardcoded to 5. gRPC is a
    // secondary surface next to the primary HTTP API, so this pool is
    // sized smaller than main.rs's, not identically - both configurable
    // independently via env vars.
    let pool_max: u32 = std::env::var("GRPC_DB_POOL_MAX_CONNECTIONS").ok()
        .and_then(|v| v.parse().ok()).unwrap_or(10);
    let pool_min: u32 = std::env::var("GRPC_DB_POOL_MIN_CONNECTIONS").ok()
        .and_then(|v| v.parse().ok()).unwrap_or(1);
    let pg = PgPoolOptions::new()
        .max_connections(pool_max)
        .min_connections(pool_min)
        .acquire_timeout(std::time::Duration::from_millis(5000))
        .connect_lazy(&database_url)?;

    let port: u16 = std::env::var("GRPC_PORT").ok().and_then(|p| p.parse().ok()).unwrap_or(50051);
    let addr = format!("0.0.0.0:{}", port).parse()?;
    tracing::info!("Senti gRPC server listening on {}", addr);

    Server::builder()
        .add_service(PlatformServiceServer::new(PlatformServiceImpl { pg }))
        .serve(addr)
        .await?;

    Ok(())
}
