# docs/incident-playbooks/account-takeover.md

# INCIDENT PLAYBOOK: Account Takeover

**Severity:** P1 - Immediate response required
**Owner:** Platform Security
**Last updated:** 2025

---

## Detection signals

- Multiple failed login attempts followed by success from new IP
- Session created from geography not matching user history
- API key used from new IP with unusual endpoint access
- Security event: `auth_failure` rate spike in `security_events` table
- Kafka topic `senti.security.alerts` alert_type=`suspicious_login`

## Immediate containment (0-15 minutes)

1. **Revoke all active sessions for affected user**
```sql
   UPDATE user_sessions SET revoked = TRUE, revoked_at = NOW(), revoke_reason = 'account_takeover_suspected'
   WHERE user_id = '<user_id>' AND revoked = FALSE;
```

2. **Blacklist all JWT tokens for the user** (add to Redis JWT blacklist)
```bash
   redis-cli -p 6380 --tls SET "jwt_blacklist:<user_id>" "1" EX 86400
```

3. **Disable API keys for affected user**
```sql
   UPDATE api_keys SET is_active = FALSE, deactivated_at = NOW()
   WHERE user_id = '<user_id>';
```

4. **Notify user via all verified channels** (email + SMS + in-app)

5. **Trigger step-up auth requirement** on next login attempt

## Investigation (15-60 minutes)

1. Pull complete session history from audit_chain_log:
```sql
   SELECT * FROM audit_chain_log WHERE user_id = '<user_id>'
   ORDER BY created_at DESC LIMIT 200;
```

2. Check all API key activity in past 24h

3. Identify all tenants the user had access to

4. Check for any financial operations (GL entries, payroll runs, transfers) made in the suspicious session

5. Verify audit chain integrity:
```bash
   curl -X POST http://localhost:8000/api/v2/admin/audit/verify \
     -H "Authorization: Bearer $SUPERADMIN_TOKEN" \
     -d '{"tenant_id": "<tenant_id>"}'
```

## Remediation

1. Force password reset via secure channel
2. Re-enroll WebAuthn/passkey if compromised
3. Rotate any API keys that were active during the attack window
4. If financial operations were made: initiate maker-checker review of all transactions in window
5. File incident report and notify affected tenant admin

## Post-incident

1. Document timeline in `security_events` table
2. Run audit chain verification for all tenants the user had access to
3. Update detection rules if new attack vector identified
4. Notify regulators if PII was accessed (ODPC Kenya Data Protection Act requirement)
