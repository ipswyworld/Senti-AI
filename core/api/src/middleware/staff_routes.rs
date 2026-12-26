// core/api/src/middleware/staff_routes.rs
//
// Which routes are OPERATOR-ONLY (staff tier required).
//
// Kept free of any crate dependency on purpose: it is pure string logic, so it can be compiled and
// tested on its own (the backend crate needs a live Postgres just to compile its sqlx queries).
//
// Background (MASTER_WORK_QUEUE.md, found during the W21 agent-authorization fix): 44 handlers took a
// `Claims` argument and never looked at it, so any logged-in customer could call them. Everything under
// /api/v2/admin/* was already gated by require_staff_middleware, but these lived elsewhere. They include
// setting ANY tenant's quota, starting backup/pipeline jobs, running SIEM correlation, and deciding a
// KYC onboarding.
//
// Each entry below was chosen on evidence, not by prefix:
//   1. the handler ignores its token (`_claims: Claims`), AND
//   2. no frontend (customer apps, staff Control Centre, shared UI) calls the route, AND
//   3. it is an operator action, not a customer-owned one.
// Deliberately NOT listed, because they are customer-facing or use the caller's identity properly:
//   /api/v2/data-platform/sharing-requests/*  (a data owner consents or denies)
//   /api/v2/onboarding/:id/{documents,assess}, /api/v2/customer-success/signals
// so a prefix lock would have broken real features. Method + exact pattern only.
//
// Routes that still ignore their token but need a tenant-role decision rather than "staff" (business
// units, studio agents, MCP connections, plugins, goal checkpoints, ...) are tracked in the queue.

const ADMIN_PATH_PREFIX: &str = "/api/v2/admin/";

/// Paths under /api/v2/admin/ that are NOT staff-gated. Deliberately empty.
///
/// This used to exempt `/api/v2/admin/nodes` (list nodes) and `/api/v2/admin/dispatch` (queue a command for a
/// node) on the theory that nodes authenticate with a node secret. They do not use these routes: nodes talk to
/// `/internal/agent/*` (which checks AGENT_TOKEN). These two are the superadmin UI's routes, and because the
/// exemption also put them on the anonymous list in rls_context, anyone on the internet could list the fleet and
/// queue commands for its nodes with no login at all (found by scripts/ci/check_route_auth.py).
const PUBLIC_ADMIN_PATHS: &[&str] = &[];

/// (HTTP method, path pattern). A `:name` segment matches any single non-empty segment.
const STAFF_ONLY_ROUTES: &[(&str, &str)] = &[
    // data platform: backups, pipelines, datasets, benchmarks, embedding models, features
    ("GET", "/api/v2/data-platform/backup-jobs"),
    ("POST", "/api/v2/data-platform/backup-jobs"),
    ("POST", "/api/v2/data-platform/backup-jobs/:id/complete"),
    ("GET", "/api/v2/data-platform/pipeline-jobs"),
    ("POST", "/api/v2/data-platform/pipeline-jobs"),
    ("POST", "/api/v2/data-platform/pipeline-jobs/:id/complete"),
    ("POST", "/api/v2/data-platform/features/volatility/compute"),
    ("GET", "/api/v2/data-platform/datasets"),
    ("GET", "/api/v2/data-platform/embedding-models"),
    ("GET", "/api/v2/data-platform/benchmark-runs"),
    ("GET", "/api/v2/data-platform/benchmark-runs/compare"),
    // data catalog: quality checks and schema history
    ("POST", "/api/v2/data-catalog/:id/quality-checks"),
    ("POST", "/api/v2/data-catalog/quality-checks/:id/run"),
    ("GET", "/api/v2/data-catalog/:id/schema"),
    // the company's own decision log (it has no tenant: any customer could read it and add to it)
    ("GET", "/api/v2/decisions"),
    ("POST", "/api/v2/decisions"),
    // security operations
    ("POST", "/api/v2/security/siem/run-correlation"),
    // observability: replaying another request's data
    ("GET", "/api/v2/observability/replay/:request_id/preview"),
    // customer-success operations
    ("POST", "/api/v2/customer-success/detect-login-drops"),
    ("POST", "/api/v2/customer-success/signals/:id/resolve"),
    // other users' search queries
    ("GET", "/api/v2/search/zero-results"),
    // a compliance officer's decision on a KYC onboarding (customers only start it and submit documents)
    ("POST", "/api/v2/onboarding/:id/decide"),
    // team management: Senti's own staff roles (platform_roles: superadmin, ceo, ...) and just-in-time grants.
    // None of these took a `Claims`, so any logged-in customer could invite members, assign or revoke staff roles,
    // and request-then-approve their own privileged access. Only the staff Control Centre calls them.
    ("POST", "/api/v2/team/members"),
    ("GET", "/api/v2/team/members"),
    ("POST", "/api/v2/team/members/:id/roles"),
    ("DELETE", "/api/v2/team/members/:id/roles/:key"),
    ("GET", "/api/v2/team/teams"),
    ("POST", "/api/v2/team/teams"),
    ("PATCH", "/api/v2/team/teams/:id"),
    ("PUT", "/api/v2/team/members/:id/team"),
    ("GET", "/api/v2/team/roles"),
    ("POST", "/api/v2/team/jit-requests"),
    ("POST", "/api/v2/team/jit-requests/:id/approve"),
    // A-60 (2026-12): internal workspace tools over Senti's own staff tables (team_members, work_tasks, platform_roles,
    // decision_log, activity_timeline), cross-tenant operator views (security events by any tenant_id, request
    // replay, key rotations, feature store, universal search). Their handlers take no identity and no app calls them.
    ("GET", "/api/v2/my-day"),
    ("GET", "/api/v2/work-inbox"),
    ("POST", "/api/v2/work-inbox/:id/action"),
    ("POST", "/api/v2/work-inbox/:id/dismiss"),
    ("GET", "/api/v2/decisions"),
    ("POST", "/api/v2/decisions"),
    ("GET", "/api/v2/timeline"),
    ("GET", "/api/v2/security/events"),
    ("GET", "/api/v2/observability/replay"),
    ("GET", "/api/v2/observability/replay/:request_id"),
    ("GET", "/api/v2/data-platform/key-rotations"),
    // (/internal/features/* is not here: its caller is a service account with `features:read`, not staff; A-60.)
    ("GET", "/api/v2/search/universal"),
    ("GET", "/api/v2/command-palette/search"),
    // payouts: these SEND money out of the platform's own account to any phone number, took no identity at all, and
    // nothing in the customer or staff apps calls them. A customer has no business disbursing Senti's float.
    // A second staff member must also approve the exact recipient and amount (api/middleware/maker_checker.rs).
    ("POST", "/api/v2/payments/b2c"),
    ("POST", "/api/v2/momo/transfer"),
];

/// Shared with workspace_roles.rs.
pub(crate) fn matches_pattern(pattern: &str, path: &str) -> bool {
    let mut pat = pattern.split('/');
    let mut seg = path.split('/');
    loop {
        match (pat.next(), seg.next()) {
            (None, None) => return true,
            (Some(p), Some(s)) => {
                let wildcard = p.starts_with(':') && !s.is_empty();
                if !(wildcard || p == s) {
                    return false;
                }
            }
            _ => return false,
        }
    }
}

/// Does this request need a staff-tier token?
pub fn is_staff_only(method: &str, path: &str) -> bool {
    if PUBLIC_ADMIN_PATHS.contains(&path) {
        return false;
    }
    if path.starts_with(ADMIN_PATH_PREFIX) {
        return true;
    }
    STAFF_ONLY_ROUTES
        .iter()
        .any(|(m, pattern)| m.eq_ignore_ascii_case(method) && matches_pattern(pattern, path))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_whole_admin_prefix_is_staff_only_including_node_dispatch() {
        assert!(is_staff_only("GET", "/api/v2/admin/dashboard"));
        assert!(is_staff_only("POST", "/api/v2/admin/anything/else"));
        // These two were anonymous: a stranger could queue commands for infrastructure nodes.
        assert!(is_staff_only("POST", "/api/v2/admin/dispatch"));
        assert!(is_staff_only("GET", "/api/v2/admin/nodes"));
        assert!(PUBLIC_ADMIN_PATHS.is_empty(), "no admin path may be exempt from the staff gate");
    }

    #[test]
    fn operator_routes_are_staff_only() {
        for (method, path) in [
            ("POST", "/api/v2/data-platform/backup-jobs"),
            ("GET", "/api/v2/data-catalog/ds-1/schema"),
            ("POST", "/api/v2/customer-success/signals/7/resolve"),
            ("POST", "/api/v2/data-platform/pipeline-jobs/9/complete"),
            ("POST", "/api/v2/security/siem/run-correlation"),
            ("GET", "/api/v2/observability/replay/req-1/preview"),
            ("POST", "/api/v2/onboarding/abc/decide"),
            ("GET", "/api/v2/search/zero-results"),
            ("POST", "/api/v2/customer-success/detect-login-drops"),
        ] {
            assert!(is_staff_only(method, path), "{method} {path} must be staff-only");
        }
    }

    #[test]
    fn customer_facing_and_identity_aware_routes_stay_open() {
        for (method, path) in [
            ("POST", "/api/v2/data-platform/sharing-requests/5/consent"),   // a data owner consents
            ("POST", "/api/v2/data-platform/sharing-requests/5/deny"),
            ("GET", "/api/v2/data-platform/sharing-requests"),
            ("POST", "/api/v2/onboarding"),                                  // start onboarding
            ("POST", "/api/v2/onboarding/abc/documents"),                    // submit own documents
            ("POST", "/api/v2/onboarding/abc/assess"),
            ("GET", "/api/v2/onboarding/abc"),
            ("POST", "/api/v2/customer-success/signals"),
            ("GET", "/api/v2/business-templates"),
            ("GET", "/api/v2/agents/tax.vat"),
            ("POST", "/api/v2/chat/message"),
        ] {
            assert!(!is_staff_only(method, path), "{method} {path} must stay open to authenticated customers");
        }
    }

    #[test]
    fn method_matters() {
        // GET on datasets is an operator listing; POST registers a version and is not in this list
        assert!(is_staff_only("GET", "/api/v2/data-platform/datasets"));
        assert!(!is_staff_only("POST", "/api/v2/data-platform/datasets"));
        // CORS preflight must never be blocked
        assert!(!is_staff_only("OPTIONS", "/api/v2/onboarding/abc/decide"));
        assert!(is_staff_only("post", "/api/v2/onboarding/abc/decide"), "method match is case-insensitive");
    }

    #[test]
    fn wildcards_match_exactly_one_non_empty_segment() {
        assert!(!is_staff_only("POST", "/api/v2/onboarding//decide"), "empty id is not a match");
        assert!(!is_staff_only("POST", "/api/v2/onboarding/a/b/decide"), "extra segment is not a match");
        assert!(!is_staff_only("POST", "/api/v2/onboarding/decide"), "missing segment is not a match");
        assert!(!is_staff_only("POST", "/api/v2/onboarding/abc/decide/extra"));
    }

    #[test]
    fn team_management_is_staff_only() {
        assert!(is_staff_only("POST", "/api/v2/team/members/abc/roles"));
        assert!(is_staff_only("DELETE", "/api/v2/team/members/abc/roles/cfo"));
        assert!(is_staff_only("POST", "/api/v2/team/jit-requests/abc/approve"));
        assert!(is_staff_only("GET", "/api/v2/team/roles"));
        assert!(is_staff_only("POST", "/api/v2/team/jit-requests"));
    }

    #[test]
    fn payout_routes_are_operator_only() {
        assert!(is_staff_only("POST", "/api/v2/payments/b2c"));
        assert!(is_staff_only("POST", "/api/v2/momo/transfer"));
        // their customer-facing neighbours stay open
        assert!(!is_staff_only("POST", "/api/v2/payments/stk-push"));
    }

    #[test]
    fn feature_store_is_for_service_accounts_not_staff() {
        // A staff gate here would lock out the only real caller, which authenticates with a service-account key.
        assert!(!is_staff_only("GET", "/internal/features/volatility_30d/KCB"));
    }
}
