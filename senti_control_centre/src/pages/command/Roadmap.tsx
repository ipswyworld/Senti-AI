import { useState } from 'react';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { adminApi } from '../../lib/api';
import { Btn, PageHeader } from '../../components/common/PageHeader';
import { DataTable } from '../../components/common/DataTable';
import { useNotificationStore } from '../../stores/notificationStore';
import { LabelledInput, Section, errorText, inputStyle, words } from './shared';

const STAGES = ['idea', 'planned', 'building', 'released', 'dropped'];

export default function Roadmap() {
  const qc = useQueryClient();
  const notify = useNotificationStore(s => s.add);
  const [title, setTitle] = useState('');
  const [area, setArea] = useState('');
  const [target, setTarget] = useState('');
  const { data, isLoading, error } = useQuery({ queryKey: ['roadmap'], queryFn: adminApi.roadmap });
  const refresh = () => qc.invalidateQueries({ queryKey: ['roadmap'] });
  const failed = (e: Error) => { notify({ type: 'error', title: 'Not saved', message: e.message }); };
  const add = useMutation({
    mutationFn: () => adminApi.addRoadmapItem({ title, area: area || undefined, target_date: target || undefined }),
    onSuccess: () => { setTitle(''); setArea(''); setTarget(''); refresh(); },
    onError: failed,
  });
  const move = useMutation({
    mutationFn: ({ id, stage }: { id: string; stage: string }) => adminApi.updateRoadmapItem(id, { stage }),
    onSuccess: refresh, onError: failed,
  });
  return (
    <>
      <PageHeader title="Roadmap" subtitle="What is being built, and what customers said in the last 90 days" />
      <Section title="Add an item">
        <div style={{ display: 'flex', gap: 10, flexWrap: 'wrap', alignItems: 'flex-end' }}>
          <LabelledInput id="r-title" label="Title" width={320} value={title} onChange={setTitle} />
          <LabelledInput id="r-area" label="Area" value={area} onChange={setArea} placeholder="Invoicing" />
          <LabelledInput id="r-date" label="Target date" type="date" value={target} onChange={setTarget} />
          <Btn onClick={() => add.mutate()} disabled={!title.trim() || add.isPending}>Add item</Btn>
        </div>
      </Section>
      <Section title="Items">
        <DataTable data={data?.items || []} loading={isLoading} error={errorText(error)} emptyMessage="Nothing on the roadmap yet"
          columns={[
            { key: 'title', header: 'Item', sortable: true },
            { key: 'area', header: 'Area', sortable: true },
            { key: 'target_date', header: 'Target', sortable: true },
            { key: 'stage', header: 'Stage', sortable: true, render: (stage: string, r: any) => (
              <select aria-label={`Stage of ${r.title}`} value={stage} disabled={move.isPending} style={inputStyle}
                onChange={e => move.mutate({ id: r.item_id, stage: e.target.value })}>
                {STAGES.map(s => <option key={s} value={s}>{s}</option>)}
              </select>
            ) },
          ]} />
      </Section>
      <Section title="Customer feedback">
        <DataTable data={data?.feedback_90_days || []} loading={isLoading} error={errorText(error)} emptyMessage="No feedback in the last 90 days"
          columns={[
            { key: 'feedback_type', header: 'Kind', render: words },
            { key: 'responses', header: 'Responses', type: 'number', sortable: true },
            { key: 'avg_score', header: 'Average score' },
            { key: 'comments', header: 'With a comment', type: 'number' },
          ]} />
      </Section>
    </>
  );
}
