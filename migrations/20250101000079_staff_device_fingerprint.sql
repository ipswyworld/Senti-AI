-- Real device fingerprinting/trust state (audit gap: "Device Registry
-- PARTIAL - device_name label only, no real fingerprinting/trust
-- state"). staff_sessions already recorded login_ip/login_user_agent as
-- raw strings but nothing computed a real device identity from them or
-- tracked whether a login came from a device seen before.
ALTER TABLE staff_sessions ADD COLUMN IF NOT EXISTS device_fingerprint TEXT;
ALTER TABLE staff_sessions ADD COLUMN IF NOT EXISTS is_new_device BOOLEAN NOT NULL DEFAULT FALSE;
CREATE INDEX IF NOT EXISTS idx_staff_sessions_fingerprint ON staff_sessions(staff_id, device_fingerprint);
