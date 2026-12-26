// Accounts with a low trust score, why, and a way to correct a score that is wrong.
import { useState } from 'react';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { adminApi } from '../../lib/api';
import { Btn, PageHeader } from '../../components/common/PageHeader';
import { DataTable } from '../../components/common/DataTable';
import { useNotificationStore } from '../../stores/notificationStore';
import { LabelledInput, Section, errorText, words } from './shared';

export default function TrustScores() {
  const qc = useQueryClient();
  const notify = useNotificationStore(s => s.add);
  const [userHash, setUserHash] = useState<string | null>(null);
  const [delta, setDelta] = useState('');
  const [reason, setReason] = useState('');
  const list = useQuery({ queryKey: ['trust'], queryFn: () => adminApi.trustAccounts(39) });
  const detail = useQuery({ queryKey: ['trust', userHash], queryFn: () => adminApi.trustAccount(userHash!), enabled: !!userHash });
  const adjust = useMutation({
    mutationFn: () => adminApi.adjustTrust(userHash!, Number(delta), reason),
    onSuccess: () => { setDelta(''); setReason(''); qc.invalidateQueries({ queryKey: ['trust'] }); },
    onError: (e: Error) => { notify({ type: 'error', title: 'Score not changed', message: e.message }); },
  });
  const change = Number(delta);
  return (
    <>
      <PageHeader title="Trust scores" subtitle={list.data ? (list.data.enforcing ? 'Low scores are being acted on' : 'Recording only: nobody is limited yet') : 'Accounts scoring below 40'} />
      {userHash && (
        <Section title={`Account ${userHash.slice(0, 12)}…${detail.data ? `, score ${detail.data.score}` : ''}`}>
          <DataTable data={detail.data?.events || []} loading={detail.isLoading} error={errorText(detail.error)} emptyMessage="No signals recorded"
            columns={[
              { key: 'occurred_at', header: 'When', type: 'date' },
              { key: 'signal', header: 'Signal', render: words },
              { key: 'delta', header: 'Points', render: (d: number) => (d > 0 ? `+${d}` : String(d)) },
              { key: 'note', header: 'Note' },
            ]} />
          <div style={{ display: 'flex', gap: 10, alignItems: 'flex-end', flexWrap: 'wrap', marginTop: 10 }}>
            <LabelledInput id="t-delta" label="Change by" type="number" width={90} value={delta} onChange={setDelta} />
            <LabelledInput id="t-reason" label="Reason" width={320} value={reason} onChange={setReason} />
            <Btn disabled={!Number.isInteger(change) || change === 0 || !reason.trim() || adjust.isPending} onClick={() => adjust.mutate()}>Change score</Btn>
            <Btn variant="ghost" onClick={() => setUserHash(null)}>Close</Btn>
          </div>
        </Section>
      )}
      <DataTable data={list.data?.accounts || []} loading={list.isLoading} error={errorText(list.error)} emptyMessage="No accounts below 40"
        columns={[
          { key: 'user_hash', header: 'Account', render: (h: string) => <code>{h.slice(0, 12)}…</code> },
          { key: 'score', header: 'Score', type: 'number', sortable: true },
          { key: 'band', header: 'Band', type: 'badge', sortable: true },
          { key: 'signals', header: 'Signals', type: 'number' },
          { key: 'updated_at', header: 'Updated', type: 'date', sortable: true },
          { key: 'actions', header: 'Actions', render: (_: unknown, r: any) => <Btn size="sm" variant="ghost" onClick={() => setUserHash(r.user_hash)}>See why</Btn> },
        ]} />
    </>
  );
}
