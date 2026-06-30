# docs/incident-playbooks/key-compromise.md

# INCIDENT PLAYBOOK: Key Compromise

**Severity:** P0 - All hands
**Owner:** Platform Security + Engineering Lead

---

## Detection signals

- Secret scanning alert from CI/CD pipeline
- Unusual API key usage pattern from unknown IPs
- HMAC signature failures on webhooks (someone has our secret)
- JWT tokens accepted from unexpected sources

## Immediate actions (0-5 minutes)

1. **Identify which key is compromised** (JWT / API signing / CSRF / DEK / webhook / Kafka TLS)

2. **For JWT secret compromise:**
```bash
   # Dispatch key rotation to ALL nodes via superadmin
   curl -X POST http://localhost:8000/api/v2/admin/dispatch \
     -d '{"node_id": "all", "action": "rotate_key", "params": {"key_type": "jwt"}}'
   # This immediately invalidates ALL existing sessions platform-wide
```

3. **For API signing key compromise:**
```bash
   # Rotate in Secrets Manager first, then signal services to reload
   gcloud secrets versions add senti-api-signing-key --data-file=<new_key_file>
   # Then signal all workers to reload
```

4. **For DEK (data encryption key) compromise:**
   - This is the most severe - requires re-encryption of all sensitive columns
   - Pull new master key from Secrets Manager
   - Run re-encryption job: `python scripts/security/reencrypt_sensitive.py --tenant all`
   - This operation is slow - prioritize by data sensitivity

## During the incident

- All financial operations are SUSPENDED until keys are rotated
- Maker-checker approval required for any exception
- Continuous monitoring of `senti.security.alerts` Kafka topic

## Post-incident

1. Run full SSDF dependency and secret scan
2. Audit all services that had access to the compromised key
3. Review CI/CD pipeline for leak vector
4. Verify all webhook signatures are now valid
5. Rotate ALL related secrets (assume blast radius is wide)
