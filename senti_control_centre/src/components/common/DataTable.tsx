// frontend/apps/superadmin/src/components/common/DataTable.tsx

import { useState, useMemo, useRef } from 'react';
import { useVirtualizer } from '@tanstack/react-virtual';
import type { TableColumn, TableAction, PaginationState } from '../../types';

// Row list virtualization (large tables - e.g. unpaginated exports,
// full audit dumps) - only the rows scrolled into view actually mount,
// keeping the DOM small regardless of how many records `data` holds.
// Kept to a conservative default row height; real rows vary a little
// (badges/progress bars wrap sometimes) but overscan below absorbs
// that without visible pop-in.
const ROW_HEIGHT_PX = 37;
const MAX_BODY_HEIGHT_PX = 600;

interface DataTableProps<T> {
  data:         T[];
  columns:      TableColumn<T>[];
  actions?:     TableAction<T>[];
  loading?:     boolean;
  error?:       string | null;
  pagination?:  PaginationState;
  onPageChange?:(page: number) => void;
  onSearch?:    (q: string) => void;
  searchPlaceholder?: string;
  selectable?:  boolean;
  onBulkAction?:(rows: T[], action: string) => void;
  bulkActions?: { label: string; key: string; variant?: string }[];
  exportable?:  boolean;
  exportFilename?:string;
  emptyMessage?:string;
}

export function DataTable<T extends Record<string, any>>({
  data, columns, actions, loading, error,
  pagination, onPageChange, onSearch,
  searchPlaceholder = "Search...",
  selectable, onBulkAction, bulkActions,
  exportable, exportFilename = "export",
  emptyMessage = "No records found",
}: DataTableProps<T>) {
  const [search,   setSearch]   = useState('');
  const [sortKey,  setSortKey]  = useState<string | null>(null);
  const [sortDir,  setSortDir]  = useState<'asc' | 'desc'>('asc');
  const [selected, setSelected] = useState<Set<number>>(new Set());

  const filtered = useMemo(() => {
    if (!search || onSearch) return data;
    const q = search.toLowerCase();
    return data.filter(row =>
      Object.values(row).some(v =>
        String(v || '').toLowerCase().includes(q)
      )
    );
  }, [data, search, onSearch]);

  const sorted = useMemo(() => {
    if (!sortKey) return filtered;
    return [...filtered].sort((a, b) => {
      const av = a[sortKey]; const bv = b[sortKey];
      if (av == null) return 1; if (bv == null) return -1;
      const cmp = String(av).localeCompare(String(bv), undefined, { numeric: true });
      return sortDir === 'asc' ? cmp : -cmp;
    });
  }, [filtered, sortKey, sortDir]);

  const handleSort = (key: string) => {
    if (sortKey === key) setSortDir(d => d === 'asc' ? 'desc' : 'asc');
    else { setSortKey(key); setSortDir('asc'); }
  };

  const handleSearch = (q: string) => {
    setSearch(q);
    onSearch?.(q);
  };

  const exportCSV = () => {
    const headers = columns.filter(c => c.type !== 'actions').map(c => c.header);
    const rows = sorted.map(row =>
      columns.filter(c => c.type !== 'actions').map(c =>
        JSON.stringify(row[c.key as string] ?? '')
      )
    );
    const csv = [headers.join(','), ...rows.map(r => r.join(','))].join('\n');
    const a   = document.createElement('a');
    a.href    = URL.createObjectURL(new Blob([csv], { type: 'text/csv' }));
    a.download= `${exportFilename}-${new Date().toISOString().slice(0,10)}.csv`;
    a.click();
  };

  const tableBodyRef = useRef<HTMLDivElement>(null);
  const rowVirtualizer = useVirtualizer({
    count: sorted.length,
    getScrollElement: () => tableBodyRef.current,
    estimateSize: () => ROW_HEIGHT_PX,
    overscan: 10,
  });

  const allSelected = selected.size === sorted.length && sorted.length > 0;
  const toggleAll   = () => setSelected(allSelected ? new Set() : new Set(sorted.map((_, i) => i)));
  const toggleRow   = (i: number) => setSelected(prev => {
    const next = new Set(prev);
    next.has(i) ? next.delete(i) : next.add(i);
    return next;
  });

  const renderCell = (col: TableColumn<T>, row: T) => {
    const val = col.key ? row[col.key as string] : null;
    if (col.render) return col.render(val, row);

    switch (col.type) {
      case 'badge': {
        const map = col.badgeMap?.[val];
        if (map) return <Badge variant={map.variant}>{map.label}</Badge>;
        return <Badge variant={defaultBadgeVariant(val)}>{val}</Badge>;
      }
      case 'date':
        return val ? <span style={{fontSize:10,color:'var(--text-muted)',fontFamily:'monospace'}}>{new Date(val).toLocaleString()}</span> : '—';
      case 'number':
        return <span style={{fontFamily:'monospace'}}>{Number(val || 0).toLocaleString()}</span>;
      case 'currency':
        return <span style={{fontFamily:'monospace',color:'var(--accent-green-text)'}}>KES {Number(val || 0).toLocaleString()}</span>;
      case 'boolean':
        return <Badge variant={val ? 'green' : 'red'}>{val ? 'Yes' : 'No'}</Badge>;
      case 'progress':
        return (
          <div style={{display:'flex',alignItems:'center',gap:8}}>
            <div style={{flex:1,height:4,background:'var(--border-color)',borderRadius:2,overflow:'hidden'}}>
              <div style={{height:'100%',width:`${Math.min(Number(val||0),100)}%`,
                background: Number(val) > 85 ? '#FF3858' : Number(val) > 65 ? '#F5A000' : '#00C896',
                borderRadius:2}} />
            </div>
            <span style={{fontFamily:'monospace',fontSize:10,color:'var(--text-secondary)',width:36}}>{Number(val||0).toFixed(1)}%</span>
          </div>
        );
      case 'tags':
        return (
          <div style={{display:'flex',flexWrap:'wrap',gap:3}}>
            {(Array.isArray(val) ? val : []).map((t: string, i: number) =>
              <span key={i} style={{fontSize:8,fontWeight:700,padding:'1px 5px',borderRadius:3,
                background:'rgba(59,127,255,.1)',color:'var(--accent-blue-text)',border:'1px solid rgba(59,127,255,.2)'}}>
                {t}
              </span>
            )}
          </div>
        );
      default:
        return <span style={{color:'var(--text-secondary)',fontSize:11}}>{String(val ?? '—')}</span>;
    }
  };

  return (
    <div style={{background:'var(--bg-card)',border:'1px solid var(--border-color)',borderRadius:10,overflow:'hidden'}}>
      {/* Toolbar */}
      <div style={{display:'flex',alignItems:'center',gap:8,padding:'12px 14px',borderBottom:'1px solid var(--border-color)',flexWrap:'wrap'}}>
        <input
          style={{flex:1,minWidth:180,background:'var(--bg-primary)',border:'1px solid var(--border-color)',borderRadius:6,
            color:'var(--text-primary)',fontFamily:'Inter,sans-serif',fontSize:11,padding:'6px 10px',outline:'none'}}
          placeholder={searchPlaceholder}
          value={search}
          onChange={e => handleSearch(e.target.value)}
        />
        {selected.size > 0 && bulkActions && (
          <div style={{display:'flex',gap:4}}>
            <span style={{fontSize:10,color:'var(--text-muted)',alignSelf:'center'}}>{selected.size} selected</span>
            {bulkActions.map(a => (
              <button key={a.key}
                onClick={() => onBulkAction?.(sorted.filter((_,i)=>selected.has(i)), a.key)}
                style={{fontSize:9,fontWeight:700,padding:'4px 8px',borderRadius:5,cursor:'pointer',border:'none',
                  background: a.variant==='danger' ? 'rgba(255,56,88,.15)' : '#3B7FFF',
                  color: a.variant==='danger' ? 'var(--accent-red-text)' : 'var(--ink-on-accent)'}}>
                {a.label}
              </button>
            ))}
          </div>
        )}
        {exportable && (
          <button onClick={exportCSV}
            style={{fontSize:9,fontWeight:700,padding:'4px 10px',borderRadius:5,cursor:'pointer',
              background:'var(--bg-primary)',color:'var(--text-secondary)',border:'1px solid var(--border-color)',fontFamily:'inherit'}}>
            Export CSV
          </button>
        )}
        {pagination && (
          <span style={{fontSize:10,color:'var(--text-muted)',marginLeft:'auto'}}>
            {pagination.total.toLocaleString()} total
          </span>
        )}
      </div>

      {/* Table - scrollable body enables row virtualization below */}
      <div ref={tableBodyRef} style={{overflow:'auto', maxHeight: MAX_BODY_HEIGHT_PX}}>
        <table style={{width:'100%',borderCollapse:'collapse',fontSize:11}}>
          <thead>
            <tr>
              {selectable && (
                <th style={{padding:'8px 10px',width:32}}>
                  <input type="checkbox" checked={allSelected} onChange={toggleAll}
                    style={{accentColor:'#3B7FFF'}} />
                </th>
              )}
              {columns.map(col => (
                <th key={String(col.key)} onClick={() => col.sortable && handleSort(String(col.key))}
                  style={{padding:'8px 10px',textAlign:'left',fontSize:8,fontWeight:700,
                    textTransform:'uppercase',letterSpacing:'.08em',color:'var(--text-muted)',
                    background:'var(--bg-primary)',borderBottom:'1px solid var(--border-color)',
                    cursor:col.sortable?'pointer':'default',
                    width:col.width, userSelect:'none', whiteSpace:'nowrap'}}>
                  {col.header}
                  {col.sortable && sortKey === String(col.key) && (
                    <span style={{marginLeft:4}}>{sortDir==='asc'?'↑':'↓'}</span>
                  )}
                </th>
              ))}
              {actions && actions.length > 0 && (
                <th style={{padding:'8px 10px',fontSize:8,fontWeight:700,
                  textTransform:'uppercase',letterSpacing:'.08em',color:'var(--text-muted)',
                  background:'var(--bg-primary)',borderBottom:'1px solid var(--border-color)',textAlign:'right'}}>
                  Actions
                </th>
              )}
            </tr>
          </thead>
          <tbody>
            {loading ? (
              Array.from({length:5}).map((_,i)=>(
                <tr key={i}>
                  {selectable && <td><div style={{height:12,width:12,background:'var(--border-color)',borderRadius:3,animation:'pulse 1.5s infinite'}} /></td>}
                  {columns.map((_c,j)=>(
                    <td key={j} style={{padding:'10px'}}>
                      <div style={{height:12,background:'var(--border-color)',borderRadius:4,
                        width:`${50+Math.random()*40}%`,animation:'pulse 1.5s infinite'}} />
                    </td>
                  ))}
                  {actions && <td />}
                </tr>
              ))
            ) : error ? (
              <tr><td colSpan={columns.length + (selectable?1:0) + (actions?1:0)}
                style={{padding:'32px',textAlign:'center',color:'var(--accent-red-text)',fontSize:12}}>
                Error: {error}
              </td></tr>
            ) : sorted.length === 0 ? (
              <tr><td colSpan={columns.length + (selectable?1:0) + (actions?1:0)}
                style={{padding:'40px',textAlign:'center',color:'var(--text-muted)',fontSize:12}}>
                {emptyMessage}
              </td></tr>
            ) : (() => {
              // Virtualized rows: only the ones scrolled into view mount.
              // Two spacer <tr>s (top/bottom) stand in for the off-screen
              // rows so native scrollbar height/position stay correct -
              // the standard tanstack-virtual pattern for real <table>
              // elements (can't absolutely-position individual <tr>s the
              // way you can with a plain <div> list).
              const virtualRows = rowVirtualizer.getVirtualItems();
              const totalSize = rowVirtualizer.getTotalSize();
              const paddingTop = virtualRows.length > 0 ? virtualRows[0].start : 0;
              const paddingBottom = virtualRows.length > 0 ? totalSize - virtualRows[virtualRows.length - 1].end : 0;
              const colSpan = columns.length + (selectable?1:0) + (actions?1:0);

              return (
                <>
                  {paddingTop > 0 && (
                    <tr aria-hidden="true"><td colSpan={colSpan} style={{padding:0,height:paddingTop,border:'none'}} /></tr>
                  )}
                  {virtualRows.map(virtualRow => {
                    const i = virtualRow.index;
                    const row = sorted[i];
                    return (
                      <tr key={i}
                        data-index={i}
                        ref={rowVirtualizer.measureElement}
                        style={{borderBottom:'1px solid var(--border-color)',
                          background: selected.has(i) ? 'var(--bg-active)' : undefined}}
                        onMouseEnter={e=>(e.currentTarget.style.background='var(--bg-hover)')}
                        onMouseLeave={e=>(e.currentTarget.style.background=selected.has(i)?'var(--bg-active)':'')}>
                        {selectable && (
                          <td style={{padding:'9px 10px'}}>
                            <input type="checkbox" checked={selected.has(i)} onChange={()=>toggleRow(i)}
                              style={{accentColor:'#3B7FFF'}} />
                          </td>
                        )}
                        {columns.map(col => (
                          <td key={String(col.key)} style={{padding:'9px 10px',verticalAlign:'middle'}}>
                            {renderCell(col, row)}
                          </td>
                        ))}
                        {actions && actions.length > 0 && (
                          <td style={{padding:'9px 10px',textAlign:'right'}}>
                            <div style={{display:'flex',gap:4,justifyContent:'flex-end'}}>
                              {actions.filter(a => !a.hidden?.(row)).map((a, ai) => (
                                <button key={ai} onClick={() => a.onClick(row)}
                                  style={{fontSize:8,fontWeight:700,padding:'3px 7px',borderRadius:4,
                                    cursor:'pointer',border:'none',fontFamily:'inherit',
                                    background: a.variant==='danger' ? 'rgba(255,56,88,.12)' :
                                                a.variant==='primary' ? '#3B7FFF' : 'var(--bg-primary)',
                                    color: a.variant==='danger' ? 'var(--accent-red-text)' :
                                           a.variant==='primary' ? 'var(--ink-on-accent)' : 'var(--text-secondary)',
                                    borderWidth: a.variant==='ghost'||!a.variant ? 1 : 0,
                                    borderStyle:'solid',
                                    borderColor: a.variant==='danger' ? 'rgba(255,56,88,.3)' : 'var(--border-color)'}}>
                                  {a.label}
                                </button>
                              ))}
                            </div>
                          </td>
                        )}
                      </tr>
                    );
                  })}
                  {paddingBottom > 0 && (
                    <tr aria-hidden="true"><td colSpan={colSpan} style={{padding:0,height:paddingBottom,border:'none'}} /></tr>
                  )}
                </>
              );
            })()}
          </tbody>
        </table>
      </div>

      {/* Pagination */}
      {pagination && pagination.total > pagination.limit && (
        <div style={{display:'flex',alignItems:'center',justifyContent:'space-between',
          padding:'10px 14px',borderTop:'1px solid var(--border-color)'}}>
          <span style={{fontSize:10,color:'var(--text-muted)'}}>
            Page {pagination.page} of {Math.ceil(pagination.total / pagination.limit)}
          </span>
          <div style={{display:'flex',gap:4}}>
            {[...Array(Math.min(Math.ceil(pagination.total / pagination.limit), 7))].map((_, i) => (
              <button key={i} onClick={() => onPageChange?.(i + 1)}
                style={{width:26,height:26,borderRadius:5,cursor:'pointer',
                  border: pagination.page === i+1 ? 'none' : '1px solid var(--border-color)',
                  background: pagination.page === i+1 ? '#3B7FFF' : 'var(--bg-primary)',
                  color: pagination.page === i+1 ? 'var(--ink-on-accent)' : 'var(--text-secondary)',
                  fontSize:10,fontWeight:700}}>
                {i + 1}
              </button>
            ))}
          </div>
        </div>
      )}
    </div>
  );
}

// ── BADGE ─────────────────────────────────────────────────────
export function Badge({ children, variant }: { children: React.ReactNode; variant?: string }) {
  const styles: Record<string, {bg:string;color:string;border:string}> = {
    green:     {bg:'rgba(0,200,150,.12)',   color:'var(--accent-green-text)', border:'rgba(0,200,150,.2)'},
    red:       {bg:'rgba(255,56,88,.1)',    color:'var(--accent-red-text)', border:'rgba(255,56,88,.2)'},
    amber:     {bg:'rgba(245,160,0,.12)',   color:'var(--accent-amber-text)', border:'rgba(245,160,0,.25)'},
    // "blue" and "purple" used to render as literal accent/decorative
    // colors here, but neither is a status per DESIGN.md's Status-Only
    // Rule (amber=tag, green=live/success, red=danger — Signal Blue is
    // interactive-state only, never a categorical badge color). Kept as
    // keys so existing callers passing variant="blue"/"purple" don't
    // break; both now render the same neutral gray as an unrecognized
    // variant would.
    blue:      {bg:'rgba(74,97,120,.12)',   color:'var(--text-muted)', border:'rgba(74,97,120,.2)'},
    purple:    {bg:'rgba(74,97,120,.12)',   color:'var(--text-muted)', border:'rgba(74,97,120,.2)'},
    gray:      {bg:'rgba(74,97,120,.12)',   color:'var(--text-muted)', border:'rgba(74,97,120,.2)'},
    // Named variants
    active:    {bg:'rgba(0,200,150,.12)',   color:'var(--accent-green-text)', border:'rgba(0,200,150,.2)'},
    healthy:   {bg:'rgba(0,200,150,.12)',   color:'var(--accent-green-text)', border:'rgba(0,200,150,.2)'},
    running:   {bg:'rgba(0,200,150,.12)',   color:'var(--accent-green-text)', border:'rgba(0,200,150,.2)'},
    pending:   {bg:'rgba(245,160,0,.12)',   color:'var(--accent-amber-text)', border:'rgba(245,160,0,.25)'},
    suspended: {bg:'rgba(255,56,88,.1)',    color:'var(--accent-red-text)', border:'rgba(255,56,88,.2)'},
    down:      {bg:'rgba(255,56,88,.1)',    color:'var(--accent-red-text)', border:'rgba(255,56,88,.2)'},
    degraded:  {bg:'rgba(245,160,0,.12)',   color:'var(--accent-amber-text)', border:'rgba(245,160,0,.25)'},
    critical:  {bg:'rgba(255,56,88,.15)',   color:'var(--accent-red-text)', border:'rgba(255,56,88,.3)'},
    high:      {bg:'rgba(245,160,0,.12)',   color:'var(--accent-amber-text)', border:'rgba(245,160,0,.2)'},
    medium:    {bg:'rgba(74,97,120,.12)',   color:'var(--text-muted)', border:'rgba(74,97,120,.2)'},
    low:       {bg:'rgba(0,200,150,.08)',   color:'var(--accent-green-text)', border:'rgba(0,200,150,.15)'},
    personal:  {bg:'rgba(0,200,150,.08)',   color:'var(--accent-green-text)', border:'rgba(0,200,150,.15)'},
    business:  {bg:'rgba(74,97,120,.12)',   color:'var(--text-muted)', border:'rgba(74,97,120,.2)'},
    institutional:{bg:'rgba(74,97,120,.12)',color:'var(--text-muted)',border:'rgba(74,97,120,.2)'},
    trial:     {bg:'rgba(245,160,0,.12)',   color:'var(--accent-amber-text)', border:'rgba(245,160,0,.2)'},
    P0:        {bg:'rgba(255,56,88,.2)',    color:'var(--accent-red-text)', border:'rgba(255,56,88,.3)'},
    P1:        {bg:'rgba(255,56,88,.12)',   color:'var(--accent-red-text)', border:'rgba(255,56,88,.2)'},
    P2:        {bg:'rgba(245,160,0,.12)',   color:'var(--accent-amber-text)', border:'rgba(245,160,0,.2)'},
    P3:        {bg:'rgba(74,97,120,.12)',   color:'var(--text-muted)', border:'rgba(74,97,120,.2)'},
    resolved:  {bg:'rgba(0,200,150,.12)',   color:'var(--accent-green-text)', border:'rgba(0,200,150,.2)'},
    paid:      {bg:'rgba(0,200,150,.12)',   color:'var(--accent-green-text)', border:'rgba(0,200,150,.2)'},
    failed:    {bg:'rgba(255,56,88,.1)',    color:'var(--accent-red-text)', border:'rgba(255,56,88,.2)'},
    cancelled: {bg:'rgba(74,97,120,.12)',   color:'var(--text-muted)', border:'rgba(74,97,120,.2)'},
    compliant: {bg:'rgba(0,200,150,.12)',   color:'var(--accent-green-text)', border:'rgba(0,200,150,.2)'},
    review_needed:{bg:'rgba(245,160,0,.12)',color:'var(--accent-amber-text)', border:'rgba(245,160,0,.2)'},
    non_compliant:{bg:'rgba(255,56,88,.1)', color:'var(--accent-red-text)', border:'rgba(255,56,88,.2)'},
    ok:        {bg:'rgba(0,200,150,.12)',   color:'var(--accent-green-text)', border:'rgba(0,200,150,.2)'},
    error:     {bg:'rgba(255,56,88,.1)',    color:'var(--accent-red-text)', border:'rgba(255,56,88,.2)'},
    warn:      {bg:'rgba(245,160,0,.12)',   color:'var(--accent-amber-text)', border:'rgba(245,160,0,.2)'},
  };
  const s = styles[variant || String(children)?.toLowerCase()] || styles.gray;
  return (
    <span style={{display:'inline-flex',alignItems:'center',gap:3,fontSize:8,fontWeight:700,
      padding:'2px 7px',borderRadius:10,textTransform:'uppercase',letterSpacing:'.06em',
      background:s.bg, color:s.color, border:`1px solid ${s.border}`, whiteSpace:'nowrap'}}>
      {children}
    </span>
  );
}

function defaultBadgeVariant(val: string): string {
  const map: Record<string, string> = {
    active:'active', healthy:'healthy', running:'running', ok:'ok',
    pending:'pending', suspended:'suspended', down:'down', degraded:'degraded',
    failed:'failed', error:'error', cancelled:'cancelled', paid:'paid',
    resolved:'resolved', critical:'critical', high:'high', medium:'medium', low:'low',
  };
  return map[String(val)?.toLowerCase()] || 'gray';
}
