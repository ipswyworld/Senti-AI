import React from 'react';
import { View, Text, StyleSheet } from 'react-native';
import Ionicons from 'react-native-vector-icons/Ionicons';
import { Colors } from '../theme/colors';

interface MetricCardProps {
  label: string;
  value: string;
  trend: number;
  trendDirection: 'up' | 'down' | 'flat';
  icon: string;
  color: string;
}

const trendIconMap: Record<string, keyof typeof Ionicons.glyphMap> = {
  up: 'arrow-up',
  down: 'arrow-down',
  flat: 'remove',
};

export default function MetricCard({
  label,
  value,
  trend,
  trendDirection,
  icon,
  color,
}: MetricCardProps) {
  const trendColor =
    trendDirection === 'up'
      ? Colors.success
      : trendDirection === 'down'
      ? Colors.danger
      : Colors.textMuted;

  const iconName: keyof typeof Ionicons.glyphMap =
    icon === 'trending-up'
      ? 'trending-up'
      : icon === 'arrow-down-right'
      ? 'arrow-down'
      : icon === 'bar-chart-2'
      ? 'bar-chart'
      : icon === 'users'
      ? 'people'
      : 'stats-chart';

  return (
    <View style={styles.outerShell}>
      <View style={styles.innerCore}>
        {/* Icon badge */}
        <View style={[styles.iconBadge, { backgroundColor: color + '14' }]}>
          <Ionicons name={iconName} size={18} color={color} />
        </View>

        {/* Label */}
        <Text style={styles.label}>{label}</Text>

        {/* Value */}
        <Text style={styles.value}>{value}</Text>

        {/* Trend */}
        <View style={styles.trendRow}>
          <Ionicons
            name={trendIconMap[trendDirection]}
            size={12}
            color={trendColor}
          />
          <Text style={[styles.trendText, { color: trendColor }]}>
            {trend > 0 ? '+' : ''}
            {trend}%
          </Text>
          <Text style={styles.trendPeriod}>vs last month</Text>
        </View>
      </View>
    </View>
  );
}

const styles = StyleSheet.create({
  outerShell: {
    flex: 1,
    backgroundColor: Colors.border,
    borderRadius: 14,
    padding: 1,
    minWidth: '47%',
  },
  innerCore: {
    backgroundColor: Colors.surface,
    borderRadius: 13,
    padding: 14,
    gap: 6,
  },
  iconBadge: {
    width: 34,
    height: 34,
    borderRadius: 9,
    alignItems: 'center',
    justifyContent: 'center',
    marginBottom: 2,
  },
  label: {
    fontSize: 12,
    fontWeight: '500',
    color: Colors.textMuted,
    letterSpacing: 0.2,
  },
  value: {
    fontSize: 20,
    fontWeight: '700',
    color: Colors.textPrimary,
    letterSpacing: -0.4,
  },
  trendRow: {
    flexDirection: 'row',
    alignItems: 'center',
    gap: 3,
    marginTop: 2,
  },
  trendText: {
    fontSize: 11,
    fontWeight: '600',
  },
  trendPeriod: {
    fontSize: 10,
    color: Colors.textLight,
    fontWeight: '400',
  },
});
