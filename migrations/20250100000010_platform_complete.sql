-- migrations/20250101000010_platform_complete.sql
-- Complete Senti AI V2 platform data structure
-- Covers ALL domains: identity, tenants, marketplace, billing,
-- conversation, FEE engine, compliance, notifications, analytics, content

-- ═══════════════════════════════════════════════════════════════
-- DOMAIN 1: IDENTITY AND AUTHENTICATION (gaps from Phase 1-6)
-- ═══════════════════════════════════════════════════════════════

-- Extended user profiles (PII-free — all hashed)
CREATE TABLE IF NOT EXISTS user_profiles (
    user_hash       TEXT         PRIMARY KEY REFERENCES users(user_hash),
    display_name    TEXT,
    avatar_url      TEXT,
    timezone        TEXT         NOT NULL DEFAULT 'Africa/Nairobi',
    language        TEXT         NOT NULL DEFAULT 'en',
    locale          TEXT         NOT NULL DEFAULT 'en-KE',
    date_format     TEXT         NOT NULL DEFAULT 'DD/MM/YYYY',
    currency_pref   TEXT         NOT NULL DEFAULT 'KES',
    theme           TEXT         NOT NULL DEFAULT 'dark',
    onboarding_done BOOLEAN      NOT NULL DEFAULT FALSE,
    last_active_at  TIMESTAMPTZ,
    created_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    updated_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);

-- Step-up authentication event log
CREATE TABLE IF NOT EXISTS stepup_events (
    event_id        UUID         PRIMARY KEY DEFAULT gen_random_uuid(),
    user_hash       TEXT         NOT NULL,
    action_type     TEXT         NOT NULL,   -- disbursement|export|admin_action|key_rotation
    challenge_type  TEXT         NOT NULL,   -- webauthn|totp|biometric
    success         BOOLEAN      NOT NULL,
    ip_address      TEXT,
    user_agent      TEXT,
    created_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_stepup_user ON stepup_events(user_hash, created_at DESC);

-- Session audit trail
CREATE TABLE IF NOT EXISTS session_audit (
    audit_id        UUID         PRIMARY KEY DEFAULT gen_random_uuid(),
    session_id      TEXT         NOT NULL,
    user_hash       TEXT         NOT NULL,
    event_type      TEXT         NOT NULL,   -- login|logout|refresh|revoke|stepup
    ip_address      TEXT,
    user_agent      TEXT,
    tenant_id       TEXT,
    created_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_session_audit_user ON session_audit(user_hash, created_at DESC);

-- ═══════════════════════════════════════════════════════════════
-- DOMAIN 2: TENANTS, BRANDING, AND PORTAL CONFIGURATION
-- ═══════════════════════════════════════════════════════════════

-- Tenant branding (white-label per institution)
CREATE TABLE IF NOT EXISTS tenant_branding (
    tenant_id           TEXT         PRIMARY KEY,
    display_name        TEXT         NOT NULL,  -- "Equity Bank Kenya AI"
    short_name          TEXT,                   -- "Equity AI"
    logo_url            TEXT,
    logo_dark_url       TEXT,
    favicon_url         TEXT,
    primary_color       TEXT         NOT NULL DEFAULT '#00C896',
    secondary_color     TEXT,
    accent_color        TEXT,
    font_heading        TEXT         NOT NULL DEFAULT 'Syne',
    font_body           TEXT         NOT NULL DEFAULT 'Inter',
    subdomain           TEXT         UNIQUE,    -- equity.senti.ai
    custom_domain       TEXT         UNIQUE,    -- ai.equitybank.co.ke
    login_background_url TEXT,
    welcome_message     TEXT,
    footer_text         TEXT,
    support_email       TEXT,
    support_phone       TEXT,
    created_at          TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    updated_at          TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);

-- Tenant industry and regulatory profile
CREATE TABLE IF NOT EXISTS tenant_profiles (
    tenant_id           TEXT         PRIMARY KEY,
    industry_type       TEXT         NOT NULL,  -- sacco|commercial_bank|mfi|insurance|investment|fintech|ngo|government|health|education|retail|hospitality|agribusiness|other
    regulatory_bodies   TEXT[]       NOT NULL DEFAULT '{}',  -- CBK|SASRA|IRA|CMA|HELB
    country             TEXT         NOT NULL DEFAULT 'KE',
    countries_operated  TEXT[]       NOT NULL DEFAULT '{"KE"}',
    employee_count      TEXT,        -- range: 1-10|11-50|51-200|201-500|500+
    asset_size          TEXT,        -- range for financial institutions
    year_founded        INT,
    registration_number TEXT,
    tax_pin             TEXT,
    website             TEXT,
    created_at          TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);

-- Portal configurations (ICT admin defines one per role type)
CREATE TABLE IF NOT EXISTS portal_configs (
    config_id           UUID         PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id           TEXT         NOT NULL,
    config_name         TEXT         NOT NULL,   -- "CFO Portal", "Loan Officer - Branches"
    role_label          TEXT         NOT NULL,   -- displayed to user
    description         TEXT,
    default_mode        TEXT         NOT NULL DEFAULT 'chat',   -- chat|dashboard|document|workflow
    default_dashboard_id UUID,
    left_panel_config   JSONB        NOT NULL DEFAULT '{}',
    right_panel_config  JSONB        NOT NULL DEFAULT '{}',
    chat_config         JSONB        NOT NULL DEFAULT '{}',
    allowed_tool_slugs  TEXT[]       NOT NULL DEFAULT '{}',
    allowed_data_sources TEXT[]      NOT NULL DEFAULT '{}',
    output_defaults     JSONB        NOT NULL DEFAULT '{}',
    pinned_workflow_slugs TEXT[]     NOT NULL DEFAULT '{}',
    widget_layout       JSONB        NOT NULL DEFAULT '[]',
    is_active           BOOLEAN      NOT NULL DEFAULT TRUE,
    created_by          TEXT         NOT NULL,
    created_at          TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    updated_at          TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    UNIQUE(tenant_id, config_name)
);
CREATE INDEX idx_portal_configs_tenant ON portal_configs(tenant_id, is_active);

-- User portal assignments (ICT admin assigns users to portal configs)
CREATE TABLE IF NOT EXISTS user_portal_assignments (
    assignment_id       UUID         PRIMARY KEY DEFAULT gen_random_uuid(),
    user_hash           TEXT         NOT NULL,
    tenant_id           TEXT         NOT NULL,
    config_id           UUID         NOT NULL REFERENCES portal_configs(config_id),
    assigned_by         TEXT         NOT NULL,   -- ICT admin user_hash
    assigned_at         TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    notes               TEXT,
    is_active           BOOLEAN      NOT NULL DEFAULT TRUE,
    UNIQUE(user_hash, tenant_id)
);
CREATE INDEX idx_portal_assignments_user ON user_portal_assignments(user_hash, tenant_id);

-- Tenant custom roles (ICT admin defines role labels)
CREATE TABLE IF NOT EXISTS tenant_roles (
    role_id             UUID         PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id           TEXT         NOT NULL,
    role_key            TEXT         NOT NULL,   -- internal key
    role_label          TEXT         NOT NULL,   -- "Chief Financial Officer"
    role_category       TEXT         NOT NULL,   -- executive|management|operations|compliance|analyst|support
    permission_level    INT          NOT NULL DEFAULT 1,   -- 1-10 (10 = highest)
    description         TEXT,
    is_active           BOOLEAN      NOT NULL DEFAULT TRUE,
    created_at          TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    UNIQUE(tenant_id, role_key)
);

-- ICT admin action log (all config changes are audited)
CREATE TABLE IF NOT EXISTS ict_admin_audit (
    log_id              UUID         PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id           TEXT         NOT NULL,
    admin_user_hash     TEXT         NOT NULL,
    action              TEXT         NOT NULL,   -- create_portal|assign_user|activate_tool|update_branding
    entity_type         TEXT         NOT NULL,   -- portal_config|user_assignment|tool_activation|branding
    entity_id           TEXT,
    before_state        JSONB,
    after_state         JSONB,
    ip_address          TEXT,
    created_at          TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_ict_audit_tenant ON ict_admin_audit(tenant_id, created_at DESC);

-- Dashboard configurations (saved dashboards per user or tenant)
CREATE TABLE IF NOT EXISTS dashboard_configs (
    dashboard_id        UUID         PRIMARY KEY DEFAULT gen_random_uuid(),
    owner_hash          TEXT,        -- user-owned
    tenant_id           TEXT,        -- or tenant-wide
    name                TEXT         NOT NULL,
    description         TEXT,
    is_tenant_default   BOOLEAN      NOT NULL DEFAULT FALSE,
    widgets             JSONB        NOT NULL DEFAULT '[]',
    layout              JSONB        NOT NULL DEFAULT '{}',
    refresh_interval_s  INT          NOT NULL DEFAULT 300,
    is_public           BOOLEAN      NOT NULL DEFAULT FALSE,
    created_at          TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    updated_at          TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_dashboards_owner ON dashboard_configs(owner_hash);
CREATE INDEX idx_dashboards_tenant ON dashboard_configs(tenant_id, is_tenant_default);

-- ═══════════════════════════════════════════════════════════════
-- DOMAIN 3: MARKETPLACE
-- ═══════════════════════════════════════════════════════════════

-- Marketplace sections (top-level navigation in marketplace UI)
CREATE TABLE IF NOT EXISTS marketplace_sections (
    section_id      TEXT         PRIMARY KEY,   -- featured|tools|skills|mcp|integrations|templates|packs|data_feeds
    label           TEXT         NOT NULL,
    description     TEXT,
    icon_name       TEXT,
    sort_order      INT          NOT NULL DEFAULT 0,
    is_active       BOOLEAN      NOT NULL DEFAULT TRUE
);

INSERT INTO marketplace_sections VALUES
  ('featured',     'Featured',       'Curated highlights and new arrivals',         'star',          0, TRUE),
  ('tools',        'Tools',          'Functional modules and applications',          'tool',          1, TRUE),
  ('skills',       'Skills',         'AI capability extensions and knowledge packs', 'brain',         2, TRUE),
  ('mcp',          'MCP Connectors', 'Connect external services via MCP protocol',   'plug',          3, TRUE),
  ('integrations', 'Integrations',   'Connect third-party services and APIs',        'link',          4, TRUE),
  ('templates',    'Templates',      'Pre-built reports, dashboards, and workflows', 'file-template', 5, TRUE),
  ('packs',        'Industry Packs', 'Bundled solutions for specific verticals',     'package',       6, TRUE),
  ('data_feeds',   'Data Feeds',     'Live data subscriptions and market feeds',     'database',      7, TRUE)
ON CONFLICT (section_id) DO NOTHING;

-- Marketplace categories (hierarchical)
CREATE TABLE IF NOT EXISTS marketplace_categories (
    category_id     TEXT         PRIMARY KEY,
    parent_id       TEXT         REFERENCES marketplace_categories(category_id),
    section_id      TEXT         NOT NULL REFERENCES marketplace_sections(section_id),
    label           TEXT         NOT NULL,
    icon_name       TEXT,
    sort_order      INT          NOT NULL DEFAULT 0
);

INSERT INTO marketplace_categories (category_id, parent_id, section_id, label, sort_order) VALUES
  -- Tools categories
  ('finance',        NULL, 'tools', 'Finance and Accounting',   1),
  ('credit',         NULL, 'tools', 'Credit and Lending',       2),
  ('compliance',     NULL, 'tools', 'Compliance and Regulatory',3),
  ('risk',           NULL, 'tools', 'Risk Management',          4),
  ('bi',             NULL, 'tools', 'Business Intelligence',    5),
  ('documents',      NULL, 'tools', 'Document Generation',      6),
  ('markets',        NULL, 'tools', 'Markets and Investment',   7),
  ('hr',             NULL, 'tools', 'HR and Payroll',           8),
  ('pos',            NULL, 'tools', 'Point of Sale',            9),
  ('insurance',      NULL, 'tools', 'Insurance',               10),
  ('healthcare',     NULL, 'tools', 'Healthcare',              11),
  ('agriculture',    NULL, 'tools', 'Agriculture',             12),
  ('realestate',     NULL, 'tools', 'Real Estate',             13),
  ('education',      NULL, 'tools', 'Education',               14),
  ('hospitality',    NULL, 'tools', 'Hospitality',             15),
  ('government',     NULL, 'tools', 'Government and Public Sector', 16),
  -- Skills categories
  ('knowledge',      NULL, 'skills', 'Knowledge Packs',         1),
  ('language',       NULL, 'skills', 'Language and Communication', 2),
  ('domain',         NULL, 'skills', 'Domain Expertise',         3),
  ('automation',     NULL, 'skills', 'Workflow Automation',      4),
  -- MCP categories
  ('mcp_finance',    NULL, 'mcp',  'Banking and Finance',        1),
  ('mcp_productivity',NULL,'mcp',  'Productivity',               2),
  ('mcp_crm',        NULL, 'mcp',  'CRM and Sales',              3),
  ('mcp_devtools',   NULL, 'mcp',  'Developer Tools',            4),
  ('mcp_comms',      NULL, 'mcp',  'Communication',              5),
  -- Integration categories
  ('int_erp',        NULL, 'integrations', 'ERP Systems',         1),
  ('int_banking',    NULL, 'integrations', 'Core Banking',        2),
  ('int_payments',   NULL, 'integrations', 'Payments',            3),
  ('int_ecommerce',  NULL, 'integrations', 'E-Commerce',          4),
  -- Template categories
  ('tpl_reports',    NULL, 'templates', 'Reports',                1),
  ('tpl_dashboards', NULL, 'templates', 'Dashboards',             2),
  ('tpl_workflows',  NULL, 'templates', 'Workflows',              3),
  ('tpl_docs',       NULL, 'templates', 'Documents',              4),
  -- Pack categories
  ('pack_sacco',     NULL, 'packs', 'SACCO',                      1),
  ('pack_bank',      NULL, 'packs', 'Commercial Banking',         2),
  ('pack_mfi',       NULL, 'packs', 'Microfinance',               3),
  ('pack_insurance', NULL, 'packs', 'Insurance',                  4),
  ('pack_investment',NULL, 'packs', 'Investment',                 5),
  ('pack_retail',    NULL, 'packs', 'Retail and Commerce',        6),
  ('pack_health',    NULL, 'packs', 'Healthcare',                 7),
  ('pack_agri',      NULL, 'packs', 'Agribusiness',               8),
  -- Data feed categories
  ('feed_markets',   NULL, 'data_feeds', 'Market Data',           1),
  ('feed_macro',     NULL, 'data_feeds', 'Macroeconomic Data',    2),
  ('feed_news',      NULL, 'data_feeds', 'News and Media',        3),
  ('feed_regulatory',NULL, 'data_feeds', 'Regulatory Data',       4)
ON CONFLICT (category_id) DO NOTHING;

-- The marketplace catalog (all items)
CREATE TABLE IF NOT EXISTS marketplace_items (
    item_id             UUID         PRIMARY KEY DEFAULT gen_random_uuid(),
    slug                TEXT         NOT NULL UNIQUE,
    section_id          TEXT         NOT NULL REFERENCES marketplace_sections(section_id),
    category_id         TEXT         REFERENCES marketplace_categories(category_id),
    item_type           TEXT         NOT NULL,   -- tool|skill|mcp|integration|template|pack|data_feed
    name                TEXT         NOT NULL,
    tagline             TEXT,
    description         TEXT,
    long_description    TEXT,
    icon_url            TEXT,
    screenshot_urls     TEXT[]       NOT NULL DEFAULT '{}',
    banner_url          TEXT,
    -- Access control
    min_tier            TEXT         NOT NULL DEFAULT 'personal',   -- personal|business|institutional
    is_free             BOOLEAN      NOT NULL DEFAULT FALSE,
    pricing_model       TEXT         NOT NULL DEFAULT 'included',   -- included|addon|usage_based|pack
    price_monthly       FLOAT8,
    price_annual        FLOAT8,
    currency            TEXT         NOT NULL DEFAULT 'KES',
    -- Metadata
    developer           TEXT         NOT NULL DEFAULT 'Senti AI',
    version             TEXT         NOT NULL DEFAULT '1.0.0',
    tags                TEXT[]       NOT NULL DEFAULT '{}',
    industries          TEXT[]       NOT NULL DEFAULT '{"all"}',    -- sacco|bank|mfi|insurance|all etc
    countries           TEXT[]       NOT NULL DEFAULT '{"all"}',
    -- Dependencies and compatibility
    requires_slugs      TEXT[]       NOT NULL DEFAULT '{}',         -- other items required
    conflicts_with      TEXT[]       NOT NULL DEFAULT '{}',
    -- MCP-specific
    mcp_server_url      TEXT,        -- for mcp type items
    mcp_auth_type       TEXT,        -- oauth|api_key|none
    mcp_oauth_scopes    TEXT[],
    -- Status
    is_active           BOOLEAN      NOT NULL DEFAULT TRUE,
    is_featured         BOOLEAN      NOT NULL DEFAULT FALSE,
    is_new              BOOLEAN      NOT NULL DEFAULT FALSE,
    is_preview          BOOLEAN      NOT NULL DEFAULT FALSE,        -- coming soon
    is_verified         BOOLEAN      NOT NULL DEFAULT TRUE,         -- Senti-verified
    install_count       INT          NOT NULL DEFAULT 0,
    rating_avg          FLOAT4,
    rating_count        INT          NOT NULL DEFAULT 0,
    sort_order          INT          NOT NULL DEFAULT 0,
    created_at          TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    updated_at          TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_items_section   ON marketplace_items(section_id, is_active, sort_order);
CREATE INDEX idx_items_tier      ON marketplace_items(min_tier, is_active);
CREATE INDEX idx_items_category  ON marketplace_items(category_id, is_active);
CREATE INDEX idx_items_featured  ON marketplace_items(is_featured, is_active);
CREATE INDEX idx_items_search    ON marketplace_items USING gin(to_tsvector('english', name || ' ' || COALESCE(tagline,'') || ' ' || COALESCE(description,'')));

-- Item features (bullet points on the item detail page)
CREATE TABLE IF NOT EXISTS marketplace_item_features (
    feature_id      UUID         PRIMARY KEY DEFAULT gen_random_uuid(),
    item_id         UUID         NOT NULL REFERENCES marketplace_items(item_id) ON DELETE CASCADE,
    feature_text    TEXT         NOT NULL,
    sort_order      INT          NOT NULL DEFAULT 0
);

-- Industry packs (bundles with included item slugs)
CREATE TABLE IF NOT EXISTS marketplace_packs (
    pack_id         UUID         PRIMARY KEY DEFAULT gen_random_uuid(),
    item_id         UUID         NOT NULL REFERENCES marketplace_items(item_id) ON DELETE CASCADE,
    included_slugs  TEXT[]       NOT NULL DEFAULT '{}',
    savings_pct     INT          NOT NULL DEFAULT 0,     -- % savings vs buying individually
    UNIQUE(item_id)
);

-- User/tenant item activations (the installed state)
CREATE TABLE IF NOT EXISTS item_activations (
    activation_id   UUID         PRIMARY KEY DEFAULT gen_random_uuid(),
    item_slug       TEXT         NOT NULL,
    user_hash       TEXT,        -- for personal/business
    tenant_id       TEXT,        -- for institutional
    activated_by    TEXT         NOT NULL,
    status          TEXT         NOT NULL DEFAULT 'active',  -- active|suspended|expired|cancelled
    billing_ref     TEXT,
    trial_ends_at   TIMESTAMPTZ,
    expires_at      TIMESTAMPTZ,
    config          JSONB        NOT NULL DEFAULT '{}',     -- item-specific configuration
    activated_at    TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    updated_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    CHECK (user_hash IS NOT NULL OR tenant_id IS NOT NULL)
);
CREATE UNIQUE INDEX idx_activations_user_slug   ON item_activations(user_hash,  item_slug) WHERE user_hash  IS NOT NULL;
CREATE UNIQUE INDEX idx_activations_tenant_slug ON item_activations(tenant_id,  item_slug) WHERE tenant_id  IS NOT NULL;
CREATE INDEX idx_activations_status             ON item_activations(status);

-- MCP connection registry (per user or tenant)
CREATE TABLE IF NOT EXISTS mcp_connections (
    connection_id   UUID         PRIMARY KEY DEFAULT gen_random_uuid(),
    item_slug       TEXT         NOT NULL,      -- references marketplace_items.slug
    user_hash       TEXT,
    tenant_id       TEXT,
    server_url      TEXT         NOT NULL,
    server_name     TEXT         NOT NULL,
    auth_type       TEXT         NOT NULL DEFAULT 'none',   -- oauth|api_key|none
    access_token    TEXT,        -- encrypted
    refresh_token   TEXT,        -- encrypted
    token_expires_at TIMESTAMPTZ,
    api_key_ref     TEXT,        -- reference to secrets manager
    discovered_tools JSONB       NOT NULL DEFAULT '[]',     -- tool schemas from MCP discovery
    last_ping_at    TIMESTAMPTZ,
    is_active       BOOLEAN      NOT NULL DEFAULT TRUE,
    connected_at    TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    updated_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_mcp_user   ON mcp_connections(user_hash,  is_active);
CREATE INDEX idx_mcp_tenant ON mcp_connections(tenant_id,  is_active);

-- Tool usage events (what users actually use)
CREATE TABLE IF NOT EXISTS item_usage_events (
    event_id        BIGSERIAL    PRIMARY KEY,
    item_slug       TEXT         NOT NULL,
    user_hash       TEXT,
    tenant_id       TEXT,
    event_type      TEXT         NOT NULL,   -- open|action|export|error
    event_data      JSONB        NOT NULL DEFAULT '{}',
    created_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_usage_item   ON item_usage_events(item_slug, created_at DESC);
CREATE INDEX idx_usage_user   ON item_usage_events(user_hash, created_at DESC);
CREATE INDEX idx_usage_tenant ON item_usage_events(tenant_id, created_at DESC);

-- Item reviews and ratings
CREATE TABLE IF NOT EXISTS item_reviews (
    review_id       UUID         PRIMARY KEY DEFAULT gen_random_uuid(),
    item_slug       TEXT         NOT NULL,
    user_hash       TEXT         NOT NULL,
    rating          INT          NOT NULL CHECK (rating BETWEEN 1 AND 5),
    review_text     TEXT,
    is_verified     BOOLEAN      NOT NULL DEFAULT FALSE,  -- verified purchaser
    created_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);
CREATE UNIQUE INDEX idx_reviews_unique ON item_reviews(item_slug, user_hash);

-- Seed core marketplace items
INSERT INTO marketplace_items (slug, section_id, category_id, item_type, name, tagline, min_tier, is_free, pricing_model, is_featured, is_active, developer, tags, industries) VALUES
  -- TOOLS: Finance
  ('gl-engine',          'tools','finance',     'tool','General Ledger Engine',       'Double-entry bookkeeping and chart of accounts', 'business',     FALSE,'addon', TRUE,  TRUE,'Senti AI',ARRAY['accounting','ledger'],          ARRAY['all']),
  ('treasury-suite',     'tools','finance',     'tool','Treasury Management Suite',   'Cash positioning, liquidity, FX exposure',       'institutional',FALSE,'addon', FALSE, TRUE,'Senti AI',ARRAY['treasury','finance'],          ARRAY['bank','mfi']),
  ('consolidation',      'tools','finance',     'tool','Multi-Entity Consolidation',  'Group P&L, balance sheet, eliminations',         'institutional',FALSE,'addon', FALSE, TRUE,'Senti AI',ARRAY['consolidation','group'],        ARRAY['bank']),
  ('budget-tracker',     'tools','finance',     'tool','Budget vs Actual Tracker',    'Plan vs performance with variance analysis',     'business',     FALSE,'addon', FALSE, TRUE,'Senti AI',ARRAY['budget','planning'],           ARRAY['all']),
  ('cashflow-forecast',  'tools','finance',     'tool','Cash Flow Forecasting',       '90-day rolling cash flow with alerts',           'business',     TRUE, 'included',FALSE,TRUE,'Senti AI',ARRAY['cashflow','forecast'],        ARRAY['all']),
  -- TOOLS: Credit
  ('credit-appraisal',   'tools','credit',      'tool','Credit Appraisal Engine',     'Full loan appraisal reports with scoring',       'institutional',FALSE,'addon', TRUE,  TRUE,'Senti AI',ARRAY['credit','loan'],              ARRAY['sacco','bank','mfi']),
  ('par-monitor',        'tools','credit',      'tool','PAR Monitoring Dashboard',    'Real-time PAR 30/60/90 with SASRA thresholds',  'institutional',FALSE,'addon', TRUE,  TRUE,'Senti AI',ARRAY['par','sacco','sasra'],         ARRAY['sacco','mfi']),
  ('member-360',         'tools','credit',      'tool','Member 360 View',             'Complete member profile with loan and savings', 'institutional',FALSE,'addon', FALSE, TRUE,'Senti AI',ARRAY['member','sacco'],              ARRAY['sacco','mfi']),
  ('arrears-board',      'tools','credit',      'tool','Arrears Recovery Board',      'Kanban-style loan aging and recovery tracker',  'institutional',FALSE,'addon', FALSE, TRUE,'Senti AI',ARRAY['arrears','collections'],        ARRAY['sacco','bank','mfi']),
  ('credit-scoring',     'tools','credit',      'tool','Credit Scoring Simulator',    'Rule-based eligibility and scoring engine',     'institutional',FALSE,'addon', FALSE, TRUE,'Senti AI',ARRAY['scoring','risk'],              ARRAY['sacco','bank','mfi']),
  -- TOOLS: Compliance
  ('cbk-return',         'tools','compliance',  'tool','CBK Return Generator',        'Auto-fill CBK supervisory returns from data',   'institutional',FALSE,'addon', TRUE,  TRUE,'Senti AI',ARRAY['cbk','regulatory'],            ARRAY['bank']),
  ('sasra-suite',        'tools','compliance',  'tool','SASRA Compliance Suite',      'Full SASRA returns, PAR, capital adequacy',     'institutional',FALSE,'addon', TRUE,  TRUE,'Senti AI',ARRAY['sasra','sacco','compliance'],  ARRAY['sacco']),
  ('kra-package',        'tools','compliance',  'tool','KRA Filing Package',          'PAYE, VAT, TOT, WHT auto-generated filings',    'business',     FALSE,'addon', FALSE, TRUE,'Senti AI',ARRAY['kra','tax'],                  ARRAY['all']),
  ('ira-package',        'tools','compliance',  'tool','IRA Compliance Package',      'Insurance Regulatory Authority filings',        'institutional',FALSE,'addon', FALSE, TRUE,'Senti AI',ARRAY['ira','insurance'],             ARRAY['insurance']),
  ('cma-package',        'tools','compliance',  'tool','CMA Compliance Package',      'Capital Markets Authority regulatory tools',    'institutional',FALSE,'addon', FALSE, TRUE,'Senti AI',ARRAY['cma','investment'],            ARRAY['investment']),
  -- TOOLS: Risk
  ('risk-cockpit',       'tools','risk',        'tool','Risk Cockpit',               'NPL, heatmaps, sector concentration, alerts',    'institutional',FALSE,'addon', TRUE,  TRUE,'Senti AI',ARRAY['risk','npl','analytics'],       ARRAY['bank','sacco','mfi']),
  ('stress-testing',     'tools','risk',        'tool','Stress Testing Engine',       'Rate shock and portfolio stress scenarios',     'institutional',FALSE,'addon', FALSE, TRUE,'Senti AI',ARRAY['stress','scenarios'],           ARRAY['bank','mfi']),
  ('audit-workflow',     'tools','risk',        'tool','Audit Workflow and Findings', 'Internal audit programme and finding tracker',  'institutional',FALSE,'addon', FALSE, TRUE,'Senti AI',ARRAY['audit','compliance'],           ARRAY['all']),
  -- TOOLS: BI
  ('bi-builder',         'tools','bi',          'tool','BI Dashboard Builder',       'Natural language to live dashboards',            'institutional',FALSE,'addon', TRUE,  TRUE,'Senti AI',ARRAY['bi','dashboard','analytics'],   ARRAY['all']),
  ('esg-suite',          'tools','bi',          'tool','ESG Reporting Suite',         'GRI/SASB-aligned sustainability reports',       'institutional',FALSE,'addon', FALSE, TRUE,'Senti AI',ARRAY['esg','sustainability'],         ARRAY['all']),
  ('kpi-tracker',        'tools','bi',          'tool','KPI and OKR Tracker',         'Strategic objectives and key result tracking',  'business',     FALSE,'addon', FALSE, TRUE,'Senti AI',ARRAY['kpi','okr','strategy'],        ARRAY['all']),
  -- TOOLS: Documents
  ('board-pack',         'tools','documents',   'tool','Board Pack Generator',        'One-click complete board meeting packages',     'institutional',FALSE,'addon', TRUE,  TRUE,'Senti AI',ARRAY['board','governance','pdf'],    ARRAY['all']),
  ('pptx-builder',       'tools','documents',   'tool','Presentation Builder',        'AI-generated slide decks from your data',       'business',     FALSE,'addon', TRUE,  TRUE,'Senti AI',ARRAY['powerpoint','slides','pptx'],  ARRAY['all']),
  ('annual-report',      'tools','documents',   'tool','Annual Report Generator',     'Professional annual reports from live data',    'institutional',FALSE,'addon', FALSE, TRUE,'Senti AI',ARRAY['annual','report'],             ARRAY['all']),
  ('financial-stmts',    'tools','documents',   'tool','Financial Statements Generator','P&L, balance sheet, cash flow generation',   'business',     FALSE,'addon', FALSE, TRUE,'Senti AI',ARRAY['financial','statements','pdf'], ARRAY['all']),
  -- TOOLS: Markets
  ('markets-cockpit',    'tools','markets',     'tool','Global Markets Cockpit',     'Live data from 60+ global exchanges',            'business',     FALSE,'addon', TRUE,  TRUE,'Senti AI',ARRAY['markets','stocks','nse'],      ARRAY['all']),
  ('portfolio-analytics','tools','markets',     'tool','Portfolio Analytics',         'Performance attribution and risk metrics',      'business',     FALSE,'addon', FALSE, TRUE,'Senti AI',ARRAY['portfolio','performance'],      ARRAY['all']),
  ('investment-research','tools','markets',     'tool','Investment Research Workspace','Notes, thesis, comparisons with live data',   'institutional',FALSE,'addon', FALSE, TRUE,'Senti AI',ARRAY['research','investment'],         ARRAY['investment','bank']),
  -- TOOLS: POS
  ('pos-retail',         'tools','pos',         'tool','Retail POS',                  'Point of sale for general retail businesses',   'business',     FALSE,'addon', TRUE,  TRUE,'Senti AI',ARRAY['pos','retail','inventory'],    ARRAY['retail']),
  ('pos-restaurant',     'tools','pos',         'tool','Restaurant POS',              'F&B point of sale with table management',       'business',     FALSE,'addon', FALSE, TRUE,'Senti AI',ARRAY['pos','restaurant','fnb'],      ARRAY['hospitality']),
  ('pos-pharmacy',       'tools','pos',         'tool','Pharmacy POS',               'Drug dispensing with expiry and batch tracking', 'business',     FALSE,'addon', FALSE, TRUE,'Senti AI',ARRAY['pos','pharmacy','health'],     ARRAY['healthcare']),
  ('pos-salon',          'tools','pos',         'tool','Salon and Beauty POS',        'Appointment, services, and product sales',      'business',     FALSE,'addon', FALSE, TRUE,'Senti AI',ARRAY['pos','salon','services'],      ARRAY['hospitality']),
  -- TOOLS: Insurance
  ('claims-workflow',    'tools','insurance',   'tool','Claims Processing Workflow',  'End-to-end claims management and settlement',  'institutional',FALSE,'addon', TRUE,  TRUE,'Senti AI',ARRAY['claims','insurance'],            ARRAY['insurance']),
  ('policy-admin',       'tools','insurance',   'tool','Policy Administration',       'Policy lifecycle, premiums, renewals',          'institutional',FALSE,'addon', FALSE, TRUE,'Senti AI',ARRAY['policy','insurance'],           ARRAY['insurance']),
  ('actuarial-tools',    'tools','insurance',   'tool','Actuarial Calculation Tools', 'Reserve calculations and risk pricing',         'institutional',FALSE,'addon', FALSE, TRUE,'Senti AI',ARRAY['actuarial','reserves'],         ARRAY['insurance']),
  ('underwriting',       'tools','insurance',   'tool','Underwriting Engine',         'Motor, life, and health underwriting tools',    'institutional',FALSE,'addon', FALSE, TRUE,'Senti AI',ARRAY['underwriting','insurance'],     ARRAY['insurance']),
  -- TOOLS: HR
  ('payroll-engine',     'tools','hr',          'tool','Payroll Engine',              'Full payroll with PAYE, NSSF, SHA, Housing',   'business',     FALSE,'addon', TRUE,  TRUE,'Senti AI',ARRAY['payroll','hr','paye'],          ARRAY['all']),
  ('expense-mgmt',       'tools','hr',          'tool','Expense Management',          'Staff expense submission, approval, reporting', 'business',     FALSE,'addon', FALSE, TRUE,'Senti AI',ARRAY['expenses','hr'],               ARRAY['all']),
  ('leave-tracker',      'tools','hr',          'tool','Leave and Benefits Tracker',  'Annual leave, sick leave, benefits management', 'business',     FALSE,'addon', FALSE, TRUE,'Senti AI',ARRAY['leave','hr','benefits'],        ARRAY['all']),
  -- SKILLS
  ('skill-sacco',        'skills','domain',     'skill','SACCO Intelligence Pack',   'Deep SACCO domain knowledge and SASRA rules',   'business',     FALSE,'addon', TRUE,  TRUE,'Senti AI',ARRAY['sacco','knowledge'],            ARRAY['sacco']),
  ('skill-banking',      'skills','domain',     'skill','Banking Knowledge Pack',     'Commercial banking, CBK regulations, Basel',   'business',     FALSE,'addon', TRUE,  TRUE,'Senti AI',ARRAY['banking','knowledge'],           ARRAY['bank']),
  ('skill-insurance',    'skills','domain',     'skill','Insurance Knowledge Pack',   'Underwriting, actuarial, IRA regulations',      'business',     FALSE,'addon', FALSE, TRUE,'Senti AI',ARRAY['insurance','knowledge'],         ARRAY['insurance']),
  ('skill-swahili',      'skills','language',   'skill','Swahili Language Pack',      'Enhanced Swahili and Sheng financial vocabulary','personal',    TRUE, 'included',TRUE, TRUE,'Senti AI',ARRAY['swahili','language'],           ARRAY['all']),
  ('skill-legal',        'skills','knowledge',  'skill','Kenya Legal Pack',           'Kenya law references for document drafting',    'business',     FALSE,'addon', FALSE, TRUE,'Senti AI',ARRAY['legal','kenya'],               ARRAY['all']),
  ('skill-agri',         'skills','domain',     'skill','Agribusiness Intelligence',  'Agricultural finance, seasons, commodities',    'business',     FALSE,'addon', FALSE, TRUE,'Senti AI',ARRAY['agriculture','agri'],           ARRAY['agribusiness']),
  ('skill-automation',   'skills','automation', 'skill','Workflow Automation Pack',   'Pre-built automation rules and triggers',       'business',     FALSE,'addon', FALSE, TRUE,'Senti AI',ARRAY['automation','workflow'],         ARRAY['all']),
  -- MCP CONNECTORS
  ('mcp-google-drive',   'mcp','mcp_productivity','mcp','Google Drive',              'Access and search files in Google Drive',        'personal',     TRUE, 'included',TRUE, TRUE,'Google',   ARRAY['google','drive','files'],       ARRAY['all']),
  ('mcp-gmail',          'mcp','mcp_productivity','mcp','Gmail',                      'Read, send, and search emails in Gmail',        'personal',     TRUE, 'included',FALSE, TRUE,'Google',   ARRAY['google','email','gmail'],       ARRAY['all']),
  ('mcp-slack',          'mcp','mcp_comms',    'mcp','Slack',                         'Read and send messages in Slack workspaces',    'business',     FALSE,'addon', TRUE,  TRUE,'Slack',    ARRAY['slack','messaging','teams'],    ARRAY['all']),
  ('mcp-teams',          'mcp','mcp_comms',    'mcp','Microsoft Teams',              'Connect to Teams channels and meetings',         'business',     FALSE,'addon', FALSE, TRUE,'Microsoft', ARRAY['teams','microsoft','messaging'],ARRAY['all']),
  ('mcp-notion',         'mcp','mcp_productivity','mcp','Notion',                     'Access Notion databases and pages',             'business',     FALSE,'addon', FALSE, TRUE,'Notion',   ARRAY['notion','notes','wiki'],        ARRAY['all']),
  ('mcp-github',         'mcp','mcp_devtools', 'mcp','GitHub',                        'Access repositories, issues, and PRs',         'business',     FALSE,'addon', FALSE, TRUE,'GitHub',   ARRAY['github','code','devops'],       ARRAY['all']),
  ('mcp-jira',           'mcp','mcp_devtools', 'mcp','Jira',                          'Access and manage Jira projects and tickets',  'business',     FALSE,'addon', FALSE, TRUE,'Atlassian',ARRAY['jira','tickets','projects'],   ARRAY['all']),
  ('mcp-hubspot',        'mcp','mcp_crm',      'mcp','HubSpot CRM',                  'Access contacts, deals, and pipeline data',     'business',     FALSE,'addon', TRUE,  TRUE,'HubSpot',  ARRAY['crm','hubspot','sales'],        ARRAY['all']),
  ('mcp-salesforce',     'mcp','mcp_crm',      'mcp','Salesforce',                   'Connect to Salesforce CRM and data',            'institutional',FALSE,'addon', FALSE, TRUE,'Salesforce',ARRAY['salesforce','crm'],            ARRAY['all']),
  ('mcp-xero',           'mcp','mcp_finance',  'mcp','Xero Accounting',              'Connect to Xero chart of accounts and data',    'business',     FALSE,'addon', FALSE, TRUE,'Xero',     ARRAY['xero','accounting','erp'],      ARRAY['all']),
  ('mcp-quickbooks',     'mcp','mcp_finance',  'mcp','QuickBooks',                   'Connect to QuickBooks Online company data',     'business',     FALSE,'addon', FALSE, TRUE,'Intuit',   ARRAY['quickbooks','accounting'],      ARRAY['all']),
  ('mcp-sage',           'mcp','mcp_finance',  'mcp','Sage Business Cloud',          'Connect to Sage accounting and payroll',        'business',     FALSE,'addon', FALSE, TRUE,'Sage',     ARRAY['sage','accounting','erp'],      ARRAY['all']),
  -- DATA FEEDS
  ('feed-nse',           'data_feeds','feed_markets','data_feed','NSE Kenya Live Feed','Real-time NSE prices via direct connection',  'business',     FALSE,'addon', TRUE,  TRUE,'Senti AI',ARRAY['nse','kenya','stocks'],        ARRAY['all']),
  ('feed-global-markets','data_feeds','feed_markets','data_feed','Global Markets Feed','60+ exchanges via yfinance aggregation',       'business',     TRUE, 'included',FALSE,TRUE,'Senti AI',ARRAY['markets','global','stocks'],  ARRAY['all']),
  ('feed-crypto',        'data_feeds','feed_markets','data_feed','Crypto Feed',        'Live crypto prices from CoinGecko',           'personal',     TRUE, 'included',FALSE,TRUE,'Senti AI',ARRAY['crypto','bitcoin','ethereum'], ARRAY['all']),
  ('feed-cbk',           'data_feeds','feed_macro', 'data_feed','CBK Data Feed',      'Central Bank of Kenya rates and bulletins',   'personal',     TRUE, 'included',FALSE,TRUE,'Senti AI',ARRAY['cbk','kenya','rates'],         ARRAY['all']),
  ('feed-economic',      'data_feeds','feed_macro', 'data_feed','Africa Economic Data','GDP, inflation, trade data for 54 countries','business',     FALSE,'addon', FALSE,TRUE,'Senti AI',ARRAY['macro','africa','economic'],    ARRAY['all']),
  ('feed-news-global',   'data_feeds','feed_news',  'data_feed','Global Financial News','NewsAPI financial news from 80+ sources',   'business',     FALSE,'addon', FALSE,TRUE,'Senti AI',ARRAY['news','financial','global'],    ARRAY['all'])
ON CONFLICT (slug) DO NOTHING;

-- Industry packs seed data
INSERT INTO marketplace_items (slug, section_id, category_id, item_type, name, tagline, min_tier, pricing_model, price_monthly, is_featured, developer, tags, industries) VALUES
  ('pack-sacco',    'packs','pack_sacco',     'pack','SACCO Complete Pack',    'Everything a SACCO needs — compliance, credit, members',  'institutional',  'pack', 15000, TRUE,  'Senti AI', ARRAY['sacco','sasra'],     ARRAY['sacco']),
  ('pack-bank',     'packs','pack_bank',      'pack','Commercial Bank Pack',   'CBK compliance, treasury, credit risk, multi-entity',      'institutional',  'pack', 45000, TRUE,  'Senti AI', ARRAY['bank','cbk'],        ARRAY['bank']),
  ('pack-mfi',      'packs','pack_mfi',       'pack','Microfinance Pack',      'Group lending, PAR, field agents, donor reporting',        'institutional',  'pack', 20000, FALSE, 'Senti AI', ARRAY['mfi','microfinance'], ARRAY['mfi']),
  ('pack-insurance','packs','pack_insurance', 'pack','Insurance Pack',         'Claims, underwriting, actuarial, IRA compliance',          'institutional',  'pack', 35000, FALSE, 'Senti AI', ARRAY['insurance','ira'],   ARRAY['insurance']),
  ('pack-retail',   'packs','pack_retail',    'pack','Retail and Commerce Pack','POS, inventory, payroll, invoicing, analytics',           'business',       'pack',  8000, TRUE,  'Senti AI', ARRAY['retail','pos'],      ARRAY['retail'])
ON CONFLICT (slug) DO NOTHING;

INSERT INTO marketplace_packs (item_id, included_slugs, savings_pct)
SELECT item_id, ARRAY['par-monitor','member-360','arrears-board','credit-scoring','sasra-suite','credit-appraisal','skill-sacco','feed-cbk'], 35
FROM marketplace_items WHERE slug = 'pack-sacco' ON CONFLICT DO NOTHING;

INSERT INTO marketplace_packs (item_id, included_slugs, savings_pct)
SELECT item_id, ARRAY['cbk-return','treasury-suite','consolidation','risk-cockpit','stress-testing','credit-appraisal','skill-banking'], 40
FROM marketplace_items WHERE slug = 'pack-bank' ON CONFLICT DO NOTHING;

INSERT INTO marketplace_packs (item_id, included_slugs, savings_pct)
SELECT item_id, ARRAY['pos-retail','payroll-engine','expense-mgmt','budget-tracker','kra-package','bi-builder'], 30
FROM marketplace_items WHERE slug = 'pack-retail' ON CONFLICT DO NOTHING;

-- ═══════════════════════════════════════════════════════════════
-- DOMAIN 4: SENTI SUBSCRIPTIONS AND BILLING
-- ═══════════════════════════════════════════════════════════════

CREATE TABLE IF NOT EXISTS senti_subscriptions (
    subscription_id UUID         PRIMARY KEY DEFAULT gen_random_uuid(),
    user_hash       TEXT,
    tenant_id       TEXT,
    tier            TEXT         NOT NULL DEFAULT 'personal',   -- personal|business|institutional
    status          TEXT         NOT NULL DEFAULT 'active',     -- active|trial|suspended|cancelled|expired
    billing_cycle   TEXT         NOT NULL DEFAULT 'monthly',    -- monthly|annual
    price           FLOAT8       NOT NULL DEFAULT 0,
    currency        TEXT         NOT NULL DEFAULT 'KES',
    trial_ends_at   TIMESTAMPTZ,
    current_period_start TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    current_period_end   TIMESTAMPTZ,
    cancelled_at    TIMESTAMPTZ,
    cancel_reason   TEXT,
    payment_method  TEXT,        -- mpesa|card|bank_transfer|invoice
    payment_ref     TEXT,
    created_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    updated_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);
CREATE UNIQUE INDEX idx_sub_user   ON senti_subscriptions(user_hash)  WHERE user_hash  IS NOT NULL AND status != 'cancelled';
CREATE UNIQUE INDEX idx_sub_tenant ON senti_subscriptions(tenant_id)  WHERE tenant_id  IS NOT NULL AND status != 'cancelled';

CREATE TABLE IF NOT EXISTS billing_history (
    billing_id      UUID         PRIMARY KEY DEFAULT gen_random_uuid(),
    subscription_id UUID         NOT NULL REFERENCES senti_subscriptions(subscription_id),
    amount          FLOAT8       NOT NULL,
    currency        TEXT         NOT NULL DEFAULT 'KES',
    status          TEXT         NOT NULL DEFAULT 'pending',    -- pending|paid|failed|refunded
    payment_method  TEXT,
    mpesa_receipt   TEXT,
    invoice_url     TEXT,
    period_start    TIMESTAMPTZ  NOT NULL,
    period_end      TIMESTAMPTZ  NOT NULL,
    paid_at         TIMESTAMPTZ,
    created_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS usage_quotas (
    quota_id        UUID         PRIMARY KEY DEFAULT gen_random_uuid(),
    tier            TEXT         NOT NULL UNIQUE,
    messages_per_day INT         DEFAULT 100,
    documents_per_month INT      DEFAULT 10,
    api_calls_per_min INT        NOT NULL DEFAULT 60,
    storage_mb       INT         DEFAULT 500,
    team_members     INT         DEFAULT 1,
    marketplace_addons INT       DEFAULT 0,   -- how many paid addons allowed
    created_at       TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

INSERT INTO usage_quotas (tier, messages_per_day, documents_per_month, api_calls_per_min, storage_mb, team_members, marketplace_addons) VALUES
  ('personal',     100,  10,   60,    500,   1,    5),
  ('business',     1000, 100,  120,   5000,  25,   20),
  ('institutional',NULL, NULL, 200,   NULL,  NULL, NULL)  -- unlimited
ON CONFLICT (tier) DO NOTHING;

-- ═══════════════════════════════════════════════════════════════
-- DOMAIN 5: CONVERSATION AND AI AUDIT
-- ═══════════════════════════════════════════════════════════════

-- FEE calculation log (every calculation persisted for audit)
CREATE TABLE IF NOT EXISTS fee_calculation_log (
    calc_id         UUID         PRIMARY KEY DEFAULT gen_random_uuid(),
    user_hash       TEXT         NOT NULL,
    tenant_id       TEXT,
    conversation_id UUID,
    formula_slug    TEXT         NOT NULL,   -- paye|emi|par|vat|tot|sha|housing_levy
    formula_version TEXT         NOT NULL DEFAULT '2025.1',
    inputs          JSONB        NOT NULL,
    outputs         JSONB        NOT NULL,
    overridden_by_ml BOOLEAN     NOT NULL DEFAULT FALSE,
    computed_at     TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_fee_log_user   ON fee_calculation_log(user_hash, computed_at DESC);
CREATE INDEX idx_fee_log_tenant ON fee_calculation_log(tenant_id, computed_at DESC);
CREATE INDEX idx_fee_log_formula ON fee_calculation_log(formula_slug, computed_at DESC);

-- AI tool call log (every MCP/tool call during conversations)
CREATE TABLE IF NOT EXISTS ai_tool_calls (
    call_id         UUID         PRIMARY KEY DEFAULT gen_random_uuid(),
    conversation_id UUID         NOT NULL,
    message_id      UUID,
    user_hash       TEXT         NOT NULL,
    tool_source     TEXT         NOT NULL,   -- internal|mcp|marketplace
    tool_name       TEXT         NOT NULL,
    tool_slug       TEXT,
    inputs          JSONB        NOT NULL DEFAULT '{}',
    outputs         JSONB,
    latency_ms      INT,
    success         BOOLEAN      NOT NULL DEFAULT TRUE,
    error_message   TEXT,
    called_at       TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_tool_calls_conv ON ai_tool_calls(conversation_id, called_at DESC);
CREATE INDEX idx_tool_calls_user ON ai_tool_calls(user_hash, called_at DESC);

-- Conversation context snapshot (what was active at time of conversation)
CREATE TABLE IF NOT EXISTS conversation_contexts (
    context_id      UUID         PRIMARY KEY DEFAULT gen_random_uuid(),
    conversation_id UUID         NOT NULL UNIQUE,
    portal_config_id UUID,
    active_tool_slugs TEXT[]     NOT NULL DEFAULT '{}',
    active_mcp_slugs TEXT[]      NOT NULL DEFAULT '{}',
    active_doc_ids  UUID[]       NOT NULL DEFAULT '{}',
    data_sources    TEXT[]       NOT NULL DEFAULT '{}',
    output_format   TEXT,
    output_tone     TEXT,
    model_version   TEXT,
    created_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);

-- ═══════════════════════════════════════════════════════════════
-- DOMAIN 6: NOTIFICATIONS LOG
-- ═══════════════════════════════════════════════════════════════

CREATE TABLE IF NOT EXISTS notification_log (
    log_id          UUID         PRIMARY KEY DEFAULT gen_random_uuid(),
    user_hash       TEXT         NOT NULL,
    tenant_id       TEXT,
    notification_type TEXT       NOT NULL,
    title           TEXT         NOT NULL,
    body            TEXT,
    channel         TEXT         NOT NULL,   -- InApp|Telegram|Email|SMS|Push
    priority        TEXT         NOT NULL DEFAULT 'Normal',
    status          TEXT         NOT NULL DEFAULT 'sent',   -- sent|delivered|failed|read
    external_id     TEXT,        -- channel-specific message ID
    read_at         TIMESTAMPTZ,
    failed_reason   TEXT,
    metadata        JSONB        NOT NULL DEFAULT '{}',
    created_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_notif_log_user ON notification_log(user_hash, created_at DESC);
CREATE INDEX idx_notif_unread   ON notification_log(user_hash, status) WHERE status != 'read';

-- ═══════════════════════════════════════════════════════════════
-- DOMAIN 7: CONTENT AND KNOWLEDGE BASE
-- ═══════════════════════════════════════════════════════════════

CREATE TABLE IF NOT EXISTS help_articles (
    article_id      UUID         PRIMARY KEY DEFAULT gen_random_uuid(),
    slug            TEXT         NOT NULL UNIQUE,
    title           TEXT         NOT NULL,
    body            TEXT         NOT NULL,
    category        TEXT         NOT NULL,
    tags            TEXT[]       NOT NULL DEFAULT '{}',
    is_published    BOOLEAN      NOT NULL DEFAULT TRUE,
    created_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    updated_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_help_articles_category ON help_articles(category);
CREATE INDEX idx_help_articles_slug ON help_articles(slug);

-- ═══════════════════════════════════════════════════════════════
-- DOMAIN 8: COMPLIANCE AND AUDIT
-- ═══════════════════════════════════════════════════════════════

CREATE TABLE IF NOT EXISTS compliance_records (
    record_id       UUID         PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT         NOT NULL,
    rule_id         UUID,
    status          TEXT         NOT NULL DEFAULT 'compliant', -- compliant|non_compliant|pending
    assessment_notes TEXT,
    created_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_compliance_tenant ON compliance_records(tenant_id);

-- ═══════════════════════════════════════════════════════════════
-- DOMAIN 9: ANALYTICS AND METRICS
-- ═══════════════════════════════════════════════════════════════

CREATE TABLE IF NOT EXISTS analytics_snapshots (
    snapshot_id     UUID         PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT,
    metric_name     TEXT         NOT NULL,
    metric_value    DOUBLE PRECISION NOT NULL,
    timestamp       TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_analytics_tenant ON analytics_snapshots(tenant_id, metric_name);
