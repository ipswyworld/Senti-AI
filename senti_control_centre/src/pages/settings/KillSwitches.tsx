// frontend/apps/superadmin/src/pages/settings/KillSwitches.tsx

import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query';
import { adminApi } from '../../lib/api';
import { PageHeader } from '../../components/common/PageHeader';
import { ConfirmDialog } from '../../components/common/ConfirmDialog';
import { useState } from 'react';
import { useNotificationStore } from '../../stores/notificationStore';

export default function KillSwitches() {
  const qc       = useQueryClient();
  const addNotif = useNotificationStore(s => s.add);
  const [confirm,setConfirm] = useState<any>(null);

  const { data, isLoading } = useQuery({
    queryKey: ['kill-switches'],
    queryFn:  adminApi.killSwitches,
  });

  const toggleMut = useMutation({
    mutationFn: ({ key, enabled }: any) => adminApi.toggleKillSwitch(key, enabled),
    onSuccess: (_, vars) => {
      addNotif({
        type:    vars.enabled ? 'error' : 'success',
        title:   `Kill switch ${vars.enabled ? 'ACTIVATED' : 'deactivated'}`,
        message: vars.key,
      });
      qc.invalidateQueries({ queryKey:['kill-switches'] });
      setConfirm(null);
    },
    onError: (e:any) => addNotif({ type:'error', title:'Failed', message: e.message }),
  });

  const switches = data?.switches || [];

  return (
    <>
      <PageHeader title="Kill Switches" subtitle="Emergency platform controls — use with extreme caution" />

      <div style={{background:'rgba(255,56,88,.06)',border:'1px solid rgba(255,56,88,.2)',
        borderRadius:8,padding:'12px 16px',marginBottom:18,fontSize:12,color:'var(--accent-red-text)'}}>
        Kill switches immediately affect live user traffic. Every activation is permanently audit-logged with your employee ID and timestamp. Coordinate with SRE before use.
      </div>

      <div className="card">
        {isLoading ? (
          <div style={{color:'var(--text-muted)',textAlign:'center',padding:'32px'}}>Loading kill switches...</div>
        ) : (
          switches.map((sw: any) => (
            <div key={sw.key}
              style={{display:'flex',alignItems:'center',gap:16,padding:'14px 0',
                borderBottom:'1px solid rgba(10,24,40,.5)'}}>
              <div style={{flex:1}}>
                <div style={{fontSize:12,fontWeight:700,color: sw.enabled ? 'var(--accent-red-text)' : 'var(--text-primary)',marginBottom:3}}>
                  {sw.name}
                  {sw.enabled && <span style={{marginLeft:8,fontSize:9,fontWeight:700,padding:'1px 6px',borderRadius:3,
                    background:'rgba(255,56,88,.2)',color:'var(--accent-red-text)'}}>ACTIVE</span>}
                </div>
                <div style={{fontSize:10,color:'var(--text-muted)'}}>{sw.description}</div>
                {sw.enabled && sw.activated_at && (
                  <div style={{fontSize:9,color:'var(--accent-red-text)',marginTop:3}}>
                    Activated {new Date(sw.activated_at).toLocaleString()} by {sw.activated_by}
                  </div>
                )}
              </div>
              <div style={{display:'flex',alignItems:'center',gap:10}}>
                <div style={{fontSize:9,color:'var(--text-muted)',textTransform:'uppercase',letterSpacing:'.06em'}}>
                  {sw.scope}
                </div>
                {/* Toggle */}
                <div onClick={() => setConfirm({ switch: sw, newState: !sw.enabled })}
                  style={{width:44,height:24,borderRadius:24,cursor:'pointer',position:'relative',
                    background: sw.enabled ? '#FF3858' : 'var(--border-color)', transition:'background .2s'}}>
                  <div style={{position:'absolute',width:18,height:18,borderRadius:'50%',
                    background:'white',top:3,left: sw.enabled ? 23 : 3, transition:'left .2s'}} />
                </div>
              </div>
            </div>
          ))
        )}
        {!isLoading && switches.length === 0 && (
          <div style={{color:'var(--text-muted)',textAlign:'center',padding:'32px',fontSize:12}}>
            No kill switches configured
          </div>
        )}
      </div>

      <ConfirmDialog
        open={!!confirm}
        title={confirm?.newState ? `Activate Kill Switch` : `Deactivate Kill Switch`}
        message={confirm?.newState
          ? `ACTIVATING "${confirm?.switch?.name}" will ${confirm?.switch?.effect || 'immediately affect live users'}. This is logged permanently.`
          : `Deactivate "${confirm?.switch?.name}"? Normal operation will resume.`}
        variant={confirm?.newState ? 'danger' : 'warning'}
        confirmLabel={confirm?.newState ? 'Activate Kill Switch' : 'Deactivate'}
        onConfirm={() => toggleMut.mutate({ key: confirm?.switch?.key, enabled: confirm?.newState })}
        onCancel={() => setConfirm(null)}
      />
    </>
  );
}
