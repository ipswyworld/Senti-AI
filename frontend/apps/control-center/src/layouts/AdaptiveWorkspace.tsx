// frontend/apps/control-center/src/layouts/AdaptiveWorkspace.tsx
// The ONE workspace shell — assembled dynamically per identity via /workspace/compose

import { useEffect, useState } from 'react';
import { Outlet, NavLink } from 'react-router-dom';
import { useQuery } from '@tanstack/react-query';
import { useAuthStore } from '../stores/authStore';
import { CommandPalette } from '../components/CommandPalette';
import { WorkInboxBell } from '../components/WorkInboxBell';
import { api } from '../lib/api';

const ALL_NAV_SECTIONS: Record<string, {icon:string; label:string; to:string}> = {
  'analytics':          { icon:'∿', label:'Analytics',       to:'/analytics' },
  'analytics.cost':      { icon:'$', label:'Cost & Revenue',  to:'/analytics/cost' },
  'finance':             { icon:'$', label:'Finance',         to:'/finance' },
  'approvals':           { icon:'✓', label:'Approvals',       to:'/approvals' },
  'company_memory':      { icon:'◈', label:'Company Memory',  to:'/company-memory' },
  'infrastructure':      { icon:'◎', label:'Infrastructure',  to:'/infrastructure/nodes' },
  'ml':                  { icon:'◈', label:'ML & Models',     to:'/ml/models' },
  'security':            { icon:'⊛', label:'Security',        to:'/security/events' },
  'platform':            { icon:'◇', label:'Platform',        to:'/platform/tenants' },
  'platform.tenants':    { icon:'◇', label:'Tenants',         to:'/platform/tenants' },
  'infrastructure.service_health': { icon:'♡', label:'Service Health', to:'/infrastructure/health' },
  'team':                { icon:'◐', label:'Team',            to:'/operations/team' },
  'compliance':          { icon:'◈', label:'Compliance',      to:'/compliance/dashboard' },
  'operations':          { icon:'⇄', label:'Operations',      to:'/operations/incidents' },
};

export function AdaptiveWorkspace() {
  const user = useAuthStore(s => s.user);
  const [paletteOpen, setPaletteOpen] = useState(false);

  const { data: workspace } = useQuery({
    queryKey: ['workspace', user?.user_id],
    queryFn:  () => api.get(`/api/v2/workspace/compose`, { user_id: user?.user_id }),
    enabled:  !!user?.user_id,
  });

  useEffect(() => {
    const handler = (e: KeyboardEvent) => {
      if ((e.metaKey || e.ctrlKey) && e.key === 'k') {
        e.preventDefault();
        setPaletteOpen(true);
      }
    };
    window.addEventListener('keydown', handler);
    return () => window.removeEventListener('keydown', handler);
  }, []);

  const navSections = workspace?.nav_sections || [];

  return (
    <div style={{display:'grid',gridTemplateColumns:'220px 1fr',height:'100vh',background:'#040810'}}>
      <aside style={{background:'#020609',borderRight:'1px solid #0A1828',display:'flex',flexDirection:'column'}}>
        <div style={{padding:'14px'}}>
          <div style={{fontFamily:'"Syne",sans-serif',fontSize:16,fontWeight:800,color:'#D0E8FF'}}>Senti</div>
          <div style={{fontSize:8,fontWeight:700,textTransform:'uppercase',letterSpacing:'.12em',color:'#F5A000'}}>Control Center</div>
        </div>
        <nav style={{flex:1,padding:'6px'}}>
          <NavLink to="/" end style={({isActive}) => ({
            display:'flex',alignItems:'center',gap:7,padding:'6px 8px',borderRadius:6,fontSize:11,fontWeight:600,
            color: isActive ? '#3B7FFF':'#3A5570', background: isActive?'rgba(59,127,255,.12)':'transparent',
            textDecoration:'none', marginBottom:1,
          })}>
            <span>◉</span> My Day
          </NavLink>
          {navSections.map((key: string) => {
            const nav = ALL_NAV_SECTIONS[key];
            if (!nav) return null;
            return (
              <NavLink key={key} to={nav.to} style={({isActive}) => ({
                display:'flex',alignItems:'center',gap:7,padding:'6px 8px',borderRadius:6,fontSize:11,fontWeight:600,
                color: isActive ? '#3B7FFF':'#3A5570', background: isActive?'rgba(59,127,255,.12)':'transparent',
                textDecoration:'none', marginBottom:1,
              })}>
                <span>{nav.icon}</span> {nav.label}
              </NavLink>
            );
          })}
        </nav>
        <div style={{padding:'10px 14px',borderTop:'1px solid #0A1828'}}>
          <div style={{fontSize:11,fontWeight:600,color:'#8AAED4'}}>{workspace?.display_name || user?.display_name}</div>
          <div style={{fontSize:9,color:'#3A5570'}}>{(workspace?.roles||[]).join(', ')}</div>
        </div>
      </aside>

      <div style={{display:'flex',flexDirection:'column',overflow:'hidden'}}>
        <div style={{height:48,borderBottom:'1px solid #0A1828',display:'flex',alignItems:'center',
          justifyContent:'space-between',padding:'0 20px'}}>
          <button onClick={() => setPaletteOpen(true)}
            style={{background:'#060C18',border:'1px solid #0A1828',borderRadius:8,color:'#3A5570',
              fontSize:11,padding:'6px 14px',cursor:'pointer',display:'flex',alignItems:'center',gap:8}}>
            🔍 Search or jump to... <span style={{opacity:.5}}>⌘K</span>
          </button>
          <WorkInboxBell userId={user?.user_id} />
        </div>
        <div style={{flex:1,overflowY:'auto',padding:'24px 28px'}}>
          <Outlet />
        </div>
      </div>

      <CommandPalette open={paletteOpen} onClose={() => setPaletteOpen(false)} />
    </div>
  );
}
