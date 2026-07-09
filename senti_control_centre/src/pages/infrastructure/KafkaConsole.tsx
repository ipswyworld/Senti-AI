// frontend/apps/superadmin/src/pages/infrastructure/KafkaConsole.tsx

import { useQuery } from '@tanstack/react-query';
import { adminApi } from '../../lib/api';
import { DataTable, Badge } from '../../components/common/DataTable';
import { MetricCard } from '../../components/common/MetricCard';
import { PageHeader } from '../../components/common/PageHeader';

export default function KafkaConsole() {
  const { data: topics, isLoading: tl } = useQuery({ queryKey:['kafka-topics'], queryFn: adminApi.kafkaTopics, refetchInterval:30_000 });
  const { data: groups, isLoading: gl } = useQuery({ queryKey:['kafka-groups'], queryFn: adminApi.kafkaGroups, refetchInterval:15_000 });

  const totalLag = (groups?.groups||[]).reduce((a:any,g:any)=>a+(g.total_lag||0),0);
  const unhealthy = (groups?.groups||[]).filter((g:any)=>g.total_lag > 1000).length;

  return (
    <>
      <PageHeader title="Kafka Console" subtitle="12 topics · KRaft mode · no ZooKeeper" />
      <div className="grid-4" style={{marginBottom:18}}>
        <MetricCard label="Topics"       value={(topics?.topics||[]).length} />
        <MetricCard label="Consumer Groups" value={(groups?.groups||[]).length} />
        <MetricCard label="Total Lag"    value={Number(totalLag).toLocaleString()} color={totalLag>5000?'red':totalLag>1000?'amber':'green'} />
        <MetricCard label="Unhealthy Groups" value={unhealthy} color={unhealthy>0?'red':'green'} />
      </div>

      <div style={{marginBottom:14}}>
        <div style={{fontSize:12,fontWeight:700,color:'var(--text-primary)',marginBottom:10}}>Topics</div>
        <DataTable
          data={topics?.topics || []}
          loading={tl}
          columns={[
            {key:'name',         header:'Topic',      type:'text', sortable:true},
            {key:'partitions',   header:'Partitions', type:'number'},
            {key:'replication',  header:'Replication',type:'number'},
            {key:'messages_total',header:'Messages',  type:'number', sortable:true},
            {key:'retention_hours',header:'Retention',
              render:(v:any)=><span style={{fontFamily:'monospace',fontSize:11,color:'var(--text-secondary)'}}>{v}h</span>},
            {key:'bytes_total',  header:'Size',
              render:(v:any)=><span style={{fontFamily:'monospace',fontSize:11,color:'var(--text-secondary)'}}>
                {v ? `${(v/1024/1024).toFixed(1)} MB` : '—'}
              </span>},
          ]}
          emptyMessage="No topics found — Kafka may not be connected"
        />
      </div>

      <div>
        <div style={{fontSize:12,fontWeight:700,color:'var(--text-primary)',marginBottom:10}}>Consumer Groups</div>
        <DataTable
          data={groups?.groups || []}
          loading={gl}
          columns={[
            {key:'group_id', header:'Group',   type:'text', sortable:true},
            {key:'topic',    header:'Topic',   type:'text'},
            {key:'members',  header:'Members', type:'number'},
            {key:'state',    header:'State',   type:'badge',
              badgeMap:{Stable:{label:'Stable',variant:'active'},Empty:{label:'Empty',variant:'gray'},
                PreparingRebalance:{label:'Rebalancing',variant:'amber'}}},
            {key:'total_lag',header:'Consumer Lag',
              render:(v:any)=>(
                <span style={{fontFamily:'monospace',fontSize:12,fontWeight:700,
                  color: v>1000?'var(--accent-red-text)':v>100?'var(--accent-amber-text)':'var(--accent-green-text)'}}>
                  {Number(v).toLocaleString()}
                </span>
              )},
          ]}
          emptyMessage="No consumer groups found"
        />
      </div>
    </>
  );
}
