// frontend/apps/superadmin/src/pages/compliance/ComplianceDashboard.tsx

import { useQuery } from '@tanstack/react-query';
import { useNavigate } from 'react-router-dom';
import { adminApi } from '../../lib/api';
import { MetricCard } from '../../components/common/MetricCard';
import { Badge } from '../../components/common/DataTable';
import { PageHeader } from '../../components/common/PageHeader';

export default function ComplianceDashboard() {
  const navigate = useNavigate();
  const { data, isLoading } = useQuery({
    queryKey: ['compliance-dashboard'],
    queryFn:  adminApi.complianceDashboard,
    refetchInterval: 60_000,
  });

  const d = data || {};

  const regulators = [
    {name:'CBK',          label:'Central Bank of Kenya',      status:d.cbk_status,  path:'/compliance/exports'},
    {name:'DPA 2019',     label:'Data Protection Act 2019',   status:d.dpa_status,  path:'/compliance/consent'},
    {name:'SASRA',        label:'SACCO Societies Reg Authority',status:d.sasra_status||'compliant', path:'/compliance/exports'},
    {name:'KRA',          label:'Kenya Revenue Authority',     status:d.kra_status||'compliant', path:'/compliance/exports'},
  ];

  return (
    <>
      <PageHeader title="Compliance Command Center" subtitle="Regulatory status across all frameworks" />
      <div className="grid-4" style={{marginBottom:18}}>
        <MetricCard label="AML Hits Pending"  value={d.aml_hits_pending ?? '—'} color={d.aml_hits_pending>0?'red':'green'} onClick={()=>navigate('/security/watchlist')} />
        <MetricCard label="Consent Rate"      value={d.consent_rate_pct != null ? `${d.consent_rate_pct.toFixed(1)}%` : '—'} color={d.consent_rate_pct<90?'amber':'green'} onClick={()=>navigate('/compliance/consent')} />
        <MetricCard label="Active Legal Holds"value={d.legal_holds_active ?? '—'} color={d.legal_holds_active>0?'amber':'green'} onClick={()=>navigate('/compliance/legal-holds')} />
        <MetricCard label="Evidence Items"    value={d.evidence_items ?? '—'} onClick={()=>navigate('/compliance/evidence')} />
      </div>

      {/* Regulatory Framework Status */}
      <div className="card" style={{marginBottom:14}}>
        <div style={{fontSize:12,fontWeight:700,color:'var(--text-primary)',marginBottom:14}}>Regulatory Framework Status</div>
        <div style={{display:'grid',gridTemplateColumns:'repeat(auto-fill,minmax(220px,1fr))',gap:10}}>
          {regulators.map(reg => (
            <div key={reg.name}
              onClick={() => navigate(reg.path)}
              style={{background:'var(--bg-primary)',border:`1px solid ${
                reg.status==='compliant'?'rgba(0,200,150,.2)':
                reg.status==='review_needed'?'rgba(245,160,0,.2)':'rgba(255,56,88,.2)'}`,
                borderRadius:8,padding:'14px',cursor:'pointer'}}>
              <div style={{display:'flex',justifyContent:'space-between',alignItems:'flex-start',marginBottom:8}}>
                <div style={{fontFamily:'monospace',fontSize:14,fontWeight:700,color:'var(--text-primary)'}}>{reg.name}</div>
                <Badge variant={reg.status || 'compliant'}>{reg.status || 'compliant'}</Badge>
              </div>
              <div style={{fontSize:10,color:'var(--text-muted)'}}>{reg.label}</div>
            </div>
          ))}
        </div>
      </div>

      {/* Upcoming Compliance Actions */}
      <div className="card">
        <div style={{fontSize:12,fontWeight:700,color:'var(--text-primary)',marginBottom:12}}>Upcoming Actions</div>
        {[
          {action:'ODPC Annual Report',    due:'30 days', priority:'high'},
          {action:'CBK Quarterly Return',  due:'14 days', priority:'high'},
          {action:'Data Retention Review', due:d.retention_due ? `${d.retention_due} items` : '45 days', priority:d.retention_due>0?'critical':'medium'},
          {action:'AML Annual Review',     due:'60 days', priority:'medium'},
        ].map((a,i) => (
          <div key={i} style={{display:'flex',justifyContent:'space-between',padding:'9px 0',
            borderBottom:'1px solid rgba(10,24,40,.5)',alignItems:'center'}}>
            <span style={{fontSize:12,color:'var(--text-secondary)'}}>{a.action}</span>
            <div style={{display:'flex',gap:8,alignItems:'center'}}>
              <span style={{fontSize:10,color:'var(--text-muted)'}}>{a.due}</span>
              <Badge variant={a.priority}>{a.priority}</Badge>
            </div>
          </div>
        ))}
      </div>
    </>
  );
}
