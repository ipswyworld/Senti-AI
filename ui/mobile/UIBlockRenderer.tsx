// ui/mobile/UIBlockRenderer.tsx
import React from 'react';
import { View, Text, StyleSheet, TouchableOpacity, Linking } from 'react-native';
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
    return (
      <View style={styles.emptyFeed}>
        <Text style={styles.emptyFeedText}>No blocks to render.</Text>
      </View>
    );
  }
  return (
    <View style={styles.feedContainer}>
      {blocks.map((block, idx) => (
        <UIBlockRenderer key={idx} block={block} />
      ))}
    </View>
  );
}

// Inline Sub-Renderer for Metric
function MetricRenderer({ label, value, delta_pct }: { label: string; value: number; delta_pct: number | null }) {
  const isPositive = delta_pct !== null && delta_pct >= 0;

  return (
    <View style={styles.metricContainer}>
      <Text style={styles.metricLabel}>{label}</Text>
      <Text style={styles.metricValue}>
        {value.toLocaleString(undefined, { maximumFractionDigits: 2 })}
      </Text>
      {delta_pct !== null && (
        <Text style={[styles.metricDelta, { color: isPositive ? '#16A34A' : '#DC2626' }]}>
          {isPositive ? '▲' : '▼'} {Math.abs(delta_pct).toFixed(1)}%
        </Text>
      )}
    </View>
  );
}

// Inline Sub-Renderer for FileArtifact
function FileArtifactRenderer({ block }: { block: any }) {
  const { tool_name, filename, format, size_kb, download_url } = block;

  const handleDownload = () => {
    Linking.openURL(download_url).catch(err =>
      console.error('An error occurred opening download URL:', err)
    );
  };

  return (
    <TouchableOpacity activeOpacity={0.8} onPress={handleDownload} style={styles.artifactCard}>
      <Text style={styles.artifactIcon}>💾</Text>
      <View style={styles.artifactInfo}>
        <Text style={styles.artifactFilename} numberOfLines={1}>
          {filename}
        </Text>
        <Text style={styles.artifactSubText}>
          {tool_name} · {size_kb} KB
        </Text>
      </View>
      <View style={styles.artifactBadge}>
        <Text style={styles.artifactBadgeText}>{format}</Text>
      </View>
    </TouchableOpacity>
  );
}

// Inline Sub-Renderer for Text
function TextRenderer({ content }: { content: string }) {
  return (
    <View style={styles.textContainer}>
      <Text style={styles.textBlock}>{content}</Text>
    </View>
  );
}

const styles = StyleSheet.create({
  feedContainer: {
    flexDirection: 'column',
    gap: 12,
    width: '100%',
  },
  emptyFeed: {
    padding: 24,
    alignItems: 'center',
    justifyContent: 'center',
    borderWidth: 1,
    borderColor: '#CBD5E1',
    borderRadius: 12,
    backgroundColor: '#F8FAFC',
    borderStyle: 'dashed',
  },
  emptyFeedText: {
    color: '#94A3B8',
    fontSize: 12,
  },
  metricContainer: {
    backgroundColor: '#ffffff',
    borderWidth: 1,
    borderColor: '#E2E8F0',
    borderRadius: 12,
    padding: 14,
    alignSelf: 'flex-start',
    minWidth: 150,
    marginVertical: 4,
  },
  metricLabel: {
    fontSize: 9,
    fontWeight: '700',
    color: '#64748B',
    textTransform: 'uppercase',
    letterSpacing: 0.5,
  },
  metricValue: {
    fontSize: 20,
    fontWeight: '800',
    color: '#1E293B',
    fontFamily: 'monospace',
    marginVertical: 2,
  },
  metricDelta: {
    fontSize: 10,
    fontWeight: '700',
  },
  artifactCard: {
    flexDirection: 'row',
    alignItems: 'center',
    backgroundColor: '#ffffff',
    borderWidth: 1,
    borderColor: '#E2E8F0',
    borderRadius: 12,
    padding: 12,
    marginVertical: 4,
  },
  artifactIcon: {
    fontSize: 18,
    marginRight: 10,
  },
  artifactInfo: {
    flex: 1,
  },
  artifactFilename: {
    fontSize: 12,
    fontWeight: '600',
    color: '#1E293B',
  },
  artifactSubText: {
    fontSize: 10,
    color: '#64748B',
    marginTop: 2,
  },
  artifactBadge: {
    backgroundColor: '#F1F5F9',
    paddingVertical: 2,
    paddingHorizontal: 6,
    borderRadius: 4,
  },
  artifactBadgeText: {
    fontSize: 9,
    fontWeight: '700',
    color: '#475569',
    textTransform: 'uppercase',
  },
  textContainer: {
    backgroundColor: '#F8FAFC',
    borderWidth: 1,
    borderColor: '#E2E8F0',
    borderRadius: 12,
    padding: 12,
    marginVertical: 4,
  },
  textBlock: {
    fontSize: 12,
    color: '#334155',
    lineHeight: 18,
  },
});
