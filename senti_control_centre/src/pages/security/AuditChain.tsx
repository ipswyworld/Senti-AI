// senti_control_centre/src/pages/security/AuditChain.tsx (stale pre-merge path fixed; real current path)

import { useState } from 'react';
import { useQuery } from '@tanstack/react-query';
import { adminApi } from '../../lib/api';
import { PageHeader, Btn } from '../../components/common/PageHeader';
import { DataTable } from '../../components/common/DataTable';
import { useNotificationStore } from '../../stores/notificationStore';

export default function AuditChain() {
  const addNotif = useNotificationStore(s => s.add);
  const [tenantId, setTenantId] = useState('all');

  const { data: verifyData, refetch, isFetching } = useQuery({
    queryKey: ['audit-verify', tenantId],
    queryFn: () => adminApi.auditChain(tenantId),
    enabled: false,
  });

  const { data: auditLog, isLoading } = useQuery({
    queryKey: ['audit-log'],
    queryFn: () => adminApi.auditLog(),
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

  return (
    <>
      <PageHeader title="Tamper-Evident Audit Chain" subtitle="Verify cryptographic integrity of compliance and transaction records" />
      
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

      <DataTable
        data={auditLog || []}
        loading={isLoading}
        columns={[
          { key: 'id', header: 'Entry ID', type: 'text', sortable: true },
          { key: 'action', header: 'Action', type: 'text' },
          { key: 'actor', header: 'Actor', type: 'text' },
          { key: 'timestamp', header: 'Time', type: 'date', sortable: true },
          { key: 'previous_hash', header: 'Parent Block Hash', render: (v: any) => <span style={{ fontFamily: 'monospace', fontSize: 10, color: 'var(--text-muted)' }}>{v ? `${v.substring(0, 12)}...` : '—'}</span> },
          { key: 'hash', header: 'SHA256 Hash Signature', render: (v: any) => <span style={{ fontFamily: 'monospace', fontSize: 10, color: 'var(--accent-green-text)' }}>{v ? `${v.substring(0, 12)}...` : '—'}</span> },
        ]}
      />
    </>
  );
}
