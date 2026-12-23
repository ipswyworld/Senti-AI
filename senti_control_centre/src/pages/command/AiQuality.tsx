import { useQuery } from '@tanstack/react-query';
import { adminApi } from '../../lib/api';
import { PageHeader } from '../../components/common/PageHeader';
import { DataTable } from '../../components/common/DataTable';
import { Section, errorText, words } from './shared';

export default function AiQuality() {
  const { data, isLoading, error } = useQuery({ queryKey: ['ai-quality'], queryFn: adminApi.aiQuality });
  const common = { loading: isLoading, error: errorText(error) };
  return (
    <>
      <PageHeader title="AI quality" subtitle="Model calls and tool calls over the last seven days" />
      <Section title="Models">
        <DataTable {...common} data={data?.workers || []} emptyMessage="No model calls in the last seven days"
          columns={[
            { key: 'worker', header: 'Worker', sortable: true, render: words },
            { key: 'model_version', header: 'Model' },
            { key: 'calls', header: 'Calls', type: 'number', sortable: true },
            { key: 'failed', header: 'Failed', type: 'number', sortable: true },
            { key: 'p95_latency_ms', header: '95% answered within (ms)', type: 'number', sortable: true },
            { key: 'tokens', header: 'Tokens', type: 'number', sortable: true },
          ]} />
      </Section>
      <Section title="Tools">
        <DataTable {...common} data={data?.tools || []} emptyMessage="No tool calls in the last seven days"
          columns={[
            { key: 'tool_name', header: 'Tool', sortable: true },
            { key: 'tool_source', header: 'Source' },
            { key: 'calls', header: 'Calls', type: 'number', sortable: true },
            { key: 'failed', header: 'Failed', type: 'number', sortable: true },
          ]} />
      </Section>
      <Section title="Drift alerts">
        <DataTable {...common} data={data?.drift_alerts || []} emptyMessage="No drift alerts"
          columns={[
            { key: 'detected_at', header: 'When', type: 'date', sortable: true },
            { key: 'worker', header: 'Worker', render: words },
            { key: 'metric', header: 'Measure', render: words },
            { key: 'pct_change', header: 'Change', render: (v: number) => `${v > 0 ? '+' : ''}${Number(v).toFixed(1)}%` },
          ]} />
      </Section>
    </>
  );
}
