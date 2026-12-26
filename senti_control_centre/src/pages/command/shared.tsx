// Small pieces shared by the command centre pages.
import type { CSSProperties, ReactNode } from 'react';

export const inputStyle: CSSProperties = {
  background: 'var(--bg-primary)', border: '1px solid var(--border-color)', color: 'var(--text-primary)',
  padding: '6px 10px', borderRadius: 6, fontFamily: 'inherit', fontSize: 12,
};

export function Section({ title, children }: { title: string; children: ReactNode }) {
  return (
    <section style={{ marginBottom: 22 }}>
      <h2 style={{ fontSize: 13, fontWeight: 700, color: 'var(--text-primary)', margin: '0 0 10px' }}>{title}</h2>
      {children}
    </section>
  );
}

export function LabelledInput({ id, label, value, onChange, width = 180, type = 'text', placeholder }: {
  id: string; label: string; value: string; onChange: (v: string) => void; width?: number; type?: string; placeholder?: string;
}) {
  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: 4 }}>
      <label htmlFor={id} style={{ fontSize: 11, color: 'var(--text-muted)' }}>{label}</label>
      <input id={id} type={type} value={value} placeholder={placeholder} onChange={e => onChange(e.target.value)} style={{ ...inputStyle, width }} />
    </div>
  );
}

export const words = (s?: string | null) => (s ? s.replace(/_/g, ' ') : '—');

export const errorText = (e: unknown) => (e ? (e instanceof Error ? e.message : 'Could not load this') : null);
