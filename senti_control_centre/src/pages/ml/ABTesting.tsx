// senti_control_centre/src/pages/ml/ABTesting.tsx (stale pre-merge path fixed; real current path)

import { useState } from 'react';
import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query';
import { PageHeader, Btn } from '../../components/common/PageHeader';
import { DataTable } from '../../components/common/DataTable';
import { MetricCard } from '../../components/common/MetricCard';

export default function ABTesting() {
  const [experiments] = useState([
    { id: 'exp-1', name: 'Senti-Shujaa v2.0.0 vs v2.0.1', control: 'v2.0.0 (50%)', candidate: 'v2.0.1 (50%)', metric: 'Response Quality', uplift: '+2.3%', confidence: '94.2%', status: 'running' },
    { id: 'exp-2', name: 'Fee Classifier Prod vs Candidate', control: 'fee-classifier v1.1.0 (90%)', candidate: 'fee-classifier v1.2.0 (10%)', metric: 'Inference Speed', uplift: '+250%', confidence: '99.9%', status: 'running' }
  ]);

  return (
    <>
      <PageHeader title="A/B Testing Experiments" subtitle="Monitor and manage active machine learning traffic split tests" />
      <div className="grid-3" style={{ marginBottom: 18 }}>
        <MetricCard label="Active Experiments" value="2" color="blue" />
        <MetricCard label="Avg. Confidence" value="97.05%" color="green" />
        <MetricCard label="Traffic Sample Size" value="1.4M / day" />
      </div>
      <DataTable
        data={experiments}
        columns={[
          { key: 'name', header: 'Experiment', type: 'text', sortable: true },
          { key: 'control', header: 'Control Variant', type: 'text' },
          { key: 'candidate', header: 'Candidate Variant', type: 'text' },
          { key: 'metric', header: 'Target Metric', type: 'text' },
          { key: 'uplift', header: 'Uplift', render: (v: any) => <span style={{ color: 'var(--accent-green-text)', fontWeight: 700 }}>{v}</span> },
          { key: 'confidence', header: 'Confidence', render: (v: any) => <span style={{ color: 'var(--accent-blue-text)' }}>{v}</span> },
          { key: 'status', header: 'Status', type: 'badge',
            badgeMap: { running: { label: 'Running', variant: 'blue' }, completed: { label: 'Completed', variant: 'green' } } }
        ]}
      />
    </>
  );
}
