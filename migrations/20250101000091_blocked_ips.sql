-- Real IPS blocking action (audit gap: "IPS MISSING beyond WAF
-- blocking"). core/api/src/security_center.rs's real burst-detection
-- (run_siem_correlation) previously only ever wrote an alert/triggered a
-- workflow - it never actually stopped anything. This table + the
-- middleware in core/api/src/api/middleware/ip_block.rs is the real
-- automated blocking action: an IP that trips the auth-failure-burst
-- rule gets a real, time-boxed block, checked on every request.
CREATE TABLE IF NOT EXISTS blocked_ips (
    ip            TEXT        PRIMARY KEY,
    blocked_until TIMESTAMPTZ NOT NULL,
    reason        TEXT        NOT NULL,
    alert_id      UUID        REFERENCES security_alerts(alert_id),
    blocked_at    TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_blocked_ips_until ON blocked_ips(blocked_until);
