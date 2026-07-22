// frontend/apps/superadmin/src/pages/infrastructure/NodeRegistry.tsx

import { useEffect, useState } from 'react';
import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query';
import { adminApi } from '../../lib/api';
import { MetricCard } from '../../components/common/MetricCard';
import { Badge } from '../../components/common/DataTable';
import { PageHeader, Btn, Modal, FormField, Select } from '../../components/common/PageHeader';
import { ConfirmDialog } from '../../components/common/ConfirmDialog';
import { useNotificationStore } from '../../stores/notificationStore';
import { useAuthStore } from '../../stores/authStore';

const BASE_URL = import.meta.env.VITE_API_URL || 'http://localhost:8000';

const PROVIDER_COLORS: Record<string,string> = {
  aws:'#FF9900', gcp:'#34A853', hf_spaces:'#FFD700',
  on_prem:'#3B7FFF', oracle:'#F44336', hetzner:'#D50000', digitalocean:'#0080FF',
};

const DISPATCH_ACTIONS = [
  {value:'restart_service', label:'Restart service'},
  {value:'get_logs',        label:'Get logs'},
  {value:'scale_service',   label:'Scale service'},
  {value:'health_check',    label:'Health check'},
  {value:'rotate_key',      label:'Rotate key'},
  {value:'disk_usage',      label:'Disk usage'},
  {value:'run_backup',      label:'Run backup'},
];

export default function NodeRegistry() {
  const qc      = useQueryClient();
  const addNotif= useNotificationStore(s => s.add);
  const [cmdModal, setCmdModal] = useState<any>(null);
  const [cmdAction, setCmdAction] = useState('restart_service');
  const [cmdParam,  setCmdParam]  = useState('');
  const [cmdLog,    setCmdLog]    = useState<{time:string;node:string;action:string;ok:boolean}[]>([]);

  const { data, isLoading } = useQuery({
    queryKey: ['nodes'],
    queryFn:  adminApi.nodes,
    // Real push (#214) below delivers updates as soon as the backend
    // recomputes the node list; kept as a resync safety net (same
    // WS+poll hybrid pattern as ServiceHealth.tsx / NotificationBell.jsx).
    refetchInterval: 15_000,
  });

  // Live push: staff broadcast socket updates the ['nodes'] query cache
  // directly on a "nodes" event instead of waiting for the next poll tick.
  useEffect(() => {
    const token = useAuthStore.getState().token;
    if (!token) return undefined;

    const wsUrl = `${BASE_URL.replace(/^http/, 'ws')}/api/v2/ws/staff?token=${encodeURIComponent(token)}`;
    let socket: WebSocket | undefined;
    let reconnectTimer: ReturnType<typeof setTimeout> | undefined;

    const connect = () => {
      socket = new WebSocket(wsUrl);
      socket.onmessage = (e) => {
        try {
          const msg = JSON.parse(e.data);
          if (msg.event === 'nodes') {
            qc.setQueryData(['nodes'], msg.payload);
          }
        } catch { /* ignore malformed frame */ }
      };
      socket.onclose = () => {
        reconnectTimer = setTimeout(connect, 10_000);
      };
      socket.onerror = () => socket?.close();
    };
    connect();

    return () => {
      clearTimeout(reconnectTimer);
      socket?.close();
    };
  }, [qc]);

  const dispatch = useMutation({
    mutationFn: ({ node_id, action, params }: any) =>
      adminApi.dispatch(node_id, action, params),
    onSuccess: (_, vars) => {
      setCmdLog(prev => [{
        time:   new Date().toLocaleTimeString(),
        node:   vars.node_id,
        action: `${vars.action}${vars.params?.service ? ` — ${vars.params.service}` : ''}`,
        ok:     true,
      }, ...prev.slice(0,29)]);
      addNotif({ type:'success', title:'Command dispatched', message:`${vars.action} on ${vars.node_id}` });
      setCmdModal(null);
      setCmdParam('');
      qc.invalidateQueries({ queryKey:['nodes'] });
    },
    onError: (err: any, vars) => {
      setCmdLog(prev => [{
        time:   new Date().toLocaleTimeString(),
        node:   vars.node_id,
        action: vars.action,
        ok:     false,
      }, ...prev.slice(0,29)]);
      addNotif({ type:'error', title:'Dispatch failed', message: err.message });
    },
  });

  const nodes   = data?.nodes   || [];
  const online  = nodes.filter((n: any) => n.online).length;
  const warning = nodes.filter((n: any) => n.online && (n.cpu_percent>80 || n.mem_percent>85)).length;
  const offline = nodes.filter((n: any) => !n.online).length;
  const totalSvc= nodes.reduce((a: number, n: any) => a + (n.services?.filter((s:any)=>s.healthy).length||0), 0);

  const barColor = (v: number) => v > 85 ? '#FF3858' : v > 65 ? '#F5A000' : '#00C896';

  const handleDispatch = () => {
    if (!cmdModal) return;
    const params: any = {};
    if (['restart_service','get_logs','scale_service','rotate_key'].includes(cmdAction) && cmdParam)
      params.service = cmdParam;
    dispatch.mutate({ node_id: cmdModal.node_id, action: cmdAction, params });
  };

  return (
    <>
      <PageHeader
        title="Node Registry"
        subtitle={`${nodes.length} registered nodes across all providers`}
        actions={<Btn onClick={() => qc.invalidateQueries({ queryKey:['nodes'] })}>Refresh</Btn>}
      />

      <div className="grid-4">
        <MetricCard label="Online"          value={online}   color="green" />
        <MetricCard label="High Load"       value={warning}  color={warning>0?'amber':'green'} />
        <MetricCard label="Offline"         value={offline}  color={offline>0?'red':'green'} />
        <MetricCard label="Healthy Services"value={totalSvc} />
      </div>

      {isLoading ? (
        <div style={{color:'var(--text-muted)',textAlign:'center',padding:'40px'}}>Loading nodes...</div>
      ) : (
        <div style={{display:'grid',gridTemplateColumns:'repeat(auto-fill,minmax(290px,1fr))',gap:12,marginBottom:18}}>
          {nodes.map((node: any) => {
            const status = !node.online ? 'offline' : (node.cpu_percent>80||node.mem_percent>85) ? 'warning' : 'online';
            const statusColor = status==='offline'?'#FF3858':status==='warning'?'#F5A000':'#00C896';
            return (
              <div key={node.node_id} style={{background:'var(--bg-card)',borderRadius:10,padding:14,
                border:`1px solid ${status==='online'?'rgba(0,200,150,.2)':status==='warning'?'rgba(245,160,0,.2)':'rgba(255,56,88,.15)'}`}}>

                <div style={{display:'flex',alignItems:'center',gap:7,marginBottom:10}}>
                  <div style={{width:7,height:7,borderRadius:'50%',background:statusColor,flexShrink:0}} />
                  <div style={{flex:1}}>
                    <div style={{fontSize:12,fontWeight:700,color:'var(--text-primary)'}}>{node.node_id}</div>
                    <div style={{fontSize:9,color:'var(--text-muted)',fontWeight:500}}>{node.role}</div>
                  </div>
                  <span style={{fontSize:8,fontWeight:700,padding:'1px 5px',borderRadius:3,
                    background:`rgba(${node.provider_type==='aws'?'255,153,0':node.provider_type==='gcp'?'52,168,83':'59,127,255'},.15)`,
                    color: PROVIDER_COLORS[node.provider_type] || 'var(--accent-blue-text)',
                    border:`1px solid ${PROVIDER_COLORS[node.provider_type] || '#3B7FFF'}33`}}>
                    {node.provider_type?.replace('_',' ')}
                  </span>
                </div>

                {node.online && [
                  {label:'CPU',  val:node.cpu_percent},
                  {label:'MEM',  val:node.mem_percent},
                  {label:'DISK', val:node.disk_percent},
                ].map(m => (
                  <div key={m.label} style={{marginBottom:5}}>
                    <div style={{display:'flex',justifyContent:'space-between',marginBottom:2}}>
                      <span style={{fontSize:8,color:'var(--text-muted)',textTransform:'uppercase',letterSpacing:'.06em'}}>{m.label}</span>
                      <span style={{fontFamily:'monospace',fontSize:9,color:'var(--text-secondary)'}}>{(m.val||0).toFixed(1)}%</span>
                    </div>
                    <div style={{height:3,background:'var(--border-color)',borderRadius:2,overflow:'hidden'}}>
                      <div style={{height:'100%',width:'100%',transformOrigin:'left',
                        transform:`scaleX(${Math.min(node.online ? m.val : 0,100)/100})`,
                        background:barColor(m.val||0),borderRadius:2,transition:'transform .3s'}} />
                    </div>
                  </div>
                ))}

                <div style={{display:'flex',flexWrap:'wrap',gap:3,margin:'8px 0'}}>
                  {(node.services||[]).map((s: any) => (
                    <span key={s.name} style={{fontSize:8,fontWeight:700,padding:'1px 5px',borderRadius:3,
                      background: s.healthy?'rgba(0,200,150,.1)':'rgba(255,56,88,.1)',
                      color: s.healthy?'var(--accent-green-text)':'var(--accent-red-text)',
                      border:`1px solid ${s.healthy?'rgba(0,200,150,.2)':'rgba(255,56,88,.2)'}`}}>
                      {s.name}
                    </span>
                  ))}
                </div>

                <div style={{display:'flex',flexWrap:'wrap',gap:4,paddingTop:8,borderTop:'1px solid var(--border-color)'}}>
                  <button onClick={() => { setCmdModal(node); setCmdAction('restart_service'); }}
                    style={{fontSize:8,fontWeight:700,padding:'3px 7px',borderRadius:4,cursor:'pointer',
                      border:'none',background:'#3B7FFF',color:'var(--ink-on-accent)',fontFamily:'inherit'}}>
                    Dispatch
                  </button>
                  <button onClick={() => dispatch.mutate({ node_id:node.node_id, action:'get_logs', params:{ service:'control-plane' } })}
                    style={{fontSize:8,fontWeight:700,padding:'3px 7px',borderRadius:4,cursor:'pointer',
                      background:'var(--bg-primary)',color:'var(--text-muted)',border:'1px solid var(--border-color)',fontFamily:'inherit'}}>
                    Logs
                  </button>
                  <button onClick={() => dispatch.mutate({ node_id:node.node_id, action:'health_check', params:{} })}
                    style={{fontSize:8,fontWeight:700,padding:'3px 7px',borderRadius:4,cursor:'pointer',
                      background:'var(--bg-primary)',color:'var(--text-muted)',border:'1px solid var(--border-color)',fontFamily:'inherit'}}>
                    Health
                  </button>
                </div>
              </div>
            );
          })}
        </div>
      )}

      {cmdLog.length > 0 && (
        <div className="card">
          <div style={{fontSize:11,fontWeight:700,color:'var(--text-primary)',marginBottom:10,
            display:'flex',justifyContent:'space-between'}}>
            Command History
            <button onClick={() => setCmdLog([])}
              style={{fontSize:9,background:'none',border:'none',color:'var(--text-muted)',cursor:'pointer'}}>
              Clear
            </button>
          </div>
          {cmdLog.map((l,i) => (
            <div key={i} style={{display:'flex',gap:10,padding:'6px 0',
              borderBottom:'1px solid rgba(10,24,40,.5)',fontSize:11,alignItems:'center'}}>
              <span style={{fontFamily:'monospace',fontSize:9,color:'var(--text-muted)',width:60}}>{l.time}</span>
              <span style={{color:'var(--accent-blue-text)',fontWeight:600,width:120,overflow:'hidden',textOverflow:'ellipsis',whiteSpace:'nowrap'}}>{l.node}</span>
              <span style={{flex:1,color:'var(--text-secondary)'}}>{l.action}</span>
              <span style={{color:l.ok?'var(--accent-green-text)':'var(--accent-red-text)',fontSize:9,fontWeight:700}}>{l.ok?'OK':'FAIL'}</span>
            </div>
          ))}
        </div>
      )}

      {/* Dispatch Modal */}
      <Modal open={!!cmdModal} onClose={() => setCmdModal(null)}
        title={`Dispatch — ${cmdModal?.node_id}`}>
        {cmdModal && (
          <>
            <div style={{display:'flex',gap:6,marginBottom:14}}>
              <span style={{fontSize:8,fontWeight:700,padding:'2px 6px',borderRadius:3,
                background:'rgba(59,127,255,.1)',color:'var(--accent-blue-text)',border:'1px solid rgba(59,127,255,.2)'}}>
                {cmdModal.provider_type}
              </span>
              <span style={{fontSize:8,fontWeight:700,padding:'2px 6px',borderRadius:3,
                background:'rgba(0,200,150,.1)',color:'var(--accent-green-text)',border:'1px solid rgba(0,200,150,.2)'}}>
                {cmdModal.role}
              </span>
            </div>
            <FormField label="Action">
              <Select value={cmdAction} onChange={(e: any) => setCmdAction(e.target.value)}>
                {DISPATCH_ACTIONS.map(a => <option key={a.value} value={a.value}>{a.label}</option>)}
                {cmdModal.provider_type === 'aws' && <>
                  <option value="resize_instance">[AWS] Resize instance</option>
                  <option value="snapshot_volume">[AWS] Snapshot EBS volume</option>
                </>}
                {cmdModal.provider_type === 'gcp' && <>
                  <option value="reset_instance">[GCP] Reset instance</option>
                  <option value="create_snapshot">[GCP] Create snapshot</option>
                </>}
                {cmdModal.provider_type === 'hf_spaces' && <>
                  <option value="restart_space">[HF] Restart Space</option>
                  <option value="pause_space">[HF] Pause Space</option>
                </>}
              </Select>
            </FormField>
            {['restart_service','get_logs','scale_service','rotate_key','resize_instance'].includes(cmdAction) && (
              <FormField label={cmdAction==='rotate_key'?'Key type':cmdAction==='resize_instance'?'Instance type':'Service name'}>
                <input value={cmdParam} onChange={e=>setCmdParam(e.target.value)}
                  placeholder={cmdAction==='rotate_key'?'jwt, api_signing, csrf...':
                               cmdAction==='resize_instance'?'t3.large, c5.xlarge...':
                               'control-plane, fee-engine...'}
                  style={{width:'100%',background:'var(--bg-primary)',border:'1px solid var(--border-color)',borderRadius:7,
                    color:'var(--text-primary)',fontFamily:'inherit',fontSize:12,padding:'8px 11px',outline:'none'}} />
              </FormField>
            )}
            <div style={{background:'var(--bg-primary)',border:'1px solid var(--border-color)',borderRadius:6,
              padding:'10px 12px',fontSize:10,color:'var(--text-muted)',marginBottom:14}}>
              Audit logged: Yes — every command is traceable to your employee ID
            </div>
            <div style={{display:'flex',gap:8,justifyContent:'flex-end'}}>
              <Btn variant="ghost" onClick={() => setCmdModal(null)}>Cancel</Btn>
              <Btn onClick={handleDispatch}>
                {dispatch.isPending ? 'Dispatching...' : 'Dispatch'}
              </Btn>
            </div>
          </>
        )}
      </Modal>
    </>
  );
}
