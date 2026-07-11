// senti_control_centre/src/pages/tools/Compose.tsx
//
// Track 2 [Backend] #1/#2: the first real frontend consumer of both the
// Response Composer (core/api/src/response_composer.rs) and the Senti
// UI Runtime (core/api/src/ui_runtime.rs) — until this page, both were
// backend-complete with zero frontend callers anywhere in the
// codebase (confirmed by grepping for `/compose/` before writing this).
// Pick a bundle, run it, see the real generated artifacts rendered as
// real UIBlocks (download cards for now — every current bundle produces
// files, not raw chartable data; ui_runtime.rs's generic
// `blocks_from_json` path is exercised by anything that posts arbitrary
// query data to it, not by this page specifically).

import { useState } from 'react';
import { useQuery, useMutation } from '@tanstack/react-query';
import { api } from '../../lib/api';
import { PageHeader } from '../../components/common/PageHeader';
import { UIBlockFeed } from '../../components/ui-runtime/UIBlockRenderer';
import type { UIBlock } from '../../components/ui-runtime/types';

interface BundleInfo { bundle_name: string; tools: string[] }

export default function Compose() {
  const [selected, setSelected] = useState<string | null>(null);

  const { data: bundles, isLoading } = useQuery<BundleInfo[]>({
    queryKey: ['compose-bundles'],
    queryFn: () => api.get<BundleInfo[]>('/api/v2/compose/bundles'),
  });

  const runMutation = useMutation<UIBlock[], Error, string>({
    mutationFn: (bundleName: string) => api.post<UIBlock[]>(`/api/v2/ui-runtime/compose/${bundleName}`, {}),
  });

  const handleRun = (bundleName: string) => {
    setSelected(bundleName);
    runMutation.mutate(bundleName);
  };

  return (
    <>
      <PageHeader title="Response Composer" subtitle="Generate coordinated multi-artifact bundles (board packs, monthly close, payroll runs) in one action" />

      <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fill, minmax(220px, 1fr))', gap: 12, marginBottom: 20 }}>
        {isLoading && <div style={{ fontSize: 12, color: 'var(--text-muted)' }}>Loading bundles...</div>}
        {bundles?.map((b: BundleInfo) => (
          <button
            key={b.bundle_name}
            onClick={() => handleRun(b.bundle_name)}
            disabled={runMutation.isPending && selected === b.bundle_name}
            style={{
              textAlign: 'left', background: 'var(--bg-card)',
              border: selected === b.bundle_name ? '1px solid #3B7FFF' : '1px solid var(--border-color)',
              borderRadius: 10, padding: 14, cursor: 'pointer', fontFamily: 'inherit',
            }}
          >
            <div style={{ fontSize: 12, fontWeight: 700, color: 'var(--text-primary)', textTransform: 'capitalize' }}>
              {b.bundle_name.replace(/_/g, ' ')}
            </div>
            <div style={{ fontSize: 10, color: 'var(--text-muted)', marginTop: 4 }}>
              {b.tools.length} artifact{b.tools.length !== 1 ? 's' : ''}
            </div>
          </button>
        ))}
      </div>

      {selected && (
        <div>
          <div style={{ fontSize: 12, fontWeight: 700, color: 'var(--text-primary)', marginBottom: 10, textTransform: 'capitalize' }}>
            {selected.replace(/_/g, ' ')} — Result
          </div>
          {runMutation.isPending && <div style={{ fontSize: 12, color: 'var(--text-muted)' }}>Generating...</div>}
          {runMutation.isError && (
            <div style={{ fontSize: 12, color: 'var(--accent-red-text)' }}>
              Failed: {runMutation.error?.message}
            </div>
          )}
          {runMutation.isSuccess && <UIBlockFeed blocks={runMutation.data} />}
        </div>
      )}
    </>
  );
}
