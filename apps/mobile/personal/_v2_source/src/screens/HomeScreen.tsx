import React from 'react';
import {
  View,
  Text,
  StyleSheet,
  ScrollView,
  SafeAreaView,
  StatusBar,
} from 'react-native';
import LinearGradient from 'react-native-linear-gradient';
import { colors, gradients, radii, spacing, typography } from '../theme/colors';
import {
  mockUser,
  mockTransactions,
  mockWeeklySpending,
  quickActions,
  formatKES,
  getTimeGreeting,
} from '../data/mockData';
import GradientCard from '../components/GradientCard';
import TransactionItem from '../components/TransactionItem';
import QuickAction from '../components/QuickAction';

interface HomeScreenProps {
  navigation: any;
}

export default function HomeScreen({ navigation }: HomeScreenProps) {
  const greeting = getTimeGreeting();
  const maxSpending = Math.max(...mockWeeklySpending.map((d) => d.amount));

  const navigateToTab = (screen: string) => {
    navigation.navigate(screen);
  };

  return (
    <SafeAreaView style={styles.screen}>
      <StatusBar barStyle="dark-content" backgroundColor={colors.background} />
      <ScrollView
        style={styles.scrollView}
        contentContainerStyle={styles.scrollContent}
        showsVerticalScrollIndicator={false}
      >
        {/* Greeting Header */}
        <View style={styles.greetingSection}>
          <View style={styles.greetingRow}>
            <View>
              <Text style={styles.greeting}>{greeting},</Text>
              <Text style={styles.userName}>{mockUser.name.split(' ')[0]} 👋</Text>
            </View>
            <View style={styles.avatar}>
              <Text style={styles.avatarText}>{mockUser.initials}</Text>
            </View>
          </View>
        </View>

        {/* Balance Card */}
        <View style={styles.section}>
          <GradientCard>
            <Text style={styles.balanceLabel}>Total Balance</Text>
            <Text style={styles.balanceAmount}>{formatKES(mockUser.balance)}</Text>
            <View style={styles.balanceRow}>
              <View style={styles.balanceStat}>
                <Text style={styles.balanceStatLabel}>Income</Text>
                <Text style={styles.balanceStatValue}>
                  ↑ {formatKES(mockUser.monthlyIncome)}
                </Text>
              </View>
              <View style={styles.balanceDivider} />
              <View style={styles.balanceStat}>
                <Text style={styles.balanceStatLabel}>Expenses</Text>
                <Text style={styles.balanceStatValue}>
                  ↓ {formatKES(mockUser.monthlyExpenses)}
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

        {/* Spending Chart */}
        <View style={styles.section}>
          <View style={styles.cardOuter}>
            <View style={styles.cardInner}>
              <View style={styles.sectionHeader}>
                <Text style={styles.sectionTitle}>Weekly Spending</Text>
                <Text style={styles.sectionSubtitle}>This week</Text>
              </View>
              <View style={styles.chartContainer}>
                {mockWeeklySpending.map((day, index) => {
                  const barHeight = (day.amount / maxSpending) * 100;
                  const isToday = index === new Date().getDay() - 1;
                  return (
                    <View key={day.day} style={styles.chartColumn}>
                      <Text style={styles.chartValue}>
                        {(day.amount / 1000).toFixed(1)}k
                      </Text>
                      <View style={styles.chartBarTrack}>
                        {isToday ? (
                          <LinearGradient
                            colors={gradients.primary as unknown as [string, string]}
                            start={{ x: 0, y: 1 }}
                            end={{ x: 0, y: 0 }}
                            style={[
                              styles.chartBar,
                              { height: `${barHeight}%` },
                            ]}
                          />
                        ) : (
                          <View
                            style={[
                              styles.chartBar,
                              styles.chartBarInactive,
                              { height: `${barHeight}%` },
                            ]}
                          />
                        )}
                      </View>
                      <Text
                        style={[
                          styles.chartLabel,
                          isToday && styles.chartLabelActive,
                        ]}
                      >
                        {day.day}
                      </Text>
                    </View>
                  );
                })}
              </View>
            </View>
          </View>
        </View>

        {/* Recent Transactions */}
        <View style={styles.section}>
          <View style={styles.cardOuter}>
            <View style={styles.cardInnerFlush}>
              <View style={[styles.sectionHeader, { paddingHorizontal: spacing.lg }]}>
                <Text style={styles.sectionTitle}>Recent Transactions</Text>
                <Text style={styles.seeAll}>View all</Text>
              </View>
              {mockTransactions.slice(0, 5).map((txn, index) => (
                <TransactionItem
                  key={txn.id}
                  transaction={txn}
                  isLast={index === 4}
                />
              ))}
            </View>
          </View>
        </View>

        <View style={{ height: spacing['3xl'] }} />
      </ScrollView>
    </SafeAreaView>
  );
}

const styles = StyleSheet.create({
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
  chartContainer: {
    flexDirection: 'row',
    justifyContent: 'space-between',
    alignItems: 'flex-end',
    height: 140,
  },
  chartColumn: {
    flex: 1,
    alignItems: 'center',
  },
  chartValue: {
    ...typography.caption,
    color: colors.textSecondary,
    opacity: 0.6,
    marginBottom: spacing.xs,
  },
  chartBarTrack: {
    flex: 1,
    width: 20,
    backgroundColor: colors.borderLight,
    borderRadius: radii.sm,
    justifyContent: 'flex-end',
    overflow: 'hidden',
    marginBottom: spacing.sm,
  },
  chartBar: {
    width: '100%',
    borderRadius: radii.sm,
    minHeight: 4,
  },
  chartBarInactive: {
    backgroundColor: colors.border,
  },
  chartLabel: {
    ...typography.caption,
    color: colors.textSecondary,
    opacity: 0.6,
  },
  chartLabelActive: {
    color: colors.primary,
    fontWeight: '600',
    opacity: 1,
  },
});
