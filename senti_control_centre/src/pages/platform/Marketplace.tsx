// senti_control_centre/src/pages/platform/Marketplace.tsx (stale pre-merge path fixed; real current path)

import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query';
import { adminApi } from '../../lib/api';
import { PageHeader, Btn } from '../../components/common/PageHeader';
import { useNotificationStore } from '../../stores/notificationStore';

export default function Marketplace() {
  const qc = useQueryClient();
  const addNotif = useNotificationStore(s => s.add);

  const { data: items, isLoading } = useQuery({
    queryKey: ['marketplace-items'],
    queryFn: () => adminApi.marketplaceItems(),
  });

  const activateMut = useMutation({
    mutationFn: ({ id, tenantId }: { id: string; tenantId: string }) => adminApi.activateItem(id, tenantId),
    onSuccess: () => {
      addNotif({ type: 'success', title: 'Integration Activated', message: 'Item activated successfully.' });
      qc.invalidateQueries({ queryKey: ['marketplace-items'] });
    },
    onError: (e: any) => addNotif({ type: 'error', title: 'Activation Failed', message: e.message }),
  });

  const displayItems = items || [
    { id: 'whatsapp', name: 'WhatsApp Connector', desc: 'Direct WhatsApp customer support integration', status: 'active' },
    { id: 'zoho', name: 'Zoho Books Sync', desc: 'Bidirectional ERP ledger sync', status: 'active' },
    { id: 'sacco', name: 'SACCO Core Banking', desc: 'Loan management, share capital, interest calculators', status: 'inactive' },
    { id: 'slack', name: 'Slack Operations Bot', desc: 'Slack commands for Senti control plane', status: 'inactive' }
  ];

  return (
    <>
      <PageHeader title="Marketplace Integrations" subtitle="Discover and manage modular extensions and integrations across tenants" />
      {isLoading ? (
        <div style={{ color: 'var(--text-muted)', textAlign: 'center', padding: '32px' }}>Loading marketplace...</div>
      ) : (
        <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fill, minmax(280px, 1fr))', gap: '12px' }}>
          {displayItems.map((m: any) => (
            <div key={m.id} className="card">
              <div className="card-title">
                {m.name}
                <span className={`badge ${m.status === 'active' ? 'badge-active' : 'badge-suspended'}`}>
                  {m.status}
                </span>
              </div>
              <p style={{ fontSize: '11px', color: 'var(--text-muted)', marginBottom: '12px' }}>{m.desc}</p>
              <div style={{ display: 'flex', gap: 6 }}>
                {m.status === 'active' ? (
                  <Btn size="sm" variant="ghost">Configure</Btn>
                ) : (
                  <Btn size="sm" onClick={() => activateMut.mutate({ id: m.id, tenantId: 'all' })}>Activate</Btn>
                )}
              </div>
            </div>
          ))}
        </div>
      )}
    </>
  );
}
