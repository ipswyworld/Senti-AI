import { useState } from 'react';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { adminApi } from '../../lib/api';
import { Btn, PageHeader } from '../../components/common/PageHeader';
import { DataTable } from '../../components/common/DataTable';
import { useNotificationStore } from '../../stores/notificationStore';
import { Section, errorText, inputStyle, words } from './shared';

export default function Support() {
  const qc = useQueryClient();
  const notify = useNotificationStore(s => s.add);
  const [openId, setOpenId] = useState<string | null>(null);
  const [reply, setReply] = useState('');
  const { data, isLoading, error } = useQuery({ queryKey: ['support'], queryFn: adminApi.supportTickets });
  const ticket = data?.tickets?.find((t: any) => t.ticket_id === openId);
  const update = useMutation({
    mutationFn: (t: any) => adminApi.updateTicket(openId!, t),
    onSuccess: () => { setReply(''); qc.invalidateQueries({ queryKey: ['support'] }); },
    onError: (e: Error) => { notify({ type: 'error', title: 'Not saved', message: e.message }); },
  });
  const s = data?.summary;
  return (
    <>
      <PageHeader title="Support" subtitle={s ? `${s.open} open, ${s.unanswered} not answered yet${s.avg_first_reply_hours != null ? `, first reply after ${s.avg_first_reply_hours} hours on average` : ''}` : 'Customer requests'} />
      {ticket && (
        <Section title={ticket.subject}>
          <p style={{ whiteSpace: 'pre-wrap', maxWidth: '70ch', fontSize: 13, color: 'var(--text-secondary)' }}>{ticket.body}</p>
          {ticket.reply && <p style={{ whiteSpace: 'pre-wrap', maxWidth: '70ch', fontSize: 13 }}><strong>Last reply: </strong>{ticket.reply}</p>}
          <label htmlFor="t-reply" style={{ fontSize: 11, color: 'var(--text-muted)' }}>Reply (the customer sees this)</label>
          <textarea id="t-reply" rows={4} value={reply} onChange={e => setReply(e.target.value)} style={{ ...inputStyle, width: '100%', maxWidth: 600, display: 'block', margin: '4px 0 10px' }} />
          <div style={{ display: 'flex', gap: 8, flexWrap: 'wrap' }}>
            <Btn disabled={!reply.trim() || update.isPending} onClick={() => update.mutate({ reply, status: 'waiting_on_customer', assign_to_me: true })}>Send reply</Btn>
            <Btn variant="ghost" disabled={update.isPending} onClick={() => update.mutate({ status: 'in_progress', assign_to_me: true })}>Assign to me</Btn>
            <Btn variant="success" disabled={update.isPending} onClick={() => update.mutate({ status: 'resolved', reply: reply.trim() || undefined })}>Resolve</Btn>
            <Btn variant="ghost" onClick={() => setOpenId(null)}>Close</Btn>
          </div>
        </Section>
      )}
      <DataTable data={data?.tickets || []} loading={isLoading} error={errorText(error)} emptyMessage="No open requests"
        columns={[
          { key: 'created_at', header: 'Received', type: 'date', sortable: true },
          { key: 'subject', header: 'Subject', sortable: true },
          { key: 'priority', header: 'Priority', type: 'badge', sortable: true },
          { key: 'status', header: 'Status', sortable: true, render: words },
          { key: 'ticket_id', header: 'Actions', render: (id: string) => <Btn size="sm" variant="ghost" onClick={() => { setOpenId(id); setReply(''); }}>Read</Btn> },
        ]} />
    </>
  );
}
