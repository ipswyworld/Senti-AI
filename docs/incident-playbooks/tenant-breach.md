# docs/incident-playbooks/tenant-breach.md

# INCIDENT PLAYBOOK: Tenant Data Breach

**Severity:** P0
**Legal notification required:** Yes - Kenya ODPC within 72 hours

---

## Detection signals

- RLS violation logged in `security_events` (cross-tenant data access attempt)
- Unusual volume of data export from a single tenant
- `validation_violations` spike for injection attempts on financial endpoints
- Audit chain broken for a tenant (tamper detected)

## Immediate containment

1. **Verify the breach scope:**
```sql
   SELECT * FROM security_events
   WHERE event_type IN ('rls_violation', 'suspicious_query', 'validation_fail')
     AND created_at > NOW() - INTERVAL '24 hours'
   ORDER BY created_at DESC;
```

2. **Verify audit chain integrity for affected tenant:**
```bash
   curl http://localhost:8000/api/v2/admin/audit/verify?tenant_id=<tenant_id>
```

3. **Isolate affected tenant** (disable login):
```sql
   UPDATE tenants SET status = 'suspended', suspended_reason = 'security_incident'
   WHERE tenant_id = '<tenant_id>';
```

4. **Snapshot tenant data** for forensics before any changes

5. **Enable legal hold** for affected tenant:
```sql
   INSERT INTO legal_holds (tenant_id, name, description, placed_by, legal_reference)
   VALUES ('<tenant_id>', 'Security Incident Hold', 'Data preserved for forensic investigation', 'security_team', 'INC-XXXX');
```

## Investigation

1. Identify all data accessed in the breach window
2. Determine if cross-tenant contamination occurred (RLS bypass attempt)
3. Pull full ERP sync log for the affected tenant
4. Check if any documents were exfiltrated (check GCS/S3 access logs)
5. Review all API key activity

## Legal obligations (Kenya)

Per the Kenya Data Protection Act (2019) and ODPC regulations:
- Notify ODPC within **72 hours** of discovery
- Notify affected data subjects if high risk to their rights and freedoms
- Document: what data, how many subjects, likely consequences, measures taken

## Recovery

1. Patch the vulnerability that enabled the breach
2. Re-run RLS policy verification across all tables
3. Force re-consent for affected users
4. Restore tenant from clean backup if data integrity is in question
5. Run PITR drill to verify recovery point is clean
