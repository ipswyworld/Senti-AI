-- migrations/20250101000131_mcp_data_contracts.sql
--
-- O-6: what a connected MCP server may be sent, and on what terms. MCP itself has no way to say this.
-- allowed_fields is enforced before every call (core/src/mcp_client/contract.rs). Retention, location and the
-- training ban are the terms the workspace holds the provider to; they are sent with each call but cannot be
-- enforced from here.

CREATE TABLE IF NOT EXISTS mcp_data_contracts (
    connection_id        UUID        PRIMARY KEY REFERENCES mcp_connections(connection_id) ON DELETE CASCADE,
    dataset              TEXT        NOT NULL,
    purpose              TEXT        NOT NULL,
    allowed_fields       TEXT[]      NOT NULL DEFAULT '{}',
    retention_days       INT         NOT NULL CHECK (retention_days >= 0),
    processing_location  TEXT        NOT NULL,
    -- Not a setting: no contract may allow it.
    model_training       TEXT        NOT NULL DEFAULT 'DENIED' CHECK (model_training = 'DENIED'),
    accepted_by          TEXT        NOT NULL,
    accepted_at          TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
ALTER TABLE mcp_data_contracts ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS tenant_isolation ON mcp_data_contracts;
CREATE POLICY tenant_isolation ON mcp_data_contracts AS RESTRICTIVE FOR ALL TO app_user
    USING (EXISTS (SELECT 1 FROM mcp_connections c WHERE c.connection_id = mcp_data_contracts.connection_id
                    AND (c.tenant_id = current_tenant_id() OR c.user_hash = current_user_id())));
DROP POLICY IF EXISTS app_user_permissive ON mcp_data_contracts;
CREATE POLICY app_user_permissive ON mcp_data_contracts AS PERMISSIVE FOR ALL TO app_user USING (TRUE) WITH CHECK (TRUE);
DROP POLICY IF EXISTS bypass_rls ON mcp_data_contracts;
CREATE POLICY bypass_rls ON mcp_data_contracts AS PERMISSIVE FOR ALL TO senti_rls_bypass USING (TRUE) WITH CHECK (TRUE);
GRANT SELECT, INSERT, UPDATE ON mcp_data_contracts TO app_user;
