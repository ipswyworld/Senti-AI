// senti_control_centre/src/pages/analytics/CostDashboard.tsx (stale pre-merge path fixed; real current path)

import { useQuery } from '@tanstack/react-query';
import { adminApi } from '../../lib/api';
import { PageHeader } from '../../components/common/PageHeader';
import { MetricCard } from '../../components/common/MetricCard';

const usd = (n: any) => n == null ? null : `$${Number(n).toLocaleString(undefined, { minimumFractionDigits: 2, maximumFractionDigits: 2 })}`;

export default function CostDashboard() {
  // Real gap fixed: this page previously rendered three hardcoded dollar figures
  // ("$4,832.18" etc.) regardless of the actual adminApi.providers() response.
  // GET /api/v2/admin/providers (core/api/src/api/admin.rs::list_providers) returns
  // real rows from the cloud_providers table (name, provider_type, cost_today_usd,
  // cost_mtd_usd) - render those directly instead of a fixed AWS/GCP/HuggingFace layout,
  // since the real provider set is whatever's actually registered, not a fixed three.
  const { data, isLoading, isError } = useQuery({
    queryKey: ['infra-providers'],
    queryFn: () => adminApi.providers(),
  });
  const providers: any[] = data?.providers ?? [];
  const totalMtd = providers.reduce((sum: number, p: any) => sum + (Number(p.cost_mtd_usd) || 0), 0);

  // Real gap fixed (Phase 2, infra roadmap): AI token usage/cost tracking previously
  // MISSING entirely - GET /api/v2/admin/ai-cost reads real senti_ai_tokens_total counters
  // (incremented in core/api/src/adapters/inference_client.rs on every real LLM call).
  const { data: aiCost, isLoading: aiCostLoading } = useQuery({
    queryKey: ['ai-cost'],
    queryFn: () => adminApi.aiCost(),
  });
  const aiModels: any[] = aiCost?.by_model ?? [];

  return (
    <>
      <PageHeader title="Cloud Infrastructure Costs" subtitle="Breakdown of compute, storage, GPU cluster, and AI API costs across providers" />

      <div className="card" style={{ marginBottom: 18 }}>
        <div style={{ fontSize: 11, fontWeight: 700, color: 'var(--text-primary)', marginBottom: 14 }}>AI Model Usage</div>
        {aiCostLoading ? (
          <div style={{ padding: '12px 0', textAlign: 'center', color: 'var(--text-muted)', fontSize: 12 }}>Loading…</div>
        ) : aiModels.length === 0 ? (
          <div style={{ padding: '12px 0', textAlign: 'center', color: 'var(--text-muted)', fontSize: 12 }}>
            No AI model calls recorded yet since this process started.
          </div>
        ) : (
          <>
            {!aiCost?.rate_configured && (
              <div style={{ fontSize: 12, color: 'var(--text-muted)', marginBottom: 10 }}>
                Cost-per-1k-tokens rate isn't configured yet (system_config: ai_cost_per_1k_tokens_usd) — showing real token counts only, no cost estimate.
              </div>
            )}
            <table style={{ width: '100%', fontSize: 12 }}>
              <thead>
                <tr style={{ textAlign: 'left', color: 'var(--text-muted)' }}>
                  <th style={{ paddingBottom: 6 }}>Model</th>
                  <th style={{ paddingBottom: 6 }}>Tokens (since process start)</th>
                  <th style={{ paddingBottom: 6 }}>Estimated cost</th>
                </tr>
              </thead>
              <tbody>
                {aiModels.map((m: any) => (
                  <tr key={m.model} style={{ borderTop: '1px solid var(--border-subtle)' }}>
                    <td style={{ padding: '6px 0' }}>{m.model}</td>
                    <td>{Number(m.tokens_total).toLocaleString()}</td>
                    <td>{aiCost?.rate_configured ? usd(m.estimated_cost_usd) : '—'}</td>
                  </tr>
                ))}
              </tbody>
            </table>
            <div style={{ fontSize: 11, color: 'var(--text-muted)', marginTop: 10 }}>
              {aiCost?.note}
            </div>
          </>
        )}
      </div>
      {isLoading ? (
        <div className="card" style={{ padding: '24px 0', textAlign: 'center', color: 'var(--text-muted)', fontSize: 12 }}>
          Loading provider cost data…
        </div>
      ) : isError ? (
        <div className="card" style={{ padding: '24px 0', textAlign: 'center', color: 'var(--text-muted)', fontSize: 12 }}>
          Could not load provider cost data.
        </div>
      ) : providers.length === 0 ? (
        <div className="card" style={{ padding: '24px 0', textAlign: 'center', color: 'var(--text-muted)', fontSize: 12 }}>
          No cloud providers registered yet — nothing to show a cost breakdown for.
        </div>
      ) : (
        <>
          <div className="grid-3" style={{ marginBottom: 18 }}>
            {providers.map((p) => (
              <MetricCard
                key={p.provider_id}
                label={`${p.name} (${p.provider_type})`}
                value={usd(p.cost_mtd_usd) ?? 'Not tracked yet'}
                color="amber"
              />
            ))}
          </div>
          <div className="card">
            <div style={{ fontSize: 11, fontWeight: 700, color: 'var(--text-primary)', marginBottom: 14 }}>Provider Cost Summary</div>
            <div style={{ fontSize: 12, color: 'var(--text-muted)', marginBottom: 10 }}>
              Month-to-date total across {providers.length} provider{providers.length === 1 ? '' : 's'}: <strong style={{ color: 'var(--text-primary)' }}>{usd(totalMtd) ?? 'not tracked yet'}</strong>
            </div>
            <table style={{ width: '100%', fontSize: 12 }}>
              <thead>
                <tr style={{ textAlign: 'left', color: 'var(--text-muted)' }}>
                  <th style={{ paddingBottom: 6 }}>Provider</th>
                  <th style={{ paddingBottom: 6 }}>Region</th>
                  <th style={{ paddingBottom: 6 }}>Status</th>
                  <th style={{ paddingBottom: 6 }}>Today</th>
                  <th style={{ paddingBottom: 6 }}>Month to date</th>
                  <th style={{ paddingBottom: 6 }}>Last synced</th>
                </tr>
              </thead>
              <tbody>
                {providers.map((p) => (
                  <tr key={p.provider_id} style={{ borderTop: '1px solid var(--border-subtle)' }}>
                    <td style={{ padding: '6px 0' }}>{p.name}</td>
                    <td>{p.region || '—'}</td>
                    <td>{p.status || '—'}</td>
                    <td>{usd(p.cost_today_usd) ?? 'Not tracked yet'}</td>
                    <td>{usd(p.cost_mtd_usd) ?? 'Not tracked yet'}</td>
                    <td>{p.last_synced_at ? new Date(p.last_synced_at).toLocaleString() : 'Never'}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </>
      )}
    </>
  );
}
