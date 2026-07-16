// senti_control_centre/src/pages/ml/TrainingJobs.tsx (stale pre-merge path fixed; real current path)

import { useState } from 'react';
import { PageHeader } from '../../components/common/PageHeader';
import { DataTable } from '../../components/common/DataTable';
import { MetricCard } from '../../components/common/MetricCard';

export default function TrainingJobs() {
  const [jobs] = useState([
    { id: 'TR-8321', name: 'senti-shujaa-v2.1.0', epoch: '12/20', loss: 0.142, val_acc: '88.1%', gpu_mem: '68.4 GB / 80 GB', status: 'training' },
    { id: 'TR-8319', name: 'fee-classifier-v1.3.0', epoch: '5/5', loss: 0.082, val_acc: '94.7%', gpu_mem: '12.0 GB / 80 GB', status: 'completed' }
  ]);

  return (
    <>
      <PageHeader title="ML Training Jobs" subtitle="Monitor training runs, epochs loss, and GPU cluster metrics" />
      <div className="grid-3" style={{ marginBottom: 18 }}>
        <MetricCard label="Active Jobs" value="1" color="amber" />
        <MetricCard label="GPU Allocation" value="80.4 / 160 GB" color="blue" />
        <MetricCard label="Cluster Cost" value="$18.42/hr" />
      </div>
      <DataTable
        data={jobs}
        columns={[
          { key: 'id', header: 'Job ID', type: 'text', sortable: true },
          { key: 'name', header: 'Model Name', type: 'text' },
          { key: 'epoch', header: 'Epoch', type: 'text' },
          { key: 'loss', header: 'Loss', render: (v: any) => <span>{v.toFixed(3)}</span> },
          { key: 'val_acc', header: 'Val Accuracy', type: 'text' },
          { key: 'gpu_mem', header: 'GPU Memory', type: 'text' },
          { key: 'status', header: 'Status', type: 'badge',
            badgeMap: { training: { label: 'Training', variant: 'amber' }, completed: { label: 'Completed', variant: 'green' } } }
        ]}
      />
    </>
  );
}
