// senti_control_centre/src/components/ui-runtime/UIBlockRenderer.tsx
//
// Track 2 [Backend] #2: Senti UI Runtime frontend half — renders the
// `UIBlock` union core/api/src/ui_runtime.rs's auto-detection produces.
// ChartBlock is built on `recharts` (already a project dependency, not
// a new one added just for this). TableRenderer reuses the existing
// `DataTable` component instead of a second table implementation —
// `ui/CHARTER.md`'s "how it renders" scope is met by wiring real
// libraries together, not reinventing a grid.

import { useState } from 'react';
import { LineChart, Line, BarChart, Bar, AreaChart, Area, XAxis, YAxis, CartesianGrid, Tooltip, ResponsiveContainer } from 'recharts';
import { DataTable, Badge } from '../common/DataTable';
import { useVoiceOutput } from '../../hooks/useVoiceOutput';
import type { TableColumn } from '../../types';
import type { UIBlock, TableBlock as TableBlockT, ChartBlockData, MetricBlock as MetricBlockT, FormBlock as FormBlockT, FileArtifactBlock as FileArtifactBlockT, TextBlock as TextBlockT, FormField } from './types';

const CHART_COLORS = ['#3B7FFF', '#00C896', '#F5A000', '#FF3858', '#9D6BFF'];

export function UIBlockRenderer({ block }: { block: UIBlock }) {
  switch (block.kind) {
    case 'table':          return <TableRenderer block={block} />;
    case 'chart':           return <ChartRenderer block={block} />;
    case 'metric':          return <MetricRenderer block={block} />;
    case 'form':             return <FormRenderer block={block} />;
    case 'file_artifact':    return <FileArtifactRenderer block={block} />;
    case 'text':             return <TextRenderer block={block} />;
    default:                 return null;
  }
}

/// Renders a whole ordered feed of blocks — the shape any UI Runtime
/// caller actually gets back (a composed response is rarely one block).
export function UIBlockFeed({ blocks }: { blocks: UIBlock[] }) {
  if (blocks.length === 0) {
    return <div style={{ padding: 20, textAlign: 'center', color: 'var(--text-muted)', fontSize: 12 }}>Nothing to render.</div>;
  }
  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: 14 }}>
      {blocks.map((b, i) => <UIBlockRenderer key={i} block={b} />)}
    </div>
  );
}

function TableRenderer({ block }: { block: TableBlockT }) {
  const columns: TableColumn<Record<string, unknown>>[] = block.columns.map(c => ({ key: c, header: c, sortable: true }));
  return (
    <div>
      <BlockTitle>{block.title}</BlockTitle>
      <DataTable data={block.rows} columns={columns} exportable exportFilename={block.title.replace(/\s+/g, '-').toLowerCase()} />
    </div>
  );
}

function ChartRenderer({ block }: { block: ChartBlockData }) {
  const commonProps = { data: block.points, margin: { top: 8, right: 12, left: 0, bottom: 0 } };
  return (
    <div>
      <BlockTitle>{block.title}</BlockTitle>
      <div style={{ background: 'var(--bg-card)', border: '1px solid var(--border-color)', borderRadius: 10, padding: '14px 8px 4px', height: 260 }}>
        <ResponsiveContainer width="100%" height="100%">
          {block.chart_type === 'bar' ? (
            <BarChart {...commonProps}>
              <CartesianGrid strokeDasharray="3 3" stroke="var(--border-color)" />
              <XAxis dataKey="label" tick={{ fontSize: 10, fill: 'var(--text-muted)' }} />
              <YAxis tick={{ fontSize: 10, fill: 'var(--text-muted)' }} />
              <Tooltip contentStyle={{ background: 'var(--bg-card)', border: '1px solid var(--border-color)', fontSize: 11 }} />
              {block.series_keys.map((k, i) => <Bar key={k} dataKey={k} fill={CHART_COLORS[i % CHART_COLORS.length]} radius={[3, 3, 0, 0]} />)}
            </BarChart>
          ) : block.chart_type === 'area' ? (
            <AreaChart {...commonProps}>
              <CartesianGrid strokeDasharray="3 3" stroke="var(--border-color)" />
              <XAxis dataKey="label" tick={{ fontSize: 10, fill: 'var(--text-muted)' }} />
              <YAxis tick={{ fontSize: 10, fill: 'var(--text-muted)' }} />
              <Tooltip contentStyle={{ background: 'var(--bg-card)', border: '1px solid var(--border-color)', fontSize: 11 }} />
              {block.series_keys.map((k, i) => <Area key={k} dataKey={k} stroke={CHART_COLORS[i % CHART_COLORS.length]} fill={CHART_COLORS[i % CHART_COLORS.length]} fillOpacity={0.15} />)}
            </AreaChart>
          ) : (
            <LineChart {...commonProps}>
              <CartesianGrid strokeDasharray="3 3" stroke="var(--border-color)" />
              <XAxis dataKey="label" tick={{ fontSize: 10, fill: 'var(--text-muted)' }} />
              <YAxis tick={{ fontSize: 10, fill: 'var(--text-muted)' }} />
              <Tooltip contentStyle={{ background: 'var(--bg-card)', border: '1px solid var(--border-color)', fontSize: 11 }} />
              {block.series_keys.map((k, i) => <Line key={k} dataKey={k} stroke={CHART_COLORS[i % CHART_COLORS.length]} strokeWidth={2} dot={false} />)}
            </LineChart>
          )}
        </ResponsiveContainer>
      </div>
    </div>
  );
}

function MetricRenderer({ block }: { block: MetricBlockT }) {
  const positive = (block.delta_pct ?? 0) >= 0;
  return (
    <div style={{ background: 'var(--bg-card)', border: '1px solid var(--border-color)', borderRadius: 10, padding: 16, display: 'inline-flex', flexDirection: 'column', gap: 4, minWidth: 160 }}>
      <span style={{ fontSize: 9, fontWeight: 700, textTransform: 'uppercase', letterSpacing: '.08em', color: 'var(--text-muted)' }}>{block.label}</span>
      <span style={{ fontSize: 24, fontWeight: 800, color: 'var(--text-primary)', fontFamily: 'monospace' }}>
        {block.value.toLocaleString(undefined, { maximumFractionDigits: 2 })}
      </span>
      {block.delta_pct != null && (
        <span style={{ fontSize: 11, fontWeight: 700, color: positive ? 'var(--accent-green-text)' : 'var(--accent-red-text)' }}>
          {positive ? '▲' : '▼'} {Math.abs(block.delta_pct).toFixed(1)}%
        </span>
      )}
    </div>
  );
}

function FormRenderer({ block }: { block: FormBlockT }) {
  const [values, setValues] = useState<Record<string, string>>({});
  const [submitted, setSubmitted] = useState(false);

  const set = (key: string, v: string) => setValues(prev => ({ ...prev, [key]: v }));

  const missing = block.fields.filter(f => f.required && !values[f.key]);

  return (
    <div style={{ background: 'var(--bg-card)', border: '1px solid var(--border-color)', borderRadius: 10, padding: 16 }}>
      <BlockTitle>{block.title}</BlockTitle>
      <div style={{ display: 'flex', flexDirection: 'column', gap: 10, marginTop: 8 }}>
        {block.fields.map(f => <FormFieldInput key={f.key} field={f} value={values[f.key] || ''} onChange={v => set(f.key, v)} />)}
      </div>
      <button
        disabled={missing.length > 0 || submitted}
        onClick={() => setSubmitted(true)}
        style={{
          marginTop: 12, fontSize: 11, fontWeight: 700, padding: '7px 16px', borderRadius: 6, border: 'none',
          cursor: missing.length > 0 ? 'not-allowed' : 'pointer',
          background: submitted ? 'var(--bg-primary)' : missing.length > 0 ? 'var(--border-color)' : '#3B7FFF',
          color: submitted ? 'var(--text-muted)' : 'var(--ink-on-accent)',
        }}
      >
        {submitted ? 'Submitted' : `Submit (${block.submit_action_ref})`}
      </button>
    </div>
  );
}

function FormFieldInput({ field, value, onChange }: { field: FormField; value: string; onChange: (v: string) => void }) {
  const label = (
    <label style={{ fontSize: 10, fontWeight: 600, color: 'var(--text-secondary)' }}>
      {field.label}{field.required && <span style={{ color: 'var(--accent-red-text)' }}> *</span>}
    </label>
  );
  const inputStyle: React.CSSProperties = {
    background: 'var(--bg-primary)', border: '1px solid var(--border-color)', borderRadius: 6,
    color: 'var(--text-primary)', fontSize: 11, padding: '6px 10px', outline: 'none', fontFamily: 'inherit',
  };

  if (field.field_type === 'select' && field.options) {
    return (
      <div>
        {label}
        <select value={value} onChange={e => onChange(e.target.value)} style={{ ...inputStyle, width: '100%', marginTop: 3 }}>
          <option value="">Select...</option>
          {field.options.map(o => <option key={o} value={o}>{o}</option>)}
        </select>
      </div>
    );
  }
  if (field.field_type === 'boolean') {
    return (
      <label style={{ display: 'flex', alignItems: 'center', gap: 8, fontSize: 11, color: 'var(--text-secondary)' }}>
        <input type="checkbox" checked={value === 'true'} onChange={e => onChange(String(e.target.checked))} />
        {field.label}
      </label>
    );
  }
  return (
    <div>
      {label}
      <input
        type={field.field_type === 'number' ? 'number' : field.field_type === 'date' ? 'date' : 'text'}
        value={value}
        onChange={e => onChange(e.target.value)}
        style={{ ...inputStyle, width: '100%', marginTop: 3 }}
      />
    </div>
  );
}

function FileArtifactRenderer({ block }: { block: FileArtifactBlockT }) {
  return (
    <a href={block.download_url} target="_blank" rel="noreferrer"
      style={{ display: 'flex', alignItems: 'center', gap: 10, textDecoration: 'none', background: 'var(--bg-card)', border: '1px solid var(--border-color)', borderRadius: 10, padding: '12px 14px' }}>
      <span style={{ fontSize: 20 }}>⬇</span>
      <div style={{ flex: 1, minWidth: 0 }}>
        <div style={{ fontSize: 12, fontWeight: 700, color: 'var(--text-primary)', overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap' }}>{block.filename}</div>
        <div style={{ fontSize: 10, color: 'var(--text-muted)' }}>{block.tool_name} · {block.size_kb} KB</div>
      </div>
      <Badge variant="gray">{block.format}</Badge>
    </a>
  );
}

function TextRenderer({ block }: { block: TextBlockT }) {
  // Open Items #1: Voice interface, output half — real browser TTS
  // reading a text block aloud, the natural real consumer for
  // useVoiceOutput.ts (the input half already lives in
  // CommandPalette.tsx's mic button).
  const voice = useVoiceOutput();
  return (
    <div style={{ display: 'flex', alignItems: 'flex-start', gap: 8 }}>
      <div style={{ flex: 1, fontSize: 12, color: 'var(--text-secondary)', lineHeight: 1.5, whiteSpace: 'pre-wrap' }}>
        {block.content}
      </div>
      {voice.supported && (
        <button
          type="button"
          title={voice.speaking ? 'Stop reading aloud' : 'Read aloud'}
          aria-label={voice.speaking ? 'Stop reading aloud' : 'Read aloud'}
          onClick={() => voice.speaking ? voice.cancel() : voice.speak(block.content)}
          style={{ background: 'none', border: 'none', cursor: 'pointer', fontSize: 13, flexShrink: 0,
            color: voice.speaking ? 'var(--accent-blue-text)' : 'var(--text-muted)' }}
        >
          {voice.speaking ? '⏹' : '🔊'}
        </button>
      )}
    </div>
  );
}

function BlockTitle({ children }: { children: React.ReactNode }) {
  return <div style={{ fontSize: 11, fontWeight: 700, color: 'var(--text-primary)', marginBottom: 6 }}>{children}</div>;
}
