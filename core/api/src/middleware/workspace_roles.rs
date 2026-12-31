// core/api/src/middleware/workspace_roles.rs
//
// A-45 owner RBAC: which role inside a business or institutional workspace may call which route.
//
// Before this, `tenant_members.role` was stored but never read for authorization. Any member of a workspace could
// invite someone else as its admin, change its branding and portal set-up, approve payroll, move treasury money,
// post ledger journals and approve supplier invoices. The role is now looked up per request (from the database, not
// the token, so a demotion takes effect at once) by middleware/require_workspace_role.rs, using the table below.
//
// Pure string logic with no crate dependencies besides staff_routes' pattern matcher, so it is unit-tested without
// the database the backend crate needs to compile.

use super::staff_routes::matches_pattern;

pub const OWNER: &str = "owner";
pub const ADMIN: &str = "admin";
pub const ACCOUNTANT: &str = "accountant";
pub const MANAGER: &str = "manager";
pub const CASHIER: &str = "cashier";

/// Built-in workspace roles, highest first. `org_admin` (what registration has always written for the person who
/// created the workspace) is the owner. Custom role keys from `tenant_roles` rank as `member`.
pub const BUILTIN_ROLES: &[&str] = &["owner", "org_admin", "admin", "accountant", "manager", "cashier", "member", "viewer"];

pub fn rank(role: &str) -> u8 {
    match role {
        "owner" | "org_admin" => 100,
        "admin" | "institutional_admin" | "ict_admin" => 80,
        "accountant" => 60,
        "manager" => 50,
        "cashier" | "member" => 20,
        "viewer" => 5,
        _ => 20,
    }
}

pub fn is_owner(role: &str) -> bool {
    rank(role) == 100
}

/// Does `role` meet the minimum `required` role?
pub fn allows(role: &str, required: &str) -> bool {
    rank(role) >= rank(required)
}

/// May someone holding `granter` give a member the role `target`? Up to their own level; only an owner makes owners.
pub fn can_grant(granter: &str, target: &str) -> bool {
    rank(granter) >= rank(ADMIN) && rank(target) <= rank(granter) && (!is_owner(target) || is_owner(granter))
}

/// May someone holding `actor` change or remove a member whose current role is `target_current`? Owners manage
/// everyone; anyone else only members strictly below them (an admin cannot demote or remove another admin).
pub fn can_manage(actor: &str, target_current: &str) -> bool {
    is_owner(actor) || (rank(actor) >= rank(ADMIN) && rank(target_current) < rank(actor))
}

/// (HTTP method, path pattern, minimum role). A `:name` segment matches any single segment.
const WORKSPACE_ROLE_ROUTES: &[(&str, &str, &str)] = &[
    // workspace administration
    ("GET", "/api/v2/tenant/users", MANAGER),
    ("POST", "/api/v2/tenant/users/invite", ADMIN),
    ("POST", "/api/v2/tenant/users/:hash/assign-portal", ADMIN),
    ("PATCH", "/api/v2/tenant/users/:hash/role", ADMIN),
    ("DELETE", "/api/v2/tenant/users/:hash", ADMIN),
    ("POST", "/api/v2/tenant/portal-configs", ADMIN),
    ("PUT", "/api/v2/tenant/portal-configs/:id", ADMIN),
    ("DELETE", "/api/v2/tenant/portal-configs/:id", ADMIN),
    ("PUT", "/api/v2/tenant/branding", ADMIN),
    ("POST", "/api/v2/tenant/roles", ADMIN),
    ("GET", "/api/v2/tenant/audit", ADMIN),
    // ledger
    ("POST", "/api/v2/gl/provision", ADMIN),
    ("POST", "/api/v2/gl/journal", ACCOUNTANT),
    ("GET", "/api/v2/gl/trial-balance", MANAGER),
    ("GET", "/api/v2/gl/income-statement", MANAGER),
    ("GET", "/api/v2/gl/balance-sheet", MANAGER),
    // payroll: salaries are confidential; approving releases money
    ("POST", "/api/v2/payroll/run", ACCOUNTANT),
    ("POST", "/api/v2/payroll/runs", ACCOUNTANT),
    ("GET", "/api/v2/payroll/runs", ACCOUNTANT),
    ("GET", "/api/v2/payroll/runs/:id/slips", ACCOUNTANT),
    ("POST", "/api/v2/payroll/runs/:id/approve", ADMIN),
    // treasury and credit
    ("GET", "/api/v2/treasury/position", MANAGER),
    ("GET", "/api/v2/treasury/forecast", MANAGER),
    ("POST", "/api/v2/treasury/receipt", ACCOUNTANT),
    ("POST", "/api/v2/treasury/transfer", ADMIN),
    ("POST", "/api/v2/credit/limit/:id", MANAGER),
    // approvals
    ("POST", "/api/v2/business/expense/claims/:id/approve", MANAGER),
    ("POST", "/api/v2/business/suppliers/invoices/:id/approve", MANAGER),
    ("POST", "/api/v2/business/budgets/:id/activate", ADMIN),
    ("DELETE", "/api/v2/business/payment-links/:id/deactivate", MANAGER),
    ("POST", "/api/v2/business/sandbox/reset", ADMIN),
    // point of sale: a refund takes money out of the till
    ("POST", "/api/v2/pos/sale", CASHIER),
    // P0-3: asking a customer to pay by M-Pesa is a till action (the payer still confirms with their PIN)
    ("POST", "/api/v2/payments/stk-push", CASHIER),
    ("POST", "/api/v2/pos/refund", MANAGER),
    // sales invoices, receipts, KRA
    ("POST", "/api/v2/business/invoices", CASHIER),
    ("POST", "/api/v2/business/invoices/:id/issue", CASHIER),
    ("POST", "/api/v2/business/invoices/:id/payments", CASHIER),
    ("POST", "/api/v2/business/invoices/:id/void", MANAGER),
    ("POST", "/api/v2/business/receipts/send", CASHIER),
    ("GET", "/api/v2/business/kra/vat-summary", ACCOUNTANT),
    ("GET", "/api/v2/business/kra/vat-export", ACCOUNTANT),
    // Countercheck Engine (Phase 11): findings name salaries, claims and unpaid bills, so the queue is for managers
    // up; a one-click fix changes a bill or a claim, and an assessment reads salaries, so those need the accountant.
    ("POST", "/api/v2/countercheck/run", MANAGER),
    ("GET", "/api/v2/countercheck/findings", MANAGER),
    ("PATCH", "/api/v2/countercheck/findings/:id", MANAGER),
    ("POST", "/api/v2/countercheck/findings/:id/fix", ACCOUNTANT),
    ("POST", "/api/v2/countercheck/assess", ACCOUNTANT),
    // records: the rest is open to members, with confidential records limited in the handlers
    ("DELETE", "/api/v2/records/:id", ADMIN),
    ("POST", "/api/v2/records/:id/hold", ADMIN),
    // A-49 (owner decision 2026-12-18: owner/admin writes, members read). Each handler already confines the record
    // to the caller's workspace; this adds who inside the workspace may change it. Reads and use stay open to
    // members: listing units and their members, plugin history, invoking or testing a studio agent.
    //   business units (the org chart and who belongs where)
    ("POST", "/api/v2/business-units", ADMIN),
    ("PATCH", "/api/v2/business-units/:id", ADMIN),
    ("DELETE", "/api/v2/business-units/:id", ADMIN),
    ("POST", "/api/v2/business-units/:id/members", ADMIN),
    ("DELETE", "/api/v2/business-units/:id/members/:user_hash", ADMIN),
    //   AI Studio agents (what the workspace's own agents may do)
    ("POST", "/api/v2/studio/agents", ADMIN),
    ("PATCH", "/api/v2/studio/agents/:id", ADMIN),
    ("DELETE", "/api/v2/studio/agents/:id", ADMIN),
    //   MCP connections (outside servers the workspace's agents can call, and which of their tools they may use)
    ("POST", "/api/v2/mcp/connections", ADMIN),
    ("POST", "/api/v2/marketplace/connect-mcp", ADMIN),
    ("DELETE", "/api/v2/mcp/connections/:id", ADMIN),
    ("POST", "/api/v2/mcp/connections/:id/discover", ADMIN),
    ("POST", "/api/v2/mcp/connections/:id/permissions", ADMIN),
    ("PUT", "/api/v2/mcp/connections/:id/contract", ADMIN),
    ("GET", "/api/v2/business/fx-impact", MANAGER),
    //   plugins (third-party code installed into the workspace)
    ("POST", "/api/v2/security/abac/grant-clearance", ADMIN),
    ("POST", "/api/v2/plugins", ADMIN),
    ("PATCH", "/api/v2/plugins/:id", ADMIN),
    ("DELETE", "/api/v2/plugins/:id", ADMIN),
    ("POST", "/api/v2/plugins/:id/activate", ADMIN),
    ("POST", "/api/v2/plugins/:id/deactivate", ADMIN),
    ("POST", "/api/v2/plugins/:id/publish", ADMIN),
    //   workspace settings (template, features, theme)
    ("PATCH", "/api/v2/workspace/config", ADMIN),
    ("POST", "/api/v2/workspace/apply-template", ADMIN),
    ("POST", "/api/v2/workspace/layout-presets/:preset_key/apply", ADMIN),
];

/// The minimum workspace role this request needs, or None when any member (or the handler itself) decides.
pub fn required_role(method: &str, path: &str) -> Option<&'static str> {
    WORKSPACE_ROLE_ROUTES
        .iter()
        .find(|(m, pattern, _)| m.eq_ignore_ascii_case(method) && matches_pattern(pattern, path))
        .map(|(_, _, role)| *role)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_registered_creator_is_an_owner_and_unknown_roles_are_members() {
        assert!(is_owner("org_admin"));
        assert!(is_owner("owner"));
        assert_eq!(rank("some_custom_role"), rank("member"));
        assert!(rank("viewer") < rank("cashier"));
    }

    #[test]
    fn a_member_cannot_reach_admin_or_money_routes() {
        for (method, path) in [
            ("POST", "/api/v2/tenant/users/invite"),
            ("PUT", "/api/v2/tenant/branding"),
            ("POST", "/api/v2/payroll/runs/7f0c/approve"),
            ("POST", "/api/v2/treasury/transfer"),
            ("POST", "/api/v2/gl/journal"),
            ("GET", "/api/v2/business/kra/vat-export"),
            ("POST", "/api/v2/pos/refund"),
            ("POST", "/api/v2/business/invoices/1/void"),
        ] {
            let need = required_role(method, path).unwrap_or_else(|| panic!("{method} {path} has no rule"));
            assert!(!allows("member", need), "{method} {path} let a member through");
        }
    }

    #[test]
    fn a_cashier_sells_invoices_and_sends_receipts_but_a_viewer_cannot() {
        for (method, path) in [
            ("POST", "/api/v2/pos/sale"),
            ("POST", "/api/v2/business/invoices"),
            ("POST", "/api/v2/business/invoices/abc/issue"),
            ("POST", "/api/v2/business/invoices/abc/payments"),
            ("POST", "/api/v2/business/receipts/send"),
        ] {
            let need = required_role(method, path).unwrap();
            assert!(allows("cashier", need) && allows("member", need), "{method} {path}");
            assert!(!allows("viewer", need), "{method} {path} let a viewer through");
        }
    }

    #[test]
    fn reading_invoices_needs_no_extra_role_and_methods_are_distinct() {
        assert_eq!(required_role("GET", "/api/v2/business/invoices"), None);
        assert_eq!(required_role("GET", "/api/v2/business/invoices/abc"), None);
        assert_eq!(required_role("POST", "/api/v2/business/invoices"), Some(CASHIER));
        // the DELETE member rule must not swallow the invite or role sub-routes
        assert_eq!(required_role("POST", "/api/v2/tenant/users/invite"), Some(ADMIN));
        assert_eq!(required_role("DELETE", "/api/v2/tenant/users/invite/extra"), None);
    }

    #[test]
    fn granting_is_capped_at_your_own_level_and_only_owners_make_owners() {
        assert!(can_grant("org_admin", "owner"));
        assert!(can_grant("admin", "admin"));
        assert!(can_grant("admin", "accountant"));
        assert!(!can_grant("admin", "owner"));
        assert!(!can_grant("accountant", "cashier"), "only admins and owners manage members");
        assert!(!can_grant("member", "member"));
    }

    #[test]
    fn admins_manage_only_members_below_them() {
        assert!(can_manage("owner", "org_admin"));
        assert!(can_manage("admin", "accountant"));
        assert!(!can_manage("admin", "admin"));
        assert!(!can_manage("admin", "org_admin"));
        assert!(!can_manage("manager", "cashier"));
    }

    #[test]
    fn a49_writes_need_an_admin_and_reads_stay_open_to_members() {
        for (method, path) in [
            ("POST", "/api/v2/business-units"),
            ("DELETE", "/api/v2/business-units/u1"),
            ("POST", "/api/v2/business-units/u1/members"),
            ("DELETE", "/api/v2/business-units/u1/members/abc"),
            ("POST", "/api/v2/studio/agents"),
            ("PATCH", "/api/v2/studio/agents/a1"),
            ("DELETE", "/api/v2/studio/agents/a1"),
            ("POST", "/api/v2/mcp/connections"),
            ("DELETE", "/api/v2/mcp/connections/c1"),
            ("POST", "/api/v2/mcp/connections/c1/discover"),
            ("POST", "/api/v2/plugins"),
            ("DELETE", "/api/v2/plugins/p1"),
            ("POST", "/api/v2/plugins/p1/publish"),
            ("PATCH", "/api/v2/workspace/config"),
        ] {
            let need = required_role(method, path).unwrap_or_else(|| panic!("{method} {path} has no rule"));
            assert!(!allows("member", need), "{method} {path} let a member through");
            assert!(allows("admin", need) && allows("org_admin", need), "{method} {path} refused an admin");
        }
        for (method, path) in [
            ("GET", "/api/v2/business-units"),
            ("GET", "/api/v2/business-units/u1/members"),
            ("GET", "/api/v2/plugins/p1/history"),
            ("POST", "/api/v2/studio/agents/a1/invoke"),
            ("POST", "/api/v2/studio/agents/a1/test"),
            ("GET", "/api/v2/mcp/connections"),
            ("GET", "/api/v2/workspace/config"),
        ] {
            assert_eq!(required_role(method, path), None, "{method} {path} must stay open to members");
        }
    }
}
