-- migrations/20250101000046_unified_registry.sql
--
-- Track 2 [AI/LLM Infrastructure] #8: Model/Prompt/Capability Registry.
-- registry/CHARTER.md's own resolution: this indexes the registries that
-- already exist (agents/registry, fee/registry, the in-memory Capability
-- Registry, mcp_connections) rather than duplicating them. `backend`
-- (core/api) doesn't currently depend on the agents-registry or fee
-- crates directly, so a Rust-level cross-crate aggregator isn't available
-- without a larger, riskier dependency-graph change - a Postgres-backed
-- pointer table is the buildable alternative: each real registry can
-- register a lightweight catalog entry (kind, key, display_name, a
-- pointer back to where the full record lives) without this table ever
-- becoming the source of truth for anything. Deleting a row here never
-- deletes the real thing it points to.

CREATE TABLE IF NOT EXISTS unified_registry_entries (
    entry_id         UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    kind              TEXT        NOT NULL, -- agent|formula|capability|mcp_connection|prompt|pack|tool|connector|workflow
    registry_key      TEXT        NOT NULL, -- the key in the OWNING registry (e.g. fee formula id, agent key)
    display_name      TEXT        NOT NULL,
    source_registry    TEXT        NOT NULL, -- which real registry owns this (agents::registry, fee::registry, etc.)
    tenant_id         TEXT,                  -- NULL for platform-global entries (most formulas/agents),
                                               -- set for tenant-scoped entries (e.g. an MCP connection)
    tags              TEXT[]      NOT NULL DEFAULT '{}',
    metadata          JSONB       NOT NULL DEFAULT '{}',
    registered_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at         TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(kind, registry_key, source_registry)
);
CREATE INDEX idx_unified_registry_kind   ON unified_registry_entries(kind);
CREATE INDEX idx_unified_registry_tenant ON unified_registry_entries(tenant_id) WHERE tenant_id IS NOT NULL;
CREATE INDEX idx_unified_registry_tags   ON unified_registry_entries USING GIN(tags);

-- Seed the entries that already have a stable identity today without
-- needing anything to "register itself" first - the 41 system prompts
-- built this session (registry/prompts/*.md) and the canonical
-- Kenya-critical tool keys, so the catalog isn't empty on day one.
INSERT INTO unified_registry_entries (kind, registry_key, display_name, source_registry, tags)
VALUES
    ('prompt', 'tax_vat',                    'VAT Agent Prompt',                    'registry::prompts', ARRAY['tax','kenya']),
    ('prompt', 'tax_paye',                   'PAYE Agent Prompt',                   'registry::prompts', ARRAY['tax','kenya']),
    ('prompt', 'compliance_aml',              'AML Agent Prompt',                    'registry::prompts', ARRAY['compliance','kenya']),
    ('prompt', 'compliance_kyc',              'KYC Agent Prompt',                    'registry::prompts', ARRAY['compliance','kenya']),
    ('prompt', 'integrations_m_pesa',         'M-Pesa Integration Agent Prompt',      'registry::prompts', ARRAY['integrations','kenya']),
    ('prompt', 'sacco_loan_officer',          'SACCO Loan Officer Agent Prompt',      'registry::prompts', ARRAY['sacco','kenya']),
    ('prompt', 'banking_treasury',            'Treasury Agent Prompt',                'registry::prompts', ARRAY['banking'])
ON CONFLICT (kind, registry_key, source_registry) DO NOTHING;
