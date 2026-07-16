// senti_control_centre/src/pages/security/RBAC.tsx (stale pre-merge path fixed; real current path)

import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query';
import { adminApi } from '../../lib/api';
import { PageHeader, Btn } from '../../components/common/PageHeader';
import { DataTable } from '../../components/common/DataTable';
import { useNotificationStore } from '../../stores/notificationStore';

export default function RBAC() {
  const qc = useQueryClient();
  const addNotif = useNotificationStore(s => s.add);

  const { data: roles, isLoading } = useQuery({
    queryKey: ['rbac-roles'],
    queryFn: () => adminApi.roles(),
  });

  const assignMut = useMutation({
    mutationFn: ({ userId, role }: { userId: string; role: string }) => adminApi.assignRole(userId, { role }),
    onSuccess: () => {
      addNotif({ type: 'success', title: 'Role Assigned', message: 'User role updated.' });
      qc.invalidateQueries({ queryKey: ['rbac-roles'] });
    },
    onError: (e: any) => addNotif({ type: 'error', title: 'Assignment Failed', message: e.message }),
  });

  const revokeMut = useMutation({
    mutationFn: ({ userId, roleKey }: { userId: string; roleKey: string }) => adminApi.revokeRole(userId, roleKey),
    onSuccess: () => {
      addNotif({ type: 'success', title: 'Role Revoked', message: 'User role revoked.' });
      qc.invalidateQueries({ queryKey: ['rbac-roles'] });
    },
    onError: (e: any) => addNotif({ type: 'error', title: 'Revocation Failed', message: e.message }),
  });

  const displayRoles = roles || [
    { key: 'superadmin', name: 'Super Administrator', description: 'Complete access to all platform resources' },
    { key: 'compliance_officer', name: 'Compliance Officer', description: 'Access to evidence, watchlists, and regulatory exports' },
    { key: 'secops', name: 'Security Operations', description: 'Manage firewall rules, access tokens, and PKI certs' }
  ];

  return (
    <>
      <PageHeader title="Role-Based Access Control (RBAC)" subtitle="View and edit platform security roles and user permissions mapping" />
      <DataTable
        data={displayRoles}
        loading={isLoading}
        columns={[
          { key: 'name', header: 'Role Name', type: 'text', sortable: true },
          { key: 'key', header: 'Role Key', type: 'text' },
          { key: 'description', header: 'Description', type: 'text' },
        ]}
      />
    </>
  );
}
