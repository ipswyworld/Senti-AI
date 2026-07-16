// ui/web/ChartBlock.tsx
import React, { useState } from 'react';
import { ChartBlockData } from './types';

const COLORS = ['#3B7FFF', '#00C896', '#F5A000', '#FF3858', '#9D6BFF', '#FF8E3C', '#24D2F0'];

export function ChartBlock({ block }: { block: ChartBlockData }) {
  const { title, chart_type, series_keys, points } = block;
  const [activeSeries, setActiveSeries] = useState<string[]>(series_keys);
  const [hoveredIdx, setHoveredIdx] = useState<number | null>(null);
  const [hoveredPieIdx, setHoveredPieIdx] = useState<number | null>(null);

  // Toggle series visibility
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
      <div style={styles.container}>
        <h4 style={styles.title}>{title}</h4>
        <div style={styles.empty}>No data available for chart</div>
      </div>
    );
  }

  // Dimensions
  const width = 600;
  const height = 300;
  const padding = { top: 20, right: 30, bottom: 40, left: 50 };

  // Calculate scales for Bar / Line
  const getChartData = () => {
    // Find numeric value key in points if not explicitly specified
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

    // Add padding to max val
    maxVal = maxVal * 1.1;
    return { activeKeys, maxVal, minVal };
  };

  const { activeKeys, maxVal, minVal } = getChartData();

  const chartWidth = width - padding.left - padding.right;
  const chartHeight = height - padding.top - padding.bottom;

  const getX = (index: number) => {
    if (points.length <= 1) return padding.left + chartWidth / 2;
    return padding.left + (index / (points.length - 1)) * chartWidth;
  };

  const getY = (val: number) => {
    const range = maxVal - minVal;
    if (range === 0) return padding.top + chartHeight / 2;
    const pct = (val - minVal) / range;
    return padding.top + chartHeight - pct * chartHeight;
  };

  // Pie chart calculation
  const renderPieChart = () => {
    // For pie, we usually take the first active key across all points, or values of keys for points[0]
    // Let's take the first active key and slice it by points
    const key = activeKeys[0] || (points[0] ? Object.keys(points[0]).find(k => typeof points[0][k] === 'number') : null);
    if (!key) return <div style={styles.empty}>No numeric keys found for pie chart</div>;

    const dataSlices = points.map((p, idx) => {
      const val = Number(p[key] || p.value || 0);
      return {
        label: String(p.label || p.name || `Slice ${idx + 1}`),
        value: isNaN(val) ? 0 : val,
        color: COLORS[idx % COLORS.length]
      };
    });

    const total = dataSlices.reduce((sum, s) => sum + s.value, 0);
    if (total === 0) return <div style={styles.empty}>Total value is 0</div>;

    const cx = width / 2;
    const cy = height / 2 - 10;
    const r = 90;

    let accumulatedAngle = -Math.PI / 2; // Start from top

    return (
      <div style={{ display: 'flex', flexDirection: 'column', alignItems: 'center' }}>
        <svg width={width} height={height - 40} style={{ overflow: 'visible' }}>
          {dataSlices.map((slice, idx) => {
            if (slice.value === 0) return null;
            const angle = (slice.value / total) * 360;
            const angleRad = (slice.value / total) * 2 * Math.PI;

            // Coordinates
            const x1 = cx + r * Math.cos(accumulatedAngle);
            const y1 = cy + r * Math.sin(accumulatedAngle);

            const endAngle = accumulatedAngle + angleRad;
            const x2 = cx + r * Math.cos(endAngle);
            const y2 = cy + r * Math.sin(endAngle);

            const largeArcFlag = angle > 180 ? 1 : 0;

            const pathData = `
              M ${cx} ${cy}
              L ${x1} ${y1}
              A ${r} ${r} 0 ${largeArcFlag} 1 ${x2} ${y2}
              Z
            `;

            const isHovered = hoveredPieIdx === idx;
            const transform = isHovered ? `translate(${Math.cos(accumulatedAngle + angleRad / 2) * 8}px, ${Math.sin(accumulatedAngle + angleRad / 2) * 8}px)` : 'none';

            const originalAccumulated = accumulatedAngle;
            accumulatedAngle = endAngle;

            return (
              <g key={idx}>
                <path
                  d={pathData}
                  fill={slice.color}
                  stroke="#ffffff"
                  strokeWidth={2}
                  style={{ transition: 'transform 0.2s ease', transform, cursor: 'pointer' }}
                  onMouseEnter={() => setHoveredPieIdx(idx)}
                  onMouseLeave={() => setHoveredPieIdx(null)}
                />
              </g>
            );
          })}
        </svg>

        {/* Legend / Info */}
        <div style={styles.pieLegendContainer}>
          {dataSlices.map((slice, idx) => (
            <div
              key={idx}
              style={{
                ...styles.pieLegendItem,
                opacity: hoveredPieIdx === null || hoveredPieIdx === idx ? 1 : 0.6,
                transform: hoveredPieIdx === idx ? 'scale(1.05)' : 'scale(1)'
              }}
              onMouseEnter={() => setHoveredPieIdx(idx)}
              onMouseLeave={() => setHoveredPieIdx(null)}
            >
              <span style={{ ...styles.legendDot, backgroundColor: slice.color }} />
              <span style={styles.legendText}>
                {slice.label}: <strong>{slice.value}</strong> ({((slice.value / total) * 100).toFixed(1)}%)
              </span>
            </div>
          ))}
        </div>
      </div>
    );
  };

  const renderCartesianGrid = () => {
    const ticks = 4;
    const gridLines = [];
    for (let i = 0; i <= ticks; i++) {
      const val = minVal + (i / ticks) * (maxVal - minVal);
      const y = getY(val);
      gridLines.push(
        <g key={i}>
          <line
            x1={padding.left}
            y1={y}
            x2={width - padding.right}
            y2={y}
            stroke="#E2E8F0"
            strokeDasharray="3,3"
          />
          <text
            x={padding.left - 10}
            y={y + 4}
            textAnchor="end"
            style={styles.axisLabel}
          >
            {val.toFixed(0)}
          </text>
        </g>
      );
    }
    return gridLines;
  };

  const renderXAxis = () => {
    return points.map((p, idx) => {
      // Don't clutter X-axis if there are many points
      const step = Math.ceil(points.length / 8);
      if (idx % step !== 0 && idx !== points.length - 1) return null;

      const x = getX(idx);
      const label = String(p.label || p.name || idx);

      return (
        <text
          key={idx}
          x={x}
          y={height - padding.bottom + 20}
          textAnchor="middle"
          style={styles.axisLabel}
        >
          {label}
        </text>
      );
    });
  };

  const renderLineChart = () => {
    return (
      <svg width={width} height={height} style={{ overflow: 'visible' }}>
        {renderCartesianGrid()}
        {renderXAxis()}

        {/* Lines */}
        {activeKeys.map((key, seriesIdx) => {
          const color = COLORS[seriesIdx % COLORS.length];
          const pathPoints = points.map((p, idx) => {
            const val = Number(p[key]);
            return `${getX(idx)},${getY(isNaN(val) ? 0 : val)}`;
          });

          const pathD = `M ${pathPoints.join(' L ')}`;

          return (
            <path
              key={key}
              d={pathD}
              fill="none"
              stroke={color}
              strokeWidth={2.5}
              strokeLinecap="round"
              strokeLinejoin="round"
            />
          );
        })}

        {/* Hover detection bars / overlay */}
        {points.map((p, idx) => {
          const x = getX(idx);
          return (
            <g key={idx}>
              <line
                x1={x}
                y1={padding.top}
                x2={x}
                y2={height - padding.bottom}
                stroke={hoveredIdx === idx ? '#3B7FFF' : 'transparent'}
                strokeWidth={hoveredIdx === idx ? 1.5 : 1}
                strokeDasharray="4,4"
              />
              {/* Invisible interactive strip */}
              <rect
                x={x - (chartWidth / points.length) / 2}
                y={padding.top}
                width={chartWidth / points.length}
                height={chartHeight}
                fill="transparent"
                style={{ cursor: 'pointer' }}
                onMouseEnter={() => setHoveredIdx(idx)}
                onMouseLeave={() => setHoveredIdx(null)}
              />
            </g>
          );
        })}

        {/* Dots on hover */}
        {hoveredIdx !== null && activeKeys.map((key, seriesIdx) => {
          const color = COLORS[seriesIdx % COLORS.length];
          const val = Number(points[hoveredIdx][key]);
          if (isNaN(val)) return null;
          return (
            <circle
              key={key}
              cx={getX(hoveredIdx)}
              cy={getY(val)}
              r={5}
              fill={color}
              stroke="#ffffff"
              strokeWidth={2}
            />
          );
        })}
      </svg>
    );
  };

  const renderBarChart = () => {
    const numPoints = points.length;
    const numSeries = activeKeys.length;
    const groupWidth = (chartWidth / numPoints) * 0.75;
    const barWidth = groupWidth / numSeries;

    return (
      <svg width={width} height={height} style={{ overflow: 'visible' }}>
        {renderCartesianGrid()}
        {renderXAxis()}

        {points.map((p, idx) => {
          const xCenter = getX(idx);
          const xStart = xCenter - groupWidth / 2;

          return (
            <g key={idx}>
              {activeKeys.map((key, seriesIdx) => {
                const color = COLORS[seriesIdx % COLORS.length];
                const val = Number(p[key]);
                const y = getY(isNaN(val) ? 0 : val);
                const barHeight = height - padding.bottom - y;

                return (
                  <rect
                    key={key}
                    x={xStart + seriesIdx * barWidth}
                    y={y}
                    width={Math.max(barWidth - 1, 1)}
                    height={Math.max(barHeight, 0)}
                    fill={color}
                    opacity={hoveredIdx === null || hoveredIdx === idx ? 1 : 0.6}
                    rx={2}
                    ry={2}
                    onMouseEnter={() => setHoveredIdx(idx)}
                    onMouseLeave={() => setHoveredIdx(null)}
                    style={{ transition: 'opacity 0.2s ease', cursor: 'pointer' }}
                  />
                );
              })}
            </g>
          );
        })}
      </svg>
    );
  };

  return (
    <div style={styles.container}>
      <h4 style={styles.title}>{title}</h4>

      {/* Series Toggles (Legends) */}
      {chart_type !== 'pie' && (
        <div style={styles.legendContainer}>
          {series_keys.map((key, idx) => {
            const isVisible = activeSeries.includes(key);
            const color = COLORS[idx % COLORS.length];
            return (
              <button
                key={key}
                onClick={() => toggleSeries(key)}
                style={{
                  ...styles.legendBtn,
                  opacity: isVisible ? 1 : 0.4,
                  borderColor: color,
                }}
              >
                <span style={{ ...styles.legendDot, backgroundColor: color }} />
                <span>{key}</span>
              </button>
            );
          })}
        </div>
      )}

      {/* Main Chart Body */}
      <div style={styles.chartWrapper}>
        {chart_type === 'pie'
          ? renderPieChart()
          : chart_type === 'bar'
          ? renderBarChart()
          : renderLineChart()}

        {/* Hover Tooltip (Bar/Line) */}
        {chart_type !== 'pie' && hoveredIdx !== null && (
          <div
            style={{
              ...styles.tooltip,
              left: getX(hoveredIdx) + 15 > width - 130 ? getX(hoveredIdx) - 150 : getX(hoveredIdx) + 15,
              top: 50,
            }}
          >
            <div style={styles.tooltipLabel}>
              {String(points[hoveredIdx].label || points[hoveredIdx].name || `Item ${hoveredIdx + 1}`)}
            </div>
            {activeKeys.map((key, idx) => (
              <div key={key} style={styles.tooltipValRow}>
                <span style={{ ...styles.legendDot, backgroundColor: COLORS[idx % COLORS.length] }} />
                <span>{key}: <strong>{points[hoveredIdx][key]}</strong></span>
              </div>
            ))}
          </div>
        )}
      </div>
    </div>
  );
}

const styles = {
  container: {
    fontFamily: 'system-ui, -apple-system, sans-serif',
    background: '#ffffff',
    border: '1px solid #E2E8F0',
    borderRadius: '12px',
    padding: '18px',
    boxShadow: '0 2px 8px rgba(0,0,0,0.04)',
    margin: '12px 0',
  },
  title: {
    margin: '0 0 10px 0',
    fontSize: '15px',
    fontWeight: '700',
    color: '#1E293B',
  },
  legendContainer: {
    display: 'flex',
    flexWrap: 'wrap' as const,
    gap: '8px',
    marginBottom: '15px',
  },
  legendBtn: {
    display: 'flex',
    alignItems: 'center',
    gap: '6px',
    fontSize: '11px',
    fontWeight: '600',
    padding: '4px 10px',
    borderRadius: '20px',
    border: '1px solid',
    background: '#F8FAFC',
    cursor: 'pointer',
    color: '#475569',
    transition: 'all 0.2s',
  },
  legendDot: {
    width: '8px',
    height: '8px',
    borderRadius: '50%',
    display: 'inline-block',
  },
  chartWrapper: {
    position: 'relative' as const,
    display: 'flex',
    justifyContent: 'center',
    alignItems: 'center',
  },
  empty: {
    height: '180px',
    display: 'flex',
    alignItems: 'center',
    justifyContent: 'center',
    color: '#94A3B8',
    fontSize: '13px',
  },
  axisLabel: {
    fontSize: '10px',
    fill: '#64748B',
    fontFamily: 'monospace',
  },
  tooltip: {
    position: 'absolute' as const,
    background: 'rgba(15, 23, 42, 0.95)',
    color: '#ffffff',
    borderRadius: '6px',
    padding: '8px 12px',
    fontSize: '11px',
    boxShadow: '0 4px 12px rgba(0,0,0,0.15)',
    pointerEvents: 'none' as const,
    zIndex: 10,
    minWidth: '120px',
    transition: 'left 0.1s ease, top 0.1s ease',
  },
  tooltipLabel: {
    fontWeight: '700',
    borderBottom: '1px solid rgba(255,255,255,0.2)',
    paddingBottom: '4px',
    marginBottom: '4px',
    textTransform: 'capitalize' as const,
  },
  tooltipValRow: {
    display: 'flex',
    alignItems: 'center',
    gap: '6px',
    margin: '2px 0',
  },
  pieLegendContainer: {
    display: 'flex',
    flexWrap: 'wrap' as const,
    justifyContent: 'center',
    gap: '12px',
    marginTop: '10px',
  },
  pieLegendItem: {
    display: 'flex',
    alignItems: 'center',
    gap: '6px',
    fontSize: '11px',
    cursor: 'pointer',
    transition: 'all 0.2s',
  },
  legendText: {
    color: '#334155',
  },
};
