// senti_control_centre/src/pages/platform/Approvals.tsx (stale pre-merge path fixed; real current path)

import { useState } from 'react';
import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query';
import { adminApi } from '../../lib/api';
import { PageHeader, Btn, Modal, FormField, Input } from '../../components/common/PageHeader';
import { DataTable } from '../../components/common/DataTable';
import { useNotificationStore } from '../../stores/notificationStore';
import { useAuthStore } from '../../stores/authStore';

// A pending decision (approve or reject) awaiting the reviewer's
// required reason — the confirm-with-reason step Priority Issue #1
// flagged as missing entirely (no ConfirmDialog, hardcoded audit note).
interface PendingDecision {
  id:     string;
  action: 'approve' | 'reject';
  requestType: string;
}

export default function Approvals() {
  const qc = useQueryClient();
  const addNotif = useNotificationStore(s => s.add);
  const user = useAuthStore(s => s.user);
  const [pending, setPending] = useState<PendingDecision | null>(null);
  const [reason, setReason] = useState('');

  const { data: approvalsResp, isLoading } = useQuery({
    queryKey: ['approvals'],
    queryFn: () => adminApi.approvals(),
  });
  // Real fix: GET /api/v2/approvals returns {approvals: [...]}, not a
  // bare array - DataTable's virtualizer calls sorted.length on
  // whatever `data` it's given, and a plain object's .length is
  // undefined, which crashed react-virtual with no error boundary
  // anywhere in the tree to catch it (took the whole app down, not
  // just this page).
  const approvals = approvalsResp?.approvals;

  const decisionMut = useMutation({
    mutationFn: ({ id, action, reason }: { id: string; action: 'approve' | 'reject'; reason: string }) =>
      action === 'approve'
        ? adminApi.approveRequest(id, { decided_by: user?.user_id, reason })
        : adminApi.rejectRequest(id, { decided_by: user?.user_id, reason }),
    onSuccess: (_data, vars) => {
      addNotif({
        type: 'success',
        title: vars.action === 'approve' ? 'Request Approved' : 'Request Rejected',
        message: `${vars.action === 'approve' ? 'Approved' : 'Rejected'} by ${user?.display_name ?? 'you'}.`,
      });
      qc.invalidateQueries({ queryKey: ['approvals'] });
      setPending(null);
      setReason('');
    },
    onError: (e: any) => addNotif({
      type: 'error',
      title: pending?.action === 'approve' ? 'Approval Failed' : 'Rejection Failed',
      message: e.message,
    }),
  });

  const submitDecision = () => {
    if (!pending || !reason.trim()) return;
    decisionMut.mutate({ id: pending.id, action: pending.action, reason: reason.trim() });
  };

  return (
    <>
      <PageHeader title="Maker-Checker Queue" subtitle="Approve or reject high-privilege platform actions" />
      <DataTable
        data={approvals || []}
        loading={isLoading}
        columns={[
          { key: 'id', header: 'Request ID', type: 'text', sortable: true },
          { key: 'request_type', header: 'Request Type', type: 'badge',
            badgeMap: {
              deploy: { label: 'Deploy' },
              config: { label: 'Config' },
              payroll: { label: 'Payroll' },
              key_rotation: { label: 'Key Rotation' },
            }
          },
          { key: 'requested_by', header: 'Requested By', type: 'text' },
          { key: 'details', header: 'Details', type: 'text' },
          { key: 'status', header: 'Status', type: 'badge' },
          { key: 'actions', header: 'Actions', render: (_val: any, row: any) => (
            row.status === 'pending' ? (
              <div style={{ display: 'flex', gap: 6 }}>
                <Btn size="sm" onClick={() => setPending({ id: row.id, action: 'approve', requestType: row.request_type })}>Approve</Btn>
                <Btn size="sm" variant="danger" onClick={() => setPending({ id: row.id, action: 'reject', requestType: row.request_type })}>Reject</Btn>
              </div>
            ) : <span>—</span>
          ) },
        ]}
      />

      {/* Required-reason confirmation — every decision here is a
          maker-checker control on payroll/key-rotation/deploy/config
          actions; a one-click decision with no confirmation step and no
          real reviewer identity was the P0 finding from the design
          critique this fixes. */}
      <Modal
        open={!!pending}
        onClose={() => { setPending(null); setReason(''); }}
        title={pending?.action === 'approve' ? 'Approve Request' : 'Reject Request'}
      >
        {pending && (
          <div>
            <p style={{ fontSize: 12, color: 'var(--text-secondary)', lineHeight: 1.6, marginBottom: 16 }}>
              You are about to <strong>{pending.action}</strong> a <strong>{pending.requestType}</strong> request
              ({pending.id}) as <strong>{user?.display_name ?? 'an unidentified reviewer'}</strong>.
              This decision is recorded in the approval audit log and cannot be undone from here.
            </p>
            <FormField label="Reason" hint="Required — recorded in the audit trail alongside your identity.">
              <Input
                value={reason}
                onChange={(e: any) => setReason(e.target.value)}
                placeholder={pending.action === 'approve' ? 'Why is this approved?' : 'Why is this rejected?'}
              />
            </FormField>
            <div style={{ display: 'flex', gap: 8, justifyContent: 'flex-end', marginTop: 18 }}>
              <Btn variant="ghost" onClick={() => { setPending(null); setReason(''); }}>Cancel</Btn>
              <Btn
                variant={pending.action === 'approve' ? 'success' : 'danger'}
                disabled={!reason.trim() || decisionMut.isPending}
                onClick={submitDecision}
              >
                {pending.action === 'approve' ? 'Confirm approval' : 'Confirm rejection'}
              </Btn>
            </div>
          </div>
        )}
      </Modal>
    </>
  );
}
