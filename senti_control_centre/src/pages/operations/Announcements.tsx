// senti_control_centre/src/pages/operations/Announcements.tsx (stale pre-merge path fixed; real current path)

import { useState } from 'react';
import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query';
import { adminApi } from '../../lib/api';
import { PageHeader, Btn } from '../../components/common/PageHeader';
import { DataTable } from '../../components/common/DataTable';
import { useNotificationStore } from '../../stores/notificationStore';

export default function Announcements() {
  const qc = useQueryClient();
  const addNotif = useNotificationStore(s => s.add);
  const [title, setTitle] = useState('');
  const [content, setContent] = useState('');
  const [targetAudience, setTargetAudience] = useState('all');

  const { data: announcements, isLoading } = useQuery({
    queryKey: ['announcements'],
    queryFn: () => adminApi.announcements(),
  });

  const createMut = useMutation({
    mutationFn: () => adminApi.createAnnouncement({ title, content, target_audience: targetAudience }),
    onSuccess: () => {
      addNotif({ type: 'success', title: 'Announcement Published', message: 'Message sent to selected users.' });
      setTitle('');
      setContent('');
      qc.invalidateQueries({ queryKey: ['announcements'] });
    },
    onError: (e: any) => addNotif({ type: 'error', title: 'Publication Failed', message: e.message }),
  });

  const deleteMut = useMutation({
    mutationFn: (id: string) => adminApi.deleteAnnouncement(id),
    onSuccess: () => {
      addNotif({ type: 'success', title: 'Announcement Removed', message: 'Announcement deleted.' });
      qc.invalidateQueries({ queryKey: ['announcements'] });
    },
    onError: (e: any) => addNotif({ type: 'error', title: 'Deletion Failed', message: e.message }),
  });

  return (
    <>
      <PageHeader title="Announcements & Notifications" subtitle="Broadcast system alerts, outages, updates, or messages system-wide" />
      
      <div className="card" style={{ marginBottom: 18 }}>
        <div style={{ fontSize: 11, fontWeight: 700, color: 'var(--text-primary)', marginBottom: 12 }}>Broadcast New Announcement</div>
        <div style={{ display: 'flex', gap: 10, flexDirection: 'column', maxWidth: 450 }}>
          <div style={{ display: 'flex', flexDirection: 'column', gap: 4 }}>
            <span style={{ fontSize: 10, color: 'var(--text-muted)' }}>Title</span>
            <input
              value={title}
              onChange={e => setTitle(e.target.value)}
              style={{ background: 'var(--bg-primary)', border: '1px solid var(--border-color)', color: 'var(--text-primary)', padding: '6px 10px', borderRadius: 6, outline: 'none' }}
            />
          </div>
          <div style={{ display: 'flex', flexDirection: 'column', gap: 4 }}>
            <span style={{ fontSize: 10, color: 'var(--text-muted)' }}>Content Body</span>
            <textarea
              value={content}
              onChange={e => setContent(e.target.value)}
              rows={3}
              style={{ background: 'var(--bg-primary)', border: '1px solid var(--border-color)', color: 'var(--text-primary)', padding: '6px 10px', borderRadius: 6, outline: 'none', fontFamily: 'inherit', resize: 'none' }}
            />
          </div>
          <div style={{ display: 'flex', flexDirection: 'column', gap: 4 }}>
            <span style={{ fontSize: 10, color: 'var(--text-muted)' }}>Audience</span>
            <select
              value={targetAudience}
              onChange={e => setTargetAudience(e.target.value)}
              style={{ background: 'var(--bg-primary)', border: '1px solid var(--border-color)', color: 'var(--text-primary)', padding: '6px 10px', borderRadius: 6, outline: 'none' }}
            >
              <option value="all">All Users</option>
              <option value="institutional">Institutional Admin Only</option>
              <option value="business">Business Admins Only</option>
            </select>
          </div>
          <Btn onClick={() => createMut.mutate()} disabled={!title || !content || createMut.isPending}>Broadcast Message</Btn>
        </div>
      </div>

      <DataTable
        data={announcements || []}
        loading={isLoading}
        columns={[
          { key: 'title', header: 'Title', type: 'text', sortable: true },
          { key: 'target_audience', header: 'Audience Scope', type: 'text' },
          { key: 'created_at', header: 'Published Time', type: 'date', sortable: true },
          { key: 'id', header: 'Actions', render: (id: any) => (
            <Btn size="sm" variant="danger" onClick={() => deleteMut.mutate(id)}>Remove</Btn>
          ) }
        ]}
      />
    </>
  );
}
