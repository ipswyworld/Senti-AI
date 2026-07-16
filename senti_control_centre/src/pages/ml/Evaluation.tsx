// senti_control_centre/src/pages/ml/Evaluation.tsx (stale pre-merge path fixed; real current path)

import { PageHeader } from '../../components/common/PageHeader';
import { MetricCard } from '../../components/common/MetricCard';

export default function Evaluation() {
  return (
    <>
      <PageHeader title="Evaluation & Drift Telemetry" subtitle="Model accuracy drift, data distributions, and feature performance over time" />
      <div className="grid-3" style={{ marginBottom: 18 }}>
        <MetricCard label="Current Drift Score" value="0.12" color="green" />
        <MetricCard label="Warning Threshold" value="0.25" />
        <MetricCard label="Features Tracked" value="142" color="blue" />
      </div>
      <div className="card">
        <div style={{ fontSize: 12, fontWeight: 700, color: 'var(--text-primary)', marginBottom: 14 }}>Model Drift Status</div>
        <div style={{ padding: '24px 0', textAlign: 'center', color: 'var(--text-muted)', fontSize: 13 }}>
          No significant data drift detected. Current drift score: 0.12 (below warning threshold of 0.25).
        </div>
      </div>
    </>
  );
}
