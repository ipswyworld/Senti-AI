// frontend/apps/superadmin/src/pages/settings/SystemConfig.tsx

import { useState } from 'react';
import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query';
import { adminApi } from '../../lib/api';
import { PageHeader, Btn, FormField, Input } from '../../components/common/PageHeader';
import { useNotificationStore } from '../../stores/notificationStore';

export default function SystemConfig() {
  const qc       = useQueryClient();
  const addNotif = useNotificationStore(s => s.add);
  const [editing, setEditing] = useState<string | null>(null);
  const [editValue, setEditValue] = useState('');

  const { data, isLoading } = useQuery({ queryKey:['system-config'], queryFn: adminApi.config });

  const updateMut = useMutation({
    mutationFn: ({ key, value }: any) => adminApi.updateConfig(key, value),
    onSuccess: () => { addNotif({ type:'success', title:'Config updated', message: editing! }); qc.invalidateQueries({ queryKey:['system-config'] }); setEditing(null); },
    onError: (e:any) => addNotif({ type:'error', title:'Failed', message: e.message }),
  });

  const configs = data?.config || [];
  const grouped = configs.reduce((acc: any, c: any) => {
    if (!acc[c.category]) acc[c.category] = [];
    acc[c.category].push(c);
    return acc;
  }, {} as Record<string, any[]>);

  return (
    <>
      <PageHeader title="System Configuration" subtitle="Global platform configuration — all changes are audit-logged" />

      {isLoading ? (
        <div style={{color:'var(--text-muted)',textAlign:'center',padding:'32px'}}>Loading config...</div>
      ) : (
        Object.entries(grouped).map(([category, items]: any) => (
          <div key={category} className="card" style={{marginBottom:12}}>
            <div style={{fontSize:11,fontWeight:700,color:'var(--text-primary)',marginBottom:14,
              textTransform:'capitalize'}}>{category.replace(/_/g,' ')}</div>
            {items.map((item: any) => (
              <div key={item.key}
                style={{display:'flex',alignItems:'center',gap:12,padding:'10px 0',
                  borderBottom:'1px solid rgba(10,24,40,.5)'}}>
                <div style={{flex:1}}>
                  <div style={{fontFamily:'monospace',fontSize:11,color:'var(--accent-blue-text)',marginBottom:2}}>{item.key}</div>
                  <div style={{fontSize:10,color:'var(--text-muted)'}}>{item.description}</div>
                </div>
                {editing === item.key ? (
                  <div style={{display:'flex',gap:6,alignItems:'center'}}>
                    <input value={editValue} onChange={e=>setEditValue(e.target.value)}
                      style={{background:'var(--bg-primary)',border:'1px solid #3B7FFF',borderRadius:6,
                        color:'var(--text-primary)',fontFamily:'monospace',fontSize:12,padding:'4px 8px',outline:'none',width:200}} />
                    <Btn size="sm" onClick={() => updateMut.mutate({ key:item.key, value:editValue })}>Save</Btn>
                    <Btn size="sm" variant="ghost" onClick={() => setEditing(null)}>Cancel</Btn>
                  </div>
                ) : (
                  <div style={{display:'flex',gap:8,alignItems:'center'}}>
                    <span style={{fontFamily:'monospace',fontSize:12,color:'var(--text-secondary)',
                      maxWidth:200,overflow:'hidden',textOverflow:'ellipsis',whiteSpace:'nowrap'}}>
                      {item.is_secret ? '••••••••••••' : item.value}
                    </span>
                    {!item.is_secret && (
                      <Btn size="sm" variant="ghost"
                        onClick={() => { setEditing(item.key); setEditValue(item.value); }}>
                        Edit
                      </Btn>
                    )}
                  </div>
                )}
              </div>
            ))}
          </div>
        ))
      )}

      {!isLoading && Object.keys(grouped).length === 0 && (
        <div className="card" style={{textAlign:'center',color:'var(--text-muted)',padding:'40px',fontSize:12}}>
          No configuration entries found
        </div>
      )}
    </>
  );
}
