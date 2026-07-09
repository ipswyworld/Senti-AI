// frontend/apps/superadmin/src/components/common/MetricCard.tsx

interface MetricCardProps {
  label:      string;
  value:      string | number;
  sub?:       string;
  color?:     'green' | 'amber' | 'red' | 'blue' | 'default';
  onClick?:   () => void;
}

export function MetricCard({ label, value, sub, color = 'default', onClick }: MetricCardProps) {
  const colors = {
    green:   'var(--accent-green-text)',
    amber:   'var(--accent-amber-text)',
    red:     'var(--accent-red-text)',
    blue:    'var(--accent-blue-text)',
    default: 'var(--text-primary)',
  };
  return (
    <div onClick={onClick}
      style={{background:'var(--bg-card)',border:'1px solid var(--border-color)',borderRadius:8,padding:'14px 16px',
        cursor:onClick?'pointer':undefined,transition:'border-color .15s'}}
      onMouseEnter={e=>onClick&&(e.currentTarget.style.borderColor='var(--text-muted)')}
      onMouseLeave={e=>onClick&&(e.currentTarget.style.borderColor='var(--border-color)')}>
      <div style={{fontFamily:'"JetBrains Mono",monospace',fontSize:22,fontWeight:700,
        color:colors[color],marginBottom:3}}>{value}</div>
      <div style={{fontSize:9,textTransform:'uppercase',letterSpacing:'.08em',color:'var(--text-muted)'}}>{label}</div>
      {sub && <div style={{fontSize:10,color:'var(--text-muted)',marginTop:3}}>{sub}</div>}
    </div>
  );
}
