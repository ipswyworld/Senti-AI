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
    green:   '#00C896',
    amber:   '#F5A000',
    red:     '#FF3858',
    blue:    '#3B7FFF',
    default: '#D0E8FF',
  };
  return (
    <div onClick={onClick}
      style={{background:'#060C18',border:'1px solid #0A1828',borderRadius:8,padding:'14px 16px',
        cursor:onClick?'pointer':undefined,transition:'border-color .15s'}}
      onMouseEnter={e=>onClick&&(e.currentTarget.style.borderColor='#1A2E44')}
      onMouseLeave={e=>onClick&&(e.currentTarget.style.borderColor='#0A1828')}>
      <div style={{fontFamily:'"JetBrains Mono",monospace',fontSize:22,fontWeight:700,
        color:colors[color],marginBottom:3}}>{value}</div>
      <div style={{fontSize:9,textTransform:'uppercase',letterSpacing:'.08em',color:'#3A5570'}}>{label}</div>
      {sub && <div style={{fontSize:10,color:'#3A5570',marginTop:3}}>{sub}</div>}
    </div>
  );
}
