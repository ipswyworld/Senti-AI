import { useQuery } from '@tanstack/react-query';
import { adminApi } from '../../lib/api';
import { PageHeader } from '../../components/common/PageHeader';
import { DataTable } from '../../components/common/DataTable';
import { Section, errorText, words } from './shared';

export default function DataQuality() {
  const { data, isLoading, error } = useQuery({ queryKey: ['data-quality'], queryFn: adminApi.dataQuality });
  const common = { loading: isLoading, error: errorText(error) };
  return (
    <>
      <PageHeader title="Data quality" subtitle="Checks on catalogued datasets, problems in market feeds, and where outputs came from" />
      <Section title="Dataset checks">
        <DataTable {...common} data={data?.checks || []} emptyMessage="No checks are defined yet"
          columns={[
            { key: 'dataset_name', header: 'Dataset', sortable: true },
            { key: 'check_name', header: 'Check' },
            { key: 'rule_type', header: 'Rule', render: words },
            { key: 'last_result', header: 'Result', type: 'badge', sortable: true, badgeMap: {
              pass: { label: 'Pass', variant: 'green' }, fail: { label: 'Fail', variant: 'red' }, error: { label: 'Could not run', variant: 'amber' }, null: { label: 'Never run', variant: 'gray' },
            } },
            { key: 'last_failure_count', header: 'Bad rows', type: 'number', sortable: true },
            { key: 'last_run_at', header: 'Last run', type: 'date', sortable: true },
          ]} />
      </Section>
      <Section title="Open feed problems">
        <DataTable {...common} data={data?.feed_issues || []} emptyMessage="No open problems"
          columns={[
            { key: 'source', header: 'Source', sortable: true },
            { key: 'issue_type', header: 'Problem', render: words },
            { key: 'open_issues', header: 'Open', type: 'number', sortable: true },
            { key: 'latest', header: 'Latest', type: 'date', sortable: true },
          ]} />
      </Section>
      <Section title="Lineage, last 30 days">
        <DataTable {...common} data={data?.lineage_30_days || []} emptyMessage="No lineage recorded"
          columns={[
            { key: 'source_type', header: 'From', render: words },
            { key: 'output_type', header: 'Into', render: words },
            { key: 'records', header: 'Records', type: 'number', sortable: true },
            { key: 'verified', header: 'Verified', type: 'number', sortable: true },
          ]} />
      </Section>
    </>
  );
}
