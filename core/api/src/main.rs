mod config;
// A-06: boot-time secret loading (SECRETS_PROVIDER=env|file|gcp|vault) - see secrets/mod.rs.
mod secrets;
mod error;
mod context_loader;
mod middleware;

mod api;
mod auth;
mod adapters;
mod db;
mod security;
mod observability;
mod fault_tolerance;
mod cache;
mod capabilities;
mod policy;
mod kafka;
mod omnichannel;
mod notifications;
mod webhooks;
mod enterprise;
mod compliance;
mod marketplace;
mod institutional;
mod mcp_client;
mod integrations;
mod chronos_policy;
mod knowledge_graph;
mod feature_flags;
mod universal_search;
mod response_composer;
mod workflows;
mod planning;
mod world_model;
mod finance_lakehouse;
mod chronos_time_travel;
mod unified_registry;
mod decision_engine_api;
mod digital_workers;
mod scheduled_goals;
mod company_memory;
mod sentinel;
mod countercheck;
mod trust;
mod records;
mod fx_impact;
mod client_errors;
mod platform_ops;
mod continuous_learning;
mod plugin_sdk;
mod semantic_commands;
mod ai_studio;
mod collaboration;
mod business_units;
mod data_platform;
mod governance;
mod customer_success;
mod geography_truth_api;
mod security_center;
mod sentinel_simulation;
mod collaboration_ws;
mod explainability_api;
mod identity_graph;
mod digital_twin;
mod sentinel_operations;
mod ui_runtime;
mod notification_center;
mod graphql;
// Layer 10: real agent execution — the 404 real agent definitions
// finally have a live, reachable invocation path.
mod agent_bridge;
mod agent_governance;
mod agent_memory;
mod agent_scheduler;
mod agent_invocation;
// W24/W10: mission dispatch run through swarms/control_plane's orchestrators.
mod agent_missions;
// Layer 14: channels/api/ (the real "api" ChannelType, never populated)
// and channels/portal/ (real tenant self-service channel config).
mod channels_api;
mod channels_portal;
// apps/web/personal redesign: real self-service Settings surface
// (Memory/Personalization/Security/Notifications) - see me.rs's own header.
mod me;
// Track A5: real-time market tick streaming - connects to Twelve Data's
// WS price feed when TWELVEDATA_API_KEY is configured, publishing onto
// api/ws/hub.rs's SYMBOL_HUB - see markets/mod.rs's own header.
pub mod markets;
// Infra roadmap #2: generic idempotency-key protection for mutating endpoints with real
// external side effects - see idempotency.rs's own header for the gap this closes.
pub mod idempotency;
// Semantic layer: a discoverable catalog of canonical business metrics - see
// semantic_layer.rs's own header for the gap this closes.
pub mod semantic_layer;
pub mod ops;
pub mod ai_drift;



use std::sync::Arc;
use std::net::SocketAddr;
use sqlx::postgres::PgPoolOptions;
use tokio::net::TcpListener;

pub use config::Config;

#[derive(Clone)]
pub struct AppState {
    pub config:    Arc<Config>,
    pub pg:        sqlx::PgPool,
    // Phase 1 (DB/performance pass): read-replica routing for read-heavy endpoints. Real gap
    // this closes: the DR runbook (docs/runbooks/disaster_recovery.md) already documented "no
    // Postgres read replica / standby configured" as a stated gap. This is deliberately NOT a
    // second live database stood up speculatively - `DATABASE_URL_REPLICA` is optional, and
    // when it's unset (true today, single-instance deployment) `pg_read` is just a clone of
    // `pg` (a cheap Arc-wrapped pool handle, not a second connection pool) - every read-path
    // call site can route through `state.pg_read` right now with zero behavior change, and the
    // moment a real replica is provisioned, setting the env var alone starts actually routing
    // reads to it without touching any handler code.
    pub pg_read:   sqlx::PgPool,
    // P0-A (audit 2026-12-08): pool for tenant-scoped queries run through db::rls::begin_tenant_tx. Connects as the
    // restricted `app_user` role (subject to row-level security) when DATABASE_URL_APP is set; otherwise it is the
    // same pool as `pg`, so nothing changes until that step is taken deliberately.
    pub pg_app:    sqlx::PgPool,
    // Always the owner role (bypasses RLS). For work that is legitimately cross-tenant or happens before the caller
    // is known: background loops, service-account key lookup, sign-in. Same pool as `pg` unless DB_ENFORCE_RLS is on.
    pub pg_owner:  sqlx::PgPool,
    // Task #355: real tenant-shard routing, additive per shard_router.rs's
    // doc comment - shard 0 is always `pg` above, so this is zero
    // behavior change until SENTI_SHARD_COUNT > 1 is actually configured.
    pub shard_router: crate::db::shard_router::ShardRouterState,
    // Task #356: cell health tracking - reads/writes `cells` via
    // shard_router's own pools, so it's cheap (Arc clone) to carry here.
    pub cell_registry: Arc<crate::db::cell_registry::CellRegistry>,
    // Task #357: real per-region read routing, additive over pg_read
    // exactly like shard_router is additive over pg - no behavior change
    // until a region-specific DATABASE_URL_REPLICA_<REGION> is set.
    pub regional_read: crate::db::regional_read::RegionalReadState,
    pub redis:     Arc<deadpool_redis::Pool>,
    pub cache:     Arc<cache::redis_cache::RedisCache>,
    pub inference: Arc<dyn senti_core::ports::inference_client::InferenceClient + Send + Sync>,
    pub webauthn:  Arc<webauthn_rs::Webauthn>,
    pub capabilities: Arc<capabilities::registry::InMemoryCapabilityRegistry>,
    pub kafka:     Arc<kafka::KafkaProducer>,
    pub secrets:   integrations::secrets::SecretsManager,
    pub storage:   integrations::storage::StorageClient,
    pub encryption: crate::security::envelope_encryption::EncryptionState,
    pub agent_registry: crate::api::agent::RegistryState,
    // W23/W20 (2026-12): no resident agent system is booted. Agents are hydrated on demand from
    // AGENT_REGISTRY when invoked or scheduled (agent_invocation::run_platform_agent). The old
    // SentiAgentSystem boot kept 207 no-op agents and per-role pools in memory that nothing used.
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Real bug fix: nothing in this binary ever loaded .env - every value
    // (DATABASE_URL, REDIS_URL, MASTER_ENCRYPTION_KEY, JWT_SECRET, etc.)
    // silently fell back to Config::from_env()'s freshly-generated dev
    // defaults or, for MASTER_ENCRYPTION_KEY specifically, a hard panic
    // at startup - unless every var was manually exported into the shell
    // that launched the process first. dotenvy::dotenv() is a no-op
    // (returns Err, ignored via .ok()) when no .env file is present, e.g.
    // in production where real secrets come from the environment/secret
    // manager instead - this only helps local dev, it can't mask a
    // missing production config.
    dotenvy::dotenv().ok();

    // A-06: load every secret from the configured provider (env by default; file / gcp / vault) into the process
    // environment before anything reads configuration. Refuses to boot production on SECRETS_PROVIDER=env without
    // ALLOW_ENV_SECRETS=1, on a missing required secret, or on a .env.example placeholder value. Names only, never
    // values, are reported. Tracing is not up yet, so a failure goes to stderr.
    let secrets_report = match secrets::load_boot_secrets().await {
        Ok(report) => report,
        Err(e) => {
            eprintln!("FATAL: {e}");
            return Err(e.into());
        }
    };

    // Load config
    let config = Arc::new(Config::from_env());

    // Initialize logging
    observability::tracing_setup::init(&config.env);
    secrets_report.log();

    // DATABASE_URL/REDIS_URL fall back to a fixed local-dev connection string outside
    // production (must match whatever local Postgres/Redis is actually configured with —
    // randomizing these would break local dev, unlike jwt_secret/hash_salt which are pure
    // cryptographic secrets with no external service to stay in sync with). In production,
    // an unset value is a fatal misconfiguration, not a fallback opportunity.
    let database_url = config::require_secret_in_prod(&config.env, "DATABASE_URL", ||
        "postgres://senti:senti_dev_password@localhost:5432/senti_db".to_string());
    // The URL carries the database password: log it redacted.
    tracing::info!("Using DATABASE_URL: {}", secrets::redact_url(&database_url));

    // Connect lazily so compilation check works even if DB is offline.
    // Pool size real fix: this was hardcoded to 5, a dev-laptop number,
    // not sized for a service fronting personal + business + institutional
    // + superadmin traffic concurrently on one Postgres instance. Now
    // configurable (DB_POOL_MAX_CONNECTIONS/DB_POOL_MIN_CONNECTIONS) with
    // a real production-appropriate default; sized conservatively against
    // Postgres's own default max_connections=100 budget shared with
    // grpc_server's separate pool and several other services in
    // docker-compose.yml that also hold DATABASE_URL connections.
    let pool_max: u32 = std::env::var("DB_POOL_MAX_CONNECTIONS").ok()
        .and_then(|v| v.parse().ok()).unwrap_or(20);
    let pool_min: u32 = std::env::var("DB_POOL_MIN_CONNECTIONS").ok()
        .and_then(|v| v.parse().ok()).unwrap_or(2);
    let pg = PgPoolOptions::new()
        .max_connections(pool_max)
        .min_connections(pool_min)
        .acquire_timeout(std::time::Duration::from_millis(5000))
        .connect_lazy(&database_url)?;

    // Real read-replica routing (see AppState::pg_read's doc comment) - only opens a second
    // pool when DATABASE_URL_REPLICA is actually configured; otherwise pg_read is the same
    // pool as pg (cloning sqlx::PgPool clones the handle, not the connections).
    let pg_read = match std::env::var("DATABASE_URL_REPLICA") {
        Ok(replica_url) if !replica_url.is_empty() => {
            tracing::info!("DATABASE_URL_REPLICA configured - routing read-heavy endpoints to a dedicated replica pool");
            PgPoolOptions::new()
                .max_connections(pool_max)
                .min_connections(pool_min)
                .acquire_timeout(std::time::Duration::from_millis(5000))
                .connect_lazy(&replica_url)?
        }
        _ => pg.clone(),
    };
    let pg_app = match std::env::var("DATABASE_URL_APP") {
        Ok(app_url) if !app_url.is_empty() => {
            tracing::info!("DATABASE_URL_APP configured - tenant-scoped queries run as the RLS-restricted role");
            db::rls::tenant_stamping(PgPoolOptions::new())
                .max_connections(pool_max)
                .min_connections(pool_min)
                .acquire_timeout(std::time::Duration::from_millis(5000))
                .connect_lazy(&app_url)?
        }
        _ => pg.clone(),
    };
    // P0-A stage 2: DB_ENFORCE_RLS=1 (with DATABASE_URL_APP set) makes every request use the RLS-restricted,
    // tenant-stamped pool. Background loops keep the owner pool (they work across tenants by design).
    let enforce_rls = std::env::var("DB_ENFORCE_RLS").map(|v| v == "1" || v.eq_ignore_ascii_case("true")).unwrap_or(false)
        && std::env::var("DATABASE_URL_APP").map(|v| !v.is_empty()).unwrap_or(false);
    if enforce_rls {
        tracing::warn!("DB_ENFORCE_RLS on: requests run as the RLS-restricted role; background jobs use the owner role");
    }
    let pg_owner = pg.clone();
    let pg = if enforce_rls { pg_app.clone() } else { pg };

    // Task #355: real tenant-shard routing (see db::shard_router's doc
    // comment) - shard 0 is always `pg`, so this is a no-op today unless
    // SENTI_SHARD_COUNT > 1 is actually configured.
    let shard_router = Arc::new(
        crate::db::shard_router::ShardRouter::from_env(&pg, pool_max, pool_min).await?
    );
    tracing::info!("ShardRouter initialized with {} shard(s)", shard_router.shard_count());
    let cell_registry = Arc::new(crate::db::cell_registry::CellRegistry::new(shard_router.clone()));
    let regional_read = Arc::new(
        crate::db::regional_read::RegionalReadRouter::from_env(&pg, &pg_read, pool_max, pool_min).await?
    );
    tracing::info!("RegionalReadRouter initialized with {} dedicated region(s)", regional_read.region_count());

    let redis_url = config::require_secret_in_prod(&config.env, "REDIS_URL", ||
        "redis://:senti_redis_dev@localhost:6379/".to_string());
    tracing::info!("Using REDIS_URL: {}", redis_url);
    
    let mut redis_config = deadpool_redis::Config::from_url(redis_url);
    let mut pool_config = deadpool_redis::PoolConfig::default();
    pool_config.max_size = 5;
    pool_config.timeouts = deadpool_redis::Timeouts {
        wait: Some(std::time::Duration::from_millis(500)),
        create: Some(std::time::Duration::from_millis(500)),
        recycle: Some(std::time::Duration::from_millis(500)),
    };
    redis_config.pool = Some(pool_config);
    let redis_pool = redis_config.create_pool(Some(deadpool_redis::Runtime::Tokio1))?;
    let redis = Arc::new(redis_pool);

    let cache = Arc::new(cache::redis_cache::RedisCache::new(Arc::clone(&redis)));

    let use_ml = std::env::var("USE_ML_WORKERS")
        .map(|v| v.to_lowercase() == "true")
        .unwrap_or(false);

    let inference: Arc<dyn senti_core::ports::inference_client::InferenceClient + Send + Sync> = if use_ml {
        // Real AI Audit Trail (task #307) - pool threaded through so every
        // real inference call gets a durable ai_inference_log row alongside
        // the existing Prometheus counters.
        Arc::new(adapters::HttpInferenceClient::from_env_with_pool(Some(pg_owner.clone())))
    } else {
        // Audit P0-2 / A-01 (SENTI_V2_MULTI_PERSONA_AUDIT Part R3): the stub
        // answers every conversational query with the literal string
        // "Stub narration". Same fail-closed pattern as
        // config::require_secret_in_prod: it is only acceptable in
        // development; anywhere else, refuse to boot rather than ship a
        // placeholder to real users.
        // "testing" (configs/testing/app.env sets USE_ML_WORKERS=false) legitimately
        // runs on the stub, so it is exempt alongside development.
        if !matches!(config.env.as_str(), "development" | "testing") {
            // Returned as an error rather than panic!: the workspace denies clippy::panic, and main
            // already returns a Result, so this exits non-zero with the same message.
            return Err(format!(
                "USE_ML_WORKERS is not 'true' while APP_ENV='{}': refusing to start with the \
                 stub inference client, which returns placeholder text to users. Set \
                 USE_ML_WORKERS=true and point LLM_WORKER_URL at a real model server.",
                config.env
            )
            .into());
        }
        tracing::warn!("USE_ML_WORKERS not set: using StubInferenceClient (development only; replies are placeholders)");
        Arc::new(adapters::StubInferenceClient)
    };

    let webauthn = Arc::new(
        crate::auth::passkeys::build_webauthn(
            &config.webauthn_rp_id,
            &config.webauthn_origin,
        )?
    );

    // Load capabilities registry from DB
    let capabilities_list = capabilities::loader::load_from_db(&pg).await;
    let capabilities = Arc::new(capabilities::registry::InMemoryCapabilityRegistry::new(capabilities_list));

    let kafka = Arc::new(
        kafka::KafkaProducer::new(&config.kafka_brokers)
            .unwrap_or_else(|e| {
                tracing::warn!("Kafka unavailable: {} — events will be skipped", e);
                kafka::KafkaProducer::new("localhost:9092")
                    .expect("Kafka producer failed")
            })
    );

    let secrets = integrations::secrets::SecretsManager::from_env();
    let storage = integrations::storage::StorageClient::from_env();
    let encryption = crate::security::envelope_encryption::init_encryption(pg_owner.clone())
        .await
        .expect("Failed to initialize envelope encryption");
    senti_core::mcp_client::secret::install_cipher(encryption.clone());
    match senti_core::mcp_client::secret::seal_stored_tokens(&pg_owner).await {
        Ok(0) => {}
        Ok(n) => tracing::info!(connections = n, "sealed MCP tokens that were stored in plain text"),
        Err(e) => tracing::error!("could not seal stored MCP tokens: {e}"),
    }
    let agent_registry = Arc::new(crate::api::agent::NodeRegistry::new());

    // Track 1 Phase 5.20: data retention policy execution engine.
    // `data_retention_policies` existed with CRUD handlers but nothing
    // ever executed a policy — spawn the daily all-tenant sweep here
    // rather than depending on the scheduler.py -> `/internal/*` HTTP
    // pattern (confirmed during this work to not actually exist anywhere
    // despite several call sites already assuming it does — a separate,
    // pre-existing gap, not addressed by this spawn).
    tokio::spawn(compliance::retention::run_retention_scheduler_loop(pg_owner.clone()));

    // Real fix: core/api/src/kafka/ was producer-only (real events, real
    // publishing, zero consumers) before this - every published event
    // went nowhere once it left this process. Spawns the first real
    // consumer, a durable audit/analytics sink over a handful of the
    // topics most worth a queryable history of (see kafka/consumer.rs).
    // Non-fatal if Kafka is unreachable - logs and returns, same as the
    // producer's own fallback above.
    tokio::spawn(kafka::run_audit_sink_consumer_loop(pg_owner.clone(), config.kafka_brokers.clone(), kafka.clone()));

    // Real automated secret-rotation detection - closes the "no
    // automated/scheduled rotation" audit gap. Checked hourly.
    tokio::spawn(data_platform::poll_overdue_rotations(pg_owner.clone(), 3600));
    // Phase 11 Countercheck Engine: the Audit Agent's scheduled sweep (COUNTERCHECK_SWEEP_SECS, 0 = off).
    tokio::spawn(countercheck::run_sweep_loop(pg_owner.clone()));
    tokio::spawn(trust::run_trust_loop(pg_owner.clone()));
    tokio::spawn(platform_ops::run_connector_loop(pg_owner.clone()));

    // Task #161: SentiAgentSystem::boot() finally called for real. Same
    // candidate-path search agent_invocation.rs already uses for the
    // 404-agent TOML tree (agent_invocation::resolve_agents_dir is
    // pub(crate) specifically so this doesn't duplicate that search).
    // Propagates via `?` on failure, same convention this function
    // already uses for pg/redis/webauthn init — a real, honest startup
    // failure (visible in logs, non-zero exit) rather than a fabricated
    // fallback system this file can't compile-verify the field
    // visibility of in a sandbox with no live Postgres to check against.
    // Phase 5 real fix (task #279): the 41 real Kenya-critical prompts at
    // registry/prompts/*.md were read at hydration time but never
    // registered into unified_registry_entries, so unified_registry.rs's
    // own search/list_by_kind("prompt") API returned zero rows despite
    // real files on disk. Synced once at boot, same candidate-path search
    // agent_invocation::resolve_agents_dir() already uses for the sibling
    // agents/ tree.
    for candidate in ["registry", "../registry", "../../registry"] {
        let path = std::path::Path::new(candidate);
        if path.is_dir() {
            unified_registry::sync_prompt_registry(&pg, path).await;
            break;
        }
    }

    let state = AppState {
        config: config.clone(),
        pg,
        pg_read,
        pg_app,
        pg_owner,
        shard_router,
        cell_registry,
        regional_read,
        redis,
        cache,
        inference,
        webauthn,
        capabilities,
        kafka,
        secrets,
        storage,
        encryption,
        agent_registry,
    };

    // Final Remediation Part 6 (task #168): start the real scheduled-goals
    // polling loop at boot, same pattern as the fleet pool/scheduler wiring
    // above - a background tokio task holding a cloned AppState, not a
    // per-request path. 60s poll interval: fine-grained enough for
    // real business-hour scheduling (the smallest real Recurrence unit
    // is Daily), coarse enough not to hammer Postgres.
    // Background loops work across tenants: they get the state with the owner pool as `pg` (identical to `state`
    // unless DB_ENFORCE_RLS is on).
    let bg_state = { let mut s = state.clone(); s.pg = s.pg_owner.clone(); s };
    // A-63: strip tools no tenant agent may hold from studio agents saved before the rule existed (one pass).
    tokio::spawn(ai_studio::sweep_disallowed_studio_tools(state.pg_owner.clone()));
    tokio::spawn(scheduled_goals::run_scheduler_loop(bg_state.clone(), 60));
    tokio::spawn(workflows::run_workflow_scheduler_loop(bg_state.clone(), 60));
    tokio::spawn(agent_scheduler::run_agent_scheduler_loop(bg_state.clone(), 60));
    tokio::spawn(ai_drift::run_drift_check_loop(bg_state.clone()));
    tokio::spawn(db::cell_registry::run_cell_health_loop(state.cell_registry.clone(), state.pg_owner.clone()));

    // Track A5: real-time market tick streaming - same
    // clone-AppState-into-a-background-task pattern as the loop above.
    // Real, working connection logic when TWELVEDATA_API_KEY is set;
    // logs one warning and returns immediately (no retry loop) when it
    // isn't - see markets/mod.rs's own header for the full rationale.
    tokio::spawn(markets::run_tick_stream_loop(bg_state.clone()));

    // Build routes using api::routes::build
    let app = api::routes::build(state);

    let port = std::env::var("PORT")
        .unwrap_or_else(|_| "8000".to_string())
        .parse::<u16>()
        .unwrap_or(8000);

    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    tracing::info!("Senti AI V2 backend server listening on {}", addr);
    
    let listener = TcpListener::bind(addr).await?;
    // The peer address is what middleware/client_ip.rs identifies callers by.
    axum::serve(listener, app.into_make_service_with_connect_info::<SocketAddr>()).await?;

    Ok(())
}
