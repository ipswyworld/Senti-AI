// apps/web/cto/src/components/WorkInboxBell.tsx

import { useState } from 'react';
import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query';
import { api } from '../lib/api';

export function WorkInboxBell({ userId }: { userId?: string }) {
  const qc = useQueryClient();
  const [open, setOpen] = useState(false);

  const { data } = useQuery<any>({
    queryKey: ['work-inbox', userId],
    queryFn:  () => api.get('/api/v2/work-inbox', { user_id: userId }),
    enabled:  !!userId,
    refetchInterval: 20_000,
  });

  const actionMut = useMutation({
    mutationFn: (id: string) => api.post(`/api/v2/work-inbox/${id}/action`),
    onSuccess: () => qc.invalidateQueries({ queryKey:['work-inbox'] }),
  });
  const dismissMut = useMutation({
    mutationFn: (id: string) => api.post(`/api/v2/work-inbox/${id}/dismiss`),
    onSuccess: () => qc.invalidateQueries({ queryKey:['work-inbox'] }),
  });

  const items = data?.items || [];

  return (
    <div style={{position:'relative'}}>
      <button className="ds-focus-ring" onClick={() => setOpen(!open)} style={{background:'none',border:'none',color:'var(--text-muted)',
        cursor:'pointer',fontSize:16,position:'relative'}}>
        📥
        {items.length > 0 && (
          <span style={{position:'absolute',top:-4,right:-4,width:14,height:14,borderRadius:'50%',
            background:'#FF3858',color:'var(--ink-on-accent)',fontSize:8,fontWeight:700,display:'flex',
            alignItems:'center',justifyContent:'center'}}>{items.length}</span>
        )}
      </button>
      {open && (
        <div style={{position:'absolute',right:0,top:'calc(100% + 8px)',width:340,background:'var(--bg-card)',
          border:'1px solid var(--border-color)',borderRadius:10,zIndex:100,
          maxHeight:400,overflowY:'auto'}}>
          <div style={{padding:'10px 14px',borderBottom:'1px solid var(--border-color)',fontSize:12,fontWeight:700,color:'var(--text-primary)'}}>
            Work Inbox
          </div>
          {items.length === 0 ? (
            <div style={{padding:'24px',textAlign:'center',color:'var(--text-muted)',fontSize:11}}>Inbox zero. Nice.</div>
          ) : items.map((item: any) => (
            <div key={item.item_id} style={{padding:'10px 14px',borderBottom:'1px solid var(--border-color)'}}>
              <div style={{fontSize:11,fontWeight:600,color:'var(--text-primary)'}}>{item.title}</div>
              {item.summary && <div style={{fontSize:10,color:'var(--text-muted)',marginTop:2}}>{item.summary}</div>}
              <div style={{display:'flex',gap:6,marginTop:6}}>
                <button onClick={() => actionMut.mutate(item.item_id)}
                  style={{fontSize:9,fontWeight:700,padding:'3px 8px',borderRadius:4,border:'none',
                    background:'#3B7FFF',color:'var(--ink-on-accent)',cursor:'pointer'}}>Action</button>
                <button className="ds-focus-ring" onClick={() => dismissMut.mutate(item.item_id)}
                  style={{fontSize:9,fontWeight:700,padding:'3px 8px',borderRadius:4,border:'1px solid var(--border-color)',
                    background:'transparent',color:'var(--text-muted)',cursor:'pointer'}}>Dismiss</button>
              </div>
            </div>
          ))}
        </div>
      )}
    </div>
  );
}
