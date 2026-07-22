// senti_control_centre/src/pages/security/ReviewQueue.tsx
//
// AI response quality review queue - real backend at
// /api/v2/admin/review (core/api/src/enterprise/review_queue.rs),
// surfacing chat query/response pairs flagged for human review and
// optionally fed into training data (add_to_training). This is NOT a
// KYC/PEP case queue (that data lives under watchlist_hits /
// compliance cases instead) - the page previously claimed to be a
// "Security Review Queue" for KYC/PEP while calling a nonexistent
// '/api/v2/admin/review-queue' endpoint with mismatched column names,
// so it never rendered real data. Fixed to reflect what the wired
// endpoint actually is, using the real adminApi client (was previously
// bypassing it entirely with a one-off fetch() reading the wrong
// localStorage key).
//
// Mobile treatment (<=768px): unlike Incidents.tsx / SecurityEvents.tsx,
// this page has no metric grid or filter-tab row to restack - it's just
// PageHeader + DataTable, and DataTable's row-container already scrolls
// horizontally (see components/common/DataTable.tsx's `overflow:'auto'`
// wrapper) when the table's natural content width exceeds the viewport,
// so no page-specific CSS is needed here. What previously made this
// page unreachable from a phone was that the shell's sidebar had no way
// to collapse at all (fixed in WorkstationLayout.tsx) - that was the
// real gap for this page.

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
    mutationFn: (id: string) => adminApi.claimReview(id),
    onSuccess: () => {
      addNotif({ type: 'success', title: 'Claimed', message: 'Assigned to your queue.' });
      qc.invalidateQueries({ queryKey: ['review-queue'] });
    },
    onError: (e: any) => addNotif({ type: 'error', title: 'Claim Failed', message: e.message }),
  });

  const resolveMut = useMutation({
    mutationFn: (id: string) => adminApi.resolveReview(id, 'reject'),
    onSuccess: () => {
      addNotif({ type: 'success', title: 'Resolved', message: 'Marked as rejected.' });
      qc.invalidateQueries({ queryKey: ['review-queue'] });
    },
    onError: (e: any) => addNotif({ type: 'error', title: 'Resolution Failed', message: e.message }),
  });

  const approveMut = useMutation({
    mutationFn: (id: string) => adminApi.resolveReview(id, 'approve'),
    onSuccess: () => {
      addNotif({ type: 'success', title: 'Approved', message: 'Marked as approved.' });
      qc.invalidateQueries({ queryKey: ['review-queue'] });
    },
    onError: (e: any) => addNotif({ type: 'error', title: 'Approval Failed', message: e.message }),
  });

  return (
    <>
      <PageHeader
        title="AI Response Review Queue"
        subtitle="Flagged query/response pairs awaiting human review - approve, reject, or escalate"
      />
      <DataTable
        data={reviews || []}
        loading={isLoading}
        columns={[
          { key: 'review_id', header: 'Review ID', type: 'text', sortable: true },
          { key: 'category', header: 'Category', type: 'text' },
          { key: 'query_text', header: 'Query', type: 'text' },
          { key: 'flag_reason', header: 'Flag Reason', type: 'text' },
          { key: 'priority', header: 'Priority', type: 'badge',
            badgeMap: { critical: { label: 'Critical', variant: 'red' }, high: { label: 'High', variant: 'amber' }, medium: { label: 'Medium', variant: 'gray' }, low: { label: 'Low', variant: 'gray' } } },
          { key: 'status', header: 'Status', type: 'badge' },
          { key: 'review_id', header: 'Actions', render: (id: any, row: any) => (
            <div style={{ display: 'flex', gap: 6 }}>
              {row.status === 'pending' && (
                <Btn size="sm" onClick={() => claimMut.mutate(id)}>Claim</Btn>
              )}
              {row.status === 'in_review' && (
                <>
                  <Btn size="sm" variant="success" onClick={() => approveMut.mutate(id)}>Approve</Btn>
                  <Btn size="sm" variant="danger" onClick={() => resolveMut.mutate(id)}>Reject</Btn>
                </>
              )}
            </div>
          ) }
        ]}
      />
    </>
  );
}
