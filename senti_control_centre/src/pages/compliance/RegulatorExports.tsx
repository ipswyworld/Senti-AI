// senti_control_centre/src/pages/compliance/RegulatorExports.tsx (stale pre-merge path fixed; real current path)

import { useState } from 'react';
import { useMutation } from '@tanstack/react-query';
import { adminApi } from '../../lib/api';
import { PageHeader, Btn } from '../../components/common/PageHeader';
import { useNotificationStore } from '../../stores/notificationStore';

export default function RegulatorExports() {
  const addNotif = useNotificationStore(s => s.add);
  const [tenantId, setTenantId] = useState('all');
  const [type, setType] = useState('CBK');

  const exportMut = useMutation({
    mutationFn: () => adminApi.regulatorExport(tenantId, type),
    onSuccess: (data: any) => {
      addNotif({ type: 'success', title: 'Export Generated', message: `Export file path: ${data?.file_path || 'generated'}` });
    },
    onError: (e: any) => addNotif({ type: 'error', title: 'Export Failed', message: e.message }),
  });

  return (
    <>
      <PageHeader title="Regulator Data Exporter" subtitle="Generate cryptographically signed compliance ledger dumps for regulatory audits" />
      <div className="card">
        <div style={{ fontSize: 12, fontWeight: 700, color: 'var(--text-primary)', marginBottom: 14 }}>Export Parameters</div>
        <div style={{ display: 'flex', gap: 12, flexDirection: 'column', maxWidth: 400 }}>
          <div style={{ display: 'flex', flexDirection: 'column', gap: 4 }}>
            <span style={{ fontSize: 10, color: 'var(--text-muted)' }}>Target Authority</span>
            <select
              value={type}
              onChange={e => setType(e.target.value)}
              style={{ background: 'var(--bg-primary)', border: '1px solid var(--border-color)', color: 'var(--text-primary)', padding: '6px 10px', borderRadius: 6, outline: 'none' }}
            >
              <option value="CBK">Central Bank of Kenya (CBK)</option>
              <option value="SASRA">SACCO Societies Regulatory Authority (SASRA)</option>
              <option value="KRA">Kenya Revenue Authority (KRA)</option>
            </select>
          </div>

          <div style={{ display: 'flex', flexDirection: 'column', gap: 4 }}>
            <span style={{ fontSize: 10, color: 'var(--text-muted)' }}>Tenant Scope</span>
            <input
              value={tenantId}
              onChange={e => setTenantId(e.target.value)}
              style={{ background: 'var(--bg-primary)', border: '1px solid var(--border-color)', color: 'var(--text-primary)', padding: '6px 10px', borderRadius: 6, outline: 'none' }}
            />
          </div>

          <Btn onClick={() => exportMut.mutate()} disabled={exportMut.isPending}>
            {exportMut.isPending ? 'Signing and Packaging Data...' : 'Generate Regulator Package'}
          </Btn>
        </div>
      </div>
    </>
  );
}
