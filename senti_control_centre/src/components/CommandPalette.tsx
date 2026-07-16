// senti_control_centre/src/components/CommandPalette.tsx (stale pre-merge path fixed; real current path)

import { useState, useEffect, useRef, useMemo } from 'react';
import { useNavigate } from 'react-router-dom';
import { api } from '../lib/api';
import { useAuthStore } from '../stores/authStore';
import { useVoiceInput } from '../hooks/useVoiceInput';

export function CommandPalette({ open, onClose }: { open: boolean; onClose: () => void }) {
  const [query,   setQuery]   = useState('');
  const [results, setResults] = useState<any>({ actions: [], entities: [] });
  const [activeIndex, setActiveIndex] = useState(0);
  const navigate = useNavigate();
  const inputRef = useRef<HTMLInputElement>(null);
  const listRef  = useRef<HTMLDivElement>(null);
  const user = useAuthStore(s => s.user);

  // Open Items #1: Voice interface — a spoken command fills the same
  // query state the typed path uses, so it flows through the exact
  // same real /api/v2/command-palette/search pipeline rather than a
  // separate voice-only code path.
  const voice = useVoiceInput((finalText) => setQuery(finalText));

  useEffect(() => { if (open) { setQuery(''); setActiveIndex(0); setTimeout(() => inputRef.current?.focus(), 50); } }, [open]);

  useEffect(() => {
    if (!query) { setResults({ actions: [], entities: [] }); return; }
    const t = setTimeout(async () => {
      const res = await api.get('/api/v2/command-palette/search', { q: query, user_id: user?.user_id });
      setResults(res);
      setActiveIndex(0);
    }, 150);
    return () => clearTimeout(t);
  }, [query, user?.user_id]);

  const go = (route: string) => { navigate(route); onClose(); };

  // A single flat, ordered list (actions first, then entities) is what
  // ArrowUp/ArrowDown/Enter actually operate on — the two-section visual
  // layout stays, but keyboard navigation needs one linear index across
  // both, not two independently-scoped lists.
  const flatResults = useMemo(() => [
    ...(results.actions ?? []).map((a: any) => ({ ...a, kind: 'action' as const })),
    ...(results.entities ?? []).map((e: any, i: number) => ({ ...e, kind: 'entity' as const, _key: `entity-${i}` })),
  ], [results]);

  const handleKeyDown = (e: React.KeyboardEvent) => {
    if (e.key === 'Escape') { e.preventDefault(); onClose(); return; }
    if (!flatResults.length) return;
    if (e.key === 'ArrowDown') {
      e.preventDefault();
      setActiveIndex(i => (i + 1) % flatResults.length);
    } else if (e.key === 'ArrowUp') {
      e.preventDefault();
      setActiveIndex(i => (i - 1 + flatResults.length) % flatResults.length);
    } else if (e.key === 'Enter') {
      e.preventDefault();
      const item = flatResults[activeIndex];
      if (item?.route) go(item.route);
    }
  };

  // Keep the active item scrolled into view as arrow keys move past the
  // visible window.
  useEffect(() => {
    const el = listRef.current?.querySelector<HTMLElement>(`[data-index="${activeIndex}"]`);
    el?.scrollIntoView({ block: 'nearest' });
  }, [activeIndex]);

  if (!open) return null;

  return (
    <div onClick={onClose} onKeyDown={handleKeyDown} style={{position:'fixed',inset:0,background:'rgba(0,0,0,.7)',
      display:'flex',alignItems:'flex-start',justifyContent:'center',paddingTop:'12vh',zIndex:500}}>
      <div onClick={e=>e.stopPropagation()} style={{width:560,background:'var(--bg-card)',border:'1px solid var(--border-color)',
        borderRadius:12,overflow:'hidden'}}>
        <div style={{display:'flex',alignItems:'center',borderBottom:'1px solid var(--border-color)'}}>
          <input ref={inputRef} value={voice.listening ? (query + voice.interim) : query}
            onChange={e=>setQuery(e.target.value)} onKeyDown={handleKeyDown}
            placeholder={voice.listening ? 'Listening...' : 'Type a command or search... (↑↓ to navigate, Enter to select, Esc to close)'}
            role="combobox" aria-expanded={flatResults.length > 0} aria-controls="command-palette-results"
            aria-activedescendant={flatResults.length ? `cp-item-${activeIndex}` : undefined}
            style={{flex:1,background:'transparent',border:'none',
              color:'var(--text-primary)',fontSize:15,padding:'16px 20px',boxSizing:'border-box'}} />
          {voice.supported && (
            <button
              type="button"
              title={voice.listening ? 'Stop listening' : 'Search by voice'}
              aria-label={voice.listening ? 'Stop listening' : 'Search by voice'}
              onClick={() => voice.listening ? voice.stop() : voice.start()}
              style={{
                background: voice.listening ? 'rgba(255,56,88,.15)' : 'transparent',
                border: 'none', cursor: 'pointer', padding: '8px 16px', fontSize: 16,
                color: voice.listening ? 'var(--accent-red-text)' : 'var(--text-muted)',
              }}
            >
              {voice.listening ? '⏹' : '🎙'}
            </button>
          )}
        </div>
        {voice.error && (
          <div style={{padding:'4px 20px',fontSize:10,color:'var(--accent-red-text)'}}>{voice.error}</div>
        )}
        <div ref={listRef} id="command-palette-results" role="listbox" style={{maxHeight:400,overflowY:'auto'}}>
          {results.actions?.length > 0 && (
            <div style={{padding:'8px 0'}}>
              <div style={{fontSize:9,fontWeight:700,color:'var(--text-muted)',padding:'4px 20px',textTransform:'uppercase'}}>Actions</div>
              {results.actions.map((a: any, i: number) => (
                <div key={a.key} id={`cp-item-${i}`} data-index={i} role="option" aria-selected={activeIndex === i}
                  onClick={() => a.route && go(a.route)}
                  onMouseEnter={() => setActiveIndex(i)}
                  style={{padding:'8px 20px',cursor:'pointer',display:'flex',alignItems:'center',gap:10,fontSize:13,color:'var(--text-primary)',
                    background: activeIndex === i ? 'var(--bg-active)' : 'transparent'}}>
                  <span>{a.icon}</span> {a.label}
                </div>
              ))}
            </div>
          )}
          {results.entities?.length > 0 && (
            <div style={{padding:'8px 0',borderTop:'1px solid var(--border-color)'}}>
              <div style={{fontSize:9,fontWeight:700,color:'var(--text-muted)',padding:'4px 20px',textTransform:'uppercase'}}>Results</div>
              {results.entities.map((e: any, i: number) => {
                const flatIndex = (results.actions?.length ?? 0) + i;
                return (
                  <div key={i} id={`cp-item-${flatIndex}`} data-index={flatIndex} role="option" aria-selected={activeIndex === flatIndex}
                    onClick={() => e.route && go(e.route)}
                    onMouseEnter={() => setActiveIndex(flatIndex)}
                    style={{padding:'8px 20px',cursor:'pointer',fontSize:13,color:'var(--text-primary)',
                      background: activeIndex === flatIndex ? 'var(--bg-active)' : 'transparent'}}>
                    <span style={{fontSize:9,color:'var(--accent-blue-text)',textTransform:'uppercase',marginRight:8}}>{e.type}</span>
                    {e.label} {e.sub && <span style={{color:'var(--text-muted)'}}> — {e.sub}</span>}
                  </div>
                );
              })}
            </div>
          )}
          {!results.actions?.length && !results.entities?.length && query && (
            <div style={{padding:'24px 20px',color:'var(--text-muted)',fontSize:12,textAlign:'center'}}>No results</div>
          )}
        </div>
      </div>
    </div>
  );
}
