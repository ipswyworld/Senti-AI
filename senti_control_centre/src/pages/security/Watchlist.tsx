// senti_control_centre/src/pages/security/Watchlist.tsx (stale pre-merge path fixed; real current path)

import { useQuery } from '@tanstack/react-query';
import { adminApi } from '../../lib/api';
import { PageHeader } from '../../components/common/PageHeader';
import { DataTable } from '../../components/common/DataTable';

export default function Watchlist() {
  const { data: hits, isLoading } = useQuery({
    queryKey: ['watchlist-hits'],
    queryFn: () => adminApi.watchlistHits(),
  });

  return (
    <>
      <PageHeader title="Compliance Watchlist Hits" subtitle="Senti AML/PEP screening hits and blacklist violation checks" />
      <DataTable
        data={hits || []}
        loading={isLoading}
        columns={[
          { key: 'id', header: 'Hit ID', type: 'text', sortable: true },
          { key: 'user_name', header: 'Screened Name', type: 'text', sortable: true },
          { key: 'match_source', header: 'Source Registry', type: 'text' },
          { key: 'confidence', header: 'Match Confidence', render: (v: any) => <span>{(Number(v) * 100).toFixed(1)}%</span> },
          { key: 'status', header: 'Status', type: 'badge',
            badgeMap: { pending: { label: 'Pending Review', variant: 'amber' }, confirmed: { label: 'Confirmed PEP', variant: 'red' }, dismissed: { label: 'False Positive', variant: 'gray' } } }
        ]}
      />
    </>
  );
}
