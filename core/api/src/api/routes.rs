use axum::{Router, routing::{get, post, put, delete, patch}};
use axum::middleware as axum_middleware;
use crate::AppState;
use super::handlers::{health, query, auth, chat, documents, tasks, whatsapp, developer, ict_admin, mcp_client, phase_g, omnichannel, business, docgen, approvals, security, markets, ledger, payments, momo, workspace_config, ledger_widgets, template_synthesis, branches as branches_handler, loan_origination, loan_fairness, analytics, service_accounts, settlement, reconciliation, billing};
use crate::{enterprise, compliance, integrations, chronos_policy, chronos_time_travel, knowledge_graph, feature_flags, universal_search, response_composer, workflows, planning, world_model, finance_lakehouse, unified_registry, decision_engine_api, digital_workers, scheduled_goals, company_memory, sentinel, countercheck, trust, records, fx_impact, client_errors, platform_ops, continuous_learning, plugin_sdk, semantic_commands, ai_studio, collaboration, business_units, data_platform, governance, customer_success, geography_truth_api, security_center, sentinel_simulation, explainability_api, identity_graph, digital_twin, sentinel_operations, ui_runtime, notification_center, agent_invocation, channels_api, channels_portal, ops, ai_drift};
use super::{team, admin, proxy, workspace, my_day, command_palette, work_inbox, decision_log, knowledge_hub, activity_timeline};



pub fn build(state: AppState) -> Router {
    let rate_limiter = std::sync::Arc::new(crate::api::middleware::rate_limit::RateLimiter::new());
    // Public routes — no auth required
    let public = Router::new()
        .route("/health", get(health::health_check))
        .route("/metrics", get(health::metrics_handler))
        // Personal auth
        .route("/api/v2/auth/register",  post(auth::personal_register))
        .route("/api/v2/auth/login",     post(auth::personal_login))
        // Telegram auth
        .route("/api/v2/auth/telegram/register", post(auth::telegram_register))
        .route("/api/v2/auth/telegram/login",    post(auth::telegram_login))
        // WhatsApp webhook
        .route("/api/v2/webhook/whatsapp", get(whatsapp::whatsapp_webhook_verify).post(whatsapp::whatsapp_webhook_message))
        // Business auth
        .route("/api/v2/auth/business/register", post(auth::business_register))
        .route("/api/v2/auth/business/login",    post(auth::business_login))
        // Institutional auth (Layer 0 gap closed: previously institutional
        // had no self-serve register/login at all — see auth.rs's module
        // doc above institutional_register)
        .route("/api/v2/auth/institutional/register", post(auth::institutional_register))
        .route("/api/v2/auth/institutional/login",    post(auth::institutional_login))
        // Passkeys
        .route("/api/v2/auth/passkey/register/start",    post(auth::passkey_register_start))
        .route("/api/v2/auth/passkey/register/complete", post(auth::passkey_register_complete))
        .route("/api/v2/auth/passkey/auth/start",        post(auth::passkey_auth_start))
        .route("/api/v2/auth/passkey/auth/complete",     post(auth::passkey_auth_complete))
        // OIDC
        .route("/api/v2/auth/oidc/start",    get(auth::oidc_start))
        .route("/api/v2/auth/oidc/callback", get(auth::oidc_callback))
        // Staff/admin auth (Senti Control Centre) - real gap closed, see
        // auth/staff.rs's module doc for the full finding. Deliberately
        // outside /api/v2/admin/* (so require_staff_middleware's path
        // check doesn't apply here) - staff_login is public by nature
        // (it's how you get a token in the first place), and
        // create_staff_account does its own real authorization inline
        // (unauthenticated only for the very first bootstrap account,
        // superadmin-only afterward).
        .route("/api/v2/auth/staff/login",    post(crate::auth::staff::staff_login))
        .route("/api/v2/auth/staff/register", post(crate::auth::staff::create_staff_account))
        // Staff passkey login (#222) - public like the personal-tier
        // passkey/auth/* routes above: this IS how a staff member obtains
        // a token in the first place, so it can't itself require one.
        .route("/api/v2/auth/staff/passkey/login/start",    post(crate::auth::staff::staff_passkey_login_start))
        .route("/api/v2/auth/staff/passkey/login/complete", post(crate::auth::staff::staff_passkey_login_complete))
        // WebSocket Upgrade (handles auth query param internally)
        .route("/api/v2/ws", get(super::ws::handler::ws_handler))
        // User-scoped push (notifications + audit-log entries) - real
        // replacement path for NotificationBell.jsx's 60s poll, using
        // the same hub pattern already proven for chat above.
        .route("/api/v2/ws/user", get(super::ws::handler::user_ws_handler))
        // Staff-broadcast push (#214) - real replacement path for
        // ServiceHealth.tsx/NodeRegistry.tsx's 15s poll. Public here (same
        // reasoning as /api/v2/ws/user above: WS upgrade auth happens via
        // ?token= inside the handler, not the outer router auth layer) but
        // staff_ws_handler itself rejects non-staff-tier tokens.
        .route("/api/v2/ws/staff", get(super::ws::handler::staff_ws_handler))
        // Track A5: real-time market tick streaming, same hub-backed
        // pattern as the sockets above. Connects and stays open
        // regardless of whether TWELVEDATA_API_KEY is configured - see
        // markets/mod.rs's run_tick_stream_loop for what actually
        // publishes ticks to it.
        .route("/api/v2/ws/markets/:symbol", get(super::ws::handler::market_ws_handler))
        // AI-native Collaboration: real CRDT co-editing WebSocket
        .route("/api/v2/ws/collaboration", get(crate::collaboration_ws::collaboration_ws_handler))
        // Phase G integrations public webhooks
        .route("/api/v2/integrations/slack/webhook", post(integrations::slack::slack_webhook))
        .route("/api/v2/integrations/teams/webhook", post(integrations::teams::teams_webhook))
        // Internal Agent Endpoints
        .route("/internal/agent/register", post(super::agent::register_node))
        .route("/internal/agent/heartbeat", post(super::agent::receive_heartbeat))
        .route("/internal/agent/commands", get(super::agent::get_pending_commands))
        .route("/internal/agent/command-result", post(super::agent::receive_command_result))
        // Internal Ledger Endpoints
        .route("/internal/ledger/post", post(ledger::post_journal))
        .route("/internal/ledger/reverse", post(ledger::reverse_journal))
        .route("/internal/features/:feature_name/:entity_key", get(data_platform::get_feature_value))
        // W21: the only route for Senti's internal (team/platform) agents; service-account key + scopes, no user token
        .route("/internal/v2/agents/:key/invoke", post(agent_invocation::invoke_internal_agent))
        // M-Pesa Callbacks
        .route("/api/v2/mpesa/callback", post(payments::callback))
        .route("/api/v2/mpesa/result", post(payments::callback))
        // Phase 2 (infra roadmap): real Product/Usage/Feature/Tenant Analytics ingestion -
        // public deliberately, see analytics.rs::track's own header for why (pre-login
        // events matter too; Option<AuthUser> attaches identity when a real session exists).
        .route("/api/v2/analytics/track", post(analytics::track))
        .route("/api/v2/pricing", get(billing::list_pricing_tiers));

    // Protected routes — JWT required
    let protected = Router::new()
        // Auth management
        .route("/api/v2/auth/me",      get(auth::me))
        .route("/api/v2/auth/refresh", post(auth::refresh_token))
        .route("/api/v2/auth/logout",  post(auth::logout))
        // Layer 0 multi-workspace identity (#237/#251): list every
        // workspace (personal + business/institutional tenant
        // memberships) this login has, and mint a fresh tenant-scoped
        // token to switch the active one without re-authenticating.
        .route("/api/v2/auth/workspaces",        get(auth::list_workspaces))
        .route("/api/v2/auth/workspaces/switch", post(auth::switch_workspace))
        // Task #238: tenant workspace template/widget engine — see
        // migrations/20250101000067_tenant_workspace_widget_engine.sql
        // and handlers/workspace_config.rs. Business/institutional-tier
        // only (each handler rejects a personal-tier caller itself).
        .route("/api/v2/workspace/config",              get(workspace_config::get_workspace_config))
        .route("/api/v2/workspace/config",              patch(workspace_config::update_workspace_config))
        .route("/api/v2/workspace/widgets",              get(workspace_config::list_installed_widgets))
        .route("/api/v2/workspace/widgets",              post(workspace_config::install_widget))
        .route("/api/v2/workspace/widgets/:widget_key",  patch(workspace_config::update_widget))
        .route("/api/v2/workspace/widgets/:widget_key",  delete(workspace_config::uninstall_widget))
        .route("/api/v2/workspace/entities",             get(workspace_config::list_business_entities))
        .route("/api/v2/workspace/entities",             post(workspace_config::create_business_entity))
        // Task #239: template catalog + one-shot "apply a template"
        // (seeds gl_accounts + installs default widgets atomically).
        .route("/api/v2/business-templates",             get(workspace_config::list_business_templates))
        .route("/api/v2/workspace/layout-presets",       get(workspace_config::list_layout_presets))
        .route("/api/v2/workspace/layout-presets/:preset_key/apply", post(workspace_config::apply_layout_preset))
        .route("/api/v2/workspace/apply-template",       post(workspace_config::apply_template))
        // Task #240: core widget set wired to the real GL engine.
        // POS_GRID / QUOTATION_INVOICE / MPESA_RECONCILE(receipt):
        .route("/api/v2/workspace/ledger/sale",          post(ledger_widgets::record_sale))
        // DEBT_LEDGER (Kitabu cha Madeni payment):
        .route("/api/v2/workspace/ledger/debt-payment",  post(ledger_widgets::record_debt_payment))
        // PAYROLL_VIBARUA / general expense:
        .route("/api/v2/workspace/ledger/expense",       post(ledger_widgets::record_expense))
        // STOCK_COUNTER:
        .route("/api/v2/workspace/stock/adjust",         post(ledger_widgets::adjust_stock))
        // SHIFT_CASHDROP:
        .route("/api/v2/workspace/shift/cashdrop",       post(ledger_widgets::record_shift_cashdrop))
        // Semantic layer: a discoverable catalog of canonical business metrics - see
        // semantic_layer.rs's own header for the gap this closes.
        .route("/api/v2/metrics",              get(crate::semantic_layer::list_metrics))
        .route("/api/v2/metrics/:key/resolve", get(crate::semantic_layer::resolve_metric))
        // Task #241: "Other" business onboarding — questionnaire first,
        // real AI free-text synthesis as fallback, both alert Team
        // Centre via customer_success_signals.
        .route("/api/v2/workspace/synthesize/questionnaire", post(template_synthesis::questionnaire_synthesize))
        .route("/api/v2/workspace/synthesize/freetext",       post(template_synthesis::freetext_synthesize))
        // Task #242: capacity gating + Business -> Institutional handoff.
        .route("/api/v2/workspace/ledger/summary",     get(workspace_config::get_ledger_summary))
        .route("/api/v2/workspace/capacity",           get(workspace_config::get_capacity_status))
        .route("/api/v2/workspace/migration/export",   post(workspace_config::export_for_migration))
        // Task #243/#247: branches CRUD + teller/branch till reconciliation.
        .route("/api/v2/institutional/branches",             get(branches_handler::list_branches))
        .route("/api/v2/institutional/branches",             post(branches_handler::create_branch))
        .route("/api/v2/institutional/branches/:branch_id",  patch(branches_handler::update_branch))
        .route("/api/v2/institutional/branches/:branch_id/teller-summary", get(branches_handler::teller_branch_summary))
        // Geographic (task #330): real haversine nearest-branch search
        // over branches.latitude/longitude, previously non-existent.
        .route("/api/v2/institutional/branches/nearest", get(branches_handler::nearest_branches))
        // Task #246: Loan Origination System.
        .route("/api/v2/institutional/loans/applications",             post(loan_origination::submit_application))
        .route("/api/v2/institutional/loans/applications",             get(loan_origination::list_applications))
        .route("/api/v2/institutional/loans/applications/:application_id/decision", patch(loan_origination::record_decision))
        // Task #353/#354 — model risk: fairness audits + adverse-action notices
        .route("/api/v2/institutional/loans/fairness-audit",         post(loan_fairness::run_fairness_audit))
        .route("/api/v2/institutional/loans/fairness-audit/history", get(loan_fairness::list_fairness_audits))
        .route("/api/v2/institutional/loans/applications/:application_id/adverse-action-notice", get(loan_fairness::get_adverse_action_notice))
        // Step-up Auth
        .route("/api/v2/auth/step-up/challenge", post(auth::step_up_challenge))
        .route("/api/v2/auth/step-up/verify",    post(auth::step_up_verify))
        // Self-service Settings surface (apps/web/personal redesign) -
        // real user_memory/user_sessions/notification_prefs, scoped to
        // the caller only (see me.rs's own header for what's real here).
        .route("/api/v2/me/memory",              get(crate::me::get_memory).patch(crate::me::update_memory).delete(crate::me::clear_memory))
        .route("/api/v2/me/sessions",             get(crate::me::list_my_sessions))
        .route("/api/v2/me/sessions/:session_id", delete(crate::me::revoke_my_session))
        .route("/api/v2/me/notification-prefs",   get(crate::me::get_notification_prefs).put(crate::me::set_notification_pref))
        .route("/api/v2/me/transactions",         get(crate::me::list_transactions).post(crate::me::create_transaction))
        .route("/api/v2/me/transactions/summary", get(crate::me::transaction_summary))
        .route("/api/v2/me/export",                get(crate::me::export_my_data))
        .route("/api/v2/me/delete-account",         post(crate::me::delete_my_account))
        .route("/api/v2/me/passkeys",              get(crate::me::list_my_passkeys))
        .route("/api/v2/me/passkeys/:created_at",  delete(crate::me::delete_my_passkey))
        // Developer keys & webhooks
        .route("/api/v2/developer/keys", get(developer::list_api_keys).post(developer::create_api_key))
        .route("/api/v2/developer/keys/:key_id", delete(developer::revoke_api_key))
        .route("/api/v2/developer/webhooks", get(developer::list_webhooks).post(developer::create_webhook))
        .route("/api/v2/developer/webhooks/:endpoint_id", delete(developer::delete_webhook))
        .route("/api/v2/developer/webhooks/:endpoint_id/rotate-secret", post(developer::rotate_webhook_secret))
        .route("/api/v2/developer/usage", get(developer::get_usage_stats))
        // Customer Analytics (task #326): real tenant usage rollup over
        // the PRODUCT_EVENTS kafka_event_log write path (analytics.rs's
        // track()), which previously had no read side at all.
        .route("/api/v2/analytics/usage",  get(analytics::usage_summary))
        // Query endpoints
        .route("/api/v2/personal/process",
               post(query::process_personal))
        .route("/api/v2/business/process",
               post(query::process_business))
        .route("/api/v2/institutional/process",
               post(query::process_institutional))
        .route("/api/v2/feedback",
               post(query::submit_feedback))
        // Chat threads
        .route("/api/v2/chat/thread", post(chat::create_thread).get(chat::list_threads))
        .route("/api/v2/chat/thread/:thread_id", get(chat::get_thread).delete(chat::archive_thread).patch(chat::rename_thread))
        .route("/api/v2/chat/thread/:thread_id/regenerate", post(chat::regenerate_last_message))
        .route("/api/v2/chat/message", post(chat::send_message))
        .route("/api/v2/chat/message/:message_id", patch(chat::edit_message))
        .route("/api/v2/chat/search", get(crate::me::search_chat))
        // Documents
        .route("/api/v2/documents/upload", post(documents::upload_document))
        .route("/api/v2/documents", get(documents::list_documents))
        // Tasks
        .route("/api/v2/tasks", get(tasks::list_tasks))
        .route("/api/v2/tasks/:task_id/approve", post(tasks::approve_task))
        .route("/api/v2/tasks/:task_id/reject", post(tasks::reject_task))
        // Admin Capabilities
        .route("/api/v2/admin/capabilities/reload", post(auth::reload_capabilities))
        // Cluster management admin endpoints
        .route("/api/v2/admin/nodes", get(super::agent::list_nodes))
        .route("/api/v2/admin/dispatch", post(super::agent::dispatch_command))

        // ── TEAM MANAGEMENT ───────────────────────────────────────────
        .route("/api/v2/team/members",                  post(team::invite_member))
        .route("/api/v2/team/members",                  get(team::list_members))
        .route("/api/v2/team/members/:id/roles",        post(team::assign_role))
        .route("/api/v2/team/members/:id/roles/:key",   delete(team::revoke_role))
        .route("/api/v2/team/teams",                    get(team::list_teams).post(team::create_team))
        .route("/api/v2/team/teams/:id",                patch(team::update_team))
        .route("/api/v2/team/members/:id/team",         put(team::set_member_team))
        .route("/api/v2/team/roles",                    get(team::list_roles))

        // ── JIT ACCESS ────────────────────────────────────────────────
        .route("/api/v2/team/jit-requests",             post(team::request_jit_access))
        .route("/api/v2/team/jit-requests/:id/approve", post(team::approve_jit))

        // ── ADMIN CONTROL PANEL ENDPOINTS ─────────────────────────────
        // Dashboard & System
        .route("/api/v2/admin/service-accounts",        post(service_accounts::create_service_account).get(service_accounts::list_service_accounts))
        .route("/api/v2/admin/service-accounts/:id/revoke", post(service_accounts::revoke_service_account))
        .route("/api/v2/admin/dashboard",               get(admin::get_dashboard))
        .route("/api/v2/admin/system/health",           get(admin::get_system_health))
        .route("/api/v2/admin/services/health",         get(admin::get_system_health))

        // Tenants
        .route("/api/v2/admin/tenants",                 get(admin::list_tenants).post(admin::create_tenant))
        .route("/api/v2/admin/tenants/:id",             get(admin::get_tenant).patch(admin::update_tenant))
        .route("/api/v2/admin/tenants/:id/control-plane", get(admin::get_tenant_control_plane))
        .route("/api/v2/admin/tenants/:id/suspend",     post(admin::suspend_tenant))
        .route("/api/v2/admin/tenants/:id/reactivate",   post(admin::reactivate_tenant))

        // Users
        .route("/api/v2/admin/users",                   get(admin::list_all_users))
        .route("/api/v2/admin/users/:hash",             get(admin::get_user))
        .route("/api/v2/admin/users/:hash/suspend",     post(admin::suspend_user))
        .route("/api/v2/admin/users/:hash/force-password-reset", post(admin::force_password_reset))

        // Billing & Revenue
        .route("/api/v2/admin/subscriptions",           get(admin::list_subscriptions))
        .route("/api/v2/admin/billing/revenue",         get(admin::get_revenue))

        // Incidents
        .route("/api/v2/admin/incidents",               get(admin::list_incidents).post(admin::create_incident))
        .route("/api/v2/admin/incidents/:id",           patch(admin::update_incident))

        // Security
        .route("/api/v2/admin/security/events",         get(admin::list_security_events))
        .route("/api/v2/admin/security/sessions",       get(admin::list_sessions))
        .route("/api/v2/admin/security/sessions/:id",   delete(admin::force_logout))
        .route("/api/v2/admin/security/certificates",   get(admin::list_certificates))

        // Compliance
        .route("/api/v2/admin/compliance/dashboard",    get(admin::compliance_dashboard))
        .route("/api/v2/admin/compliance/consent",      get(admin::list_consent_records))
        .route("/api/v2/admin/compliance/legal-holds",  get(admin::list_legal_holds))
        .route("/api/v2/admin/compliance/retention",    get(admin::list_retention_policies))
        .route("/api/v2/admin/compliance/evidence",     get(admin::list_evidence_vault))
        .route("/api/v2/admin/compliance/regulator-export", post(admin::generate_regulator_export))

        // Kill Switches & Config
        .route("/api/v2/admin/kill-switches",           get(admin::list_kill_switches))
        .route("/api/v2/admin/kill-switch",             post(admin::toggle_kill_switch))
        .route("/api/v2/admin/config",                  get(admin::get_config))
        .route("/api/v2/admin/config/:key",             patch(admin::update_config))

        // ERP Oversight
        .route("/api/v2/admin/erp/connections",         get(admin::list_erp_connections_admin))

        // Payments
        .route("/api/v2/admin/payments/dashboard",      get(admin::payment_dashboard))
        .route("/api/v2/admin/payments",                get(admin::list_payments))

        // Branch-scoped RBAC + rollup reporting (task #211)
        .route("/api/v2/admin/branches/rollup",         get(admin::branch_rollup))

        // Markets
        .route("/api/v2/admin/markets/status",          get(admin::markets_status))

        // Docgen
        .route("/api/v2/admin/docgen/queue",            get(admin::docgen_queue))

        // Notifications
        .route("/api/v2/admin/notifications/log",       get(admin::notification_log))

        // Workflows
        .route("/api/v2/admin/workflow-rules",          get(admin::list_workflow_rules))
        .route("/api/v2/admin/workflow-rules/:id",      patch(admin::toggle_workflow_rule))

        // Scheduled Jobs
        .route("/api/v2/admin/scheduled-jobs",          get(admin::list_scheduled_jobs))
        .route("/api/v2/admin/scheduled-jobs/:id",      patch(admin::toggle_scheduled_job))
        .route("/api/v2/admin/scheduled-jobs/:id/trigger", post(admin::trigger_scheduled_job))

        // Kafka
        .route("/api/v2/admin/kafka/topics",            get(admin::kafka_topics))
        .route("/api/v2/admin/kafka/groups",            get(admin::kafka_groups))

        // Database
        .route("/api/v2/admin/database/status",         get(admin::db_status))
        .route("/api/v2/admin/database/migrations",     get(admin::db_migrations))
        .route("/api/v2/admin/database/slow-queries",   get(admin::db_slow_queries))

        // ── PROVIDER / CLOUD ──────────────────────────────────────────
        .route("/api/v2/admin/providers",               get(admin::list_providers))
        .route("/api/v2/admin/providers/:id/nodes",     get(admin::provider_nodes))
        .route("/api/v2/admin/providers/:id/cost",      get(admin::provider_cost))
        // Phase 2 (infra roadmap): real AI Cost Tracker - see admin.rs::ai_cost's own header.
        .route("/api/v2/admin/ai-cost",                 get(admin::ai_cost))

        // ── FEATURE FLAGS ─────────────────────────────────────────────
        .route("/api/v2/admin/flags",                   get(admin::list_flags))
        .route("/api/v2/admin/flags/:key",              patch(admin::update_flag))

        // ── ANNOUNCEMENTS ─────────────────────────────────────────────
        .route("/api/v2/admin/announcements",           post(admin::create_announcement))
        .route("/api/v2/admin/announcements",           get(admin::list_announcements))
        .route("/api/v2/admin/announcements/:id",       delete(admin::retract_announcement))

        // ── CHANGELOG ─────────────────────────────────────────────────
        .route("/api/v2/admin/changelog",               get(admin::list_changelog))
        .route("/api/v2/admin/changelog",               post(admin::add_changelog_entry))

        // ── AUDIT CHAIN ───────────────────────────────────────────────
        .route("/api/v2/admin/audit/verify",            get(admin::verify_audit_chain))
        .route("/api/v2/admin/audit/log",               get(admin::list_audit_chain_log).post(admin::append_audit_entry))

        // ── STAFF SESSIONS / PASSKEYS (#222) ─────────────────────────
        // Registered under /api/v2/admin/* so require_staff_middleware
        // covers them automatically - reuses the exact same state.webauthn
        // instance the personal-tier passkey flow uses (see
        // auth/staff.rs's module doc for why a second RP config isn't
        // warranted).
        .route("/api/v2/admin/staff/sessions",                  get(crate::auth::staff::list_staff_sessions))
        .route("/api/v2/admin/staff/sessions/:id",              delete(crate::auth::staff::revoke_staff_session))
        .route("/api/v2/admin/staff/passkeys",                  get(crate::auth::staff::list_staff_passkeys))
        .route("/api/v2/admin/staff/passkeys/:created_at",      delete(crate::auth::staff::delete_staff_passkey))
        .route("/api/v2/admin/staff/passkeys/register/start",   post(crate::auth::staff::staff_passkey_register_start))
        .route("/api/v2/admin/staff/passkeys/register/complete", post(crate::auth::staff::staff_passkey_register_complete))
        // Model registry
        .route("/api/v2/admin/models",              get(enterprise::model_registry::list_models))
        .route("/api/v2/admin/models",              post(enterprise::model_registry::register_model))
        .route("/api/v2/admin/models/:id/promote",  post(enterprise::model_registry::promote_model))
        // A/B testing
        .route("/api/v2/admin/ab_tests",            post(enterprise::model_registry::create_ab_test))
        .route("/api/v2/admin/ab_tests/:id/start",  post(enterprise::model_registry::start_ab_test))
        .route("/api/v2/admin/ab_tests/:id/stats",  get(enterprise::model_registry::ab_test_stats))
        // Human review queue
        .route("/api/v2/admin/review",              get(enterprise::review_queue::list_review_queue))
        .route("/api/v2/admin/review/:id/claim",    post(enterprise::review_queue::claim_review))
        .route("/api/v2/admin/review/:id/resolve",  post(enterprise::review_queue::resolve_review))
        // Feedback
        .route("/api/v2/admin/feedback",            post(enterprise::review_queue::submit_feedback))
        // Compliance
        .route("/api/v2/admin/watchlist",           get(compliance::watchlist::list_watchlist_hits))
        .route("/api/v2/admin/watchlist/:id",       post(compliance::watchlist::resolve_watchlist_hit))
        .route("/api/v2/admin/export/regulator",    post(compliance::watchlist::export_regulator_package))
        .route("/api/v2/admin/sanctions-watchlist", post(compliance::watchlist::add_sanctions_entry).get(compliance::watchlist::list_sanctions_entries))
        .route("/api/v2/consent",                   post(compliance::record_consent))
        .route("/api/v2/consent/:user_id",          get(compliance::get_user_consent))
        .route("/api/v2/legal-hold",                post(compliance::create_legal_hold))
        .route("/api/v2/data-retention",            post(compliance::set_retention_policy))
        .route("/api/v2/data-retention/:type",      get(compliance::get_retention_policy))
        .route("/api/v2/data-retention/sweep",      post(compliance::trigger_retention_sweep))
        .route("/api/v2/data-governance/defaults",  get(compliance::list_governance_defaults))
        // CDD/EDD onboarding
        .route("/api/v2/onboarding",                 post(compliance::start_onboarding))
        .route("/api/v2/onboarding/:id",              get(compliance::get_onboarding))
        .route("/api/v2/onboarding/:id/documents",    post(compliance::mark_documents_submitted))
        .route("/api/v2/onboarding/:id/assess",       post(compliance::assess_risk))
        .route("/api/v2/onboarding/:id/decide",       post(compliance::decide_onboarding))
        // Compliance case management
        .route("/api/v2/compliance/cases",            post(compliance::create_case).get(compliance::list_cases))
        .route("/api/v2/compliance/cases/:id/assign", post(compliance::assign_case))
        .route("/api/v2/compliance/cases/:id/notes",  post(compliance::add_case_note).get(compliance::list_case_notes))
        .route("/api/v2/compliance/cases/:id/close",  post(compliance::close_case))
        // Compliance evidence vault (Layer 13, task #165 fix - the real
        // write/verify/query paths evidence_vault's schema never had)
        .route("/api/v2/compliance/evidence",              post(compliance::upload_evidence))
        .route("/api/v2/compliance/evidence/expiring",      get(compliance::list_expiring_evidence))
        .route("/api/v2/compliance/evidence/:id/verify",    post(compliance::verify_evidence))
        .route("/api/v2/compliance/cases/:id/evidence",     get(compliance::list_case_evidence))
        // Chronos time policies (Track 2 Wave 0.4)
        .route("/api/v2/chronos/org-time-policy",  get(chronos_policy::get_org_time_policy).post(chronos_policy::set_org_time_policy))
        .route("/api/v2/chronos/user-time-profile", get(chronos_policy::get_user_time_profile).post(chronos_policy::set_user_time_profile))
        // Final Remediation Part 1: real HTTP surface over platform/chronos's
        // already-real business_day.rs, closing brain/shujaa's temporal
        // reasoning placeholder-datetime gap.
        .route("/api/v2/chronos/business-day",      get(chronos_policy::get_business_day))
        .route("/api/v2/chronos/add-business-days", get(chronos_policy::get_add_business_days))
        // Knowledge Graph first slice (Track 2 Wave 1.7)
        .route("/api/v2/kg/entities",              post(knowledge_graph::create_entity))
        .route("/api/v2/kg/entities/:id",          get(knowledge_graph::get_entity))
        .route("/api/v2/kg/entities/:id/neighbors", get(knowledge_graph::get_neighbors))
        .route("/api/v2/kg/relationships",         post(knowledge_graph::create_relationship))
        .route("/api/v2/kg/path/:from_id/:to_id",  get(knowledge_graph::find_path))
        // Feature Flags evaluation (Track 2 Wave 2.14)
        .route("/api/v2/feature-flags/:key/evaluate", get(feature_flags::evaluate_flag))
        .route("/api/v2/admin/feature-flags/usage",   get(feature_flags::flag_usage_stats))
        // Universal Search first slice (Track 2 Wave 2.16)
        .route("/api/v2/search",                     get(universal_search::search))
        .route("/api/v2/search/zero-results",        get(universal_search::list_zero_result_queries))
        // Response Composer + Artifact Engine (Track 2 Wave 2.11)
        .route("/api/v2/compose/bundles",            get(response_composer::list_bundles))
        .route("/api/v2/compose/:bundle_name",       post(response_composer::compose))
        .route("/api/v2/ui-runtime/blocks",          post(ui_runtime::render_blocks))
        .route("/api/v2/ui-runtime/compose/:bundle_name", post(ui_runtime::render_composition))
        .route("/api/v2/notification-center",             get(notification_center::list_grouped))
        .route("/api/v2/notification-center/unread-count", get(notification_center::unread_count))
        .route("/api/v2/notification-center/read-all",     post(notification_center::mark_all_read))
        .route("/api/v2/notification-center/:id/read",     post(notification_center::mark_read))
        // Layer 10 — real agent execution: the 404 real agent
        // definitions' first live, reachable invocation path.
        .route("/api/v2/agents/:key",                      get(agent_invocation::get_agent_definition))
        .route("/api/v2/agents/:key/invoke",                post(agent_invocation::invoke_agent))
        .route("/api/v2/agents/route",                      post(agent_invocation::route_agents))
        .route("/api/v2/agents/schedules",                  post(crate::agent_scheduler::create_agent_schedule).get(crate::agent_scheduler::list_agent_schedules))
        .route("/api/v2/agents/schedules/:id",              delete(crate::agent_scheduler::disable_agent_schedule))
        .route("/api/v2/agents/approvals/:request_id/execute", post(crate::agent_governance::execute_approved_tool))
        // W24/W10: mission dispatch (one agent or a swarm), on demand through the governed invoke path
        .route("/api/v2/missions",                          post(crate::agent_missions::dispatch_mission).get(crate::agent_missions::list_missions))
        .route("/api/v2/missions/:id",                      get(crate::agent_missions::get_mission))
        .route("/api/v2/missions/:id/cancel",               post(crate::agent_missions::cancel_mission))
        // Reliability (task #322): real Cloud SQL replica-promotion trigger,
        // closing disaster_recovery.md's manual runbook step 2. Gated to
        // superadmin/sre/cto staff roles inside the handler itself.
        .route("/api/v2/ops/failover/promote-replica",       post(ops::failover::trigger_replica_promotion))
        // MLOps (task #349): real drift detection over ai_inference_log.
        .route("/api/v2/admin/ai-drift/:worker/baseline", post(ai_drift::capture_baseline))
        .route("/api/v2/admin/ai-drift/:worker/check",    get(ai_drift::check_drift))
        .route("/api/v2/admin/ai-drift/:worker/alerts",   get(ai_drift::list_drift_alerts))
        // Automation & Workflow Engine (Track 2 Wave 2.12)
        .route("/api/v2/workflows",                  post(workflows::start_workflow))
        .route("/api/v2/workflows/:id",               get(workflows::get_workflow))
        .route("/api/v2/workflows/:id/advance",       post(workflows::advance_workflow))
        // Automation (task #328): real cron trigger for generic workflow
        // definitions, mirroring scheduled_goals' Recurrence-based loop.
        .route("/api/v2/workflows/schedules",                    get(workflows::list_workflow_schedules).post(workflows::create_workflow_schedule))
        .route("/api/v2/workflows/schedules/:schedule_id/disable", post(workflows::disable_workflow_schedule))
        // Planning & Execution Engine (Track 2 Wave 2.13)
        .route("/api/v2/goals",                      post(planning::create_goal))
        .route("/api/v2/goals/:id",                   get(planning::get_goal))
        .route("/api/v2/goals/:id/execute-next",      post(planning::execute_next_step))
        // Layer 13 fix (task #164): real checkpoint trail via
        // swarms/missions::CheckpointSystem, the delegation
        // planning/CHARTER.md always specified.
        .route("/api/v2/goals/:id/checkpoints",       get(planning::get_goal_checkpoints))
        // World Model first slice (Track 2 Wave 3.18)
        .route("/api/v2/world-model/schemas/:entity_type/validate", post(world_model::validate_entity_schema))
        .route("/api/v2/world-model/entities/:entity_id/chain/:relationship_type", get(world_model::inferred_ownership_chain))
        // World Model ontology/taxonomy extension (Track 2 [AI/LLM Infrastructure] #2)
        .route("/api/v2/world-model/relationships/validate", post(world_model::validate_relationship_endpoint))
        // Finance Data Lakehouse (Track 2 [Data/Analytics] #2)
        .route("/api/v2/finance-lakehouse/revenue/daily",         get(finance_lakehouse::daily_net_position))
        .route("/api/v2/finance-lakehouse/by-source/:period",     get(finance_lakehouse::monthly_by_source))
        .route("/api/v2/finance-lakehouse/by-account-type/:period", get(finance_lakehouse::monthly_by_account_type))
        .route("/api/v2/finance-lakehouse/sync",                  post(finance_lakehouse::trigger_sync))
        // BI (task #329): real CSV export, previously only PDF/PPTX/ZIP
        // existed anywhere in this codebase (docgen.rs's fixed templates).
        .route("/api/v2/finance-lakehouse/revenue/daily/csv",         get(finance_lakehouse::daily_net_position_csv))
        .route("/api/v2/finance-lakehouse/by-source/:period/csv",     get(finance_lakehouse::monthly_by_source_csv))
        .route("/api/v2/finance-lakehouse/by-account-type/:period/csv", get(finance_lakehouse::monthly_by_account_type_csv))
        // Chronos Time-Travel / Replay (Track 2 [DevOps/Security] #4)
        .route("/api/v2/chronos/accounts/:account_id/balance-as-of", get(chronos_time_travel::account_balance_as_of))
        .route("/api/v2/chronos/snapshot",                            get(chronos_time_travel::business_snapshot_as_of))
        .route("/api/v2/chronos/changes-since",                       get(chronos_time_travel::changes_since))
        // Unified Model/Prompt/Capability Registry (Track 2 [AI/LLM Infrastructure] #8)
        .route("/api/v2/registry/entries",           post(unified_registry::register_entry))
        .route("/api/v2/registry/search",            get(unified_registry::search))
        .route("/api/v2/registry/kind/:kind",         get(unified_registry::list_by_kind))
        // Decision Engine (Track 2 Wave 3.20)
        .route("/api/v2/decisions/rank",              post(decision_engine_api::rank_candidates))
        // Track 2 [Backend] #52 — Trust & Explainability Layer
        .route("/api/v2/trust/assess",                 post(explainability_api::assess_trust))
        // Track 2 [AI/LLM Infrastructure] #61 — Identity Graph
        .route("/api/v2/identity/resolve",               post(identity_graph::resolve))
        .route("/api/v2/identity/clusters/:cluster_id",   get(identity_graph::get_cluster))
        .route("/api/v2/identity/needs-review",            get(identity_graph::list_needs_review))
        // Track 2 [AI/LLM Infrastructure] #53 — Simulation Engine / Digital Twin
        .route("/api/v2/digital-twin/project",              post(digital_twin::project_scenarios))
        // Layer 6 #69 — Sentinel alerts/responses/playbooks
        .route("/api/v2/sentinel/alerts",                     post(sentinel_operations::create_alert).get(sentinel_operations::list_open_alerts))
        .route("/api/v2/sentinel/alerts/:alert_id",             patch(sentinel_operations::update_alert))
        .route("/api/v2/sentinel/playbooks/start",                post(sentinel_operations::start_playbook_run))
        .route("/api/v2/sentinel/playbooks/runs/:run_id/advance",  post(sentinel_operations::advance_playbook_step))
        // Final Remediation Part 3 (task #167): closes the real gap that
        // cyber_risk/insider_risk detectors had zero callers, plus real
        // cross-domain correlation and sequence-anomaly detection.
        .route("/api/v2/sentinel/operations/run-detections",  post(sentinel_operations::run_operations_detections))
        .route("/api/v2/sentinel/correlation",                 get(sentinel_operations::cross_domain_correlation))
        .route("/api/v2/sentinel/sequence-anomalies",           get(sentinel_operations::detect_sequence_anomalies))
        // Digital Workers first persona (Track 2 Wave 3.21)
        .route("/api/v2/digital-workers",              get(digital_workers::list_personas))
        .route("/api/v2/digital-workers/:key",         get(digital_workers::get_persona))
        .route("/api/v2/digital-workers/:key/goals",   post(digital_workers::start_persona_goal))
        // Final Remediation Part 6 (task #168): scheduled/cron persona goals
        .route("/api/v2/scheduler/goals",                    get(scheduled_goals::list_scheduled_goals).post(scheduled_goals::create_scheduled_goal))
        .route("/api/v2/scheduler/goals/:schedule_id/disable", post(scheduled_goals::disable_scheduled_goal))
        // Company Memory first slice (Track 2 Wave 3.22)
        .route("/api/v2/company-memory",               get(company_memory::list_memory_entities))
        .route("/api/v2/company-memory/decisions/:id/link", post(company_memory::link_decision))
        .route("/api/v2/company-memory/articles/:id/link",  post(company_memory::link_knowledge_article))
        // Senti Sentinel monitoring/detections slice (Track 2 Wave 3.23)
        .route("/api/v2/sentinel/run-detections",      post(sentinel::run_detections))
        // Countercheck Engine (Phase 11): the Issues Found queue and conversational counterchecking
        .route("/api/v2/countercheck/run",              post(countercheck::run_checks))
        .route("/api/v2/countercheck/findings",         get(countercheck::list_findings))
        .route("/api/v2/countercheck/findings/:id",     patch(countercheck::update_finding))
        .route("/api/v2/countercheck/findings/:id/fix", post(countercheck::apply_fix))
        .route("/api/v2/countercheck/assess",           post(countercheck::assess))
        // Staff dashboards (phases 5-9); /admin/ is staff-only by prefix
        .route("/api/v2/admin/connectors",           get(platform_ops::list_connectors).post(platform_ops::save_connector))
        .route("/api/v2/admin/connectors/:key",      delete(platform_ops::delete_connector))
        .route("/api/v2/admin/connectors/:key/sync", post(platform_ops::sync_connector))
        .route("/api/v2/admin/ci-runs",              get(platform_ops::ci_runs))
        .route("/api/v2/admin/roadmap",              get(platform_ops::roadmap).post(platform_ops::add_roadmap_item))
        .route("/api/v2/admin/roadmap/:id",          patch(platform_ops::update_roadmap_item))
        .route("/api/v2/admin/support/tickets",      get(platform_ops::ticket_queue))
        .route("/api/v2/admin/support/tickets/:id",  patch(platform_ops::update_ticket))
        .route("/api/v2/admin/data-quality",         get(platform_ops::data_quality))
        .route("/api/v2/admin/ai-quality",           get(platform_ops::ai_quality))
        .route("/api/v2/admin/financial-intelligence", get(platform_ops::financial_intelligence))
        .route("/api/v2/admin/client-errors",        get(client_errors::list))
        .route("/api/v2/client-errors",              post(client_errors::report))
        .route("/api/v2/support/tickets",            get(platform_ops::my_tickets).post(platform_ops::open_ticket))
        .route("/api/v2/announcements",              get(platform_ops::my_announcements))
        // O-4: what a rate move does to this workspace, in shillings
        .route("/api/v2/business/fx-impact", get(fx_impact::fx_impact))
        // Company records and knowledge vault (Phase 12)
        .route("/api/v2/records", get(records::list_records).post(records::create_record)
               .layer(axum::extract::DefaultBodyLimit::max(records::MAX_UPLOAD_BODY)))
        .route("/api/v2/records/:id", get(records::get_record).patch(records::update_record).delete(records::delete_record))
        .route("/api/v2/records/:id/versions",
               post(records::add_version).layer(axum::extract::DefaultBodyLimit::max(records::MAX_UPLOAD_BODY)))
        .route("/api/v2/records/:id/versions/:version/download", get(records::download_version))
        .route("/api/v2/records/:id/checkout", post(records::checkout))
        .route("/api/v2/records/:id/release",  post(records::release))
        .route("/api/v2/records/:id/hold",     post(records::set_hold))
        // Trust score (Phase 13), staff only by the /admin/ prefix
        .route("/api/v2/admin/trust/accounts",          get(trust::list_accounts))
        .route("/api/v2/admin/trust/accounts/:user",    get(trust::get_account))
        .route("/api/v2/admin/trust/accounts/:user/adjust", post(trust::adjust_account))
        // Continuous Learning System (Track 2 Wave 3.26)
        .route("/api/v2/rule-candidates",              post(continuous_learning::propose_rule).get(continuous_learning::list_rule_candidates))
        .route("/api/v2/rule-candidates/:id/advance",  post(continuous_learning::advance_rule))
        // Open Items follow-up — the real automatic learning loop
        .route("/api/v2/rule-candidates/observe",       post(continuous_learning::record_correction))
        .route("/api/v2/rule-candidates/active/:source_type", get(continuous_learning::check_active_rules))
        // Wave 5 — Plugin SDK (now validated + event-logged against
        // core::pack_common - Open Items: packs/pack_common/)
        .route("/api/v2/plugins",                      post(plugin_sdk::install_plugin).get(plugin_sdk::list_plugins))
        .route("/api/v2/plugins/marketplace",           get(plugin_sdk::list_marketplace_plugins))
        .route("/api/v2/plugins/:id",                  get(plugin_sdk::get_plugin).patch(plugin_sdk::update_plugin_config).delete(plugin_sdk::uninstall_plugin))
        .route("/api/v2/plugins/:id/activate",          post(plugin_sdk::activate_plugin))
        .route("/api/v2/plugins/:id/deactivate",        post(plugin_sdk::deactivate_plugin))
        .route("/api/v2/plugins/:id/publish",           post(plugin_sdk::publish_plugin))
        .route("/api/v2/plugins/:id/history",           get(plugin_sdk::plugin_history))
        // Wave 5 — Semantic Command System
        .route("/api/v2/commands/resolve",             post(semantic_commands::resolve_command))
        .route("/api/v2/commands",                     post(semantic_commands::register_command))
        // Wave 5 — AI Studio
        .route("/api/v2/studio/agents",                 post(ai_studio::create_agent).get(ai_studio::list_agents))
        .route("/api/v2/studio/agents/:id",              get(ai_studio::get_agent).patch(ai_studio::update_agent).delete(ai_studio::deactivate_agent))
        .route("/api/v2/studio/agents/:id/test",         post(ai_studio::test_agent))
        .route("/api/v2/studio/agents/:id/invoke",       post(ai_studio::invoke_studio_agent))
        // Wave 5 — AI-native Collaboration (presence first slice)
        .route("/api/v2/collaboration/:artifact_ref/presence", post(collaboration::update_presence).get(collaboration::get_presence))
        .route("/api/v2/collaboration/:artifact_ref/edits",    post(collaboration::add_edit_log_entry).get(collaboration::list_edit_log))
        .route("/api/v2/collaboration/:artifact_ref/conflicts", get(collaboration::detect_conflicts))
        .route("/api/v2/collaboration/edits/:id/resolve",       post(collaboration::resolve_edit_log_entry))
        // Wave 5 — Business Units / Branch Management
        .route("/api/v2/business-units",                post(business_units::create_unit).get(business_units::list_units))
        .route("/api/v2/business-units/tree",           get(business_units::get_unit_tree))
        .route("/api/v2/business-units/:id",            patch(business_units::update_unit).delete(business_units::deactivate_unit))
        .route("/api/v2/business-units/:id/members",    post(business_units::assign_member).get(business_units::list_unit_members))
        .route("/api/v2/business-units/:id/members/:user_hash", delete(business_units::remove_member))
        // Layer 8 #94 — GraphQL surface (schema attached as an
        // Extension layer below, outside this Router<AppState>, since
        // Claims-gated auth already applies to every route in this
        // `protected` block).
        .route("/api/v2/graphql",                        get(crate::graphql::graphql_playground).post(crate::graphql::graphql_handler))
        // Wave 6 — Data Platform subsystem
        .route("/api/v2/data-catalog",                  post(data_platform::register_dataset).get(data_platform::list_datasets))
        .route("/api/v2/data-catalog/:id/quality-checks", post(data_platform::add_quality_check))
        .route("/api/v2/data-catalog/quality-checks/:id/run", post(data_platform::run_quality_check))
        .route("/api/v2/data-catalog/:id/schema",            post(data_platform::update_dataset_schema).get(data_platform::list_schema_versions))
        // Data Platform: backup/DR job status registry
        .route("/api/v2/data-platform/backup-jobs",           post(data_platform::start_backup_job).get(data_platform::list_backup_jobs))
        .route("/api/v2/data-platform/backup-jobs/:id/complete", post(data_platform::complete_backup_job))
        // Data Platform completion: key rotation, ETL/ELT, feature store, data-sharing consent
        .route("/api/v2/data-platform/key-rotations",         post(data_platform::record_key_rotation).get(data_platform::list_key_rotations))
        .route("/api/v2/data-platform/pipeline-jobs",          post(data_platform::start_pipeline_job).get(data_platform::list_pipeline_jobs))
        .route("/api/v2/data-platform/pipeline-jobs/:id/complete", post(data_platform::complete_pipeline_job))
        .route("/api/v2/data-platform/features",               post(data_platform::register_feature).get(data_platform::list_features))
        .route("/api/v2/data-platform/features/volatility/compute", post(data_platform::compute_volatility_feature))
        .route("/api/v2/data-platform/datasets",               post(data_platform::register_dataset_version).get(data_platform::list_dataset_versions))
        .route("/api/v2/data-platform/embedding-models",       get(data_platform::list_embedding_models))
        .route("/api/v2/data-platform/benchmark-runs",         get(data_platform::list_benchmark_runs))
        .route("/api/v2/data-platform/benchmark-runs/compare", get(data_platform::compare_benchmark_runs))
        .route("/api/v2/settlement/run",     post(settlement::run_settlement_batch))
        .route("/api/v2/settlement/batches", get(settlement::list_settlement_batches))
        .route("/api/v2/settlement/batches/:id/reconcile", post(settlement::reconcile_settlement_batch))
        .route("/api/v2/reconciliation/bank-statement/import", post(reconciliation::import_bank_statement))
        .route("/api/v2/reconciliation/bank-statement/run",    post(reconciliation::run_bank_reconciliation))
        .route("/api/v2/reconciliation/bank-statement/unmatched", get(reconciliation::list_unmatched_lines))
        .route("/api/v2/reconciliation/bank-statement/:id/match", post(reconciliation::manual_match_line))
        .route("/api/v2/billing/invoice", post(billing::generate_invoice_for_subscription))
        .route("/api/v2/billing/history", get(billing::list_billing_history))
        .route("/api/v2/billing/subscription/cancel", post(billing::cancel_subscription))
        .route("/api/v2/data-platform/sharing-requests",       post(data_platform::request_data_sharing).get(data_platform::list_sharing_requests))
        .route("/api/v2/data-platform/sharing-requests/:id/consent", post(data_platform::consent_to_sharing))
        .route("/api/v2/data-platform/sharing-requests/:id/deny",    post(data_platform::deny_sharing))
        // Wave 6 — Governance Center + jurisdictions
        .route("/api/v2/governance/jurisdiction-rules", post(governance::add_jurisdiction_rule).get(governance::list_jurisdiction_rules))
        .route("/api/v2/governance/check-policy",       post(governance::check_policy))
        // Task #352 — risk register + change management
        .route("/api/v2/admin/governance/risks",           post(governance::create_risk).get(governance::list_risks))
        .route("/api/v2/admin/governance/risks/:id",        patch(governance::update_risk))
        .route("/api/v2/admin/governance/changes",          post(governance::create_change_request).get(governance::list_change_requests))
        .route("/api/v2/admin/governance/changes/:id",      patch(governance::update_change_request))
        // Wave 6 — Customer Success Platform
        .route("/api/v2/customer-success/detect-login-drops", post(customer_success::detect_login_frequency_drops))
        .route("/api/v2/customer-success/signals",       post(customer_success::record_signal).get(customer_success::list_signals))
        .route("/api/v2/customer-success/signals/:id/resolve", post(customer_success::resolve_signal))
        // Track 3 Wave 3.2 — Geography Truth engine (read-only reference data)
        .route("/api/v2/geography/countries",            get(geography_truth_api::list_countries))
        .route("/api/v2/geography/countries/:iso_code",   get(geography_truth_api::lookup_country))
        // Security/Governance Center: SIEM-lite + ABAC
        .route("/api/v2/security/siem/summary",           get(security_center::siem_summary))
        .route("/api/v2/security/siem/run-correlation",   post(security_center::run_siem_correlation))
        .route("/api/v2/security/alerts",                  get(security_center::list_alerts))
        .route("/api/v2/security/alerts/:id/resolve",      post(security_center::resolve_alert))
        .route("/api/v2/security/abac/check",               post(security_center::check_abac))
        .route("/api/v2/security/abac/grant-clearance",     post(security_center::grant_clearance))
        .route("/api/v2/security/dlp/scan",                  post(security_center::scan_content))
        // Final Remediation Part 5 (task #102): real IAM self-service +
        // key-management product surface
        .route("/api/v2/security/iam/my-access",             get(security_center::my_access))
        .route("/api/v2/security/iam/clearances",             get(security_center::list_clearances))
        .route("/api/v2/security/keys/inventory",             get(security_center::key_inventory))
        // Sentinel Simulation Engine (deterministic scenarios)
        .route("/api/v2/sentinel/simulation/run",             post(sentinel_simulation::run_simulation))
        .route("/api/v2/sentinel/simulation/runs",             get(sentinel_simulation::list_simulation_runs))
        .route("/api/v2/sentinel/simulation/cleanup",         post(sentinel_simulation::cleanup_simulation_data))
        // Marketplace
        .route("/api/v2/marketplace",               get(crate::marketplace::handlers::list_marketplace))
        .route("/api/v2/marketplace/activate",      post(crate::marketplace::handlers::activate_item))
        .route("/api/v2/marketplace/deactivate/:slug", post(crate::marketplace::handlers::deactivate_item))
        .route("/api/v2/marketplace/activated",     get(crate::marketplace::handlers::get_activated_items))
        .route("/api/v2/marketplace/connect-mcp",   post(crate::marketplace::handlers::connect_mcp))
        // Real staff-only catalog management (task: "marketplace connected to Control Centre")
        .route("/api/v2/admin/marketplace/items",   get(crate::marketplace::admin::admin_list_items).post(crate::marketplace::admin::admin_create_item))
        .route("/api/v2/admin/marketplace/items/:item_id", patch(crate::marketplace::admin::admin_update_item).delete(crate::marketplace::admin::admin_delete_item))
        .route("/api/v2/admin/marketplace/items/:item_id/visibility", patch(crate::marketplace::admin::admin_set_visibility))
        // Institutional Portal Config
        .route("/api/v2/institutional/portal-config", get(crate::institutional::portal_config::get_my_portal_config))

        // ICT admin portal (requires institutional_admin JWT claim)
        .route("/api/v2/tenant/portal-configs",              get(ict_admin::list_portal_configs))
        .route("/api/v2/tenant/portal-configs",              post(ict_admin::create_portal_config))
        .route("/api/v2/tenant/portal-configs/:id",          put(ict_admin::update_portal_config))
        .route("/api/v2/tenant/portal-configs/:id",          delete(ict_admin::delete_portal_config))
        .route("/api/v2/tenant/users",                       get(ict_admin::list_tenant_users))
        .route("/api/v2/tenant/users/:hash/assign-portal",   post(ict_admin::assign_portal))
        .route("/api/v2/tenant/users/invite",                post(ict_admin::invite_user))
        .route("/api/v2/tenant/users/:hash/role",            patch(ict_admin::change_member_role))
        .route("/api/v2/tenant/users/:hash",                 delete(ict_admin::remove_member))
        .route("/api/v2/tenant/branding",                    get(ict_admin::get_branding))
        .route("/api/v2/tenant/branding",                    put(ict_admin::update_branding))
        .route("/api/v2/tenant/roles",                       get(ict_admin::list_roles))
        .route("/api/v2/tenant/roles",                       post(ict_admin::create_role))
        .route("/api/v2/tenant/audit",                       get(ict_admin::get_audit_log))

        // MCP pipeline
        .route("/api/v2/mcp/tools",                  get(mcp_client::list_available_tools))
        .route("/api/v2/mcp/call",                   post(mcp_client::call_tool_direct))
        // MCP Layer completion (Track 2 Wave 1.8) — registry/discovery/permissions
        .route("/api/v2/mcp/connections",            post(crate::mcp_client::handlers::register_connection).get(crate::mcp_client::handlers::list_connections))
        .route("/api/v2/mcp/connections/:id",        delete(crate::mcp_client::handlers::deregister_connection))
        .route("/api/v2/mcp/connections/:id/discover", post(crate::mcp_client::handlers::trigger_discovery))
        .route("/api/v2/mcp/connections/:id/permissions", post(crate::mcp_client::handlers::set_tool_permission))
        .route("/api/v2/mcp/connections/:id/contract",
               get(crate::mcp_client::handlers::get_data_contract).put(crate::mcp_client::handlers::set_data_contract))

        // Phase G integrations
        .route("/api/v2/integrations/storage/upload", post(integrations::storage::upload_document))
        
        // -- Phase G: Bank import (proxied to port 8317) --
        .route("/api/v2/bank/import",           post(phase_g::proxy_bank_import))

        // -- Phase G: ERP Integration Engine (proxied to port 8318) --
        .route("/api/v2/erp/auth-url",          get(phase_g::proxy_erp_auth_url))
        .route("/api/v2/erp/connect",           post(phase_g::proxy_erp_connect))
        .route("/api/v2/erp/connections",       get(phase_g::proxy_erp_connections))
        .route("/api/v2/erp/sync/:id",          post(phase_g::proxy_erp_sync))
        .route("/api/v2/erp/connections/:id/health", get(phase_g::proxy_erp_health))
        .route("/api/v2/erp/conflicts",         get(phase_g::proxy_erp_conflicts))
        .route("/api/v2/erp/conflicts/:id/resolve", post(phase_g::proxy_erp_resolve))
        .route("/api/v2/erp/canonical/:entity", get(phase_g::proxy_erp_canonical))
        .route("/api/v2/erp/templates",         get(phase_g::proxy_erp_templates))

        // -- Phase G: Channel identity (for Teams, Slack user linking) --
        .route("/api/v2/channels/register",     post(omnichannel::register_channel_identity))
        // Layer 14: channels/api/ (real "api" ChannelType) + channels/portal/
        // (real tenant self-service channel config)
        .route("/api/v2/channels/api/message",             post(channels_api::send_message))
        .route("/api/v2/channels/portal/configs",           get(channels_portal::list_configs).post(channels_portal::upsert_config))
        .route("/api/v2/channels/portal/configs/:channel_type", delete(channels_portal::delete_config))
        .route("/api/v2/channels/portal/usage",             get(channels_portal::usage_summary))

        // -- FEE ENGINE PROXY ROUTES (were 404) ------------------------
        .route("/api/v2/financial/paye",          post(proxy::proxy_fee_paye))
        .route("/api/v2/financial/emi",           post(proxy::proxy_fee_emi))
        .route("/api/v2/financial/par",           post(proxy::proxy_fee_par))
        .route("/api/v2/financial/vat",           post(proxy::proxy_fee_vat))
        .route("/api/v2/financial/tot",           post(proxy::proxy_fee_tot))
        .route("/api/v2/financial/nhif",          post(proxy::proxy_fee_nhif))
        .route("/api/v2/financial/nssf",          post(proxy::proxy_fee_nssf))
        .route("/api/v2/financial/housing-levy",  post(proxy::proxy_fee_housing_levy))
        .route("/api/v2/financial/payroll",       post(proxy::proxy_fee_payroll))
        .route("/api/v2/financial/capital-adequacy", post(proxy::proxy_fee_capital_adequacy))

        // -- CURRENCY PROXY ROUTES (were 404) --------------------------
        .route("/api/v2/currency/convert",        post(proxy::proxy_currency_convert))
        .route("/api/v2/currency/rates",          get(proxy::proxy_currency_rates))
        .route("/api/v2/currency/supported",      get(proxy::proxy_currency_supported))

        // -- MPESA / PAYMENT ROUTES ------------------------------------
        .route("/api/v2/payments/stk-push",       post(payments::stk_push))
        .route("/api/v2/payments/b2c",            post(payments::b2c))
        .route("/api/v2/payments/status/:id",     get(payments::status))

        // -- MTN MOMO / PAYMENT ROUTES (Track 3 Wave 3.4) --------------
        .route("/api/v2/momo/request-to-pay",     post(momo::request_to_pay))
        .route("/api/v2/momo/transfer",           post(momo::transfer))
        .route("/api/v2/momo/status/:reference_id", get(momo::status))
        .route("/api/v2/momo/callback",           post(momo::callback))

        // -- MARKETS PROXY ROUTES --------------------------------------
        // Real duplicates found and fixed: /api/v2/markets/prices/:symbol
        // and /api/v2/markets/ai/analyze were also registered in the
        // richer markets:: route block below (Instruments/Price data/
        // Technical analysis/Knowledge base/Senti AI integration) - Axum
        // panics at router-build time on duplicate method+path pairs.
        // That block is the newer, more complete one; removed the
        // duplicates here rather than there.
        .route("/api/v2/markets/technical/:symbol",get(proxy::proxy_markets_technical))
        .route("/api/v2/markets/news",            get(proxy::proxy_markets_news))
        .route("/api/v2/markets/backtest",        post(proxy::proxy_markets_backtest))
        .route("/api/v2/markets/screener",        post(proxy::proxy_markets_screener))
        .route("/api/v2/markets/trade-plan",      post(proxy::proxy_markets_trade_plan))

        // -- BUSINESS ENGINE PROXY ROUTES ------------------------------
        // Real duplicate found and fixed: /api/v2/gl/trial-balance was
        // registered here AND in the "── GL ──" block below (business::
        // proxy_gl_trial_balance) - Axum panics at router-build time on
        // any duplicate method+path registration. The GL block below is
        // the coherent, intentional one (provision/journal/trial-balance/
        // income-statement/balance-sheet as one group); this one-off
        // entry among unrelated routes was the accidental stray, removed.
        // (/api/v2/pos/sale below has the same issue vs. the "── POS ──"
        // block's business::proxy_pos_sale - removed here too.)
        .route("/api/v2/payroll/run",             post(proxy::proxy_business_payroll))
        .route("/api/v2/expense-claims",          post(proxy::proxy_business_expense_claims))
        .route("/api/v2/payment-links",           post(proxy::proxy_business_payment_links))


        // ── GL ────────────────────────────────────────────────────────
        .route("/api/v2/gl/provision",          post(business::proxy_gl_provision))
        .route("/api/v2/gl/journal",            post(business::proxy_gl_journal))
        .route("/api/v2/gl/trial-balance",      get(business::proxy_gl_trial_balance))
        .route("/api/v2/gl/income-statement",   get(business::proxy_gl_income_statement))
        .route("/api/v2/gl/balance-sheet",      get(business::proxy_gl_balance_sheet))

        // ── POS ───────────────────────────────────────────────────────
        .route("/api/v2/pos/sessions/open",                         post(business::proxy_pos_open_session))
        .route("/api/v2/pos/sessions/:id/close",                    post(business::proxy_pos_close_session))
        .route("/api/v2/pos/sale",                                  post(business::proxy_pos_sale))
        .route("/api/v2/pos/refund",                                post(business::proxy_pos_refund))
        .route("/api/v2/pos/fnb/tables/:id/open",                   post(business::proxy_fnb_open_table))
        .route("/api/v2/pos/fnb/orders/:id/items",                  post(business::proxy_fnb_add_items))
        .route("/api/v2/pos/fnb/orders/:id/settle",                 post(business::proxy_fnb_settle))
        .route("/api/v2/pos/services/appointments",                 post(business::proxy_svc_book))
        .route("/api/v2/pos/services/appointments/:id/checkout",    post(business::proxy_svc_checkout))
        .route("/api/v2/pos/sacco/deposit",                         post(business::proxy_sacco_deposit))
        .route("/api/v2/pos/sacco/loan-repayment",                  post(business::proxy_sacco_repayment))

        // ── PHARMACY ──────────────────────────────────────────────────
        .route("/api/v2/pharmacy/drugs",                    post(business::proxy_pharmacy_add_drug))
        .route("/api/v2/pharmacy/stock/receive",            post(business::proxy_pharmacy_receive_stock))
        .route("/api/v2/pharmacy/expiry-alerts",            get(business::proxy_pharmacy_expiry_alerts))
        .route("/api/v2/pharmacy/prescriptions",            post(business::proxy_pharmacy_create_rx))
        .route("/api/v2/pharmacy/prescriptions/:id/validate", get(business::proxy_pharmacy_validate_rx))
        .route("/api/v2/pharmacy/dispense",                 post(business::proxy_pharmacy_dispense))

        // ── CLINIC ────────────────────────────────────────────────────
        .route("/api/v2/clinic/patients",                   post(business::proxy_clinic_register))
        .route("/api/v2/clinic/patients/search",            get(business::proxy_clinic_search_patients))
        .route("/api/v2/clinic/patients/:id/history",       get(business::proxy_clinic_patient_history))
        .route("/api/v2/clinic/visits",                     post(business::proxy_clinic_open_visit))
        .route("/api/v2/clinic/visits/:id/vitals",          post(business::proxy_clinic_vitals))
        .route("/api/v2/clinic/visits/:id/consultation",    patch(business::proxy_clinic_consultation))
        .route("/api/v2/clinic/visits/:id/labs",            post(business::proxy_clinic_request_labs))
        .route("/api/v2/clinic/labs/:id/results",           post(business::proxy_clinic_lab_result))
        .route("/api/v2/clinic/visits/:id/prescription",    post(business::proxy_clinic_prescription))
        .route("/api/v2/clinic/visits/:id/discharge",       post(business::proxy_clinic_discharge))

        // ── PAYROLL ───────────────────────────────────────────────────
        .route("/api/v2/payroll/runs",              post(business::proxy_payroll_create))
        .route("/api/v2/payroll/runs",              get(business::proxy_payroll_list))
        .route("/api/v2/payroll/runs/:id/approve",  post(business::proxy_payroll_approve))
        .route("/api/v2/payroll/runs/:id/slips",    get(business::proxy_payroll_slips))

        // ── TREASURY ──────────────────────────────────────────────────
        .route("/api/v2/treasury/position",   get(business::proxy_treasury_position))
        .route("/api/v2/treasury/receipt",    post(business::proxy_treasury_receipt))
        .route("/api/v2/treasury/transfer",   post(business::proxy_treasury_transfer))
        .route("/api/v2/treasury/forecast",   get(business::proxy_treasury_forecast))

        // ── CREDIT ────────────────────────────────────────────────────
        .route("/api/v2/credit/score/:id",    post(business::proxy_credit_score))
        .route("/api/v2/credit/limit/:id",    post(business::proxy_credit_limit))
        .route("/api/v2/credit/check/:id",    get(business::proxy_credit_check))

        // ── EXPENSE CLAIMS ────────────────────────────────────────────
        .route("/api/v2/business/expense/claims",           post(business::proxy_expense_create).get(business::proxy_expense_list))
        .route("/api/v2/business/expense/claims/:id/submit", post(business::proxy_expense_submit))
        .route("/api/v2/business/expense/claims/:id/approve", post(business::proxy_expense_approve))

        // ── OCR ───────────────────────────────────────────────────────
        .route("/api/v2/business/ocr/process",              post(business::proxy_ocr_process))

        // ── BUDGETS ───────────────────────────────────────────────────
        .route("/api/v2/business/budgets",                  post(business::proxy_budget_create))
        .route("/api/v2/business/budgets/:id/activate",     post(business::proxy_budget_activate))
        .route("/api/v2/business/budgets/:id/vs-actual",    get(business::proxy_budget_vs_actual))

        // ── SUPPLIERS ─────────────────────────────────────────────────
        .route("/api/v2/business/suppliers",                 post(business::proxy_supplier_create))
        .route("/api/v2/business/suppliers/invoices",        post(business::proxy_supplier_invoice_create))
        .route("/api/v2/business/suppliers/invoices/:id/approve", post(business::proxy_supplier_invoice_approve))
        .route("/api/v2/business/suppliers/ap-aging",        get(business::proxy_supplier_ap_aging))
        // ── A-45: SALES INVOICES, RECEIPTS, KRA VAT EXPORT ─────────────
        .route("/api/v2/business/invoices",                  post(business::proxy_invoice_create).get(business::proxy_invoice_list))
        .route("/api/v2/business/invoices/ar-aging",         get(business::proxy_invoice_ar_aging))
        .route("/api/v2/business/invoices/:id",              get(business::proxy_invoice_get))
        .route("/api/v2/business/invoices/:id/issue",        post(business::proxy_invoice_issue))
        .route("/api/v2/business/invoices/:id/payments",     post(business::proxy_invoice_payment))
        .route("/api/v2/business/invoices/:id/void",         post(business::proxy_invoice_void))
        .route("/api/v2/business/receipts/send",             post(business::proxy_receipt_send))
        .route("/api/v2/business/receipts",                  get(business::proxy_receipt_list))
        .route("/api/v2/business/kra/vat-summary",           get(business::proxy_kra_vat_summary))
        .route("/api/v2/business/kra/vat-export",            get(business::proxy_kra_vat_export))

        // ── PAYMENT LINKS ─────────────────────────────────────────────
        .route("/api/v2/business/payment-links",             post(business::proxy_payment_link_create).get(business::proxy_payment_link_list))
        .route("/api/v2/business/payment-links/:code",       get(business::proxy_payment_link_get))
        .route("/api/v2/business/payment-links/:id/deactivate", delete(business::proxy_payment_link_deactivate))
        .route("/api/v2/business/payment-links/:id/transactions", post(business::proxy_payment_link_create_txn))
        .route("/api/v2/business/payment-links/transactions/:id/complete", post(business::proxy_payment_link_complete_txn))

        // ── SANDBOX ───────────────────────────────────────────────────
        .route("/api/v2/business/sandbox",                  post(business::proxy_sandbox_create).get(business::proxy_sandbox_get))
        .route("/api/v2/business/sandbox/reset",            post(business::proxy_sandbox_reset))

        // ── WEBHOOK SIMULATOR ─────────────────────────────────────────
        .route("/api/v2/business/webhooks/simulator/events", post(business::proxy_webhook_sim_create).get(business::proxy_webhook_sim_list))
        .route("/api/v2/business/webhooks/simulator/events/:id/deliver", post(business::proxy_webhook_sim_deliver))

        // ── SESSION AUDIT ─────────────────────────────────────────────
        .route("/api/v2/business/sessions/audit",           post(business::proxy_session_audit_log).get(business::proxy_session_audit_get))

        // ── DATA LINEAGE ──────────────────────────────────────────────
        .route("/api/v2/business/data-lineage",             post(business::proxy_data_lineage_record))
        .route("/api/v2/business/data-lineage/:id/trace",    get(business::proxy_data_lineage_trace))


        // ── DOCGEN (proxied to port 8319) ─────────────────────────────
        .route("/api/v2/generate/invoice/pdf",              post(docgen::proxy_invoice_pdf))
        .route("/api/v2/generate/invoice/html",             post(docgen::proxy_invoice_html))
        .route("/api/v2/generate/payslip/pdf",              post(docgen::proxy_payslip_pdf))
        .route("/api/v2/generate/payroll/zip",              post(docgen::proxy_payroll_zip))
        .route("/api/v2/generate/financial-statements/pdf", post(docgen::proxy_financial_statements_pdf))
        .route("/api/v2/generate/board-pack/pptx",          post(docgen::proxy_board_pack_pptx))
        .route("/api/v2/generate/annual-report/zip",        post(docgen::proxy_annual_report_zip))
        .route("/api/v2/generate/tax/p9",                   post(docgen::proxy_p9_certificate))
        .route("/api/v2/generate/tax/vat-return",           post(docgen::proxy_vat_return_pdf))

        // ── ESG + HTML REPORTS ────────────────────────────────────────
        .route("/api/v2/generate/esg/pdf",                  post(docgen::proxy_esg_pdf))
        .route("/api/v2/generate/esg/pptx",                 post(docgen::proxy_esg_pptx))
        .route("/api/v2/generate/html/financial-dashboard", post(docgen::proxy_financial_dashboard_html))
        .route("/api/v2/generate/html/business-health",     post(docgen::proxy_business_health_html))

        // ── APPROVALS ──────────────────────────────────────────────────
        .route("/api/v2/approvals",                 post(approvals::submit_approval))
        .route("/api/v2/approvals",                 get(approvals::list_approvals))
        .route("/api/v2/approvals/:id/approve",     post(approvals::approve_request))
        .route("/api/v2/approvals/:id/reject",      post(approvals::reject_request))
        .route("/api/v2/approval-rules", post(approvals::create_approval_rule).get(approvals::list_approval_rules))

        // ── JAVA VALIDATION SERVICE (proxied to port 8321) ────────────
        .route("/api/v2/sanitize/text",   post(security::proxy_sanitize_text))
        .route("/api/v2/sanitize/batch",  post(security::proxy_sanitize_batch))

        // ── SECURITY EVENTS ───────────────────────────────────────────
        .route("/api/v2/security/events", get(security::list_security_events))

        // ── SENTI MARKETS v3 (proxied to port 8315) ───────────────────
        // Instruments
        .route("/api/v2/markets/instruments/search",   get(markets::proxy_instrument_search))
        .route("/api/v2/markets/instruments/:symbol",   get(markets::proxy_instrument_detail))

        // Price data
        .route("/api/v2/markets/prices/:symbol",        get(markets::proxy_prices))
        .route("/api/v2/markets/prices/multi-latest",   post(markets::proxy_multi_latest))

        // Technical analysis
        .route("/api/v2/markets/analysis/technical/:symbol", get(markets::proxy_technical))
        .route("/api/v2/markets/analysis/regime/:symbol",    get(markets::proxy_regime))

        // Strategy
        .route("/api/v2/markets/strategy/backtest",     post(markets::proxy_backtest))
        .route("/api/v2/markets/strategy/generate",     post(markets::proxy_strategy_generate))

        // Intelligence
        .route("/api/v2/markets/intelligence/news",     get(markets::proxy_news))
        .route("/api/v2/markets/intelligence/macro",    get(markets::proxy_macro))
        .route("/api/v2/markets/intelligence/fundamentals/:symbol", get(markets::proxy_fundamentals))

        // Calendar
        .route("/api/v2/markets/calendar/earnings",     get(markets::proxy_earnings_cal))
        .route("/api/v2/markets/calendar/economic",     get(markets::proxy_economic_cal))

        // Screener
        .route("/api/v2/markets/screener/scan",         post(markets::proxy_screener))

        // Trade planning
        .route("/api/v2/markets/tradeplanner/generate", post(markets::proxy_trade_plan))

        // Knowledge base
        .route("/api/v2/markets/knowledge/search",      get(markets::proxy_knowledge_search))
        .route("/api/v2/markets/knowledge/:key",        get(markets::proxy_knowledge_get))

        // Senti AI integration (internal tool routing)
        .route("/api/v2/markets/ai/analyze",            post(markets::proxy_ai_analyze))

        // Senti Swarm Control Center
        .route("/api/v2/workspace/compose",       get(workspace::compose_workspace))
        .route("/api/v2/my-day",                  get(my_day::get_my_day))
        .route("/api/v2/command-palette/search",  get(command_palette::palette_search))
        .route("/api/v2/search/universal",        get(command_palette::universal_search))
        .route("/api/v2/work-inbox",              get(work_inbox::get_inbox))
        .route("/api/v2/work-inbox/:id/action",   post(work_inbox::action_inbox_item))
        .route("/api/v2/work-inbox/:id/dismiss",  post(work_inbox::dismiss_inbox_item))
        .route("/api/v2/decisions",               get(decision_log::list_decisions))
        .route("/api/v2/decisions",               post(decision_log::create_decision))
        .route("/api/v2/decisions/aggregated",    get(decision_log::list_aggregated_decisions))
        .route("/api/v2/decisions/:source/:id",   get(decision_log::get_decision_detail))
        .route("/api/v2/knowledge",               get(knowledge_hub::search_knowledge_hub))
        .route("/api/v2/knowledge/:id",           get(knowledge_hub::get_knowledge_article))
        // Knowledge (task #332): real authoring CRUD, staff-only.
        .route("/api/v2/knowledge",               post(knowledge_hub::create_knowledge_article))
        .route("/api/v2/knowledge/:id",            patch(knowledge_hub::update_knowledge_article))
        .route("/api/v2/knowledge/:id/archive",    post(knowledge_hub::archive_knowledge_article))
        .route("/api/v2/timeline",                get(activity_timeline::get_timeline))
        // Final Remediation Part 4 (task #101): real request-replay retrieval
        .route("/api/v2/observability/replay",                    get(crate::observability::replay::list_replay_entries))
        .route("/api/v2/observability/replay/:request_id",        get(crate::observability::replay::get_replay_entry))
        .route("/api/v2/observability/replay/:request_id/preview", get(crate::observability::replay::preview_replay))
        // Operations (task #334): real capacity-planning snapshot,
        // closing the DR runbook's own flagged "unmeasured" gap.
        .route("/api/v2/ops/capacity", get(crate::observability::capacity::capacity_report))
        .route("/api/v2/ops/cells", get(crate::observability::capacity::list_cells))


        // Rate limiting on all protected routes
        .layer(axum_middleware::from_fn_with_state(
            state.clone(),
            crate::api::middleware::rate_limit_middleware::apply,
        ));

    let protected = protected.layer(axum_middleware::from_fn(
        crate::middleware::csrf::csrf_middleware,
    ));

    // Layer 8 #94 — build the GraphQL schema once at router-build time
    // (not per-request) and attach it as an Extension layer, since it
    // already captured its own AppState clone via build_schema and
    // doesn't need to ride the Router<AppState>'s State mechanism.
    let graphql_schema = crate::graphql::build_schema(state.clone());

    let router = Router::new()
        .merge(public)
        .merge(protected)
        .layer(axum::Extension(graphql_schema))
        // Real IPS enforcement (task #319) - checked before any
        // auth/rate-limit work happens, so a blocked IP is rejected as
        // cheaply as possible rather than paying for JWT verification
        // first.
        .layer(axum_middleware::from_fn_with_state(
            state.clone(),
            crate::api::middleware::ip_block::apply,
        ))
        .layer(axum_middleware::from_fn_with_state(
            state.clone(),
            crate::middleware::rls_context::rls_context_middleware,
        ))
        // Real gap closed: authorization boundary for /api/v2/admin/* -
        // rls_context_middleware above only verifies *a* valid JWT
        // exists, any tier. Nothing previously checked that a caller
        // reaching an admin endpoint actually held a staff-tier token,
        // meaning any authenticated personal/business/institutional
        // user could call any admin.rs handler. See
        // middleware/require_staff.rs's doc comment for the full finding.
        .layer(axum_middleware::from_fn_with_state(
            state.clone(),
            crate::middleware::require_staff::require_staff_middleware,
        ))
        // A-45 owner RBAC: the caller's role inside their workspace (tenant_members.role) must meet the minimum
        // named for the route in middleware/workspace_roles.rs (invites, payroll approval, ledger, refunds, ...).
        .layer(axum_middleware::from_fn_with_state(
            state.clone(),
            crate::middleware::require_workspace_role::require_workspace_role_middleware,
        ))
        // Phase 13: daily AI allowance by trust score (shadow until TRUST_ENFORCE=1).
        .layer(axum_middleware::from_fn_with_state(state.clone(), crate::trust::ai_allowance_middleware))
        .layer(axum_middleware::from_fn(
            crate::middleware::session_audit::session_audit_middleware,
        ))
        .layer(axum_middleware::from_fn(
            crate::middleware::asvs_sweep::security_headers_middleware,
        ))
        .layer(axum_middleware::from_fn(
            crate::api::middleware::security_headers::security_headers_middleware,
        ))

        .layer(axum_middleware::from_fn(
            crate::api::middleware::rate_limit::rate_limit_middleware,
        ))
        .layer(axum_middleware::from_fn(
            crate::api::middleware::mtls::mtls_middleware,
        ))
        .layer(axum_middleware::from_fn(
            crate::api::middleware::validation::validation_middleware,
        ))
        .layer(axum_middleware::from_fn_with_state(
            state.clone(),
            crate::api::middleware::maker_checker::maker_checker_middleware,
        ))
        .layer(axum::Extension(rate_limiter))
        // Final Remediation Part 4 (task #101): real request/response
        // capture for replay/debugging - real no-op unless explicitly
        // sampled in via REPLAY_CAPTURE_SAMPLE_RATE (default 0.0,
        // disabled). Needs state, so from_fn_with_state; placed before
        // request_tracing::apply so the x-request-id header
        // SetRequestIdLayer assigns is already present when this reads it.
        .layer(axum_middleware::from_fn_with_state(
            state.clone(),
            crate::observability::replay::capture_middleware,
        ))
        // A-67: outside every layer that reads the caller's address.
        .layer(axum_middleware::from_fn(crate::middleware::client_ip::client_ip_middleware));

    // Track 2 Wave 2.15: request-id + structured per-request tracing spans,
    // applied outermost so it wraps every other layer above. CORS is
    // added last (outermost of all) so browser preflight OPTIONS
    // requests are answered before auth/CSRF/rate-limit middleware ever
    // see them - none of those understand OPTIONS and would otherwise
    // reject the preflight, breaking every cross-origin browser caller.
    crate::observability::request_tracing::apply(router)
        .with_state(state)
        .layer(build_cors_layer())
}

// Real fix, added alongside the apps/web/personal frontend rebuild:
// core/api had zero CORS configuration anywhere. Every apps/web/* dev
// server (and any real deployment where the frontend and API sit on
// different origins/subdomains) runs on a different origin than this
// API, so the browser silently blocked every request before it reached
// this server - the frontend's fetch() calls failed with a generic
// "network error" that had nothing to do with the frontend code.
//
// CORS_ALLOWED_ORIGINS (comma-separated) restricts this to a real
// allowlist in any environment that sets it. Unset: permissive only when
// APP_ENV is development (so local frontends on other ports work); any
// other environment denies all cross-origin requests until it is set.
// This API's auth is Bearer-token-in-header (see auth/extractor.rs),
// never cookies, so even the dev default has no ambient-credential/
// CSRF-via-CORS exposure, but a production default should still be closed.
fn build_cors_layer() -> tower_http::cors::CorsLayer {
    use tower_http::cors::{Any, CorsLayer};
    use axum::http::HeaderValue;

    match std::env::var("CORS_ALLOWED_ORIGINS") {
        Ok(origins) if !origins.trim().is_empty() => {
            let allowed: Vec<HeaderValue> = origins
                .split(',')
                .filter_map(|o| HeaderValue::from_str(o.trim()).ok())
                .collect();
            CorsLayer::new()
                .allow_origin(allowed)
                .allow_methods(Any)
                .allow_headers(Any)
        }
        _ => {
            // Audit P0-4 / A-02 (Part I5): with no allowlist configured this
            // used to answer *any* origin, in every environment. Fail closed
            // outside development: an empty allowlist emits no
            // Access-Control-Allow-Origin header, so browsers block
            // cross-origin calls until CORS_ALLOWED_ORIGINS is set. Same
            // APP_ENV convention as config.rs (unset means development).
            let app_env = std::env::var("APP_ENV").unwrap_or_else(|_| "development".to_string());
            if matches!(app_env.as_str(), "development" | "testing") {
                CorsLayer::new()
                    .allow_origin(Any)
                    .allow_methods(Any)
                    .allow_headers(Any)
            } else {
                tracing::warn!(
                    "CORS_ALLOWED_ORIGINS is unset with APP_ENV='{}': denying all cross-origin requests",
                    app_env
                );
                CorsLayer::new()
                    .allow_origin(Vec::<HeaderValue>::new())
                    .allow_methods(Any)
                    .allow_headers(Any)
            }
        }
    }
}