// apps/web/control_center/src/components/CommandPalette.tsx

import { useState, useEffect, useRef } from 'react';
import { useNavigate } from 'react-router-dom';
import { api } from '../lib/api';
import { useAuthStore } from '../stores/authStore';

export function CommandPalette({ open, onClose }: { open: boolean; onClose: () => void }) {
  const [query,   setQuery]   = useState('');
  const [results, setResults] = useState<any>({ actions: [], entities: [] });
  const navigate = useNavigate();
  const inputRef = useRef<HTMLInputElement>(null);
  const user = useAuthStore(s => s.user);

  useEffect(() => { if (open) { setQuery(''); setTimeout(() => inputRef.current?.focus(), 50); } }, [open]);

  useEffect(() => {
    if (!query) { setResults({ actions: [], entities: [] }); return; }
    const t = setTimeout(async () => {
      const res = await api.get('/api/v2/command-palette/search', { q: query, user_id: user?.user_id });
      setResults(res);
    }, 150);
    return () => clearTimeout(t);
  }, [query, user?.user_id]);

  if (!open) return null;

  const go = (route: string) => { navigate(route); onClose(); };

  return (
    <div onClick={onClose} style={{position:'fixed',inset:0,background:'rgba(0,0,0,.7)',
      display:'flex',alignItems:'flex-start',justifyContent:'center',paddingTop:'12vh',zIndex:500}}>
      <div onClick={e=>e.stopPropagation()} style={{width:560,background:'#060C18',border:'1px solid #0A1828',
        borderRadius:12,overflow:'hidden',boxShadow:'0 20px 80px rgba(0,0,0,.6)'}}>
        <input ref={inputRef} value={query} onChange={e=>setQuery(e.target.value)}
          placeholder="Type a command or search..."
          style={{width:'100%',background:'transparent',border:'none',borderBottom:'1px solid #0A1828',
            color:'#D0E8FF',fontSize:15,padding:'16px 20px',outline:'none',boxSizing:'border-box'}} />
        <div style={{maxHeight:400,overflowY:'auto'}}>
          {results.actions?.length > 0 && (
            <div style={{padding:'8px 0'}}>
              <div style={{fontSize:9,fontWeight:700,color:'#3A5570',padding:'4px 20px',textTransform:'uppercase'}}>Actions</div>
              {results.actions.map((a: any) => (
                <div key={a.key} onClick={() => a.route && go(a.route)}
                  style={{padding:'8px 20px',cursor:'pointer',display:'flex',alignItems:'center',gap:10,fontSize:13,color:'#D0E8FF'}}
                  onMouseEnter={e=>e.currentTarget.style.background='rgba(59,127,255,.08)'}
                  onMouseLeave={e=>e.currentTarget.style.background='transparent'}>
                  <span>{a.icon}</span> {a.label}
                </div>
              ))}
            </div>
          )}
          {results.entities?.length > 0 && (
            <div style={{padding:'8px 0',borderTop:'1px solid #0A1828'}}>
              <div style={{fontSize:9,fontWeight:700,color:'#3A5570',padding:'4px 20px',textTransform:'uppercase'}}>Results</div>
              {results.entities.map((e: any, i: number) => (
                <div key={i} onClick={() => e.route && go(e.route)}
                  style={{padding:'8px 20px',cursor:'pointer',fontSize:13,color:'#D0E8FF'}}
                  onMouseEnter={ev=>ev.currentTarget.style.background='rgba(59,127,255,.08)'}
                  onMouseLeave={ev=>ev.currentTarget.style.background='transparent'}>
                  <span style={{fontSize:9,color:'#3B7FFF',textTransform:'uppercase',marginRight:8}}>{e.type}</span>
                  {e.label} {e.sub && <span style={{color:'#3A5570'}}> — {e.sub}</span>}
                </div>
              ))}
            </div>
          )}
          {!results.actions?.length && !results.entities?.length && query && (
            <div style={{padding:'24px 20px',color:'#3A5570',fontSize:12,textAlign:'center'}}>No results</div>
          )}
        </div>
      </div>
    </div>
  );
}
