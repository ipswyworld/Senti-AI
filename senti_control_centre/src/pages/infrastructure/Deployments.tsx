// senti_control_centre/src/pages/infrastructure/Deployments.tsx
//
// Honest gap, not a fabricated one: no CI/CD pipeline integration exists
// anywhere in this codebase (no deployment_history table, no GitHub
// Actions/webhook receiver for build/deploy events - confirmed by a real
// migration search, not assumed). Rather than invent fake deployment
// records to fill this page, it names the real gap and points at the
// closest thing that IS real: the platform changelog (admin.rs's
// list_changelog/add_changelog_entry), which already tracks version
// history manually. A real CI/CD integration (GitHub Actions webhook →
// a real deployment_history table) is future, named work, not silently
// faked here.

import { useQuery } from '@tanstack/react-query';
import { Link } from 'react-router-dom';
import { adminApi } from '../../lib/api';
import { PageHeader } from '../../components/common/PageHeader';
import { DataTable } from '../../components/common/DataTable';

export default function Deployments() {
  const { data, isLoading } = useQuery({
    queryKey: ['changelog-for-deployments'],
    queryFn: () => adminApi.changelog(),
  });

  const entries: any[] = data?.changelog || [];

  return (
    <>
      <PageHeader
        title="Deployments"
        subtitle="No CI/CD pipeline is connected yet - showing the platform changelog, the closest real version-history record today"
      />

      <div className="card" style={{ marginBottom: 18 }}>
        <p style={{ fontSize: 12, color: 'var(--text-muted)', lineHeight: 1.6 }}>
          There's no automated deployment tracking wired up (no GitHub Actions webhook, no build/release pipeline
          feeding this console) - so this page can't show real deploy times, commit SHAs, or rollout status without
          fabricating them. The <Link to="/operations/changelog" style={{ color: 'var(--accent-blue-text)' }}>platform changelog</Link> below
          is the real, manually-recorded version history that exists today.
        </p>
      </div>

      <DataTable
        data={entries}
        loading={isLoading}
        columns={[
          { key: 'version', header: 'Version', type: 'text', sortable: true },
          { key: 'title', header: 'Title', type: 'text' },
          { key: 'change_type', header: 'Type', type: 'badge' },
          { key: 'deployed_by', header: 'Deployed By', type: 'text' },
          { key: 'deployed_at', header: 'Deployed', type: 'date', sortable: true },
        ]}
      />
    </>
  );
}
