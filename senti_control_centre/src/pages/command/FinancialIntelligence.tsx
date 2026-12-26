import { useQuery } from '@tanstack/react-query';
import { adminApi } from '../../lib/api';
import { PageHeader } from '../../components/common/PageHeader';
import { DataTable } from '../../components/common/DataTable';
import { Section, errorText, words } from './shared';

export default function FinancialIntelligence() {
  const { data, isLoading, error } = useQuery({ queryKey: ['financial-intelligence'], queryFn: adminApi.financialIntelligence });
  const common = { loading: isLoading, error: errorText(error) };
  const severity = { key: 'severity', header: 'Severity', type: 'badge' as const, sortable: true };
  return (
    <>
      <PageHeader title="Financial risk" subtitle="Fraud, compliance and bookkeeping problems across all workspaces" />
      <Section title="Fraud detections, last 30 days">
        <DataTable {...common} data={data?.fraud_30_days || []} emptyMessage="No detections"
          columns={[{ key: 'rule_name', header: 'Rule', render: words }, severity,
            { key: 'detections', header: 'Detections', type: 'number', sortable: true },
            { key: 'workspaces', header: 'Workspaces', type: 'number', sortable: true },
            { key: 'latest', header: 'Latest', type: 'date', sortable: true }]} />
      </Section>
      <Section title="Open compliance cases">
        <DataTable {...common} data={data?.open_cases || []} emptyMessage="No open cases"
          columns={[{ key: 'case_type', header: 'Kind', render: words }, { key: 'status', header: 'Status', render: words },
            { key: 'cases', header: 'Cases', type: 'number', sortable: true }, { key: 'oldest', header: 'Oldest', type: 'date', sortable: true }]} />
      </Section>
      <Section title="Problems in the books">
        <DataTable {...common} data={data?.countercheck || []} emptyMessage="No open findings"
          columns={[{ key: 'checker', header: 'Area', render: words }, severity,
            { key: 'findings', header: 'Findings', type: 'number', sortable: true },
            { key: 'workspaces', header: 'Workspaces', type: 'number', sortable: true }]} />
      </Section>
      <Section title="Customer checks (KYC)">
        <DataTable {...common} data={data?.kyc || []} emptyMessage="No onboarding records"
          columns={[{ key: 'status', header: 'Status', render: words }, { key: 'customers', header: 'Customers', type: 'number', sortable: true }]} />
      </Section>
      <Section title="Watchlist matches to review">
        <DataTable {...common} data={data?.watchlist || []} emptyMessage="Nothing to review"
          columns={[{ key: 'list_type', header: 'List', render: words }, { key: 'waiting', header: 'Waiting', type: 'number', sortable: true }]} />
      </Section>
    </>
  );
}
