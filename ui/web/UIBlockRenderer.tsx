// ui/web/UIBlockRenderer.tsx
import React from 'react';
import { UIBlock } from './types';
import { TableBlock } from './TableBlock';
import { ChartBlock } from './ChartBlock';
import { FormBlock } from './FormBlock';
import { SpreadsheetBlock } from './SpreadsheetBlock';

export function UIBlockRenderer({ block }: { block: UIBlock }) {
  switch (block.kind) {
    case 'table':
      return <TableBlock block={block} />;
    case 'chart':
      return <ChartBlock block={block} />;
    case 'form':
      return <FormBlock block={block} />;
    case 'spreadsheet':
      return <SpreadsheetBlock block={block} />;
    case 'metric':
      return <MetricRenderer label={block.label} value={block.value} delta_pct={block.delta_pct} />;
    case 'file_artifact':
      return <FileArtifactRenderer block={block} />;
    case 'text':
      return <TextRenderer content={block.content} />;
    default:
      return null;
  }
}

export function UIBlockFeed({ blocks }: { blocks: UIBlock[] }) {
  if (!blocks || blocks.length === 0) {
    return <div style={styles.emptyFeed}>No blocks to render.</div>;
  }
  return (
    <div style={styles.feedContainer}>
      {blocks.map((block, idx) => (
        <UIBlockRenderer key={idx} block={block} />
      ))}
    </div>
  );
}

// Inline Sub-Renderer for Metric
function MetricRenderer({ label, value, delta_pct }: { label: string; value: number; delta_pct: number | null }) {
  const isPositive = delta_pct !== null && delta_pct >= 0;

  return (
    <div style={styles.metricContainer}>
      <span style={styles.metricLabel}>{label}</span>
      <span style={styles.metricValue}>
        {value.toLocaleString(undefined, { maximumFractionDigits: 2 })}
      </span>
      {delta_pct !== null && (
        <span
          style={{
            ...styles.metricDelta,
            color: isPositive ? '#16A34A' : '#DC2626',
          }}
        >
          {isPositive ? '▲' : '▼'} {Math.abs(delta_pct).toFixed(1)}%
        </span>
      )}
    </div>
  );
}

// Inline Sub-Renderer for FileArtifact
function FileArtifactRenderer({ block }: { block: any }) {
  const { tool_name, filename, format, size_kb, download_url } = block;
  return (
    <a href={download_url} target="_blank" rel="noopener noreferrer" style={styles.artifactCard}>
      <span style={styles.artifactIcon}>💾</span>
      <div style={styles.artifactInfo}>
        <div style={styles.artifactFilename}>{filename}</div>
        <div style={styles.artifactSubText}>
          {tool_name} · {size_kb} KB
        </div>
      </div>
      <span style={styles.artifactBadge}>{format}</span>
    </a>
  );
}

// Inline Sub-Renderer for Text
function TextRenderer({ content }: { content: string }) {
  return <div style={styles.textBlock}>{content}</div>;
}

const styles = {
  feedContainer: {
    display: 'flex',
    flexDirection: 'column' as const,
    gap: '16px',
    width: '100%',
  },
  emptyFeed: {
    padding: '24px',
    textAlign: 'center' as const,
    color: '#94A3B8',
    fontSize: '13px',
    border: '1px dashed #CBD5E1',
    borderRadius: '12px',
    background: '#F8FAFC',
  },
  metricContainer: {
    fontFamily: 'system-ui, -apple-system, sans-serif',
    background: '#ffffff',
    border: '1px solid #E2E8F0',
    borderRadius: '12px',
    padding: '16px',
    display: 'inline-flex',
    flexDirection: 'column' as const,
    gap: '4px',
    minWidth: '160px',
    boxShadow: '0 2px 8px rgba(0,0,0,0.04)',
    margin: '6px 0',
  },
  metricLabel: {
    fontSize: '10px',
    fontWeight: '700',
    textTransform: 'uppercase' as const,
    letterSpacing: '.06em',
    color: '#64748B',
  },
  metricValue: {
    fontSize: '22px',
    fontWeight: '800',
    color: '#1E293B',
    fontFamily: 'monospace',
  },
  metricDelta: {
    fontSize: '11px',
    fontWeight: '700',
    display: 'flex',
    alignItems: 'center',
    gap: '2px',
  },
  artifactCard: {
    fontFamily: 'system-ui, -apple-system, sans-serif',
    display: 'flex',
    alignItems: 'center',
    gap: '12px',
    textDecoration: 'none',
    background: '#ffffff',
    border: '1px solid #E2E8F0',
    borderRadius: '12px',
    padding: '12px 16px',
    boxShadow: '0 2px 8px rgba(0,0,0,0.04)',
    cursor: 'pointer',
    color: 'inherit',
    margin: '6px 0',
    transition: 'border-color 0.2s',
  },
  artifactIcon: {
    fontSize: '20px',
  },
  artifactInfo: {
    flex: 1,
    minWidth: 0,
  },
  artifactFilename: {
    fontSize: '13px',
    fontWeight: '600',
    color: '#1E293B',
    overflow: 'hidden',
    textOverflow: 'ellipsis',
    whiteSpace: 'nowrap' as const,
  },
  artifactSubText: {
    fontSize: '11px',
    color: '#64748B',
    marginTop: '2px',
  },
  artifactBadge: {
    fontSize: '10px',
    fontWeight: '700',
    textTransform: 'uppercase' as const,
    backgroundColor: '#F1F5F9',
    color: '#475569',
    padding: '3px 8px',
    borderRadius: '4px',
  },
  textBlock: {
    fontFamily: 'system-ui, -apple-system, sans-serif',
    fontSize: '13px',
    color: '#334155',
    lineHeight: '1.6',
    whiteSpace: 'pre-wrap' as const,
    backgroundColor: '#F8FAFC',
    border: '1px solid #E2E8F0',
    borderRadius: '12px',
    padding: '14px 18px',
    margin: '6px 0',
  },
};
