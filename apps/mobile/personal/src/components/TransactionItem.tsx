import React from 'react';
import { View, Text, StyleSheet } from 'react-native';
import { colors, radii, spacing, typography } from '../theme/colors';
import { Transaction, formatKES, formatRelativeDate } from '../data/staticContent';

interface TransactionItemProps {
  transaction: Transaction;
  isLast?: boolean;
}

export default function TransactionItem({ transaction, isLast = false }: TransactionItemProps) {
  const isCredit = transaction.type === 'credit';

  return (
    <View style={[styles.container, !isLast && styles.withBorder]}>
      <View style={[styles.iconContainer, isCredit ? styles.iconCredit : styles.iconDebit]}>
        <Text style={[styles.iconText, isCredit ? styles.iconTextCredit : styles.iconTextDebit]}>
          {isCredit ? '↓' : '↑'}
        </Text>
      </View>

      <View style={styles.details}>
        <Text style={styles.title} numberOfLines={1}>
          {transaction.title}
        </Text>
        <Text style={styles.description} numberOfLines={1}>
          {transaction.description}
        </Text>
      </View>

      <View style={styles.amountContainer}>
        <Text style={[styles.amount, isCredit ? styles.amountCredit : styles.amountDebit]}>
          {isCredit ? '+' : '-'} {formatKES(Math.abs(transaction.amount))}
        </Text>
        <Text style={styles.time}>{formatRelativeDate(transaction.date)}</Text>
      </View>
    </View>
  );
}

const styles = StyleSheet.create({
  container: {
    flexDirection: 'row',
    alignItems: 'center',
    paddingVertical: spacing.md,
    paddingHorizontal: spacing.lg,
  },
  withBorder: {
    borderBottomWidth: 1,
    borderBottomColor: colors.borderLight,
  },
  iconContainer: {
    width: 40,
    height: 40,
    borderRadius: radii.md,
    justifyContent: 'center',
    alignItems: 'center',
    marginRight: spacing.md,
  },
  iconCredit: {
    backgroundColor: '#DCFCE7',
  },
  iconDebit: {
    backgroundColor: '#FEF3C7',
  },
  iconText: {
    fontSize: 18,
    fontWeight: '600',
  },
  iconTextCredit: {
    color: '#059669',
  },
  iconTextDebit: {
    color: '#D97706',
  },
  details: {
    flex: 1,
    marginRight: spacing.sm,
  },
  title: {
    ...typography.bodyMd,
    fontWeight: '500',
    color: colors.text,
    marginBottom: 2,
  },
  description: {
    ...typography.bodySm,
    color: colors.textSecondary,
    opacity: 0.7,
  },
  amountContainer: {
    alignItems: 'flex-end',
  },
  amount: {
    ...typography.bodyMd,
    fontWeight: '600',
    marginBottom: 2,
  },
  amountCredit: {
    color: colors.success,
  },
  amountDebit: {
    color: colors.text,
  },
  time: {
    ...typography.caption,
    color: colors.textSecondary,
    opacity: 0.6,
  },
});
