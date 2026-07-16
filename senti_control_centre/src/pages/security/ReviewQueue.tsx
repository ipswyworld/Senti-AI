// senti_control_centre/src/pages/security/ReviewQueue.tsx (stale pre-merge path fixed; real current path)

import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query';
import { adminApi } from '../../lib/api';
import { PageHeader, Btn } from '../../components/common/PageHeader';
import { DataTable } from '../../components/common/DataTable';
import { useNotificationStore } from '../../stores/notificationStore';

export default function ReviewQueue() {
  const qc = useQueryClient();
  const addNotif = useNotificationStore(s => s.add);

  const { data: reviews, isLoading } = useQuery({
    queryKey: ['review-queue'],
    queryFn: () => adminApi.reviewQueue(),
  });

  const claimMut = useMutation({
    mutationFn: (id: string) => apiPost(`/api/v2/admin/review/${id}/claim`),
    onSuccess: () => {
      addNotif({ type: 'success', title: 'Case Claimed', message: 'Assigned to your queue.' });
      qc.invalidateQueries({ queryKey: ['review-queue'] });
    },
    onError: (e: any) => addNotif({ type: 'error', title: 'Claim Failed', message: e.message }),
  });

  const resolveMut = useMutation({
    mutationFn: (id: string) => apiPost(`/api/v2/admin/review/${id}/resolve`, { resolution: 'dismissed' }),
    onSuccess: () => {
      addNotif({ type: 'success', title: 'Case Resolved', message: 'Dismissed hit successfully.' });
      qc.invalidateQueries({ queryKey: ['review-queue'] });
    },
    onError: (e: any) => addNotif({ type: 'error', title: 'Resolution Failed', message: e.message }),
  });

  // Helper inside file for generic post to avoid types issues
  const apiPost = async (path: string, body?: any) => {
    const resp = await fetch(`http://localhost:8000${path}`, {
      method: 'POST',
      headers: {
        'Content-Type': 'application/json',
        'Authorization': `Bearer ${localStorage.getItem('token') || ''}`
      },
      body: body ? JSON.stringify(body) : undefined
    });
    if (!resp.ok) throw new Error('Request failed');
    return resp.json();
  };

  return (
    <>
      <PageHeader title="Security Review Queue" subtitle="Claim and resolve flagged KYC, PEP matches, or suspicious access alerts" />
      <DataTable
        data={reviews || []}
        loading={isLoading}
        columns={[
          { key: 'id', header: 'Case ID', type: 'text', sortable: true },
          { key: 'entity_type', header: 'Entity Type', type: 'text' },
          { key: 'risk_level', header: 'Risk Level', type: 'badge',
            badgeMap: { high: { label: 'High', variant: 'red' }, medium: { label: 'Medium', variant: 'amber' }, low: { label: 'Low', variant: 'gray' } } },
          { key: 'status', header: 'Status', type: 'badge' },
          { key: 'id', header: 'Actions', render: (id: any, row: any) => (
            <div style={{ display: 'flex', gap: 6 }}>
              {row.status === 'unassigned' && (
                <Btn size="sm" onClick={() => claimMut.mutate(id)}>Claim Case</Btn>
              )}
              {row.status === 'claimed' && (
                <Btn size="sm" variant="success" onClick={() => resolveMut.mutate(id)}>Resolve Case</Btn>
              )}
            </div>
          ) }
        ]}
      />
    </>
  );
}
