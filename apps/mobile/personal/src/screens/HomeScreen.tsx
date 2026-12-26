// Real home screen. The previous version rendered mockUser/
// mockTransactions/mockWeeklySpending directly - fabricated balance,
// income, expenses, and a full week of invented transaction history.
// Now pulls from the real endpoints already built for apps/web/personal
// (core/api/src/me.rs: GET /api/v2/me/transactions,
// /api/v2/me/transactions/summary, GET /api/v2/auth/me) - same fields,
// same source of truth as web. There is no real "account balance"
// concept in the backend (personal_transactions is a ledger, not a
// bank-balance mirror), so this screen shows income/expense/net for
// the month instead of a fabricated balance figure.
import React, { useCallback, useEffect, useState } from 'react';
import {
  View,
  Text,
  StyleSheet,
  ScrollView,
  SafeAreaView,
  StatusBar,
  ActivityIndicator,
  RefreshControl,
} from 'react-native';
import { colors, radii, spacing, typography } from '../theme/colors';
import { quickActions, formatKES, getTimeGreeting, Transaction } from '../data/staticContent';
import { authApi, transactionsApi } from '../lib/api';
import { cachedGet } from '../lib/offlineSync';
import { subscribeToNotifications } from '../lib/notificationSocket';
import GradientCard from '../components/GradientCard';
import TransactionItem from '../components/TransactionItem';
import QuickAction from '../components/QuickAction';

const WEEK_MS = 7 * 24 * 60 * 60 * 1000;

interface HomeScreenProps {
  navigation: any;
}

interface Summary {
  month_total_expense_kes: number;
  month_total_income_kes: number;
  by_category: { category: string; total_kes: number }[];
}

interface RawTxn {
  transaction_id: string;
  amount_kes: number;
  direction: 'expense' | 'income';
  category: string;
  description: string;
  occurred_at: string;
}

function toDisplayTransaction(t: RawTxn): Transaction {
  return {
    id: t.transaction_id,
    type: t.direction === 'income' ? 'credit' : 'debit',
    title: t.description || t.category,
    description: t.category,
    amount: t.amount_kes,
    date: t.occurred_at,
    category: t.category,
    icon: 'circle',
  };
}

export default function HomeScreen({ navigation }: HomeScreenProps) {
  const greeting = getTimeGreeting();
  const [displayName, setDisplayName] = useState<string | null>(null);
  const [summary, setSummary] = useState<Summary | null>(null);
  const [savedAt, setSavedAt] = useState<number | null>(null);
  const [recent, setRecent] = useState<RawTxn[]>([]);
  const [loading, setLoading] = useState(true);
  const [refreshing, setRefreshing] = useState(false);

  const load = useCallback(async () => {
    try {
      const [me, sum, txns] = await Promise.all([
        authApi.me().catch(() => null),
        // Same saved copies as the Budget screen (lib/offlineSync.ts).
        cachedGet('transactions_summary', WEEK_MS, () => transactionsApi.summary()).catch(() => null),
        cachedGet('transactions', WEEK_MS, () => transactionsApi.list(), (rows) => rows.slice(0, 50)).catch(() => null),
      ]);
      if (me) setDisplayName(me.name_display);
      if (sum) setSummary(sum.data as unknown as Summary);
      if (txns) setRecent((txns.data as RawTxn[]) || []);
      setSavedAt(sum?.savedAt ?? txns?.savedAt ?? null);
    } finally {
      setLoading(false);
      setRefreshing(false);
    }
  }, []);

  useEffect(() => { load(); }, [load]);

  // Real WS plumbing: a relevant server-pushed notification (e.g. a
  // new transaction/payment event landing via core/api's USER_HUB -
  // see core/api/src/api/ws/hub.rs's publish_user()) triggers a real
  // refetch of the transaction summary, instead of only updating on a
  // manual pull-to-refresh. subscribeToNotifications() honestly does
  // nothing if there's no stored token yet (not signed in).
  useEffect(() => {
    const unsubscribe = subscribeToNotifications(() => {
      load();
    });
    return unsubscribe;
  }, [load]);

  const navigateToTab = (screen: string) => {
    navigation.navigate(screen);
  };

  const netThisMonth = summary
    ? summary.month_total_income_kes - summary.month_total_expense_kes
    : 0;

  return (
    <SafeAreaView style={styles.screen}>
      <StatusBar barStyle="dark-content" backgroundColor={colors.background} />
      <ScrollView
        style={styles.scrollView}
        contentContainerStyle={styles.scrollContent}
        showsVerticalScrollIndicator={false}
        refreshControl={
          <RefreshControl refreshing={refreshing} onRefresh={() => { setRefreshing(true); load(); }} />
        }
      >
        {/* Greeting Header */}
        <View style={styles.greetingSection}>
          <View style={styles.greetingRow}>
            <View>
              <Text style={styles.greeting}>{greeting},</Text>
              <Text style={styles.userName}>{(displayName || 'there').split(' ')[0]} 👋</Text>
            </View>
            <View style={styles.avatar}>
              <Text style={styles.avatarText}>
                {(displayName || '?').slice(0, 2).toUpperCase()}
              </Text>
            </View>
          </View>
          {savedAt !== null && (
            <Text style={styles.savedNote}>
              Showing figures saved {new Date(savedAt).toLocaleString('en-KE', { dateStyle: 'medium', timeStyle: 'short' })}
            </Text>
          )}
        </View>

        {loading ? (
          <View style={styles.centerState}>
            <ActivityIndicator color={colors.primary} />
          </View>
        ) : (
          <>
            {/* This Month Card */}
            <View style={styles.section}>
              <GradientCard>
                <Text style={styles.balanceLabel}>This Month</Text>
                <Text style={styles.balanceAmount}>
                  {netThisMonth >= 0 ? '+' : ''}{formatKES(netThisMonth)}
                </Text>
                <View style={styles.balanceRow}>
                  <View style={styles.balanceStat}>
                    <Text style={styles.balanceStatLabel}>Income</Text>
                    <Text style={styles.balanceStatValue}>
                      ↑ {formatKES(summary?.month_total_income_kes || 0)}
                    </Text>
                  </View>
                  <View style={styles.balanceDivider} />
                  <View style={styles.balanceStat}>
                    <Text style={styles.balanceStatLabel}>Expenses</Text>
                    <Text style={styles.balanceStatValue}>
                      ↓ {formatKES(summary?.month_total_expense_kes || 0)}
                    </Text>
                  </View>
                </View>
              </GradientCard>
            </View>

            {/* Quick Actions */}
            <View style={styles.section}>
              <View style={styles.quickActionsRow}>
                {quickActions.map((action) => (
                  <QuickAction
                    key={action.id}
                    label={action.label}
                    icon={action.icon}
                    onPress={() => navigateToTab(action.screen)}
                  />
                ))}
              </View>
            </View>

            {/* Spending by category (real, from summary.by_category) */}
            {summary && summary.by_category.length > 0 && (
              <View style={styles.section}>
                <View style={styles.cardOuter}>
                  <View style={styles.cardInner}>
                    <View style={styles.sectionHeader}>
                      <Text style={styles.sectionTitle}>Spending by Category</Text>
                      <Text style={styles.sectionSubtitle}>This month</Text>
                    </View>
                    {summary.by_category.slice(0, 6).map((c) => (
                      <View key={c.category} style={styles.categoryRow}>
                        <Text style={styles.categoryName}>{c.category}</Text>
                        <Text style={styles.categoryAmount}>{formatKES(c.total_kes)}</Text>
                      </View>
                    ))}
                  </View>
                </View>
              </View>
            )}

            {/* Recent Transactions */}
            <View style={styles.section}>
              <View style={styles.cardOuter}>
                <View style={styles.cardInnerFlush}>
                  <View style={[styles.sectionHeader, { paddingHorizontal: spacing.lg }]}>
                    <Text style={styles.sectionTitle}>Recent Transactions</Text>
                    <Text style={styles.seeAll} onPress={() => navigateToTab('Budget')}>View all</Text>
                  </View>
                  {recent.length === 0 ? (
                    <View style={styles.emptyState}>
                      <Text style={styles.emptyStateText}>No transactions logged yet</Text>
                    </View>
                  ) : (
                    recent.slice(0, 5).map((txn, index) => (
                      <TransactionItem
                        key={txn.transaction_id}
                        transaction={toDisplayTransaction(txn)}
                        isLast={index === Math.min(recent.length, 5) - 1}
                      />
                    ))
                  )}
                </View>
              </View>
            </View>
          </>
        )}

        <View style={{ height: spacing['3xl'] }} />
      </ScrollView>
    </SafeAreaView>
  );
}

const styles = StyleSheet.create({
  savedNote: { ...typography.bodySm, color: colors.textSecondary, marginTop: spacing.sm },
  screen: {
    flex: 1,
    backgroundColor: colors.background,
  },
  scrollView: {
    flex: 1,
  },
  scrollContent: {
    paddingTop: spacing.lg,
  },
  centerState: {
    paddingVertical: spacing['4xl'],
    alignItems: 'center',
  },
  greetingSection: {
    paddingHorizontal: spacing['2xl'],
    marginBottom: spacing.lg,
  },
  greetingRow: {
    flexDirection: 'row',
    justifyContent: 'space-between',
    alignItems: 'center',
  },
  greeting: {
    ...typography.bodyLg,
    color: colors.textSecondary,
    opacity: 0.7,
  },
  userName: {
    ...typography.displayMd,
    color: colors.text,
    marginTop: 2,
  },
  avatar: {
    width: 44,
    height: 44,
    borderRadius: 22,
    backgroundColor: colors.primary,
    justifyContent: 'center',
    alignItems: 'center',
    shadowColor: colors.primary,
    shadowOffset: { width: 0, height: 4 },
    shadowOpacity: 0.2,
    shadowRadius: 8,
    elevation: 4,
  },
  avatarText: {
    ...typography.headingMd,
    color: colors.textOnPrimary,
    letterSpacing: 0.5,
  },
  section: {
    paddingHorizontal: spacing['2xl'],
    marginBottom: spacing.xl,
  },
  balanceLabel: {
    ...typography.bodySm,
    color: 'rgba(255,255,255,0.75)',
    marginBottom: spacing.xs,
  },
  balanceAmount: {
    fontSize: 32,
    fontWeight: '700',
    color: colors.textOnPrimary,
    letterSpacing: -0.5,
    marginBottom: spacing.xl,
  },
  balanceRow: {
    flexDirection: 'row',
    alignItems: 'center',
    backgroundColor: 'rgba(255,255,255,0.12)',
    borderRadius: radii.md,
    padding: spacing.md,
  },
  balanceStat: {
    flex: 1,
    alignItems: 'center',
  },
  balanceDivider: {
    width: 1,
    height: 28,
    backgroundColor: 'rgba(255,255,255,0.2)',
  },
  balanceStatLabel: {
    ...typography.caption,
    color: 'rgba(255,255,255,0.6)',
    marginBottom: 2,
  },
  balanceStatValue: {
    ...typography.label,
    color: colors.textOnPrimary,
  },
  quickActionsRow: {
    flexDirection: 'row',
    justifyContent: 'space-between',
  },
  cardOuter: {
    backgroundColor: colors.surfaceElevated,
    borderRadius: radii.lg,
    borderWidth: 1,
    borderColor: colors.borderLight,
    shadowColor: colors.shadow,
    shadowOffset: { width: 0, height: 4 },
    shadowOpacity: 1,
    shadowRadius: 12,
    elevation: 3,
  },
  cardInner: {
    backgroundColor: colors.surface,
    borderRadius: radii.lg - 1,
    padding: spacing.lg,
    margin: 1,
  },
  cardInnerFlush: {
    backgroundColor: colors.surface,
    borderRadius: radii.lg - 1,
    paddingVertical: spacing.lg,
    margin: 1,
  },
  sectionHeader: {
    flexDirection: 'row',
    justifyContent: 'space-between',
    alignItems: 'center',
    marginBottom: spacing.lg,
  },
  sectionTitle: {
    ...typography.headingMd,
    color: colors.text,
  },
  sectionSubtitle: {
    ...typography.bodySm,
    color: colors.textSecondary,
    opacity: 0.6,
  },
  seeAll: {
    ...typography.label,
    color: colors.primary,
  },
  categoryRow: {
    flexDirection: 'row',
    justifyContent: 'space-between',
    paddingVertical: spacing.sm,
  },
  categoryName: {
    ...typography.bodyMd,
    color: colors.text,
    textTransform: 'capitalize',
  },
  categoryAmount: {
    ...typography.bodyMd,
    color: colors.textSecondary,
    fontWeight: '600',
  },
  emptyState: {
    paddingVertical: spacing['2xl'],
    alignItems: 'center',
  },
  emptyStateText: {
    ...typography.bodyMd,
    color: colors.textSecondary,
    opacity: 0.6,
  },
});
