-- migrations/20250101000065_branches.sql
--
-- Real branch-scoped RBAC + branch rollup reporting (task #211). Confirmed
-- by direct grep before writing this: zero `branch_id` hits anywhere in
-- core/api or migrations/ prior to this file - "branch" genuinely does not
-- exist as a concept in this schema yet. This is new modeling, not a
-- wire-up of something half-built.
--
-- Design reasoning (documented here per task instructions):
--
-- 1. `branches` is tenant-scoped (`tenant_id TEXT REFERENCES tenants
--    (tenant_id)`, matching the real type used by every other tenant_id
--    column in this schema - confirmed via grep, it's TEXT everywhere,
--    never UUID, because tenants.tenant_id itself is
--    `TEXT PRIMARY KEY DEFAULT gen_random_uuid()::TEXT`). A branch only
--    makes sense as a subdivision of a business/institutional tenant
--    (e.g. a SACCO or bank's physical branches) - personal-tier users
--    have no tenant at all (see personal_transactions.sql's header:
--    tenant_id is structurally absent for personal, not just null), so
--    branches cannot and do not attach to anything personal-tier.
--
-- 2. `staff_accounts.branch_id` (nullable FK to branches): this is where
--    branch-scoped RBAC actually lives. A staff member (Senti Control
--    Centre login, see auth/staff.rs) who is assigned to a branch should
--    only see that branch's data; a staff member with branch_id = NULL
--    (e.g. a superadmin or a platform-wide role) sees everything, same
--    "NULL = unscoped/all" convention already used elsewhere in this
--    schema (see e.g. 20250100000016_team_members_and_platform_ops.sql's
--    `tenant_id TEXT, -- NULL = all tenants`). This is the field
--    core/api/src/middleware/rls_context.rs's branch scoping and
--    core/api/src/auth/jwt.rs's new Claims.branch_id are ultimately
--    sourced from (a staff member's branch assignment is baked into
--    their JWT at login, mirroring how `role` already works there).
--
-- 3. `canonical_payments.branch_id` (nullable FK to branches): this is
--    the real transactional table branch rollup reporting aggregates
--    over. Deliberately NOT personal_transactions - personal_transactions
--    is user_hash-scoped with no tenant_id at all (see its own migration
--    header), so branch scoping doesn't structurally apply to it: there
--    is no tenant, therefore no branch, for a personal-tier transaction.
--    canonical_payments is already the tenant-scoped, real-money table
--    this codebase's only existing financial rollup
--    (admin::payment_dashboard) aggregates over, so adding branch_id here
--    is extending an existing real reporting surface, not inventing a
--    parallel one. It stays NULLable because canonical_payments rows
--    arrive via ERP sync (see 20250100000011_erp_integration_engine.sql)
--    and most ERPs have no concept of "which branch processed this" -
--    branch tagging is opt-in per payment, not retroactively backfilled.
--
-- personal_transactions is intentionally NOT touched by this migration -
-- see point 3. Forcing a branch_id onto it would be a fabricated join
-- with no real tenant/branch relationship behind it.

CREATE TABLE IF NOT EXISTS branches (
    branch_id   UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id   TEXT        NOT NULL REFERENCES tenants(tenant_id),
    branch_name TEXT        NOT NULL,
    branch_code TEXT        NOT NULL,
    region      TEXT,
    is_active   BOOLEAN     NOT NULL DEFAULT TRUE,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (tenant_id, branch_code)
);

CREATE INDEX IF NOT EXISTS idx_branches_tenant ON branches(tenant_id) WHERE is_active = TRUE;

ALTER TABLE staff_accounts
    ADD COLUMN IF NOT EXISTS branch_id UUID NULL REFERENCES branches(branch_id);

CREATE INDEX IF NOT EXISTS idx_staff_accounts_branch ON staff_accounts(branch_id) WHERE branch_id IS NOT NULL;

ALTER TABLE canonical_payments
    ADD COLUMN IF NOT EXISTS branch_id UUID NULL REFERENCES branches(branch_id);

CREATE INDEX IF NOT EXISTS idx_canon_pay_branch ON canonical_payments(branch_id) WHERE branch_id IS NOT NULL;
