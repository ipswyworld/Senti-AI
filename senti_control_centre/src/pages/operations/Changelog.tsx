// senti_control_centre/src/pages/operations/Changelog.tsx (stale pre-merge path fixed; real current path)

import { useState } from 'react';
import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query';
import { adminApi } from '../../lib/api';
import { PageHeader, Btn } from '../../components/common/PageHeader';
import { DataTable } from '../../components/common/DataTable';
import { useNotificationStore } from '../../stores/notificationStore';

export default function Changelog() {
  const qc = useQueryClient();
  const addNotif = useNotificationStore(s => s.add);
  const [version, setVersion] = useState('');
  const [changeText, setChangeText] = useState('');

  const { data: log, isLoading } = useQuery({
    queryKey: ['changelog'],
    queryFn: () => adminApi.changelog(),
  });

  const addMut = useMutation({
    mutationFn: () => adminApi.addChangelog({ version, title: changeText, change_type: 'feature', affected_areas: [] }),
    onSuccess: () => {
      addNotif({ type: 'success', title: 'Changelog Added', message: `Version ${version} logged successfully.` });
      setVersion('');
      setChangeText('');
      qc.invalidateQueries({ queryKey: ['changelog'] });
    },
    onError: (e: any) => addNotif({ type: 'error', title: 'Failure', message: e.message }),
  });

  return (
    <>
      <PageHeader title="Platform Release Changelog" subtitle="Document Senti AI codebase releases, microservices updates, and patches history" />
      
      <div className="card" style={{ marginBottom: 18 }}>
        <div style={{ fontSize: 11, fontWeight: 700, color: 'var(--text-primary)', marginBottom: 12 }}>Log New Release Version</div>
        <div style={{ display: 'flex', gap: 10, alignItems: 'flex-end', flexWrap: 'wrap' }}>
          <div style={{ display: 'flex', flexDirection: 'column', gap: 4 }}>
            <span style={{ fontSize: 10, color: 'var(--text-muted)' }}>Release Version</span>
            <input
              value={version}
              onChange={e => setVersion(e.target.value)}
              placeholder="e.g. v2.1.2"
              style={{ background: 'var(--bg-primary)', border: '1px solid var(--border-color)', color: 'var(--text-primary)', padding: '6px 10px', borderRadius: 6, outline: 'none', width: 140 }}
            />
          </div>
          <div style={{ display: 'flex', flexDirection: 'column', gap: 4 }}>
            <span style={{ fontSize: 10, color: 'var(--text-muted)' }}>Change Details</span>
            <input
              value={changeText}
              onChange={e => setChangeText(e.target.value)}
              placeholder="Summary of code modifications..."
              style={{ background: 'var(--bg-primary)', border: '1px solid var(--border-color)', color: 'var(--text-primary)', padding: '6px 10px', borderRadius: 6, outline: 'none', width: 340 }}
            />
          </div>
          <Btn onClick={() => addMut.mutate()} disabled={!version || !changeText || addMut.isPending}>Add Log</Btn>
        </div>
      </div>

      <DataTable
        data={log || []}
        loading={isLoading}
        columns={[
          { key: 'version', header: 'Version Tag', type: 'text', sortable: true },
          { key: 'title', header: 'Release Summary', type: 'text' },
          { key: 'deployed_at', header: 'Release Time', type: 'date', sortable: true },
        ]}
      />
    </>
  );
}
