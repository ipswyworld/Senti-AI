// Outside tools staff rely on (Grafana, GitHub Actions, ...): is each one up, and a link to open it.
import { useState } from 'react';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { adminApi } from '../../lib/api';
import { Btn, PageHeader } from '../../components/common/PageHeader';
import { DataTable } from '../../components/common/DataTable';
import { useNotificationStore } from '../../stores/notificationStore';
import { LabelledInput, Section, errorText, inputStyle } from './shared';

const EMPTY = { connector_key: '', display_name: '', category: '', kind: 'http_health', base_url: '', open_url: '' };

export default function Connectors() {
  const qc = useQueryClient();
  const notify = useNotificationStore(s => s.add);
  const [form, setForm] = useState(EMPTY);
  const set = (k: keyof typeof EMPTY) => (v: string) => setForm(f => ({ ...f, [k]: v }));
  const { data, isLoading, error } = useQuery({ queryKey: ['connectors'], queryFn: adminApi.connectors });
  const refresh = () => qc.invalidateQueries({ queryKey: ['connectors'] });
  const failed = (e: Error) => { notify({ type: 'error', title: 'That did not work', message: e.message }); };

  const save = useMutation({
    mutationFn: () => adminApi.saveConnector(form),
    onSuccess: () => { setForm(EMPTY); refresh(); },
    onError: failed,
  });
  const sync = useMutation({ mutationFn: (key: string) => adminApi.syncConnector(key), onSuccess: refresh, onError: failed });
  const remove = useMutation({ mutationFn: (key: string) => adminApi.deleteConnector(key), onSuccess: refresh, onError: failed });

  return (
    <>
      <PageHeader title="Connectors" subtitle="Outside tools, checked every five minutes" />
      <Section title="Add a connector">
        <div style={{ display: 'flex', gap: 10, flexWrap: 'wrap', alignItems: 'flex-end' }}>
          <LabelledInput id="c-key" label="Key" value={form.connector_key} onChange={set('connector_key')} placeholder="grafana" />
          <LabelledInput id="c-name" label="Name" value={form.display_name} onChange={set('display_name')} placeholder="Grafana" />
          <LabelledInput id="c-cat" label="Category" value={form.category} onChange={set('category')} placeholder="Monitoring" />
          <div style={{ display: 'flex', flexDirection: 'column', gap: 4 }}>
            <label htmlFor="c-kind" style={{ fontSize: 11, color: 'var(--text-muted)' }}>Kind</label>
            <select id="c-kind" value={form.kind} onChange={e => set('kind')(e.target.value)} style={inputStyle}>
              <option value="http_health">Health address</option>
              <option value="github_actions">GitHub Actions</option>
            </select>
          </div>
          <LabelledInput id="c-url" label={form.kind === 'github_actions' ? 'Repository (owner/name)' : 'Health address'} width={260} value={form.base_url} onChange={set('base_url')} />
          <LabelledInput id="c-open" label="Link to open it (optional)" width={220} value={form.open_url} onChange={set('open_url')} />
          <Btn onClick={() => save.mutate()} disabled={save.isPending || !form.connector_key || !form.display_name || !form.category || !form.base_url}>Add connector</Btn>
        </div>
      </Section>
      <DataTable
        data={data?.connectors || []}
        loading={isLoading}
        error={errorText(error)}
        emptyMessage="No connectors yet"
        columns={[
          { key: 'display_name', header: 'Tool', sortable: true },
          { key: 'category', header: 'Category', sortable: true },
          { key: 'health_status', header: 'Health', type: 'badge', badgeMap: {
            healthy: { label: 'Healthy', variant: 'green' }, failing: { label: 'Failing', variant: 'red' }, unknown: { label: 'Not checked', variant: 'gray' },
          } },
          { key: 'last_error', header: 'Problem' },
          { key: 'latency_ms', header: 'Response (ms)', type: 'number' },
          { key: 'last_sync_at', header: 'Last checked', type: 'date', sortable: true },
          { key: 'connector_key', header: 'Actions', render: (key: string, row: any) => (
            <span style={{ display: 'inline-flex', gap: 6, alignItems: 'center' }}>
              <Btn size="sm" variant="ghost" disabled={sync.isPending} onClick={() => sync.mutate(key)}>Check now</Btn>
              {row.open_url && <a href={row.open_url} target="_blank" rel="noopener noreferrer" style={{ fontSize: 11 }}>Open {row.display_name}</a>}
              <Btn size="sm" variant="danger" onClick={() => { if (window.confirm(`Remove ${row.display_name} and its history?`)) remove.mutate(key); }}>Remove</Btn>
            </span>
          ) },
        ]}
      />
    </>
  );
}
