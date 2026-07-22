// frontend/apps/superadmin/src/pages/operations/Incidents.tsx

import { useState } from 'react';
import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query';
import { adminApi } from '../../lib/api';
import { DataTable, Badge } from '../../components/common/DataTable';
import { MetricCard } from '../../components/common/MetricCard';
import { PageHeader, Btn, Modal, FormField, Input, Select } from '../../components/common/PageHeader';
import { QueryState } from '../../components/common/QueryState';
import { useNotificationStore } from '../../stores/notificationStore';
import { useAuthStore } from '../../stores/authStore';
import type { IncidentSeverity } from '../../types';

const STATUS_TRANSITIONS: Record<string, string[]> = {
  open:          ['acknowledged', 'investigating'],
  acknowledged:  ['investigating', 'mitigated'],
  investigating: ['mitigated', 'resolved'],
  mitigated:     ['resolved'],
  resolved:      [],
};

// Mobile treatment (<=768px) - this is one of the handful of pages
// someone actually opens from a phone during an on-call page, so the
// 4-up metric grid and filter-tab row need to stay usable at narrow
// widths instead of squeezing/overflowing. Scoped to this page only via
// the incidents-* classes below (does not touch the shared .grid-4
// rule other pages rely on).
const MOBILE_STYLE = `
  @media (max-width:768px){
    .incidents-metrics{grid-template-columns:repeat(2,1fr)!important}
    .incidents-filters{flex-wrap:wrap}
  }
`;

export default function Incidents() {
  const qc       = useQueryClient();
  const addNotif = useNotificationStore(s => s.add);
  const user     = useAuthStore(s => s.user);
  const [filter, setFilter]  = useState('open,acknowledged,investigating');
  const [create, setCreate]  = useState(false);
  const [selected,setSelected] = useState<any>(null);
  const [form,   setForm]    = useState({ title:'', description:'', severity:'P2' as IncidentSeverity, affected_services:'' });
  const [note,   setNote]    = useState('');

  const { data, isLoading, error } = useQuery({
    queryKey: ['incidents', filter],
    queryFn:  () => adminApi.incidents({ status: filter, limit:50 }),
    refetchInterval: 30_000,
  });

  const createMut = useMutation({
    mutationFn: adminApi.createIncident,
    onSuccess: () => {
      addNotif({ type:'error', title:'Incident created', message: form.title });
      qc.invalidateQueries({ queryKey:['incidents'] });
      setCreate(false);
      setForm({ title:'', description:'', severity:'P2', affected_services:'' });
    },
    onError: (e:any) => addNotif({ type:'error', title:'Failed', message: e.message }),
  });

  const updateMut = useMutation({
    mutationFn: ({ id, body }:any) => adminApi.updateIncident(id, body),
    onSuccess: () => {
      addNotif({ type:'success', title:'Incident updated', message:'' });
      qc.invalidateQueries({ queryKey:['incidents'] });
      setSelected(null);
      setNote('');
    },
    onError: (e:any) => addNotif({ type:'error', title:'Failed', message: e.message }),
  });

  const incidents = data?.incidents || [];
  const open      = incidents.filter((i:any) => i.status === 'open').length;
  const acked     = incidents.filter((i:any) => i.status === 'acknowledged').length;
  const p0p1      = incidents.filter((i:any) => ['P0','P1'].includes(i.severity)).length;

  return (
    <>
      <style>{MOBILE_STYLE}</style>
      <PageHeader
        title="Incident Management"
        subtitle="Platform incident lifecycle and response coordination"
        actions={<Btn variant="danger" onClick={() => setCreate(true)}>Declare Incident</Btn>}
      />
      <div className="grid-4 incidents-metrics" style={{marginBottom:18}}>
        <MetricCard label="Open"         value={open}  color={open>0?'red':'green'} />
        <MetricCard label="Acknowledged" value={acked} color={acked>0?'amber':'green'} />
        <MetricCard label="P0/P1"        value={p0p1}  color={p0p1>0?'red':'green'} />
        <MetricCard label="Total Active" value={incidents.filter((i:any)=>i.status!=='resolved').length} />
      </div>

      {/* Filter tabs */}
      <div className="incidents-filters" style={{display:'flex',gap:6,marginBottom:12}}>
        {[
          {label:'Active',   value:'open,acknowledged,investigating'},
          {label:'Mitigated',value:'mitigated'},
          {label:'Resolved', value:'resolved'},
          {label:'All',      value:''},
        ].map(f=>(
          <button key={f.label} onClick={()=>setFilter(f.value)}
            style={{fontSize:10,fontWeight:700,padding:'4px 10px',borderRadius:6,cursor:'pointer',
              border:filter===f.value?'none':'1px solid var(--border-color)',
              background:filter===f.value?'#3B7FFF':'var(--bg-card)',
              color:filter===f.value?'white':'var(--text-muted)',fontFamily:'inherit'}}>
            {f.label}
          </button>
        ))}
      </div>

      {/* DataTable owns its own loading skeleton / empty-row rendering -
          QueryState here only surfaces a real fetch error, which this
          page previously dropped silently (a failed request rendered as
          an empty incidents table with no indication anything was
          wrong). */}
      <QueryState error={error}>
        <DataTable
          data={incidents}
          loading={isLoading}
          columns={[
            {key:'severity',    header:'Sev',     type:'badge'},
            {key:'status',      header:'Status',  type:'badge'},
            {key:'title',       header:'Title',   type:'text', sortable:true},
            {key:'affected_services',header:'Services',
              render:(v:any)=>(
                <div style={{display:'flex',flexWrap:'wrap',gap:2}}>
                  {(Array.isArray(v)?v:[]).slice(0,3).map((s:string,i:number)=>(
                    <span key={i} style={{fontSize:8,padding:'1px 5px',borderRadius:3,
                      background:'rgba(59,127,255,.1)',color:'var(--accent-blue-text)',border:'1px solid rgba(59,127,255,.2)'}}>{s}</span>
                  ))}
                </div>
              )},
            {key:'created_by',  header:'Reporter', type:'text'},
            {key:'created_at',  header:'Created',  type:'date', sortable:true},
            {key:'resolved_at', header:'Resolved', type:'date'},
          ]}
          actions={[
            {label:'Manage', variant:'primary', onClick:(r)=>setSelected(r), hidden:(r)=>r.status==='resolved'},
          ]}
        />
      </QueryState>

      {/* Create Incident */}
      <Modal open={create} onClose={() => setCreate(false)} title="Declare Incident">
        <div style={{background:'rgba(255,56,88,.08)',border:'1px solid rgba(255,56,88,.2)',
          borderRadius:6,padding:'10px 12px',fontSize:11,color:'var(--accent-red-text)',marginBottom:14}}>
          Declaring an incident triggers notifications to the on-call rotation and escalation chain.
        </div>
        <div className="grid-2">
          <FormField label="Severity">
            <Select value={form.severity} onChange={(e:any)=>setForm(p=>({...p,severity:e.target.value}))}>
              <option value="P0">P0 — Critical (total outage)</option>
              <option value="P1">P1 — High (major degradation)</option>
              <option value="P2">P2 — Medium (partial impact)</option>
              <option value="P3">P3 — Low (minimal impact)</option>
            </Select>
          </FormField>
          <FormField label="Affected Services">
            <Input value={form.affected_services}
              onChange={(e:any)=>setForm(p=>({...p,affected_services:e.target.value}))}
              placeholder="control-plane, fee-engine..." />
          </FormField>
        </div>
        <FormField label="Title">
          <Input value={form.title} onChange={(e:any)=>setForm(p=>({...p,title:e.target.value}))} placeholder="Brief description of the incident" />
        </FormField>
        <FormField label="Description">
          <textarea value={form.description} onChange={(e:any)=>setForm(p=>({...p,description:e.target.value}))}
            placeholder="What is happening? What is the customer impact? What have you tried?"
            style={{width:'100%',height:80,background:'var(--bg-primary)',border:'1px solid var(--border-color)',borderRadius:7,
              color:'var(--text-primary)',fontFamily:'inherit',fontSize:12,padding:'8px 11px',outline:'none',resize:'vertical'}} />
        </FormField>
        <div style={{display:'flex',gap:8,justifyContent:'flex-end',marginTop:16,paddingTop:14,borderTop:'1px solid var(--border-color)'}}>
          <Btn variant="ghost" onClick={()=>setCreate(false)}>Cancel</Btn>
          <Btn variant="danger" onClick={()=>createMut.mutate({
            ...form,
            affected_services: form.affected_services.split(',').map(s=>s.trim()).filter(Boolean),
          })} disabled={!form.title}>
            {createMut.isPending ? 'Creating...' : 'Declare Incident'}
          </Btn>
        </div>
      </Modal>

      {/* Manage Incident */}
      {selected && (
        <Modal open={!!selected} onClose={()=>setSelected(null)} title={`Incident — ${selected.title}`} width={600}>
          <div style={{display:'flex',gap:8,marginBottom:16}}>
            <Badge variant={selected.severity}>{selected.severity}</Badge>
            <Badge variant={selected.status}>{selected.status}</Badge>
          </div>
          <div style={{fontSize:12,color:'var(--text-secondary)',marginBottom:16,lineHeight:1.6}}>{selected.description}</div>

          {/* Incident timeline */}
          {selected.timeline?.length > 0 && (
            <div style={{marginBottom:16}}>
              <div style={{fontSize:11,fontWeight:700,color:'var(--text-primary)',marginBottom:8}}>Timeline</div>
              {selected.timeline.map((t:any,i:number) => (
                <div key={i} style={{display:'flex',gap:10,padding:'6px 0',
                  borderBottom:'1px solid rgba(10,24,40,.5)'}}>
                  <span style={{fontFamily:'monospace',fontSize:9,color:'var(--text-muted)',width:80,flexShrink:0}}>
                    {new Date(t.ts).toLocaleTimeString()}
                  </span>
                  <span style={{fontSize:10,color:'var(--text-secondary)',flex:1}}>{t.action}: {t.note}</span>
                </div>
              ))}
            </div>
          )}

          {/* Advance status */}
          {STATUS_TRANSITIONS[selected.status]?.length > 0 && (
            <div>
              <div style={{fontSize:11,fontWeight:700,color:'var(--text-primary)',marginBottom:10}}>Advance Status</div>
              <FormField label="Update Note">
                <textarea value={note} onChange={e=>setNote(e.target.value)}
                  placeholder="What action did you take?"
                  style={{width:'100%',height:60,background:'var(--bg-primary)',border:'1px solid var(--border-color)',borderRadius:7,
                    color:'var(--text-primary)',fontFamily:'inherit',fontSize:12,padding:'8px 11px',outline:'none',resize:'vertical'}} />
              </FormField>
              <div style={{display:'flex',gap:6,flexWrap:'wrap'}}>
                {STATUS_TRANSITIONS[selected.status].map((newStatus:string) => (
                  <Btn key={newStatus}
                    variant={newStatus==='resolved'?'success':'primary'}
                    onClick={() => updateMut.mutate({
                      id: selected.incident_id,
                      body: { status: newStatus, note, actor: user?.display_name ?? user?.user_id ?? 'unknown' },
                    })}>
                    {updateMut.isPending ? '...' : `Mark ${newStatus}`}
                  </Btn>
                ))}
              </div>
            </div>
          )}
        </Modal>
      )}
    </>
  );
}
