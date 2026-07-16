// senti_control_centre/src/pages/operations/Notifications.tsx (stale pre-merge path fixed; real current path)

import { useQuery } from '@tanstack/react-query';
import { adminApi } from '../../lib/api';
import { PageHeader } from '../../components/common/PageHeader';
import { DataTable } from '../../components/common/DataTable';

export default function Notifications() {
  const { data: logs, isLoading } = useQuery({
    queryKey: ['notification-log'],
    queryFn: () => adminApi.notificationLog(),
  });

  return (
    <>
      <PageHeader title="Notification Delivery Log" subtitle="Monitor SMS, WhatsApp, push, and webhook delivery success rates" />
      <DataTable
        data={logs || []}
        loading={isLoading}
        columns={[
          { key: 'notification_id', header: 'ID', type: 'text', sortable: true },
          { key: 'recipient', header: 'Recipient', type: 'text', sortable: true },
          { key: 'channel', header: 'Channel', type: 'badge',
            badgeMap: { sms: { label: 'SMS', variant: 'blue' }, whatsapp: { label: 'WhatsApp', variant: 'green' }, email: { label: 'Email', variant: 'purple' }, webhook: { label: 'Webhook', variant: 'gray' } } },
          { key: 'subject', header: 'Subject / Message Snippet', type: 'text' },
          { key: 'status', header: 'Delivery Status', type: 'badge' },
          { key: 'created_at', header: 'Time', type: 'date', sortable: true }
        ]}
      />
    </>
  );
}
