// apps/web/personal/src/components/blocks/BlockRenderer.tsx
//
// Renders the structured `blocks` array core/api now attaches to chat
// replies (core/api/src/api/handlers/chat.rs SendMessageResponse.blocks /
// MessageResponse.blocks), matching the UIBlock union already defined in
// ui/web/types.ts. Today the only real producer is the FEE calculation
// engine (core/src/brain/pipeline.rs's FEE branch, which turns
// fee_result.calculations into a real `table` block) - everything else
// dispatches on `block.kind` and is ready for the market-data/generator
// tools planned next (Track A3-A5), but isn't fabricating output for
// kinds nothing produces yet.
//
// `chart` blocks additionally dispatch on `chart_style` ('simple' | not
// set -> Recharts; 'financial' -> TradingView's free public "Advanced
// Real-Time Chart" embed widget (TradingViewWidget.tsx), driven by the
// block's `symbol` field. TradingView's paid/licensed "Charting Library"
// npm package is NOT used here - we don't have that license. If a
// financial block has no `symbol`, or the widget script fails to load,
// TradingViewWidget falls back to the honest "not available yet"
// placeholder rather than rendering a broken/empty embed.

import {
  LineChart, Line, BarChart, Bar, PieChart, Pie, Cell,
  XAxis, YAxis, CartesianGrid, Tooltip, ResponsiveContainer, Legend,
} from 'recharts';
import { useState, type ReactNode } from 'react';
import { submitBlockAction } from '../../api';
import type { UIBlock } from '../../types';
import TradingViewWidget from './TradingViewWidget';

const PIE_COLORS = ['#3B7FFF', '#22C55E', '#F59E0B', '#EF4444', '#8B5CF6', '#14B8A6'];

type Block<K extends UIBlock['kind']> = Extract<UIBlock, { kind: K }>;

function BlockShell({ title, children }: { title?: string; children: ReactNode }) {
  return (
    <div className="mt-2 rounded-xl border border-borderColor bg-sidebar/40 p-3">
      {title && (
        <div className="text-[12px] font-medium text-textFaint mb-2">{title}</div>
      )}
      {children}
    </div>
  );
}

function TableBlockView({ block }: { block: Block<'table'> }) {
  const { title, columns = [], rows = [] } = block;
  return (
    <BlockShell title={title}>
      <div className="overflow-x-auto">
        <table className="w-full text-[13px] border-collapse">
          <thead>
            <tr>
              {columns.map((col) => (
                <th key={col} className="text-left font-medium text-textFaint px-2 py-1.5 border-b border-borderColor">
                  {col}
                </th>
              ))}
            </tr>
          </thead>
          <tbody>
            {rows.map((row, i) => (
              <tr key={i} className="hover:bg-sidebar/60">
                {columns.map((col) => (
                  <td key={col} className="px-2 py-1.5 border-b border-borderColor/50 text-text">
                    {String(row[col] ?? '')}
                  </td>
                ))}
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </BlockShell>
  );
}

function SpreadsheetBlockView({ block }: { block: Block<'spreadsheet'> }) {
  const { title, headers = [], cells = [] } = block;
  return (
    <BlockShell title={title}>
      <div className="overflow-x-auto">
        <table className="w-full text-[13px] border-collapse">
          <thead>
            <tr>
              {headers.map((h) => (
                <th key={h} className="text-left font-medium text-textFaint px-2 py-1.5 border-b border-borderColor">
                  {h}
                </th>
              ))}
            </tr>
          </thead>
          <tbody>
            {cells.map((row, i) => (
              <tr key={i} className="hover:bg-sidebar/60">
                {row.map((cell, j) => (
                  <td key={j} className="px-2 py-1.5 border-b border-borderColor/50 text-text">{cell}</td>
                ))}
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </BlockShell>
  );
}

function MetricBlockView({ block }: { block: Block<'metric'> }) {
  const { label, value, delta_pct } = block;
  const positive = typeof delta_pct === 'number' && delta_pct >= 0;
  return (
    <BlockShell>
      <div className="flex items-baseline gap-3">
        <div>
          <div className="text-[11px] text-textFaint">{label}</div>
          <div className="text-[22px] font-semibold text-text tabular-nums">{value}</div>
        </div>
        {typeof delta_pct === 'number' && (
          <span className={`text-[12px] font-medium ${positive ? 'text-emerald-500' : 'text-red-500'}`}>
            {positive ? '+' : ''}{delta_pct.toFixed(1)}%
          </span>
        )}
      </div>
    </BlockShell>
  );
}

function SimpleChartView({ block }: { block: Block<'chart'> }) {
  const { title, chart_type, series_keys = [], points = [] } = block;

  if (chart_type === 'pie') {
    const key = series_keys[0] || 'value';
    return (
      <BlockShell title={title}>
        <ResponsiveContainer width="100%" height={220}>
          <PieChart>
            <Pie data={points} dataKey={key} nameKey="label" outerRadius={80} label>
              {points.map((_, i) => (
                <Cell key={i} fill={PIE_COLORS[i % PIE_COLORS.length]} />
              ))}
            </Pie>
            <Tooltip />
          </PieChart>
        </ResponsiveContainer>
      </BlockShell>
    );
  }

  const ChartComponent = chart_type === 'bar' ? BarChart : LineChart;

  return (
    <BlockShell title={title}>
      <ResponsiveContainer width="100%" height={220}>
        <ChartComponent data={points}>
          <CartesianGrid strokeDasharray="3 3" opacity={0.15} />
          <XAxis dataKey="label" tick={{ fontSize: 11 }} />
          <YAxis tick={{ fontSize: 11 }} />
          <Tooltip />
          {series_keys.length > 1 && <Legend wrapperStyle={{ fontSize: 11 }} />}
          {series_keys.map((key, i) => {
            const color = PIE_COLORS[i % PIE_COLORS.length];
            return chart_type === 'bar'
              ? <Bar key={key} dataKey={key} stroke={color} fill={color} />
              : <Line key={key} type="monotone" dataKey={key} stroke={color} fill={color} />;
          })}
        </ChartComponent>
      </ResponsiveContainer>
    </BlockShell>
  );
}

function ChartBlockView({ block }: { block: Block<'chart'> }) {
  // chart_style is optional today - absence means 'simple' (Recharts).
  // 'financial' renders the real TradingView public widget embed when
  // the block carries a `symbol`; TradingViewWidget itself falls back to
  // an honest placeholder if `symbol` is missing or the embed fails.
  if (block.chart_style === 'financial') {
    return (
      <BlockShell title={block.title}>
        <TradingViewWidget symbol={block.symbol} height={220} />
      </BlockShell>
    );
  }
  return <SimpleChartView block={block} />;
}

function FileArtifactBlockView({ block }: { block: Block<'file_artifact'> }) {
  const { tool_name, filename, format, size_kb, download_url } = block;
  return (
    <BlockShell>
      <a
        href={download_url}
        download={filename}
        className="flex items-center gap-3 rounded-lg border border-borderColor px-3 py-2 hover:bg-sidebar/60 transition-colors no-underline"
      >
        <div className="w-8 h-8 rounded-md bg-primary/10 flex items-center justify-center text-[11px] font-semibold text-primary-dark uppercase">
          {format?.slice(0, 3) || 'file'}
        </div>
        <div className="flex-1 min-w-0">
          <div className="text-[13px] text-text truncate">{filename}</div>
          <div className="text-[11px] text-textFaint">{tool_name} · {size_kb} KB</div>
        </div>
      </a>
    </BlockShell>
  );
}

function FormBlockView({ block }: { block: Block<'form'> }) {
  const { title, fields = [], submit_action_ref } = block;
  const [values, setValues] = useState<Record<string, string | boolean>>({});
  const [status, setStatus] = useState<'idle' | 'submitting' | 'done' | 'error'>('idle');

  const setField = (key: string, val: string | boolean) => setValues((v) => ({ ...v, [key]: val }));

  const submit = async () => {
    setStatus('submitting');
    try {
      await submitBlockAction(submit_action_ref, values);
      setStatus('done');
    } catch {
      setStatus('error');
    }
  };

  return (
    <BlockShell title={title}>
      <div className="flex flex-col gap-2">
        {fields.map((f) => (
          <label key={f.key} className="text-[12px] text-textFaint">
            {f.label}{f.required && ' *'}
            {f.field_type === 'select' ? (
              <select
                className="mt-1 w-full bg-bg border border-borderColor rounded-md px-2 py-1.5 text-[13px] text-text"
                onChange={(e) => setField(f.key, e.target.value)}
              >
                <option value="">Select…</option>
                {(f.options || []).map((o) => <option key={o} value={o}>{o}</option>)}
              </select>
            ) : f.field_type === 'boolean' ? (
              <input
                type="checkbox"
                className="ml-2"
                onChange={(e) => setField(f.key, e.target.checked)}
              />
            ) : (
              <input
                type={f.field_type === 'number' ? 'number' : f.field_type === 'date' ? 'date' : 'text'}
                className="mt-1 w-full bg-bg border border-borderColor rounded-md px-2 py-1.5 text-[13px] text-text"
                onChange={(e) => setField(f.key, e.target.value)}
              />
            )}
          </label>
        ))}
        <button
          type="button"
          onClick={submit}
          disabled={status === 'submitting' || status === 'done'}
          className="btn-primary !py-1.5 !px-3 text-[12.5px] self-start mt-1 disabled:opacity-50"
        >
          {status === 'submitting' ? 'Submitting…' : status === 'done' ? 'Submitted' : 'Submit'}
        </button>
        {status === 'error' && (
          <div className="text-[11.5px] text-red-500">Couldn't submit — please try again.</div>
        )}
      </div>
    </BlockShell>
  );
}

export default function BlockRenderer({ blocks }: { blocks?: UIBlock[] | null }) {
  if (!blocks || blocks.length === 0) return null;
  return (
    <>
      {blocks.map((block, i) => {
        switch (block.kind) {
          case 'table': return <TableBlockView key={i} block={block} />;
          case 'spreadsheet': return <SpreadsheetBlockView key={i} block={block} />;
          case 'metric': return <MetricBlockView key={i} block={block} />;
          case 'chart': return <ChartBlockView key={i} block={block} />;
          case 'file_artifact': return <FileArtifactBlockView key={i} block={block} />;
          case 'form': return <FormBlockView key={i} block={block} />;
          default: return null; // 'text' blocks and any unrecognized kind: the surrounding message text already covers it
        }
      })}
    </>
  );
}
