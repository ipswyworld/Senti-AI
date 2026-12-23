// CI runs read through a GitHub Actions connector: what was built, tested and deployed, and which workflows fail.
import { useQuery } from '@tanstack/react-query';
import { adminApi } from '../../lib/api';
import { PageHeader } from '../../components/common/PageHeader';
import { DataTable } from '../../components/common/DataTable';
import { Section, errorText, words } from './shared';

export default function Releases() {
  const { data, isLoading, error } = useQuery({ queryKey: ['ci-runs'], queryFn: adminApi.ciRuns, refetchInterval: 60_000 });
  return (
    <>
      <PageHeader title="Releases & tests" subtitle="Filled by a GitHub Actions connector; add one under Connectors" />
      <Section title="Workflows, last 30 days">
        <DataTable data={data?.workflows || []} loading={isLoading} error={errorText(error)} emptyMessage="No runs recorded yet"
          columns={[
            { key: 'workflow', header: 'Workflow', sortable: true },
            { key: 'passed', header: 'Passed', type: 'number', sortable: true },
            { key: 'failed', header: 'Failed', type: 'number', sortable: true },
            { key: 'avg_minutes', header: 'Average minutes', sortable: true },
          ]} />
      </Section>
      <Section title="Latest runs">
        <DataTable data={data?.runs || []} loading={isLoading} error={errorText(error)} emptyMessage="No runs recorded yet"
          columns={[
            { key: 'started_at', header: 'Started', type: 'date', sortable: true },
            { key: 'workflow', header: 'Workflow', sortable: true },
            { key: 'branch', header: 'Branch', sortable: true },
            { key: 'title', header: 'Change' },
            { key: 'conclusion', header: 'Result', render: (c: string, r: any) => words(c || r.status) },
            { key: 'url', header: 'Run', render: (u: string, r: any) => (u ? <a href={u} target="_blank" rel="noopener noreferrer">View {r.commit_sha.slice(0, 7)}</a> : r.commit_sha.slice(0, 7)) },
          ]} />
      </Section>
    </>
  );
}
