-- migrations/20250101000011_erp_integration_engine.sql

-- ═══════════════════════════════════════════════════════════════
-- CANONICAL DATA MODEL
-- Single source of truth across all connected ERP systems
-- ═══════════════════════════════════════════════════════════════

CREATE TABLE IF NOT EXISTS canonical_customers (
    canonical_id    UUID         PRIMARY KEY DEFAULT gen_random_uuid(),
    user_hash       TEXT,
    tenant_id       TEXT,
    external_ids    JSONB        NOT NULL DEFAULT '{}',  -- {zoho:"12", qb:"34"}
    name            TEXT         NOT NULL,
    email           TEXT,
    phone           TEXT,
    address         JSONB        NOT NULL DEFAULT '{}',
    currency        TEXT         NOT NULL DEFAULT 'KES',
    tax_number      TEXT,        -- KRA PIN for Kenya
    credit_limit    FLOAT8,
    balance         FLOAT8       NOT NULL DEFAULT 0,
    is_active       BOOLEAN      NOT NULL DEFAULT TRUE,
    version         INT          NOT NULL DEFAULT 1,
    last_synced_at  TIMESTAMPTZ,
    created_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    updated_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_canon_cust_tenant ON canonical_customers(tenant_id, is_active);
CREATE INDEX idx_canon_cust_ext    ON canonical_customers USING gin(external_ids);

CREATE TABLE IF NOT EXISTS canonical_invoices (
    canonical_id    UUID         PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT,
    external_ids    JSONB        NOT NULL DEFAULT '{}',
    customer_id     UUID         REFERENCES canonical_customers(canonical_id),
    invoice_number  TEXT         NOT NULL,
    date            DATE         NOT NULL,
    due_date        DATE,
    line_items      JSONB        NOT NULL DEFAULT '[]',
    subtotal        FLOAT8       NOT NULL DEFAULT 0,
    tax_amount      FLOAT8       NOT NULL DEFAULT 0,
    total           FLOAT8       NOT NULL DEFAULT 0,
    amount_paid     FLOAT8       NOT NULL DEFAULT 0,
    balance         FLOAT8       NOT NULL DEFAULT 0,
    currency        TEXT         NOT NULL DEFAULT 'KES',
    status          TEXT         NOT NULL DEFAULT 'draft', -- draft|sent|partial|paid|overdue|cancelled
    payment_terms   TEXT,
    notes           TEXT,
    version         INT          NOT NULL DEFAULT 1,
    last_synced_at  TIMESTAMPTZ,
    created_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    updated_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_canon_inv_tenant   ON canonical_invoices(tenant_id, status);
CREATE INDEX idx_canon_inv_customer ON canonical_invoices(customer_id);
CREATE INDEX idx_canon_inv_ext      ON canonical_invoices USING gin(external_ids);

CREATE TABLE IF NOT EXISTS canonical_payments (
    canonical_id    UUID         PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT,
    external_ids    JSONB        NOT NULL DEFAULT '{}',
    invoice_id      UUID         REFERENCES canonical_invoices(canonical_id),
    customer_id     UUID         REFERENCES canonical_customers(canonical_id),
    amount          FLOAT8       NOT NULL,
    currency        TEXT         NOT NULL DEFAULT 'KES',
    date            DATE         NOT NULL,
    method          TEXT         NOT NULL DEFAULT 'bank',  -- mpesa|bank|cash|card|cheque
    reference       TEXT,        -- M-Pesa receipt, bank ref
    mpesa_receipt   TEXT,        -- specifically for M-Pesa
    status          TEXT         NOT NULL DEFAULT 'settled',
    notes           TEXT,
    version         INT          NOT NULL DEFAULT 1,
    last_synced_at  TIMESTAMPTZ,
    created_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_canon_pay_tenant  ON canonical_payments(tenant_id);
CREATE INDEX idx_canon_pay_invoice ON canonical_payments(invoice_id);
CREATE INDEX idx_canon_pay_mpesa   ON canonical_payments(mpesa_receipt) WHERE mpesa_receipt IS NOT NULL;

CREATE TABLE IF NOT EXISTS canonical_accounts (
    canonical_id    UUID         PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT,
    external_ids    JSONB        NOT NULL DEFAULT '{}',
    code            TEXT,
    name            TEXT         NOT NULL,
    account_type    TEXT         NOT NULL,   -- asset|liability|equity|revenue|expense
    account_subtype TEXT,
    currency        TEXT         NOT NULL DEFAULT 'KES',
    balance         FLOAT8       NOT NULL DEFAULT 0,
    is_active       BOOLEAN      NOT NULL DEFAULT TRUE,
    parent_id       UUID         REFERENCES canonical_accounts(canonical_id),
    version         INT          NOT NULL DEFAULT 1,
    last_synced_at  TIMESTAMPTZ,
    created_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_canon_acc_tenant ON canonical_accounts(tenant_id, is_active);

CREATE TABLE IF NOT EXISTS canonical_journal_entries (
    canonical_id    UUID         PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT,
    external_ids    JSONB        NOT NULL DEFAULT '{}',
    date            DATE         NOT NULL,
    narration       TEXT         NOT NULL,
    lines           JSONB        NOT NULL DEFAULT '[]',  -- [{account_id, debit, credit, description}]
    total_debit     FLOAT8       NOT NULL DEFAULT 0,
    total_credit    FLOAT8       NOT NULL DEFAULT 0,
    currency        TEXT         NOT NULL DEFAULT 'KES',
    status          TEXT         NOT NULL DEFAULT 'posted',
    reference       TEXT,
    version         INT          NOT NULL DEFAULT 1,
    created_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS canonical_products (
    canonical_id    UUID         PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT,
    external_ids    JSONB        NOT NULL DEFAULT '{}',
    sku             TEXT,
    name            TEXT         NOT NULL,
    description     TEXT,
    unit_price      FLOAT8       NOT NULL DEFAULT 0,
    currency        TEXT         NOT NULL DEFAULT 'KES',
    tax_rate        FLOAT8       NOT NULL DEFAULT 16.0,   -- VAT 16% default Kenya
    category        TEXT,
    unit_of_measure TEXT         NOT NULL DEFAULT 'each',
    is_active       BOOLEAN      NOT NULL DEFAULT TRUE,
    version         INT          NOT NULL DEFAULT 1,
    last_synced_at  TIMESTAMPTZ,
    created_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_canon_prod_tenant ON canonical_products(tenant_id, is_active);

-- ═══════════════════════════════════════════════════════════════
-- ERP CONNECTION MANAGEMENT
-- ═══════════════════════════════════════════════════════════════

CREATE TABLE IF NOT EXISTS erp_connections (
    connection_id       UUID         PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id           TEXT         NOT NULL,
    erp_type            TEXT         NOT NULL,  -- erp_type can be zoho|quickbooks|sage|odoo|sap|dynamics|csv
    display_name        TEXT         NOT NULL,  -- Zoho Books - Main Company
    status              TEXT         NOT NULL DEFAULT 'pending', -- pending|active|error|paused|disconnected
    auth_type           TEXT         NOT NULL DEFAULT 'oauth2',  -- oauth2|api_key|csv
    -- Auth tokens (encrypted in secrets manager in production)
    access_token        TEXT,
    refresh_token       TEXT,
    token_expires_at    TIMESTAMPTZ,
    api_key             TEXT,
    -- ERP-specific identifiers
    erp_org_id          TEXT,        -- Zoho org_id, QB realm_id, Xero tenant_id
    erp_org_name        TEXT,
    erp_currency        TEXT         NOT NULL DEFAULT 'KES',
    erp_timezone        TEXT         NOT NULL DEFAULT 'Africa/Nairobi',
    -- Sync configuration
    sync_direction      TEXT         NOT NULL DEFAULT 'bidirectional', -- import|export|bidirectional
    sync_modules        TEXT[]       NOT NULL DEFAULT '{}',  -- customers|invoices|payments|accounts|products
    sync_frequency      TEXT         NOT NULL DEFAULT 'realtime', -- realtime|hourly|daily
    conflict_strategy   TEXT         NOT NULL DEFAULT 'manual_review', -- erp_wins|senti_wins|last_write|manual_review
    source_of_truth     TEXT         NOT NULL DEFAULT 'erp', -- erp|senti
    -- Health
    last_sync_at        TIMESTAMPTZ,
    last_sync_status    TEXT,
    last_error          TEXT,
    total_records_synced INT         NOT NULL DEFAULT 0,
    -- Metadata
    webhook_secret      TEXT,        -- For verifying incoming ERP webhooks
    schema_snapshot     JSONB        NOT NULL DEFAULT '{}',  -- ERP's discovered schema
    created_at          TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    updated_at          TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_erp_conn_tenant ON erp_connections(tenant_id, status);
CREATE UNIQUE INDEX idx_erp_conn_unique ON erp_connections(tenant_id, erp_type, erp_org_id);

-- Field mapping definitions (per connection, per entity type)
CREATE TABLE IF NOT EXISTS erp_field_mappings (
    mapping_id          UUID         PRIMARY KEY DEFAULT gen_random_uuid(),
    connection_id       UUID         NOT NULL REFERENCES erp_connections(connection_id) ON DELETE CASCADE,
    entity_type         TEXT         NOT NULL,  -- customer|invoice|payment|account|product
    senti_field         TEXT         NOT NULL,  -- canonical field name
    erp_field           TEXT         NOT NULL,  -- ERP field path (dot notation)
    transform_fn        TEXT,                   -- none|uppercase|currency_convert|date_format|custom
    transform_config    JSONB        NOT NULL DEFAULT '{}',
    is_required         BOOLEAN      NOT NULL DEFAULT FALSE,
    is_key_field        BOOLEAN      NOT NULL DEFAULT FALSE,  -- used for matching records
    direction           TEXT         NOT NULL DEFAULT 'both', -- import|export|both
    created_at          TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_erp_mappings_conn ON erp_field_mappings(connection_id, entity_type);

-- Sync event log (immutable audit trail across systems)
CREATE TABLE IF NOT EXISTS erp_sync_log (
    log_id              UUID         PRIMARY KEY DEFAULT gen_random_uuid(),
    connection_id       UUID         NOT NULL REFERENCES erp_connections(connection_id),
    tenant_id           TEXT         NOT NULL,
    direction           TEXT         NOT NULL,  -- inbound|outbound
    entity_type         TEXT         NOT NULL,
    entity_id           TEXT         NOT NULL,  -- canonical or ERP ID
    canonical_id        UUID,
    event_type          TEXT         NOT NULL,  -- create|update|delete|conflict
    before_state        JSONB,
    after_state         JSONB,
    erp_response        JSONB,
    success             BOOLEAN      NOT NULL DEFAULT TRUE,
    error_message       TEXT,
    trace_id            TEXT,
    created_at          TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_erp_log_conn   ON erp_sync_log(connection_id, created_at DESC);
CREATE INDEX idx_erp_log_entity ON erp_sync_log(entity_type, entity_id, created_at DESC);

-- Conflict registry (records where both systems changed the same data)
CREATE TABLE IF NOT EXISTS erp_conflicts (
    conflict_id         UUID         PRIMARY KEY DEFAULT gen_random_uuid(),
    connection_id       UUID         NOT NULL REFERENCES erp_connections(connection_id),
    tenant_id           TEXT         NOT NULL,
    entity_type         TEXT         NOT NULL,
    canonical_id        UUID,
    erp_version         JSONB        NOT NULL,  -- current state in ERP
    senti_version       JSONB        NOT NULL,  -- current state in Senti
    conflicting_fields  TEXT[]       NOT NULL DEFAULT '{}',
    resolution          TEXT,        -- erp_wins|senti_wins|manual|auto_merged
    resolved_by         TEXT,
    resolved_at         TIMESTAMPTZ,
    created_at          TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_conflicts_conn ON erp_conflicts(connection_id, resolved_at) WHERE resolved_at IS NULL;

-- Connector templates (pre-built mapping templates by ERP + industry)
CREATE TABLE IF NOT EXISTS erp_connector_templates (
    template_id         UUID         PRIMARY KEY DEFAULT gen_random_uuid(),
    erp_type            TEXT         NOT NULL,
    industry            TEXT         NOT NULL DEFAULT 'all',
    name                TEXT         NOT NULL,
    description         TEXT,
    default_mappings    JSONB        NOT NULL DEFAULT '{}',
    default_modules     TEXT[]       NOT NULL DEFAULT '{}',
    default_sync_dir    TEXT         NOT NULL DEFAULT 'bidirectional',
    is_kenya_optimized  BOOLEAN      NOT NULL DEFAULT FALSE,
    created_at          TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);

-- Seed templates
INSERT INTO erp_connector_templates (erp_type, industry, name, description, default_modules, is_kenya_optimized, default_mappings) VALUES
  ('zoho',       'all',       'Zoho Books Kenya Standard',      'Optimised for Kenya SMEs - KES, M-Pesa, 16% VAT', ARRAY['customers','invoices','payments','accounts'], TRUE,
    '{"customer":{"name":"contact_name","email":"email","tax_number":"tax_id","phone":"phone"},"invoice":{"invoice_number":"invoice_number","date":"date","total":"total","status":"status"}}'::jsonb),
  ('quickbooks', 'all',       'QuickBooks Kenya Standard',      'Kenya chart of accounts, VAT, M-Pesa mapping',    ARRAY['customers','invoices','payments','accounts'], TRUE,
    '{"customer":{"name":"DisplayName","email":"PrimaryEmailAddr.Address","tax_number":"PrimaryTaxIdentifier"}}'::jsonb),
  ('sage',       'all',       'Sage Business Cloud Kenya',      'Sage mapping for Kenya businesses',                ARRAY['customers','invoices','accounts'],            TRUE, '{}'::jsonb),
  ('odoo',       'all',       'Odoo Kenya Setup',               'Odoo with Kenya chart of accounts and taxes',      ARRAY['customers','invoices','payments','accounts','products'], TRUE, '{}'::jsonb),
  ('csv',        'all',       'Excel/CSV Import',               'Flexible import from any spreadsheet',             ARRAY['customers','invoices','payments'],            FALSE, '{}'::jsonb),
  ('zoho',       'sacco',     'Zoho SACCO Template',            'Zoho Books configured for SACCO accounting',       ARRAY['customers','accounts','journal_entries'],     TRUE, '{}'::jsonb),
  ('quickbooks', 'retail',    'QuickBooks Retail Template',     'QuickBooks for retail with inventory',             ARRAY['customers','invoices','payments','products'],  TRUE, '{}'::jsonb)
ON CONFLICT DO NOTHING;
