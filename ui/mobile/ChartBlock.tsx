// ui/mobile/ChartBlock.tsx
import React, { useState } from 'react';
import { View, Text, StyleSheet, TouchableOpacity, ScrollView } from 'react-native';
import { ChartBlockData } from './types';

const COLORS = ['#3B7FFF', '#00C896', '#F5A000', '#FF3858', '#9D6BFF', '#FF8E3C', '#24D2F0'];

export function ChartBlock({ block }: { block: ChartBlockData }) {
  const { title, chart_type, series_keys, points } = block;
  const [activeSeries, setActiveSeries] = useState<string[]>(series_keys);
  const [selectedIdx, setSelectedIdx] = useState<number | null>(null);

  const toggleSeries = (key: string) => {
    if (activeSeries.includes(key)) {
      if (activeSeries.length > 1) {
        setActiveSeries(activeSeries.filter(k => k !== key));
      }
    } else {
      setActiveSeries([...activeSeries, key]);
    }
  };

  if (!points || points.length === 0) {
    return (
      <View style={styles.container}>
        <Text style={styles.title}>{title}</Text>
        <Text style={styles.emptyText}>No data available</Text>
      </View>
    );
  }

  // Calculate values
  const activeKeys = activeSeries;
  let maxVal = 1;
  let minVal = 0;

  points.forEach(p => {
    activeKeys.forEach(k => {
      const val = Number(p[k]);
      if (!isNaN(val)) {
        if (val > maxVal) maxVal = val;
        if (val < minVal) minVal = val;
      }
    });
  });
  maxVal = maxVal * 1.1;

  const chartHeight = 160;

  const renderBarChart = () => {
    const numPoints = points.length;
    const numSeries = activeKeys.length;

    return (
      <View style={styles.chartArea}>
        <ScrollView horizontal showsHorizontalScrollIndicator={false} contentContainerStyle={styles.scrollContainer}>
          {points.map((p, pIdx) => {
            const label = String(p.label || p.name || pIdx);
            const isSelected = selectedIdx === pIdx;

            return (
              <TouchableOpacity
                key={pIdx}
                activeOpacity={0.8}
                onPress={() => setSelectedIdx(isSelected ? null : pIdx)}
                style={[styles.barGroupWrapper, isSelected && styles.selectedGroup]}
              >
                <View style={[styles.barGroupContainer, { height: chartHeight }]}>
                  {activeKeys.map((key, sIdx) => {
                    const color = COLORS[sIdx % COLORS.length];
                    const val = Number(p[key] || 0);
                    const pct = Math.max((val - minVal) / (maxVal - minVal), 0.05); // min 5% height to be visible
                    const barH = pct * chartHeight;

                    return (
                      <View
                        key={key}
                        style={[
                          styles.bar,
                          {
                            height: barH,
                            backgroundColor: color,
                            width: numSeries > 1 ? 12 : 24,
                          },
                        ]}
                      />
                    );
                  })}
                </View>
                <Text style={styles.axisLabel} numberOfLines={1}>
                  {label}
                </Text>
              </TouchableOpacity>
            );
          })}
        </ScrollView>
      </View>
    );
  };

  const renderLineChart = () => {
    return (
      <View style={styles.chartArea}>
        <ScrollView horizontal showsHorizontalScrollIndicator={false} contentContainerStyle={styles.scrollContainer}>
          {points.map((p, pIdx) => {
            const label = String(p.label || p.name || pIdx);
            const isSelected = selectedIdx === pIdx;

            return (
              <TouchableOpacity
                key={pIdx}
                activeOpacity={0.8}
                onPress={() => setSelectedIdx(isSelected ? null : pIdx)}
                style={[styles.lineColumnWrapper, isSelected && styles.selectedGroup]}
              >
                <View style={[styles.lineContainer, { height: chartHeight }]}>
                  {/* Vertical grid line */}
                  <View style={styles.verticalGridLine} />

                  {activeKeys.map((key, sIdx) => {
                    const color = COLORS[sIdx % COLORS.length];
                    const val = Number(p[key] || 0);
                    const pct = Math.max((val - minVal) / (maxVal - minVal), 0);
                    const dotBottom = pct * (chartHeight - 16); // padding for dot size

                    return (
                      <View
                        key={key}
                        style={[
                          styles.lineDot,
                          {
                            bottom: dotBottom,
                            backgroundColor: color,
                            borderColor: '#ffffff',
                          },
                        ]}
                      />
                    );
                  })}
                </View>
                <Text style={styles.axisLabel} numberOfLines={1}>
                  {label}
                </Text>
              </TouchableOpacity>
            );
          })}
        </ScrollView>
      </View>
    );
  };

  const renderPieChart = () => {
    const key = activeKeys[0] || (points[0] ? Object.keys(points[0]).find(k => typeof points[0][k] === 'number') : null);
    if (!key) return <Text style={styles.emptyText}>No numeric data</Text>;

    const dataSlices = points.map((p, idx) => {
      const val = Number(p[key] || p.value || 0);
      return {
        label: String(p.label || p.name || `Slice ${idx + 1}`),
        value: isNaN(val) ? 0 : val,
        color: COLORS[idx % COLORS.length],
      };
    });

    const total = dataSlices.reduce((sum, s) => sum + s.value, 0);
    if (total === 0) return <Text style={styles.emptyText}>Total is zero</Text>;

    return (
      <View style={styles.pieContainer}>
        {/* Proportional Segmented Progress Bar */}
        <View style={styles.segmentedBar}>
          {dataSlices.map((slice, idx) => {
            const widthPct = total > 0 ? (slice.value / total) * 100 : 0;
            if (widthPct === 0) return null;

            return (
              <View
                key={idx}
                style={[
                  styles.segment,
                  {
                    width: `${widthPct}%`,
                    backgroundColor: slice.color,
                  },
                ]}
              />
            );
          })}
        </View>

        {/* Legend listing values and percents */}
        <View style={styles.pieLegendList}>
          {dataSlices.map((slice, idx) => (
            <View key={idx} style={styles.pieLegendRow}>
              <View style={[styles.legendDot, { backgroundColor: slice.color }]} />
              <Text style={styles.pieLegendText} numberOfLines={1}>
                {slice.label}: <Text style={styles.boldText}>{slice.value}</Text> ({((slice.value / total) * 100).toFixed(1)}%)
              </Text>
            </View>
          ))}
        </View>
      </View>
    );
  };

  return (
    <View style={styles.container}>
      <Text style={styles.title}>{title}</Text>

      {/* Series Filter Toggles */}
      {chart_type !== 'pie' && (
        <ScrollView horizontal showsHorizontalScrollIndicator={false} contentContainerStyle={styles.legendScroll}>
          {series_keys.map((key, idx) => {
            const isVisible = activeSeries.includes(key);
            const color = COLORS[idx % COLORS.length];

            return (
              <TouchableOpacity
                key={key}
                onPress={() => toggleSeries(key)}
                style={[
                  styles.legendBtn,
                  { borderColor: color, opacity: isVisible ? 1 : 0.4 },
                ]}
              >
                <View style={[styles.legendDot, { backgroundColor: color }]} />
                <Text style={styles.legendBtnText}>{key}</Text>
              </TouchableOpacity>
            );
          })}
        </ScrollView>
      )}

      {/* Render Chart Body */}
      {chart_type === 'pie'
        ? renderPieChart()
        : chart_type === 'bar'
        ? renderBarChart()
        : renderLineChart()}

      {/* Display detail overlay when a point is pressed */}
      {chart_type !== 'pie' && selectedIdx !== null && points[selectedIdx] && (
        <View style={styles.detailBox}>
          <Text style={styles.detailTitle}>
            {String(points[selectedIdx].label || points[selectedIdx].name || `Item ${selectedIdx + 1}`)}
          </Text>
          {activeKeys.map((key, idx) => (
            <View key={key} style={styles.detailRow}>
              <View style={[styles.legendDot, { backgroundColor: COLORS[idx % COLORS.length], width: 6, height: 6 }]} />
              <Text style={styles.detailText}>
                {key}: <Text style={styles.boldText}>{points[selectedIdx][key]}</Text>
              </Text>
            </View>
          ))}
        </View>
      )}
    </View>
  );
}

const styles = StyleSheet.create({
  container: {
    backgroundColor: '#ffffff',
    borderWidth: 1,
    borderColor: '#E2E8F0',
    borderRadius: 12,
    padding: 16,
    marginVertical: 6,
  },
  title: {
    fontSize: 14,
    fontWeight: '700',
    color: '#1E293B',
    marginBottom: 8,
  },
  emptyText: {
    textAlign: 'center',
    color: '#94A3B8',
    fontSize: 12,
    paddingVertical: 30,
  },
  legendScroll: {
    flexDirection: 'row',
    gap: 6,
    marginBottom: 12,
  },
  legendBtn: {
    flexDirection: 'row',
    alignItems: 'center',
    borderWidth: 1,
    borderRadius: 16,
    paddingVertical: 4,
    paddingHorizontal: 10,
    backgroundColor: '#F8FAFC',
    marginRight: 6,
  },
  legendDot: {
    width: 8,
    height: 8,
    borderRadius: 4,
    marginRight: 6,
  },
  legendBtnText: {
    fontSize: 10,
    fontWeight: '600',
    color: '#475569',
  },
  chartArea: {
    height: 190,
    flexDirection: 'row',
    alignItems: 'flex-end',
  },
  scrollContainer: {
    flexDirection: 'row',
    alignItems: 'flex-end',
    paddingBottom: 8,
    paddingHorizontal: 8,
  },
  barGroupWrapper: {
    alignItems: 'center',
    marginHorizontal: 10,
    padding: 4,
    borderRadius: 6,
  },
  lineColumnWrapper: {
    alignItems: 'center',
    marginHorizontal: 12,
    padding: 4,
    borderRadius: 6,
    minWidth: 40,
  },
  selectedGroup: {
    backgroundColor: '#F1F5F9',
  },
  barGroupContainer: {
    flexDirection: 'row',
    alignItems: 'flex-end',
    gap: 2,
  },
  bar: {
    borderTopLeftRadius: 3,
    borderTopRightRadius: 3,
  },
  lineContainer: {
    width: '100%',
    position: 'relative',
    alignItems: 'center',
  },
  verticalGridLine: {
    position: 'absolute',
    left: '50%',
    width: 1,
    height: '100%',
    backgroundColor: '#E2E8F0',
  },
  lineDot: {
    position: 'absolute',
    width: 10,
    height: 10,
    borderRadius: 5,
    borderWidth: 2,
    transform: [{ translateX: 0 }],
  },
  axisLabel: {
    fontSize: 9,
    color: '#64748B',
    marginTop: 6,
    maxWidth: 60,
    textAlign: 'center',
  },
  pieContainer: {
    paddingVertical: 8,
  },
  segmentedBar: {
    height: 16,
    flexDirection: 'row',
    borderRadius: 8,
    overflow: 'hidden',
    backgroundColor: '#E2E8F0',
    marginBottom: 14,
  },
  segment: {
    height: '100%',
  },
  pieLegendList: {
    flexDirection: 'column',
    gap: 6,
  },
  pieLegendRow: {
    flexDirection: 'row',
    alignItems: 'center',
  },
  pieLegendText: {
    fontSize: 11,
    color: '#334155',
  },
  boldText: {
    fontWeight: '700',
  },
  detailBox: {
    backgroundColor: '#0F172A',
    borderRadius: 8,
    padding: 10,
    marginTop: 10,
  },
  detailTitle: {
    color: '#ffffff',
    fontSize: 11,
    fontWeight: '700',
    marginBottom: 4,
  },
  detailRow: {
    flexDirection: 'row',
    alignItems: 'center',
    marginVertical: 2,
  },
  detailText: {
    color: '#CBD5E1',
    fontSize: 11,
  },
});
