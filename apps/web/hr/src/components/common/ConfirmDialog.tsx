// frontend/apps/superadmin/src/components/common/ConfirmDialog.tsx

interface ConfirmDialogProps {
  open:     boolean;
  title:    string;
  message:  string;
  onConfirm:() => void;
  onCancel: () => void;
  variant?: 'danger' | 'warning' | 'info';
  confirmLabel?: string;
}

export function ConfirmDialog({
  open, title, message, onConfirm, onCancel,
  variant = 'danger', confirmLabel = 'Confirm',
}: ConfirmDialogProps) {
  if (!open) return null;
  return (
    <div style={{position:'fixed',inset:0,background:'rgba(0,0,0,.75)',
      display:'flex',alignItems:'center',justifyContent:'center',zIndex:300}}>
      <div style={{background:'var(--bg-card)',border:'1px solid var(--border-color)',borderRadius:12,
        padding:24,width:440,boxShadow:'0 20px 60px rgba(0,0,0,.5)'}}>
        <div style={{display:'flex',alignItems:'center',gap:10,marginBottom:14}}>
          <span style={{fontSize:20}}>{variant==='danger'?'⚠️':variant==='warning'?'⚡':'ℹ️'}</span>
          <div style={{fontFamily:'"Syne",sans-serif',fontSize:16,fontWeight:700,color:'var(--text-primary)'}}>{title}</div>
        </div>
        <div style={{fontSize:13,color:'var(--text-muted)',lineHeight:1.6,marginBottom:20}}>{message}</div>
        <div style={{display:'flex',gap:8,justifyContent:'flex-end'}}>
          <button onClick={onCancel}
            style={{padding:'8px 16px',borderRadius:7,cursor:'pointer',
              background:'transparent',color:'var(--text-muted)',border:'1px solid var(--border-color)',
              fontSize:11,fontWeight:700,fontFamily:'inherit'}}>
            Cancel
          </button>
          <button onClick={onConfirm}
            style={{padding:'8px 16px',borderRadius:7,cursor:'pointer',border:'none',
              background: variant==='danger'?'#FF3858':variant==='warning'?'#F5A000':'#3B7FFF',
              color:'white',fontSize:11,fontWeight:700,fontFamily:'inherit'}}>
            {confirmLabel}
          </button>
        </div>
      </div>
    </div>
  );
}
