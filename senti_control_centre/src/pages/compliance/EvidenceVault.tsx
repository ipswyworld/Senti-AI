// senti_control_centre/src/pages/compliance/EvidenceVault.tsx (stale pre-merge path fixed; real current path)

import { useQuery } from '@tanstack/react-query';
import { adminApi } from '../../lib/api';
import { PageHeader } from '../../components/common/PageHeader';
import { DataTable } from '../../components/common/DataTable';

export default function EvidenceVault() {
  const { data: evidence, isLoading } = useQuery({
    queryKey: ['evidence-vault'],
    queryFn: () => adminApi.evidenceVault(),
  });

  return (
    <>
      <PageHeader title="Evidence Vault Document Browser" subtitle="Cryptographically signed compliance documents and security reports" />
      <DataTable
        data={evidence || []}
        loading={isLoading}
        columns={[
          { key: 'id', header: 'Doc ID', type: 'text', sortable: true },
          { key: 'doc_type', header: 'Document Type', type: 'text', sortable: true },
          { key: 'storage_path', header: 'File Path', type: 'text' },
          { key: 'hash_sha256', header: 'SHA-256 Digest', render: (v: any) => <span style={{ fontFamily: 'monospace', fontSize: 10, color: 'var(--accent-blue-text)' }}>{v ? `${v.substring(0, 16)}...` : '—'}</span> },
          { key: 'created_at', header: 'Uploaded Time', type: 'date', sortable: true }
        ]}
      />
    </>
  );
}
