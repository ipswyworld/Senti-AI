// senti_control_centre/src/pages/security/AuditChain.tsx
//
// Real fix: this page called adminApi.auditLog() as a GET, but the only
// route ever registered at /api/v2/admin/audit/log was POST (append-only,
// admin::append_audit_entry) - every GET here has 405'd since the page
// was built, so the table below always rendered empty. Added a real GET
// list_audit_chain_log handler (core/api/src/api/admin.rs) reading the
// actual tamper-evident audit_chain_log table, with real page/limit
// pagination matching the convention Users.tsx already established.

import { useState } from 'react';
import { useQuery } from '@tanstack/react-query';
import { useSearchParams } from 'react-router-dom';
import { adminApi } from '../../lib/api';
import { PageHeader, Btn } from '../../components/common/PageHeader';
import { DataTable } from '../../components/common/DataTable';
import { QueryState } from '../../components/common/QueryState';
import { useNotificationStore } from '../../stores/notificationStore';

export default function AuditChain() {
  const addNotif = useNotificationStore(s => s.add);
  const [tenantId, setTenantId] = useState('all');
  const [page, setPage] = useState(1);

  // #225: "View history" affordance — Users.tsx/Payments.tsx link here
  // with ?resource=...&resource_id=..., pre-applying the filter
  // list_audit_chain_log now supports server-side. Absent (the default
  // unfiltered view), these are simply undefined and the query behaves
  // exactly as before.
  const [searchParams] = useSearchParams();
  const resourceFilter   = searchParams.get('resource') || undefined;
  const resourceIdFilter = searchParams.get('resource_id') || undefined;

  const { data: verifyData, refetch, isFetching } = useQuery({
    queryKey: ['audit-verify', tenantId],
    queryFn: () => adminApi.auditChain(tenantId),
    enabled: false,
  });

  const { data: auditLog, isLoading, error: auditLogError } = useQuery({
    queryKey: ['audit-log', page, resourceFilter, resourceIdFilter],
    queryFn: () => adminApi.auditLog({ page, limit: 25, resource: resourceFilter, resource_id: resourceIdFilter }),
    placeholderData: (prev) => prev,
  });

  const runVerification = () => {
    refetch().then((res) => {
      if (res.data && res.data.verified) {
        addNotif({ type: 'success', title: 'Audit Log Intact', message: `Verified ${res.data.count} hash chain links successfully.` });
      } else if (res.data) {
        addNotif({ type: 'error', title: 'Chain Tampering Detected!', message: `Failed at index ${res.data.failed_index}` });
      }
    });
  };

  const entries = auditLog?.entries || [];

  return (
    <>
      <PageHeader
        title="Tamper-Evident Audit Chain"
        subtitle={
          resourceFilter || resourceIdFilter
            ? `Showing history for ${resourceFilter || 'record'}${resourceIdFilter ? ` · ${resourceIdFilter}` : ''}`
            : 'Verify cryptographic integrity of compliance and transaction records'
        }
        actions={
          (resourceFilter || resourceIdFilter) ? (
            <Btn variant="ghost" size="sm" onClick={() => { window.location.href = '/security/audit-chain'; }}>
              Clear filter
            </Btn>
          ) : undefined
        }
      />

      <div className="card" style={{ marginBottom: 18 }}>
        <div style={{ display: 'flex', gap: 12, alignItems: 'center' }}>
          <Btn onClick={runVerification} disabled={isFetching}>
            {isFetching ? 'Verifying Cryptographic Signatures...' : 'Verify Entire Audit Chain'}
          </Btn>
          {verifyData && (
            <span style={{ fontSize: 12, fontWeight: 'bold', color: verifyData.verified ? 'var(--accent-green-text)' : 'var(--accent-red-text)' }}>
              {verifyData.verified ? `✓ Chain verified: ${verifyData.count} items match` : `✗ Violation: mismatch at entry ${verifyData.failed_index}`}
            </span>
          )}
        </div>
      </div>

      {/* DataTable handles its own loading skeleton / empty-row rendering
          - QueryState here only surfaces a real fetch error instead of
          letting a failed request silently render as an empty table
          (this page's pagination logic is otherwise untouched). */}
      <QueryState error={auditLogError}>
        <DataTable
          data={entries}
          loading={isLoading}
          pagination={{ page, limit: 25, total: auditLog?.total || 0 }}
          onPageChange={setPage}
          columns={[
            { key: 'id', header: 'Entry ID', type: 'text', sortable: true },
            { key: 'action', header: 'Action', type: 'text' },
            { key: 'actor', header: 'Actor', type: 'text' },
            { key: 'resource', header: 'Resource', type: 'text' },
            { key: 'timestamp', header: 'Time', type: 'date', sortable: true },
            { key: 'previous_hash', header: 'Parent Block Hash', render: (v: any) => <span style={{ fontFamily: 'monospace', fontSize: 10, color: 'var(--text-muted)' }}>{v ? `${v.substring(0, 12)}...` : '—'}</span> },
            { key: 'hash', header: 'SHA256 Hash Signature', render: (v: any) => <span style={{ fontFamily: 'monospace', fontSize: 10, color: 'var(--accent-green-text)' }}>{v ? `${v.substring(0, 12)}...` : '—'}</span> },
          ]}
        />
      </QueryState>
    </>
  );
}
