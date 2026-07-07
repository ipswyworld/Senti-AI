// frontend/apps/control-center/src/pages/MyDay.tsx
// Personal Home — Layer 2 surface, powered by the user's Personal Work Agent

import { useQuery } from '@tanstack/react-query';
import { useAuthStore } from '../stores/authStore';
import { api } from '../lib/api';

export default function MyDay() {
  const user = useAuthStore(s => s.user);

  const { data } = useQuery({
    queryKey: ['my-day', user?.user_id],
    queryFn:  () => api.get('/api/v2/my-day', { user_id: user?.user_id }),
    enabled:  !!user?.user_id,
  });

  const hour = new Date().getHours();
  const greeting = hour < 12 ? 'Good morning' : hour < 17 ? 'Good afternoon' : 'Good evening';

  return (
    <div style={{maxWidth:720}}>
      <h1 style={{fontFamily:'"Syne",sans-serif',fontSize:24,fontWeight:700,color:'#D0E8FF',marginBottom:6}}>
        {greeting}, {user?.display_name?.split(' ')[0]}.
      </h1>
      <p style={{fontSize:13,color:'#8AAED4',marginBottom:24,lineHeight:1.7}}>{data?.summary}</p>

      <div style={{display:'grid',gridTemplateColumns:'repeat(4,1fr)',gap:12,marginBottom:24}}>
        {[
          {label:'Meetings',    value: data?.meetings ?? 0},
          {label:'Open Tasks',  value: data?.tasks ?? 0},
          {label:'Overdue',     value: data?.overdue ?? 0, color: data?.overdue > 0 ? '#FF3858' : '#00C896'},
          {label:'Approvals',   value: data?.approvals ?? 0},
        ].map(m => (
          <div key={m.label} style={{background:'#060C18',border:'1px solid #0A1828',borderRadius:8,padding:'14px'}}>
            <div style={{fontFamily:'monospace',fontSize:22,fontWeight:700,color:m.color||'#D0E8FF'}}>{m.value}</div>
            <div style={{fontSize:9,color:'#3A5570',textTransform:'uppercase'}}>{m.label}</div>
          </div>
        ))}
      </div>

      {(data?.priorities || []).length > 0 && (
        <div style={{background:'#060C18',border:'1px solid #0A1828',borderRadius:10,padding:16}}>
          <div style={{fontSize:12,fontWeight:700,color:'#D0E8FF',marginBottom:12}}>Today's Priorities</div>
          {data.priorities.map((p: any, i: number) => (
            <div key={i} style={{display:'flex',justifyContent:'space-between',padding:'8px 0',
              borderBottom:'1px solid rgba(10,24,40,.5)'}}>
              <span style={{fontSize:12,color:'#D0E8FF'}}>{p.title}</span>
              <span style={{fontSize:9,fontWeight:700,color: p.priority==='urgent'?'#FF3858':p.priority==='high'?'#F5A000':'#3A5570'}}>
                {p.priority}
              </span>
            </div>
          ))}
        </div>
      )}
    </div>
  );
}
