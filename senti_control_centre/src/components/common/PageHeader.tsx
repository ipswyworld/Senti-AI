// frontend/apps/superadmin/src/components/common/PageHeader.tsx

interface PageHeaderProps {
  title:     string;
  subtitle?: string;
  actions?:  React.ReactNode;
}

export function PageHeader({ title, subtitle, actions }: PageHeaderProps) {
  return (
    <div style={{display:'flex',alignItems:'flex-start',justifyContent:'space-between',marginBottom:20}}>
      <div>
        <h1 style={{fontFamily:'"Syne",sans-serif',fontSize:20,fontWeight:700,
          color:'var(--text-primary)',margin:0,marginBottom:3}}>{title}</h1>
        {subtitle && <p style={{fontSize:12,color:'var(--text-muted)',margin:0}}>{subtitle}</p>}
      </div>
      {actions && <div style={{display:'flex',gap:8,alignItems:'center'}}>{actions}</div>}
    </div>
  );
}

export function Btn({
  children, onClick, variant = 'primary', size = 'md', disabled,
}: {
  children: React.ReactNode;
  onClick?: () => void;
  variant?: 'primary' | 'danger' | 'ghost' | 'success';
  size?:    'sm' | 'md' | 'lg';
  disabled?:boolean;
}) {
  const bg  = { primary:'#3B7FFF', danger:'rgba(255,56,88,.15)', ghost:'transparent', success:'#00C896' };
  const col = { primary:'var(--ink-on-accent)', danger:'var(--accent-red-text)', ghost:'var(--text-muted)',     success:'var(--ink-on-accent)' };
  const bdr = { primary:'none',    danger:'1px solid rgba(255,56,88,.3)', ghost:'1px solid var(--border-color)', success:'none'};
  const pad = { sm:'5px 10px', md:'8px 16px', lg:'10px 22px' };
  const fsz = { sm:10, md:11, lg:13 };
  return (
    <button onClick={onClick} disabled={disabled}
      style={{padding:pad[size],borderRadius:7,cursor:disabled?'not-allowed':'pointer',
        background:bg[variant],color:col[variant],border:bdr[variant],
        fontSize:fsz[size],fontWeight:700,fontFamily:'inherit',
        opacity:disabled?.5:1,transition:'opacity .15s'}}>
      {children}
    </button>
  );
}

export function Modal({
  open, onClose, title, children, width = 520,
}: {
  open: boolean; onClose: () => void;
  title: string; children: React.ReactNode; width?: number;
}) {
  if (!open) return null;
  return (
    <div style={{position:'fixed',inset:0,background:'rgba(0,0,0,.75)',
      display:'flex',alignItems:'center',justifyContent:'center',zIndex:200}}
      onClick={e => e.target === e.currentTarget && onClose()}>
      <div style={{background:'var(--bg-card)',border:'1px solid var(--border-color)',borderRadius:12,
        padding:22,width,maxWidth:'92vw',maxHeight:'80vh',overflowY:'auto'}}>
        <div style={{display:'flex',alignItems:'center',justifyContent:'space-between',marginBottom:18}}>
          <div style={{fontFamily:'"Syne",sans-serif',fontSize:16,fontWeight:700,color:'var(--text-primary)'}}>{title}</div>
          <button onClick={onClose}
            style={{background:'none',border:'none',color:'var(--text-muted)',cursor:'pointer',fontSize:16,padding:2}}>✕</button>
        </div>
        {children}
      </div>
    </div>
  );
}

export function FormField({
  label, children, hint,
}: { label: string; children: React.ReactNode; hint?: string }) {
  return (
    <div style={{marginBottom:14}}>
      <label style={{display:'block',fontSize:9,fontWeight:700,textTransform:'uppercase',
        letterSpacing:'.08em',color:'var(--text-muted)',marginBottom:5}}>{label}</label>
      {children}
      {hint && <div style={{fontSize:10,color:'var(--text-muted)',marginTop:4}}>{hint}</div>}
    </div>
  );
}

export function Input({ value, onChange, placeholder, type = 'text', disabled }: any) {
  return (
    <input value={value} onChange={onChange} placeholder={placeholder} type={type} disabled={disabled}
      style={{width:'100%',background:'var(--bg-primary)',border:'1px solid var(--border-color)',borderRadius:7,
        color:'var(--text-primary)',fontFamily:'Inter,sans-serif',fontSize:12,padding:'8px 11px',
        boxSizing:'border-box'}}
    />
  );
}

export function Select({ value, onChange, children, disabled }: any) {
  return (
    <select value={value} onChange={onChange} disabled={disabled}
      style={{width:'100%',background:'var(--bg-primary)',border:'1px solid var(--border-color)',borderRadius:7,
        color:'var(--text-primary)',fontFamily:'Inter,sans-serif',fontSize:12,padding:'8px 11px'}}>
      {children}
    </select>
  );
}
