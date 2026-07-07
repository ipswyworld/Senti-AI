import React, { useState } from 'react';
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
} from 'react-native';
import { colors, radii, spacing, typography } from '../theme/colors';
import {
  mockBudgetCategories,
  mockTransactions,
  formatKES,
  BudgetCategory,
  Transaction,
} from '../data/mockData';
import CategoryBar from '../components/CategoryBar';
import TransactionItem from '../components/TransactionItem';

export default function BudgetScreen() {
  const [categories, setCategories] = useState<BudgetCategory[]>(mockBudgetCategories);
  const [transactions, setTransactions] = useState<Transaction[]>(mockTransactions);
  const [modalVisible, setModalVisible] = useState(false);

  // Form states
  const [title, setTitle] = useState('');
  const [amountStr, setAmountStr] = useState('');
  const [selectedCategoryId, setSelectedCategoryId] = useState(categories[0]?.id || '');
  const [description, setDescription] = useState('');

  // Calculations
  const totalAllocated = categories.reduce((sum, c) => sum + c.allocated, 0);
  const totalSpent = categories.reduce((sum, c) => sum + c.spent, 0);
  const overallPercentage = Math.min((totalSpent / totalAllocated) * 100, 100);
  const totalRemaining = totalAllocated - totalSpent;

  const handleAddExpense = () => {
    const amount = parseFloat(amountStr);
    if (!title.trim() || isNaN(amount) || amount <= 0) return;

    const selectedCategory = categories.find((c) => c.id === selectedCategoryId);
    if (!selectedCategory) return;

    // Create new transaction
    const newTxn: Transaction = {
      id: `t_${Date.now()}`,
      type: 'debit',
      title: title.trim(),
      description: description.trim() || `Charged to ${selectedCategory.name}`,
      amount: amount,
      date: new Date().toISOString(),
      category: selectedCategory.name,
      icon: selectedCategory.icon,
    };

    // Update categories spent amount
    const updatedCategories = categories.map((c) => {
      if (c.id === selectedCategoryId) {
        return { ...c, spent: c.spent + amount };
      }
      return c;
    });

    setTransactions([newTxn, ...transactions]);
    setCategories(updatedCategories);

    // Reset Form & Close Modal
    setTitle('');
    setAmountStr('');
    setSelectedCategoryId(categories[0]?.id || '');
    setDescription('');
    setModalVisible(false);
  };

  const debitTransactions = transactions.filter((t) => t.type === 'debit');

  return (
    <SafeAreaView style={styles.container}>
      <StatusBar barStyle="dark-content" backgroundColor={colors.background} />
      
      <ScrollView
        style={styles.scrollView}
        contentContainerStyle={styles.scrollContent}
        showsVerticalScrollIndicator={false}
      >
        {/* Header */}
        <View style={styles.header}>
          <Text style={styles.headerTitle}>Budget Planner</Text>
          <Text style={styles.headerSubtitle}>Manage your monthly allocations</Text>
        </View>

        {/* Master Budget Card (Double Bezel Technique) */}
        <View style={styles.masterCardOuter}>
          <View style={styles.masterCardInner}>
            <View style={styles.masterHeader}>
              <View>
                <Text style={styles.masterLabel}>Spent this Month</Text>
                <Text style={styles.masterAmount}>{formatKES(totalSpent)}</Text>
              </View>
              <View style={styles.limitBadge}>
                <Text style={styles.limitBadgeText}>Limit: {formatKES(totalAllocated)}</Text>
              </View>
            </View>

            {/* Master Progress Bar */}
            <View style={styles.progressBarTrack}>
              <View
                style={[
                  styles.progressBarFill,
                  { width: `${overallPercentage}%` },
                ]}
              />
            </View>

            <View style={styles.masterFooter}>
              <Text style={styles.footerPct}>
                {Math.round(overallPercentage)}% of total budget used
              </Text>
              <Text
                style={[
                  styles.footerRemaining,
                  totalRemaining < 0 && styles.footerRemainingOver,
                ]}
              >
                {totalRemaining < 0
                  ? `${formatKES(Math.abs(totalRemaining))} Over`
                  : `${formatKES(totalRemaining)} Left`}
              </Text>
            </View>
          </View>
        </View>

        {/* Categories Section */}
        <View style={styles.section}>
          <View style={styles.sectionHeader}>
            <Text style={styles.sectionTitle}>Categories</Text>
          </View>
          
          <View style={styles.categoryCardOuter}>
            <View style={styles.categoryCardInner}>
              {categories.map((cat) => (
                <CategoryBar key={cat.id} category={cat} />
              ))}
            </View>
          </View>
        </View>

        {/* Recent Transactions Section */}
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
                    key={txn.id}
                    transaction={txn}
                    isLast={index === debitTransactions.length - 1}
                  />
                ))
              )}
            </View>
          </View>
        </View>
      </ScrollView>

      {/* Floating Action Button (FAB) */}
      <TouchableOpacity
        style={styles.fab}
        onPress={() => setModalVisible(true)}
        activeOpacity={0.9}
        accessibilityLabel="Add expense"
      >
        <Text style={styles.fabText}>+</Text>
      </TouchableOpacity>

      {/* Add Expense Modal */}
      <Modal
        animationType="slide"
        transparent={true}
        visible={modalVisible}
        onRequestClose={() => setModalVisible(false)}
      >
        <View style={styles.modalOverlay}>
          <KeyboardAvoidingView
            behavior={Platform.OS === 'ios' ? 'padding' : 'height'}
            style={styles.modalKeyboardAvoid}
          >
            <View style={styles.modalContent}>
              {/* Modal Header */}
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

              {/* Modal Body */}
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
                    {categories.map((cat) => {
                      const isSelected = cat.id === selectedCategoryId;
                      return (
                        <TouchableOpacity
                          key={cat.id}
                          style={[
                            styles.categoryPill,
                            isSelected && { backgroundColor: colors.primary, borderColor: colors.primary },
                          ]}
                          onPress={() => setSelectedCategoryId(cat.id)}
                        >
                          <Text
                            style={[
                              styles.categoryPillText,
                              isSelected && { color: colors.textOnPrimary },
                            ]}
                          >
                            {cat.name}
                          </Text>
                        </TouchableOpacity>
                      );
                    })}
                  </View>
                </View>

                <View style={styles.inputGroup}>
                  <Text style={styles.inputLabel}>Notes (Optional)</Text>
                  <TextInput
                    style={[styles.textInput, styles.textArea]}
                    placeholder="e.g. Weekly family shopping"
                    multiline
                    numberOfLines={3}
                    value={description}
                    onChangeText={setDescription}
                    placeholderTextColor={colors.textSecondary + '60'}
                  />
                </View>

                <TouchableOpacity
                  style={styles.submitButton}
                  onPress={handleAddExpense}
                  activeOpacity={0.8}
                >
                  <Text style={styles.submitButtonText}>Log Expense</Text>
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
  container: {
    flex: 1,
    backgroundColor: colors.background,
  },
  scrollView: {
    flex: 1,
  },
  scrollContent: {
    paddingTop: spacing.lg,
    paddingHorizontal: spacing.lg,
  },
  header: {
    marginBottom: spacing.xl,
    paddingHorizontal: spacing.sm,
  },
  headerTitle: {
    ...typography.displayMd,
    color: colors.text,
  },
  headerSubtitle: {
    ...typography.bodyMd,
    color: colors.textSecondary,
    opacity: 0.8,
    marginTop: 2,
  },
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
  masterHeader: {
    flexDirection: 'row',
    justifyContent: 'space-between',
    alignItems: 'flex-start',
    marginBottom: spacing.lg,
  },
  masterLabel: {
    ...typography.caption,
    color: colors.textSecondary,
    opacity: 0.7,
  },
  masterAmount: {
    ...typography.displayLg,
    fontSize: 28,
    color: colors.text,
    fontWeight: '700',
    marginTop: 2,
  },
  limitBadge: {
    backgroundColor: colors.background,
    borderColor: colors.border,
    borderWidth: 1,
    borderRadius: radii.full,
    paddingHorizontal: spacing.md,
    paddingVertical: spacing.xs,
  },
  limitBadgeText: {
    ...typography.caption,
    color: colors.primaryDark,
    fontWeight: '600',
  },
  progressBarTrack: {
    height: 10,
    backgroundColor: colors.borderLight,
    borderRadius: radii.full,
    overflow: 'hidden',
    marginBottom: spacing.md,
  },
  progressBarFill: {
    height: '100%',
    backgroundColor: colors.primary,
    borderRadius: radii.full,
  },
  masterFooter: {
    flexDirection: 'row',
    justifyContent: 'space-between',
    alignItems: 'center',
  },
  footerPct: {
    ...typography.bodySm,
    color: colors.textSecondary,
    opacity: 0.8,
  },
  footerRemaining: {
    ...typography.label,
    color: colors.primaryDark,
    fontWeight: '600',
  },
  footerRemainingOver: {
    color: colors.error,
  },
  section: {
    marginBottom: spacing.xl,
  },
  sectionHeader: {
    paddingHorizontal: spacing.sm,
    marginBottom: spacing.md,
  },
  sectionTitle: {
    ...typography.headingLg,
    color: colors.text,
  },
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
    paddingBottom: 0,
    margin: 1,
  },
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
  emptyState: {
    paddingVertical: spacing['2xl'],
    alignItems: 'center',
  },
  emptyStateText: {
    ...typography.bodyMd,
    color: colors.textSecondary,
    opacity: 0.6,
  },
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
  fabText: {
    fontSize: 32,
    color: colors.textOnPrimary,
    fontWeight: '300',
    marginTop: -2,
  },
  modalOverlay: {
    flex: 1,
    backgroundColor: colors.overlay,
    justifyContent: 'flex-end',
  },
  modalKeyboardAvoid: {
    justifyContent: 'flex-end',
  },
  modalContent: {
    backgroundColor: colors.surface,
    borderTopLeftRadius: radii.2xl,
    borderTopRightRadius: radii.2xl,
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
  modalTitle: {
    ...typography.headingLg,
    color: colors.text,
  },
  closeButton: {
    padding: spacing.xs,
  },
  closeButtonText: {
    fontSize: 20,
    color: colors.textSecondary,
    opacity: 0.7,
  },
  modalForm: {
    marginBottom: spacing.md,
  },
  inputGroup: {
    marginBottom: spacing.lg,
  },
  inputLabel: {
    ...typography.label,
    color: colors.text,
    marginBottom: spacing.xs,
    fontWeight: '600',
  },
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
  textArea: {
    minHeight: 80,
    textAlignVertical: 'top',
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
  categoryPillText: {
    ...typography.caption,
    color: colors.textSecondary,
    fontWeight: '600',
  },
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
  submitButtonText: {
    ...typography.headingMd,
    color: colors.textOnPrimary,
    letterSpacing: 0.3,
  },
});
