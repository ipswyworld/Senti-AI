-- migrations/20250101000018_incidents.sql

CREATE TABLE IF NOT EXISTS incidents (
    incident_id       UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    title             TEXT        NOT NULL,
    description       TEXT,
    severity          TEXT        NOT NULL DEFAULT 'P2', -- P0|P1|P2|P3
    status            TEXT        NOT NULL DEFAULT 'open',
    affected_services TEXT[]      NOT NULL DEFAULT '{}',
    created_by        TEXT        NOT NULL DEFAULT 'system',
    assigned_to       UUID        REFERENCES team_members(user_id),
    timeline          JSONB       NOT NULL DEFAULT '[]',
    created_at        TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    acknowledged_at   TIMESTAMPTZ,
    resolved_at       TIMESTAMPTZ,
    updated_at        TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_incidents_status   ON incidents(status, created_at DESC);
CREATE INDEX idx_incidents_severity ON incidents(severity, status);

CREATE TABLE IF NOT EXISTS system_config (
    key         TEXT        PRIMARY KEY,
    value       TEXT        NOT NULL DEFAULT '',
    description TEXT,
    is_secret   BOOLEAN     NOT NULL DEFAULT FALSE,
    category    TEXT        NOT NULL DEFAULT 'general',
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Seed default system config
INSERT INTO system_config (key, value, description, category) VALUES
    ('session_timeout_hrs',      '24',    'Session timeout in hours',               'auth'),
    ('mfa_required_for_admin',   'true',  'MFA required for superadmin access',     'auth'),
    ('rate_limit_default_rpm',   '100',   'Default API rate limit (req/min)',        'rate_limiting'),
    ('rate_limit_auth_rpm',      '10',    'Auth endpoint rate limit (req/min)',      'rate_limiting'),
    ('max_upload_size_mb',       '50',    'Max file upload size in MB',              'platform'),
    ('ai_max_tokens',            '4096',  'Max tokens per AI response',             'ai'),
    ('fee_engine_url',           'http://localhost:8300', 'FEE engine base URL',    'services'),
    ('mpesa_callback_url',       '',      'M-Pesa Daraja callback URL',             'mpesa'),
    ('notification_email_from',  'noreply@senti.ai', 'Notification sender email',  'notifications'),
    ('kafka_brokers',            'localhost:9092', 'Kafka broker addresses',        'kafka')
ON CONFLICT (key) DO NOTHING;
