// frontend/apps/superadmin/src/pages/platform/Tenants.tsx

import { useState } from 'react';
import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query';
import { useNavigate } from 'react-router-dom';
import { adminApi } from '../../lib/api';
import { DataTable, Badge } from '../../components/common/DataTable';
import { MetricCard } from '../../components/common/MetricCard';
import { PageHeader, Btn, Modal, FormField, Input, Select } from '../../components/common/PageHeader';
import { ConfirmDialog } from '../../components/common/ConfirmDialog';
import { useNotificationStore } from '../../stores/notificationStore';

export default function Tenants() {
  const qc      = useQueryClient();
  const navigate = useNavigate();
  const addNotif = useNotificationStore(s => s.add);
  const [page,   setPage]   = useState(1);
  const [search, setSearch] = useState('');
  const [tier,   setTier]   = useState('');
  const [status, setStatus] = useState('');
  const [create, setCreate] = useState(false);
  const [confirm,setConfirm]= useState<{type:string;tenant:any}|null>(null);
  const [form,   setForm]   = useState({ name:'', tier:'business', country:'KE', industry:'', domain:'' });

  const { data, isLoading } = useQuery({
    queryKey: ['tenants', page, search, tier, status],
    queryFn:  () => adminApi.tenants({ page, limit:20, q:search, tier:tier||undefined, status:status||undefined }),
    placeholderData: (prev) => prev,
  });

  const createMut = useMutation({
    mutationFn: adminApi.createTenant,
    onSuccess: () => {
      addNotif({ type:'success', title:'Tenant created', message: form.name });
      qc.invalidateQueries({ queryKey:['tenants'] });
      setCreate(false);
      setForm({ name:'', tier:'business', country:'KE', industry:'', domain:'' });
    },
    onError: (e: any) => addNotif({ type:'error', title:'Failed', message: e.message }),
  });

  const suspendMut = useMutation({
    mutationFn: ({ id, reason }: any) => adminApi.suspendTenant(id, reason),
    onSuccess: () => { addNotif({ type:'success', title:'Tenant suspended', message:'' }); qc.invalidateQueries({ queryKey:['tenants'] }); setConfirm(null); },
    onError: (e: any) => addNotif({ type:'error', title:'Failed', message: e.message }),
  });

  const reactivateMut = useMutation({
    mutationFn: (id: string) => adminApi.reactivateTenant(id),
    onSuccess: () => { addNotif({ type:'success', title:'Tenant reactivated', message:'' }); qc.invalidateQueries({ queryKey:['tenants'] }); setConfirm(null); },
    onError: (e: any) => addNotif({ type:'error', title:'Failed', message: e.message }),
  });

  const tenants = data?.tenants || [];
  const stats   = data?.stats   || {};

  return (
    <>
      <PageHeader
        title="Tenants"
        subtitle={`${data?.total ?? 0} total tenants`}
        actions={<Btn onClick={() => setCreate(true)}>New Tenant</Btn>}
      />

      <div className="grid-4" style={{marginBottom:18}}>
        <MetricCard label="Total"       value={stats.total       ?? data?.total ?? 0} />
        <MetricCard label="Active"      value={stats.active      ?? '—'} color="green" />
        <MetricCard label="Institutional"value={stats.institutional?? '—'} color="blue" />
        <MetricCard label="MRR"         value={stats.total_mrr ? `KES ${Number(stats.total_mrr).toLocaleString()}` : '—'} color="green" />
      </div>

      {/* Filters */}
      <div style={{display:'flex',gap:8,marginBottom:12,flexWrap:'wrap'}}>
        {[
          {label:'All Tiers',    value:'',             key:'tier'},
          {label:'Institutional',value:'institutional', key:'tier'},
          {label:'Business',    value:'business',      key:'tier'},
          {label:'Personal',    value:'personal',      key:'tier'},
        ].map(f => (
          <button key={f.label} onClick={() => setTier(f.value)}
            style={{fontSize:10,fontWeight:700,padding:'4px 10px',borderRadius:6,cursor:'pointer',
              border: tier===f.value ? 'none' : '1px solid var(--border-color)',
              background: tier===f.value ? '#3B7FFF' : 'var(--bg-card)',
              color: tier===f.value ? 'white' : 'var(--text-muted)', fontFamily:'inherit'}}>
            {f.label}
          </button>
        ))}
        <div style={{marginLeft:'auto',display:'flex',gap:6}}>
          {['','active','suspended','trial'].map(s => (
            <button key={s} onClick={() => setStatus(s)}
              style={{fontSize:10,fontWeight:700,padding:'4px 10px',borderRadius:6,cursor:'pointer',
                border: status===s ? 'none' : '1px solid var(--border-color)',
                background: status===s ? 'var(--bg-primary)' : 'var(--bg-card)',
                color: status===s ? 'var(--text-primary)' : 'var(--text-muted)', fontFamily:'inherit'}}>
              {s || 'All Status'}
            </button>
          ))}
        </div>
      </div>

      <DataTable
        data={tenants}
        loading={isLoading}
        searchPlaceholder="Search tenants..."
        onSearch={setSearch}
        exportable
        exportFilename="tenants"
        selectable
        bulkActions={[{label:'Suspend Selected', key:'suspend', variant:'danger'}]}
        onBulkAction={(rows) => rows.forEach(r => setConfirm({ type:'suspend', tenant:r }))}
        pagination={{ page, limit:20, total: data?.total||0 }}
        onPageChange={setPage}
        columns={[
          {key:'name',        header:'Tenant',    type:'text', sortable:true,
            render:(v:any,r:any)=>(
              <span style={{color:'var(--accent-blue-text)',cursor:'pointer',fontWeight:600,fontSize:12}}
                onClick={()=>navigate(`/platform/tenants/${r.tenant_id}`)}>
                {v}
              </span>
            )},
          {key:'tier',    header:'Tier',    type:'badge'},
          {key:'status',  header:'Status',  type:'badge'},
          {key:'mrr_kes', header:'MRR',     type:'currency', sortable:true},
          {key:'user_count',header:'Users', type:'number',   sortable:true},
          {key:'api_calls_today',header:'API Today',type:'number'},
          {key:'country', header:'Country', type:'text'},
          {key:'created_at',header:'Created',type:'date', sortable:true},
        ]}
        actions={[
          {label:'View',    variant:'ghost',   onClick:(r)=>navigate(`/platform/tenants/${r.tenant_id}`)},
          {label:'Suspend', variant:'danger',  onClick:(r)=>setConfirm({type:'suspend',tenant:r}), hidden:(r)=>r.status!=='active'},
          {label:'Reactivate',variant:'primary',onClick:(r)=>reactivateMut.mutate(r.tenant_id), hidden:(r)=>r.status==='active'},
        ]}
      />

      {/* Create Modal */}
      <Modal open={create} onClose={() => setCreate(false)} title="Create New Tenant">
        <div className="grid-2">
          <FormField label="Tenant Name">
            <Input value={form.name} onChange={(e:any)=>setForm(p=>({...p,name:e.target.value}))} placeholder="Company Ltd." />
          </FormField>
          <FormField label="Tier">
            <Select value={form.tier} onChange={(e:any)=>setForm(p=>({...p,tier:e.target.value}))}>
              <option value="personal">Personal</option>
              <option value="business">Business</option>
              <option value="institutional">Institutional</option>
            </Select>
          </FormField>
        </div>
        <div className="grid-2">
          <FormField label="Country">
            <Input value={form.country} onChange={(e:any)=>setForm(p=>({...p,country:e.target.value}))} placeholder="KE" />
          </FormField>
          <FormField label="Industry (optional)">
            <Input value={form.industry} onChange={(e:any)=>setForm(p=>({...p,industry:e.target.value}))} placeholder="Finance, Retail..." />
          </FormField>
        </div>
        <FormField label="Custom Domain (optional)">
          <Input value={form.domain} onChange={(e:any)=>setForm(p=>({...p,domain:e.target.value}))} placeholder="client.senti.ai" />
        </FormField>
        <div style={{display:'flex',gap:8,justifyContent:'flex-end',marginTop:16,paddingTop:14,borderTop:'1px solid var(--border-color)'}}>
          <Btn variant="ghost" onClick={()=>setCreate(false)}>Cancel</Btn>
          <Btn onClick={()=>createMut.mutate(form)} disabled={!form.name}>
            {createMut.isPending ? 'Creating...' : 'Create Tenant'}
          </Btn>
        </div>
      </Modal>

      <ConfirmDialog
        open={!!confirm && confirm.type==='suspend'}
        title="Suspend Tenant"
        message={`This will immediately suspend ${confirm?.tenant?.name}. All users will lose access. M-Pesa callbacks will continue to be received but will be queued.`}
        variant="danger"
        confirmLabel="Suspend Tenant"
        onConfirm={() => suspendMut.mutate({ id:confirm?.tenant?.tenant_id, reason:'Suspended by superadmin' })}
        onCancel={() => setConfirm(null)}
      />
    </>
  );
}
