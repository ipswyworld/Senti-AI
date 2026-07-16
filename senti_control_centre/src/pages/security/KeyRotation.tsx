// senti_control_centre/src/pages/security/KeyRotation.tsx (stale pre-merge path fixed; real current path)

import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query';
import { adminApi } from '../../lib/api';
import { PageHeader, Btn } from '../../components/common/PageHeader';
import { DataTable } from '../../components/common/DataTable';
import { useNotificationStore } from '../../stores/notificationStore';

export default function KeyRotation() {
  const qc = useQueryClient();
  const addNotif = useNotificationStore(s => s.add);

  const { data: certs, isLoading } = useQuery({
    queryKey: ['certificates'],
    queryFn: () => adminApi.certificates(),
  });

  const rotateMut = useMutation({
    mutationFn: () => adminApi.dispatch('system', 'rotate_keys', {}),
    onSuccess: () => {
      addNotif({ type: 'success', title: 'Keys Rotated', message: 'Platform secret key rotation triggered.' });
      qc.invalidateQueries({ queryKey: ['certificates'] });
    },
    onError: (e: any) => addNotif({ type: 'error', title: 'Rotation Failed', message: e.message }),
  });

  const displayCerts = certs || [];

  return (
    <>
      <PageHeader title="Key Rotation & PKI" subtitle="Monitor active TLS certificates and rotate JWT encryption keys" />
      <div style={{ marginBottom: 18 }}>
        <Btn onClick={() => rotateMut.mutate()}>Trigger Global JWT Key Rotation</Btn>
      </div>
      <DataTable
        data={displayCerts}
        loading={isLoading}
        columns={[
          { key: 'service_name', header: 'Service Name', type: 'text', sortable: true },
          { key: 'issuer', header: 'Issuer', type: 'text' },
          { key: 'expires_at', header: 'Expires At', type: 'date', sortable: true },
          { key: 'status', header: 'Status', type: 'badge',
            badgeMap: { active: { label: 'Active', variant: 'green' }, expired: { label: 'Expired', variant: 'red' } } }
        ]}
      />
    </>
  );
}
