import React from 'react';
import { View, Text, StyleSheet } from 'react-native';
import { colors, radii, spacing, typography } from '../theme/colors';
import { BudgetCategory, formatKES } from '../data/staticContent';

interface CategoryBarProps {
  category: BudgetCategory;
}

export default function CategoryBar({ category }: CategoryBarProps) {
  const percentage = Math.min((category.spent / category.allocated) * 100, 100);
  const remaining = category.allocated - category.spent;
  const isOverBudget = remaining < 0;
  const isNearLimit = percentage > 85 && !isOverBudget;

  return (
    <View style={styles.container}>
      <View style={styles.header}>
        <View style={styles.labelRow}>
          <View style={[styles.dot, { backgroundColor: category.color }]} />
          <Text style={styles.name}>{category.name}</Text>
        </View>
        <Text style={[styles.percentage, isOverBudget && styles.overBudget, isNearLimit && styles.nearLimit]}>
          {Math.round(percentage)}%
        </Text>
      </View>

      <View style={styles.trackOuter}>
        <View style={styles.trackInner}>
          <View
            style={[
              styles.fill,
              {
                width: `${percentage}%`,
                backgroundColor: isOverBudget
                  ? colors.error
                  : isNearLimit
                  ? colors.warning
                  : category.color,
              },
            ]}
          />
        </View>
      </View>

      <View style={styles.footer}>
        <Text style={styles.spent}>{formatKES(category.spent)} spent</Text>
        <Text style={[styles.remaining, isOverBudget && styles.overBudgetText]}>
          {isOverBudget
            ? `${formatKES(Math.abs(remaining))} over`
            : `${formatKES(remaining)} left`}
        </Text>
      </View>
    </View>
  );
}

const styles = StyleSheet.create({
  container: {
    marginBottom: spacing.xl,
  },
  header: {
    flexDirection: 'row',
    justifyContent: 'space-between',
    alignItems: 'center',
    marginBottom: spacing.sm,
  },
  labelRow: {
    flexDirection: 'row',
    alignItems: 'center',
  },
  dot: {
    width: 8,
    height: 8,
    borderRadius: 4,
    marginRight: spacing.sm,
  },
  name: {
    ...typography.label,
    color: colors.text,
  },
  percentage: {
    ...typography.label,
    color: colors.textSecondary,
  },
  overBudget: {
    color: colors.error,
  },
  nearLimit: {
    color: colors.warning,
  },
  trackOuter: {
    backgroundColor: colors.borderLight,
    borderRadius: radii.full,
    padding: 2,
    marginBottom: spacing.xs,
  },
  trackInner: {
    height: 6,
    borderRadius: radii.full,
    backgroundColor: colors.border,
    overflow: 'hidden',
  },
  fill: {
    height: '100%',
    borderRadius: radii.full,
  },
  footer: {
    flexDirection: 'row',
    justifyContent: 'space-between',
  },
  spent: {
    ...typography.caption,
    color: colors.textSecondary,
    opacity: 0.7,
  },
  remaining: {
    ...typography.caption,
    color: colors.textSecondary,
    opacity: 0.7,
  },
  overBudgetText: {
    color: colors.error,
    opacity: 1,
  },
});
