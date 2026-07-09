// frontend/apps/superadmin/src/pages/operations/ScheduledJobs.tsx

import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query';
import { adminApi } from '../../lib/api';
import { Badge } from '../../components/common/DataTable';
import { MetricCard } from '../../components/common/MetricCard';
import { PageHeader } from '../../components/common/PageHeader';
import { useNotificationStore } from '../../stores/notificationStore';

export default function ScheduledJobs() {
  const qc       = useQueryClient();
  const addNotif = useNotificationStore(s => s.add);

  const { data, isLoading } = useQuery({
    queryKey: ['scheduled-jobs'],
    queryFn:  adminApi.scheduledJobs,
    refetchInterval: 30_000,
  });

  const toggleMut = useMutation({
    mutationFn: ({ id, enabled }:any) => adminApi.toggleJob(id, enabled),
    onSuccess: () => { qc.invalidateQueries({ queryKey:['scheduled-jobs'] }); },
    onError: (e:any) => addNotif({ type:'error', title:'Failed', message: e.message }),
  });

  const triggerMut = useMutation({
    mutationFn: (id: string) => adminApi.triggerJob(id),
    onSuccess: (_,id) => { addNotif({ type:'success', title:'Job triggered', message: id }); qc.invalidateQueries({ queryKey:['scheduled-jobs'] }); },
    onError: (e:any) => addNotif({ type:'error', title:'Failed', message: e.message }),
  });

  const jobs   = data?.jobs || [];
  const active = jobs.filter((j:any)=>j.status==='active').length;
  const errors = jobs.filter((j:any)=>j.last_run_status==='error').length;
  const running= jobs.filter((j:any)=>j.status==='running').length;

  return (
    <>
      <PageHeader title="Scheduled Jobs" subtitle="Cron job management — enable, disable, trigger manually" />
      <div className="grid-4" style={{marginBottom:18}}>
        <MetricCard label="Active"   value={active}  color="green" />
        <MetricCard label="Running"  value={running} color="blue" />
        <MetricCard label="Errors"   value={errors}  color={errors>0?'red':'green'} />
        <MetricCard label="Disabled" value={jobs.filter((j:any)=>j.status==='disabled').length} />
      </div>

      <div className="card">
        {isLoading ? (
          <div style={{color:'var(--text-muted)',textAlign:'center',padding:'32px'}}>Loading jobs...</div>
        ) : (
          <table style={{width:'100%',borderCollapse:'collapse',fontSize:11}}>
            <thead>
              <tr>{['Job Name','Schedule','Last Run','Duration','Next Run','Status','Enabled','Actions'].map(h=>(
                <th key={h} style={{padding:'8px 10px',textAlign:'left',fontSize:8,fontWeight:700,
                  textTransform:'uppercase',letterSpacing:'.08em',color:'var(--text-muted)',
                  background:'var(--bg-primary)',borderBottom:'1px solid var(--border-color)'}}>{h}</th>
              ))}</tr>
            </thead>
            <tbody>
              {jobs.map((job: any) => (
                <tr key={job.job_id}
                  style={{borderBottom:'1px solid rgba(10,24,40,.6)'}}
                  onMouseEnter={e=>(e.currentTarget.style.background='rgba(6,12,24,.5)')}
                  onMouseLeave={e=>(e.currentTarget.style.background='')}>
                  <td style={{padding:'10px',color:'var(--text-primary)',fontWeight:600}}>{job.name}</td>
                  <td style={{padding:'10px'}}>
                    <span style={{fontFamily:'monospace',fontSize:10,color:'var(--accent-blue-text)'}}>{job.schedule}</span>
                  </td>
                  <td style={{padding:'10px',fontSize:10,color:'var(--text-muted)'}}>
                    {job.last_run_at ? new Date(job.last_run_at).toLocaleTimeString() : '—'}
                  </td>
                  <td style={{padding:'10px',fontFamily:'monospace',fontSize:10,color:'var(--text-secondary)'}}>
                    {job.last_duration_ms ? `${(job.last_duration_ms/1000).toFixed(1)}s` : '—'}
                  </td>
                  <td style={{padding:'10px',fontSize:10,color:'var(--text-muted)'}}>
                    {job.next_run_at ? new Date(job.next_run_at).toLocaleTimeString() : '—'}
                  </td>
                  <td style={{padding:'10px'}}>
                    <Badge variant={job.last_run_status || 'gray'}>{job.last_run_status || 'idle'}</Badge>
                  </td>
                  <td style={{padding:'10px'}}>
                    {/* Controlled toggle */}
                    <div onClick={() => toggleMut.mutate({ id:job.job_id, enabled:job.status!=='active' })}
                      style={{width:36,height:20,borderRadius:20,background:job.status==='active'?'#3B7FFF':'var(--border-color)',
                        cursor:'pointer',position:'relative',transition:'background .2s'}}>
                      <div style={{position:'absolute',width:14,height:14,borderRadius:'50%',
                        background:job.status==='active'?'white':'var(--text-muted)',top:3,
                        left:job.status==='active'?19:3,transition:'left .2s'}} />
                    </div>
                  </td>
                  <td style={{padding:'10px'}}>
                    <button onClick={() => triggerMut.mutate(job.job_id)}
                      disabled={triggerMut.isPending}
                      style={{fontSize:8,fontWeight:700,padding:'3px 8px',borderRadius:4,cursor:'pointer',
                        border:'none',background:'#3B7FFF',color:'var(--ink-on-accent)',fontFamily:'inherit'}}>
                      Run Now
                    </button>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </div>
    </>
  );
}
