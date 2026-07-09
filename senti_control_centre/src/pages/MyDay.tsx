// apps/web/cto/src/pages/MyDay.tsx
// Personal Home — Layer 2 surface, powered by the user's Personal Work Agent

import { useQuery } from '@tanstack/react-query';
import { useAuthStore } from '../stores/authStore';
import { api } from '../lib/api';

export default function MyDay() {
  const user = useAuthStore(s => s.user);

  const { data } = useQuery<any>({
    queryKey: ['my-day', user?.user_id],
    queryFn:  () => api.get('/api/v2/my-day', { user_id: user?.user_id }),
    enabled:  !!user?.user_id,
  });

  const hour = new Date().getHours();
  const greeting = hour < 12 ? 'Good morning' : hour < 17 ? 'Good afternoon' : 'Good evening';

  return (
    <div style={{maxWidth:720}}>
      <h1 style={{fontFamily:'"Syne",sans-serif',fontSize:24,fontWeight:700,color:'var(--text-primary)',marginBottom:6}}>
        {greeting}, {user?.display_name?.split(' ')[0]}.
      </h1>
      <p style={{fontSize:13,color:'var(--text-secondary)',marginBottom:24,lineHeight:1.7}}>{data?.summary}</p>

      <div style={{display:'grid',gridTemplateColumns:'repeat(4,1fr)',gap:12,marginBottom:24}}>
        {[
          {label:'Meetings',    value: data?.meetings ?? 0},
          {label:'Open Tasks',  value: data?.tasks ?? 0},
          {label:'Overdue',     value: data?.overdue ?? 0, color: data?.overdue > 0 ? 'var(--accent-red-text)' : 'var(--accent-green-text)'},
          {label:'Approvals',   value: data?.approvals ?? 0},
        ].map(m => (
          <div key={m.label} style={{background:'var(--bg-card)',border:'1px solid var(--border-color)',borderRadius:8,padding:'14px'}}>
            <div style={{fontFamily:'monospace',fontSize:22,fontWeight:700,color:m.color||'var(--text-primary)'}}>{m.value}</div>
            <div style={{fontSize:9,color:'var(--text-muted)',textTransform:'uppercase'}}>{m.label}</div>
          </div>
        ))}
      </div>

      {(data?.priorities || []).length > 0 && (
        <div style={{background:'var(--bg-card)',border:'1px solid var(--border-color)',borderRadius:10,padding:16}}>
          <div style={{fontSize:12,fontWeight:700,color:'var(--text-primary)',marginBottom:12}}>Today's Priorities</div>
          {data.priorities.map((p: any, i: number) => (
            <div key={i} style={{display:'flex',justifyContent:'space-between',padding:'8px 0',
              borderBottom:'1px solid var(--border-color)'}}>
              <span style={{fontSize:12,color:'var(--text-primary)'}}>{p.title}</span>
              <span style={{fontSize:9,fontWeight:700,color: p.priority==='urgent'?'var(--accent-red-text)':p.priority==='high'?'var(--accent-amber-text)':'var(--text-muted)'}}>
                {p.priority}
              </span>
            </div>
          ))}
        </div>
      )}
    </div>
  );
}
