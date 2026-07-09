// frontend/apps/superadmin/src/pages/compliance/LegalHolds.tsx

import { useState } from 'react';
import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query';
import { adminApi } from '../../lib/api';
import { DataTable } from '../../components/common/DataTable';
import { PageHeader, Btn, Modal, FormField, Input, Select } from '../../components/common/PageHeader';
import { useNotificationStore } from '../../stores/notificationStore';

export default function LegalHolds() {
  const qc      = useQueryClient();
  const addNotif= useNotificationStore(s => s.add);
  const [create, setCreate] = useState(false);
  const [form,   setForm]   = useState({ tenant_id:'', name:'', description:'', legal_reference:'' });

  const { data, isLoading } = useQuery({
    queryKey: ['legal-holds'],
    queryFn:  adminApi.legalHolds,
  });

  const { data: tenants } = useQuery({ queryKey:['tenants-list'], queryFn: () => adminApi.tenants({ limit:100 }) });

  const createMut = useMutation({
    mutationFn: adminApi.createLegalHold,
    onSuccess: () => {
      addNotif({ type:'success', title:'Legal hold placed', message: form.name });
      qc.invalidateQueries({ queryKey:['legal-holds'] });
      setCreate(false);
      setForm({ tenant_id:'', name:'', description:'', legal_reference:'' });
    },
    onError: (e:any) => addNotif({ type:'error', title:'Failed', message: e.message }),
  });

  return (
    <>
      <PageHeader
        title="Legal Holds"
        subtitle="Active preservation orders preventing data deletion"
        actions={<Btn onClick={() => setCreate(true)}>New Legal Hold</Btn>}
      />
      <DataTable
        data={data?.holds || []}
        loading={isLoading}
        exportable
        exportFilename="legal-holds"
        columns={[
          {key:'name',            header:'Hold Name',    type:'text'},
          {key:'tenant_id',       header:'Tenant',       type:'text'},
          {key:'status',          header:'Status',       type:'badge',
            badgeMap:{active:{label:'Active',variant:'amber'},released:{label:'Released',variant:'green'}}},
          {key:'legal_reference', header:'Reference',    type:'text'},
          {key:'placed_by',       header:'Placed By',    type:'text'},
          {key:'placed_at',       header:'Placed At',    type:'date', sortable:true},
          {key:'released_at',     header:'Released At',  type:'date'},
          {key:'description',     header:'Description',  type:'text'},
        ]}
        emptyMessage="No legal holds active"
      />

      <Modal open={create} onClose={() => setCreate(false)} title="Place Legal Hold">
        <div style={{background:'rgba(245,160,0,.08)',border:'1px solid rgba(245,160,0,.2)',
          borderRadius:6,padding:'10px 12px',fontSize:11,color:'var(--accent-amber-text)',marginBottom:14}}>
          A legal hold prevents all data deletion and anonymization for the specified tenant. Consult legal before proceeding.
        </div>
        <FormField label="Tenant">
          <Select value={form.tenant_id} onChange={(e:any)=>setForm(p=>({...p,tenant_id:e.target.value}))}>
            <option value="">Select tenant...</option>
            {(tenants?.tenants||[]).map((t:any) => (
              <option key={t.tenant_id} value={t.tenant_id}>{t.name}</option>
            ))}
          </Select>
        </FormField>
        <FormField label="Hold Name">
          <Input value={form.name} onChange={(e:any)=>setForm(p=>({...p,name:e.target.value}))} placeholder="Legal Hold — Case #12345" />
        </FormField>
        <FormField label="Legal Reference (optional)">
          <Input value={form.legal_reference} onChange={(e:any)=>setForm(p=>({...p,legal_reference:e.target.value}))} placeholder="Case number, court order reference..." />
        </FormField>
        <FormField label="Description">
          <textarea value={form.description} onChange={(e:any)=>setForm(p=>({...p,description:e.target.value}))}
            placeholder="Reason for hold, scope of preservation..."
            style={{width:'100%',height:80,background:'var(--bg-primary)',border:'1px solid var(--border-color)',borderRadius:7,
              color:'var(--text-primary)',fontFamily:'inherit',fontSize:12,padding:'8px 11px',outline:'none',resize:'vertical'}} />
        </FormField>
        <div style={{display:'flex',gap:8,justifyContent:'flex-end',marginTop:16,paddingTop:14,borderTop:'1px solid var(--border-color)'}}>
          <Btn variant="ghost" onClick={()=>setCreate(false)}>Cancel</Btn>
          <Btn onClick={()=>createMut.mutate(form)} disabled={!form.tenant_id||!form.name}>
            {createMut.isPending ? 'Placing...' : 'Place Hold'}
          </Btn>
        </div>
      </Modal>
    </>
  );
}
