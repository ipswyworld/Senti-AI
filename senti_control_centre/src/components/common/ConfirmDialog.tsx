// frontend/apps/superadmin/src/components/common/ConfirmDialog.tsx

import { useEffect } from 'react';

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
  // Escape-to-close, matching CommandPalette's keyboard-affordance fix —
  // any modal in this system should be dismissible without reaching for
  // the mouse.
  useEffect(() => {
    if (!open) return;
    const handler = (e: KeyboardEvent) => { if (e.key === 'Escape') onCancel(); };
    window.addEventListener('keydown', handler);
    return () => window.removeEventListener('keydown', handler);
  }, [open, onCancel]);

  if (!open) return null;

  // Monochrome glyphs, matching the nav's unicode-icon convention rather
  // than full-color platform emoji (⚠️⚡ℹ️), which was the one place this
  // component broke from the system's own visual language.
  const glyph = variant === 'danger' ? '⚠' : variant === 'warning' ? '⚡' : 'ⓘ';

  return (
    <div style={{position:'fixed',inset:0,background:'rgba(0,0,0,.75)',
      display:'flex',alignItems:'center',justifyContent:'center',zIndex:300}}>
      <div role="alertdialog" aria-modal="true" aria-labelledby="confirm-dialog-title"
        style={{background:'var(--bg-card)',border:'1px solid var(--border-color)',borderRadius:12,
        padding:24,width:440}}>
        <div style={{display:'flex',alignItems:'center',gap:10,marginBottom:14}}>
          <span aria-hidden="true" style={{fontSize:18,color:'var(--text-secondary)'}}>{glyph}</span>
          <div id="confirm-dialog-title" style={{fontFamily:'"Syne",sans-serif',fontSize:16,fontWeight:700,color:'var(--text-primary)'}}>{title}</div>
        </div>
        <div style={{fontSize:13,color:'var(--text-secondary)',lineHeight:1.6,marginBottom:20}}>{message}</div>
        <div style={{display:'flex',gap:8,justifyContent:'flex-end'}}>
          <button onClick={onCancel} className="ds-focus-ring"
            style={{padding:'8px 16px',borderRadius:7,cursor:'pointer',
              background:'transparent',color:'var(--text-muted)',border:'1px solid var(--border-color)',
              fontSize:11,fontWeight:700,fontFamily:'inherit'}}>
            Cancel
          </button>
          <button onClick={onConfirm} autoFocus className="ds-focus-ring"
            style={{padding:'8px 16px',borderRadius:7,cursor:'pointer',border:'none',
              background: variant==='danger'?'#FF3858':variant==='warning'?'#F5A000':'#3B7FFF',
              color:'var(--ink-on-accent)',fontSize:11,fontWeight:700,fontFamily:'inherit'}}>
            {confirmLabel}
          </button>
        </div>
      </div>
    </div>
  );
}
