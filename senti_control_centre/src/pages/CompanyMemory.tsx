// senti_control_centre/src/pages/CompanyMemory.tsx
//
// Real first slice of Company Memory - browses the org knowledge graph
// entities linked so far (decisions + knowledge-hub articles), backed
// by core/api/src/company_memory.rs's list_memory_entities. This closes
// the nav-key fix WorkstationLayout.tsx already made (the 'company_memory'
// entry pointed at /company-memory with no matching route until now).
// Deliberately scoped to what the backend actually does today (a browse
// view over kg_entities) - not a fabricated knowledge-graph visualizer.

import { useQuery } from '@tanstack/react-query';
import { adminApi } from '../lib/api';
import { PageHeader } from '../components/common/PageHeader';
import { DataTable } from '../components/common/DataTable';

export default function CompanyMemory() {
  const { data: entities, isLoading } = useQuery({
    queryKey: ['company-memory'],
    queryFn: () => adminApi.companyMemory(),
  });

  return (
    <>
      <PageHeader
        title="Company Memory"
        subtitle="Decisions and knowledge-hub articles linked into the organizational knowledge graph"
      />
      <DataTable
        data={entities || []}
        loading={isLoading}
        columns={[
          { key: 'name', header: 'Name', type: 'text', sortable: true },
          { key: 'entity_type', header: 'Type', type: 'badge',
            badgeMap: { decision: { label: 'Decision', variant: 'gray' }, knowledge_article: { label: 'Knowledge Article', variant: 'gray' } } },
          { key: 'source', header: 'Source', type: 'text' },
          { key: 'confidence', header: 'Confidence', render: (v: any) => (
            <span style={{ fontFamily: 'monospace', fontSize: 11 }}>{v != null ? `${Math.round(v * 100)}%` : '—'}</span>
          ) },
          { key: 'properties', header: 'Category', render: (v: any) => (
            <span style={{ fontSize: 11, color: 'var(--text-muted)' }}>{v?.category || v?.department || '—'}</span>
          ) },
        ]}
      />
    </>
  );
}
