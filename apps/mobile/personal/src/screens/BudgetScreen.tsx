// Real transaction ledger screen. The previous version seeded local
// React state from mockBudgetCategories/mockTransactions and only ever
// mutated that local state - nothing was ever sent to the backend, and
// "budget allocated" limits were fabricated numbers with no real
// counterpart (core/api's personal_transactions table has no per-
// category budget/allocation concept at all, only actual spend). This
// version shows real category totals (from GET /api/v2/me/transactions/
// summary) and a real transaction history (GET /api/v2/me/transactions),
// and "Add Expense" really persists via POST /api/v2/me/transactions -
// no local-only mutation, no invented budget ceilings.
//
// Without a connection the expense is kept in the offline queue and
// listed under "Waiting to sync", apart from the history and the total,
// which only ever show what the server has.
import React, { useCallback, useEffect, useState } from 'react';
import {
  View,
  Text,
  StyleSheet,
  ScrollView,
  SafeAreaView,
  StatusBar,
  TouchableOpacity,
  Modal,
  TextInput,
  KeyboardAvoidingView,
  Platform,
  ActivityIndicator,
  RefreshControl,
} from 'react-native';
import { colors, radii, spacing, typography } from '../theme/colors';
import { formatKES, Transaction } from '../data/staticContent';
import { transactionsApi } from '../lib/api';
import { cachedGet, useOfflineSync } from '../lib/offlineSync';
import { PendingWrite } from '../lib/writeQueue';
import TransactionItem from '../components/TransactionItem';

const CATEGORIES = ['food', 'transport', 'housing', 'utilities', 'entertainment', 'savings', 'other'];

interface RawTxn {
  transaction_id: string;
  amount_kes: number;
  direction: 'expense' | 'income';
  category: string;
  description: string;
  occurred_at: string;
}

interface Summary {
  month_total_expense_kes: number;
  by_category: { category: string; total_kes: number }[];
}

const EXPENSES_PATH = '/api/v2/me/transactions';
const WEEK_MS = 7 * 24 * 60 * 60 * 1000;

function queuedExpense(w: PendingWrite) {
  const b = (w.body || {}) as { amount_kes?: number; description?: string; category?: string };
  return { title: b.description || b.category || 'Expense', amount: Number(b.amount_kes) || 0 };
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

export default function BudgetScreen() {
  const [transactions, setTransactions] = useState<RawTxn[]>([]);
  const [summary, setSummary] = useState<Summary | null>(null);
  const [loading, setLoading] = useState(true);
  const [modalVisible, setModalVisible] = useState(false);
  const [submitting, setSubmitting] = useState(false);
  const [refreshing, setRefreshing] = useState(false);
  const [submitError, setSubmitError] = useState<string | null>(null);

  const [savedAt, setSavedAt] = useState<number | null>(null);
  const [notice, setNotice] = useState<string | null>(null);

  const { pending, failed, syncedAt, submit, flush, retry, discard, refresh } = useOfflineSync();
  const waiting = pending.filter((w) => w.path === EXPENSES_PATH);
  const refused = failed.filter((w) => w.path === EXPENSES_PATH);

  const [title, setTitle] = useState('');
  const [amountStr, setAmountStr] = useState('');
  const [selectedCategory, setSelectedCategory] = useState(CATEGORIES[0]);

  const load = useCallback(async () => {
    try {
      const [txns, sum] = await Promise.all([
        cachedGet('transactions', WEEK_MS, () => transactionsApi.list(), (rows) => rows.slice(0, 50)).catch(() => null),
        cachedGet('transactions_summary', WEEK_MS, () => transactionsApi.summary()).catch(() => null),
      ]);
      // A failed reload keeps what is already on screen.
      if (txns) setTransactions((txns.data as RawTxn[]) || []);
      if (sum) setSummary(sum.data as unknown as Summary);
      setSavedAt(txns?.savedAt ?? sum?.savedAt ?? null);
    } finally {
      setLoading(false);
      setRefreshing(false);
    }
  }, []);

  // On opening, and again whenever queued expenses reach the server.
  useEffect(() => { load(); }, [load, syncedAt]);
  useEffect(() => { refresh().catch(() => undefined); }, [refresh]);

  const totalSpent = summary?.month_total_expense_kes || 0;

  const handleAddExpense = async () => {
    const amount = parseFloat(amountStr);
    if (isNaN(amount) || amount <= 0) {
      setSubmitError('Enter an amount greater than zero');
      return;
    }

    setSubmitError(null);
    setSubmitting(true);
    try {
      const result = await submit('POST', EXPENSES_PATH, {
        amount_kes: amount,
        direction: 'expense',
        category: selectedCategory,
        description: title.trim() || undefined,
        // When it was spent, not when it is finally sent.
        occurred_at: new Date().toISOString(),
      });
      setNotice(result === 'queued' ? 'Saved on this phone. It will be sent when Senti can be reached.' : null);
      setTitle('');
      setAmountStr('');
      setSelectedCategory(CATEGORIES[0]);
      setModalVisible(false);
    } catch (e: any) {
      // Real failure - leave the modal open with the entered values so
      // the user can retry rather than silently losing what they typed.
      // A-20 fix: this used to fail silently; now the reason is shown.
      setSubmitError(
        e?.message === 'session_expired'
          ? 'Your session expired. Please sign in again.'
          : `Could not save: ${e?.message || 'unknown error'}`,
      );
    } finally {
      setSubmitting(false);
    }
  };

  const debitTransactions = transactions.filter((t) => t.direction === 'expense');

  return (
    <SafeAreaView style={styles.container}>
      <StatusBar barStyle="dark-content" backgroundColor={colors.background} />

      <ScrollView
        style={styles.scrollView}
        contentContainerStyle={styles.scrollContent}
        showsVerticalScrollIndicator={false}
        refreshControl={
          <RefreshControl refreshing={refreshing} onRefresh={() => { setRefreshing(true); flush(true).catch(() => undefined).finally(load); }} />
        }
      >
        <View style={styles.header}>
          <Text style={styles.headerTitle}>Your Ledger</Text>
          <Text style={styles.headerSubtitle}>Real spend, logged as you go</Text>
        </View>

        {notice && waiting.length > 0 && (
          <Text style={styles.noticeText} accessibilityRole="alert">{notice}</Text>
        )}
        {savedAt !== null && (
          <Text style={styles.noticeText}>
            Showing figures saved {new Date(savedAt).toLocaleString('en-KE', { dateStyle: 'medium', timeStyle: 'short' })}
          </Text>
        )}

        {loading ? (
          <View style={styles.centerState}>
            <ActivityIndicator color={colors.primary} />
          </View>
        ) : (
          <>
            <View style={styles.masterCardOuter}>
              <View style={styles.masterCardInner}>
                <Text style={styles.masterLabel}>Spent this Month</Text>
                <Text style={styles.masterAmount}>{formatKES(totalSpent)}</Text>
              </View>
            </View>

            {waiting.length + refused.length > 0 && (
              <View style={styles.section}>
                <View style={styles.sectionHeader}>
                  <Text style={styles.sectionTitle}>Waiting to sync</Text>
                </View>
                <View style={styles.categoryCardOuter}>
                  <View style={styles.categoryCardInner}>
                    {waiting.map((w) => (
                      <View key={w.id} style={styles.categoryRow}>
                        <Text style={styles.categoryName}>{queuedExpense(w).title}</Text>
                        <Text style={styles.categoryAmount}>{formatKES(queuedExpense(w).amount)}</Text>
                      </View>
                    ))}
                    {refused.map((w) => (
                      <View key={w.id} style={styles.refusedRow}>
                        <View style={styles.categoryRow}>
                          <Text style={styles.categoryName}>{queuedExpense(w).title}</Text>
                          <Text style={styles.categoryAmount}>{formatKES(queuedExpense(w).amount)}</Text>
                        </View>
                        <Text style={styles.submitErrorText}>Not sent: {w.lastError || 'unknown error'}</Text>
                        <View style={styles.refusedActions}>
                          <TouchableOpacity onPress={() => retry(w.id)} accessibilityLabel={`Send ${queuedExpense(w).title} again`}>
                            <Text style={styles.actionText}>Send again</Text>
                          </TouchableOpacity>
                          <TouchableOpacity onPress={() => discard(w.id)} accessibilityLabel={`Delete ${queuedExpense(w).title}`}>
                            <Text style={[styles.actionText, { color: colors.error }]}>Delete</Text>
                          </TouchableOpacity>
                        </View>
                      </View>
                    ))}
                    <Text style={styles.waitingNote}>Not yet counted in the total above.</Text>
                  </View>
                </View>
              </View>
            )}

            {summary && summary.by_category.length > 0 && (
              <View style={styles.section}>
                <View style={styles.sectionHeader}>
                  <Text style={styles.sectionTitle}>By Category</Text>
                </View>
                <View style={styles.categoryCardOuter}>
                  <View style={styles.categoryCardInner}>
                    {summary.by_category.map((c) => (
                      <View key={c.category} style={styles.categoryRow}>
                        <Text style={styles.categoryName}>{c.category}</Text>
                        <Text style={styles.categoryAmount}>{formatKES(c.total_kes)}</Text>
                      </View>
                    ))}
                  </View>
                </View>
              </View>
            )}

            <View style={[styles.section, { marginBottom: spacing['5xl'] }]}>
              <View style={styles.sectionHeader}>
                <Text style={styles.sectionTitle}>Expense History</Text>
              </View>
              <View style={styles.txnCardOuter}>
                <View style={styles.txnCardInner}>
                  {debitTransactions.length === 0 ? (
                    <View style={styles.emptyState}>
                      <Text style={styles.emptyStateText}>No recent expenses logged</Text>
                    </View>
                  ) : (
                    debitTransactions.map((txn, index) => (
                      <TransactionItem
                        key={txn.transaction_id}
                        transaction={toDisplayTransaction(txn)}
                        isLast={index === debitTransactions.length - 1}
                      />
                    ))
                  )}
                </View>
              </View>
            </View>
          </>
        )}
      </ScrollView>

      <TouchableOpacity
        style={styles.fab}
        onPress={() => { setSubmitError(null); setModalVisible(true); }}
        activeOpacity={0.9}
        accessibilityLabel="Add expense"
      >
        <Text style={styles.fabText}>+</Text>
      </TouchableOpacity>

      <Modal
        animationType="slide"
        transparent
        visible={modalVisible}
        onRequestClose={() => setModalVisible(false)}
      >
        <View style={styles.modalOverlay}>
          <KeyboardAvoidingView
            behavior={Platform.OS === 'ios' ? 'padding' : 'height'}
            style={styles.modalKeyboardAvoid}
          >
            <View style={styles.modalContent}>
              <View style={styles.modalHeader}>
                <Text style={styles.modalTitle}>Add Expense</Text>
                <TouchableOpacity
                  onPress={() => setModalVisible(false)}
                  style={styles.closeButton}
                  accessibilityLabel="Close modal"
                >
                  <Text style={styles.closeButtonText}>✕</Text>
                </TouchableOpacity>
              </View>

              <ScrollView style={styles.modalForm} keyboardShouldPersistTaps="handled">
                <View style={styles.inputGroup}>
                  <Text style={styles.inputLabel}>Merchant / Item Name</Text>
                  <TextInput
                    style={styles.textInput}
                    placeholder="e.g. Carrefour Westlands"
                    value={title}
                    onChangeText={setTitle}
                    placeholderTextColor={colors.textSecondary + '60'}
                  />
                </View>

                <View style={styles.inputGroup}>
                  <Text style={styles.inputLabel}>Amount (KES)</Text>
                  <TextInput
                    style={styles.textInput}
                    placeholder="e.g. 2500"
                    keyboardType="numeric"
                    value={amountStr}
                    onChangeText={setAmountStr}
                    placeholderTextColor={colors.textSecondary + '60'}
                  />
                </View>

                <View style={styles.inputGroup}>
                  <Text style={styles.inputLabel}>Category</Text>
                  <View style={styles.categoryPillsContainer}>
                    {CATEGORIES.map((cat) => {
                      const isSelected = cat === selectedCategory;
                      return (
                        <TouchableOpacity
                          key={cat}
                          style={[
                            styles.categoryPill,
                            isSelected && { backgroundColor: colors.primary, borderColor: colors.primary },
                          ]}
                          onPress={() => setSelectedCategory(cat)}
                        >
                          <Text
                            style={[
                              styles.categoryPillText,
                              isSelected && { color: colors.textOnPrimary },
                            ]}
                          >
                            {cat}
                          </Text>
                        </TouchableOpacity>
                      );
                    })}
                  </View>
                </View>

                {submitError && (
                  <Text style={styles.submitErrorText} accessibilityRole="alert">
                    {submitError}
                  </Text>
                )}

                <TouchableOpacity
                  style={[styles.submitButton, submitting && { opacity: 0.6 }]}
                  onPress={handleAddExpense}
                  activeOpacity={0.8}
                  disabled={submitting}
                >
                  {submitting ? (
                    <ActivityIndicator color={colors.textOnPrimary} />
                  ) : (
                    <Text style={styles.submitButtonText}>Log Expense</Text>
                  )}
                </TouchableOpacity>
              </ScrollView>
            </View>
          </KeyboardAvoidingView>
        </View>
      </Modal>
    </SafeAreaView>
  );
}

const styles = StyleSheet.create({
  noticeText: { ...typography.bodySm, color: colors.textSecondary, marginBottom: spacing.md, paddingHorizontal: spacing.sm },
  refusedRow: { marginBottom: spacing.sm },
  refusedActions: { flexDirection: 'row', gap: spacing.xl },
  actionText: { ...typography.bodySm, color: colors.primary, fontWeight: '700', paddingVertical: spacing.sm },
  waitingNote: { ...typography.bodySm, color: colors.textSecondary, marginTop: spacing.sm },
  submitErrorText: { color: colors.error, marginBottom: spacing.md, fontSize: 13 },
  container: { flex: 1, backgroundColor: colors.background },
  scrollView: { flex: 1 },
  scrollContent: { paddingTop: spacing.lg, paddingHorizontal: spacing.lg },
  centerState: { paddingVertical: spacing['4xl'], alignItems: 'center' },
  header: { marginBottom: spacing.xl, paddingHorizontal: spacing.sm },
  headerTitle: { ...typography.displayMd, color: colors.text },
  headerSubtitle: { ...typography.bodyMd, color: colors.textSecondary, opacity: 0.8, marginTop: 2 },
  masterCardOuter: {
    backgroundColor: colors.surfaceElevated,
    borderRadius: radii.lg,
    borderWidth: 1.5,
    borderColor: colors.borderLight,
    shadowColor: colors.shadow,
    shadowOffset: { width: 0, height: 4 },
    shadowOpacity: 0.8,
    shadowRadius: 16,
    elevation: 4,
    marginBottom: spacing.xl,
  },
  masterCardInner: {
    backgroundColor: colors.surface,
    borderRadius: radii.lg - 1,
    padding: spacing.lg,
    margin: 1.5,
  },
  masterLabel: { ...typography.caption, color: colors.textSecondary, opacity: 0.7 },
  masterAmount: { ...typography.displayLg, fontSize: 28, color: colors.text, fontWeight: '700', marginTop: 2 },
  section: { marginBottom: spacing.xl },
  sectionHeader: { paddingHorizontal: spacing.sm, marginBottom: spacing.md },
  sectionTitle: { ...typography.headingLg, color: colors.text },
  categoryCardOuter: {
    backgroundColor: colors.surfaceElevated,
    borderRadius: radii.lg,
    borderWidth: 1,
    borderColor: colors.borderLight,
    shadowColor: colors.shadow,
    shadowOffset: { width: 0, height: 4 },
    shadowOpacity: 0.5,
    shadowRadius: 12,
    elevation: 2,
  },
  categoryCardInner: {
    backgroundColor: colors.surface,
    borderRadius: radii.lg - 1,
    padding: spacing.lg,
    margin: 1,
  },
  categoryRow: {
    flexDirection: 'row',
    justifyContent: 'space-between',
    paddingVertical: spacing.sm,
  },
  categoryName: { ...typography.bodyMd, color: colors.text, textTransform: 'capitalize' },
  categoryAmount: { ...typography.bodyMd, color: colors.textSecondary, fontWeight: '600' },
  txnCardOuter: {
    backgroundColor: colors.surfaceElevated,
    borderRadius: radii.lg,
    borderWidth: 1,
    borderColor: colors.borderLight,
    shadowColor: colors.shadow,
    shadowOffset: { width: 0, height: 4 },
    shadowOpacity: 0.5,
    shadowRadius: 12,
    elevation: 2,
  },
  txnCardInner: {
    backgroundColor: colors.surface,
    borderRadius: radii.lg - 1,
    paddingVertical: spacing.md,
    margin: 1,
  },
  emptyState: { paddingVertical: spacing['2xl'], alignItems: 'center' },
  emptyStateText: { ...typography.bodyMd, color: colors.textSecondary, opacity: 0.6 },
  fab: {
    position: 'absolute',
    bottom: spacing.xl,
    right: spacing.xl,
    width: 56,
    height: 56,
    borderRadius: 28,
    backgroundColor: colors.primary,
    justifyContent: 'center',
    alignItems: 'center',
    shadowColor: colors.primary,
    shadowOffset: { width: 0, height: 6 },
    shadowOpacity: 0.3,
    shadowRadius: 10,
    elevation: 6,
  },
  fabText: { fontSize: 32, color: colors.textOnPrimary, fontWeight: '300', marginTop: -2 },
  modalOverlay: { flex: 1, backgroundColor: colors.overlay, justifyContent: 'flex-end' },
  modalKeyboardAvoid: { justifyContent: 'flex-end' },
  modalContent: {
    backgroundColor: colors.surface,
    borderTopLeftRadius: radii['2xl'],
    borderTopRightRadius: radii['2xl'],
    paddingHorizontal: spacing.lg,
    paddingTop: spacing.lg,
    paddingBottom: spacing['4xl'],
    maxHeight: '85%',
  },
  modalHeader: {
    flexDirection: 'row',
    justifyContent: 'space-between',
    alignItems: 'center',
    paddingBottom: spacing.md,
    borderBottomWidth: 1,
    borderBottomColor: colors.borderLight,
    marginBottom: spacing.lg,
  },
  modalTitle: { ...typography.headingLg, color: colors.text },
  closeButton: { padding: spacing.xs },
  closeButtonText: { fontSize: 20, color: colors.textSecondary, opacity: 0.7 },
  modalForm: { marginBottom: spacing.md },
  inputGroup: { marginBottom: spacing.lg },
  inputLabel: { ...typography.label, color: colors.text, marginBottom: spacing.xs, fontWeight: '600' },
  textInput: {
    backgroundColor: colors.inputBg,
    borderColor: colors.border,
    borderWidth: 1.2,
    borderRadius: radii.md,
    paddingHorizontal: spacing.md,
    paddingVertical: spacing.md,
    ...typography.bodyMd,
    color: colors.text,
  },
  categoryPillsContainer: {
    flexDirection: 'row',
    flexWrap: 'wrap',
    marginTop: spacing.xs,
    gap: spacing.sm,
  },
  categoryPill: {
    borderColor: colors.border,
    borderWidth: 1.2,
    borderRadius: radii.full,
    paddingHorizontal: spacing.md,
    paddingVertical: spacing.xs + 2,
    backgroundColor: colors.surfaceElevated,
  },
  categoryPillText: { ...typography.caption, color: colors.textSecondary, fontWeight: '600' },
  submitButton: {
    backgroundColor: colors.primary,
    borderRadius: radii.full,
    paddingVertical: spacing.lg,
    alignItems: 'center',
    marginTop: spacing.md,
    shadowColor: colors.primary,
    shadowOffset: { width: 0, height: 4 },
    shadowOpacity: 0.2,
    shadowRadius: 8,
    elevation: 3,
  },
  submitButtonText: { ...typography.headingMd, color: colors.textOnPrimary, letterSpacing: 0.3 },
});
