-- A-63: studio agents created by tenant-less (personal-tier) users were stored under the shared literal tenant
-- 'personal', so every personal user could see and edit each other's agents. Studio routes now require a workspace,
-- and such agents could never be invoked anyway (invocation already required one). Deactivate them; the rows are
-- kept so nothing a user wrote is destroyed, and they stay readable to nobody through the API.
UPDATE studio_agents SET is_active = FALSE WHERE tenant_id = 'personal' AND is_active = TRUE;
