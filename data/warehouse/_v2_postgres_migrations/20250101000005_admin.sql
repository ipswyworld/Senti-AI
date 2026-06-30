-- Admin roles
CREATE TABLE IF NOT EXISTS user_roles (
    user_hash   TEXT        NOT NULL,
    role        TEXT        NOT NULL,
    tenant_id   TEXT        NOT NULL DEFAULT '',
    granted_by  TEXT,
    granted_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    expires_at  TIMESTAMPTZ,
    PRIMARY KEY (user_hash, role, tenant_id)
);
CREATE INDEX IF NOT EXISTS idx_roles_user
    ON user_roles(user_hash, role);

-- Audit log enhancements (add indexes for admin queries)
CREATE INDEX IF NOT EXISTS idx_audit_tenant
    ON audit_log(tenant_id, created_at DESC);
CREATE INDEX IF NOT EXISTS idx_audit_action
    ON audit_log(action, created_at DESC);
