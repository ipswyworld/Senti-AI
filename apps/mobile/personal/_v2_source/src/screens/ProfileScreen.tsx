import React from 'react';
import {
  View,
  Text,
  StyleSheet,
  ScrollView,
  SafeAreaView,
  StatusBar,
  TouchableOpacity,
  Alert,
} from 'react-native';
import { colors, radii, spacing, typography } from '../theme/colors';
import { mockUser, profileSettings } from '../data/mockData';
import { useStore } from '../store/useStore';

export default function ProfileScreen() {
  const signOut = useStore((s) => s.signOut);

  const handleSignOut = () => {
    Alert.alert(
      'Sign Out',
      'Are you sure you want to sign out of Senti AI?',
      [
        { text: 'Cancel', style: 'cancel' },
        { text: 'Sign Out', style: 'destructive', onPress: signOut },
      ],
      { cancelable: true }
    );
  };

  // Mock AI memories captured by Senti
  const aiMemories = [
    { key: 'Risk Profile', value: 'Moderate-Conservative' },
    { key: 'Savings Target', value: 'KES 300,000 Emergency Fund' },
    { key: 'Preferred Channels', value: 'M-Pesa, KCB Money Market Fund' },
    { key: 'Commute Pattern', value: 'Westlands to CBD (Uber/Matatu)' },
    { key: 'Dependents', value: '1 (Tracks school fees cycles)' },
    { key: 'Monthly Net Income', value: 'KES 185,000 (Safaricom payroll)' },
    { key: 'Tax Profile', value: 'KRA PAYE Compliant (Resident)' },
  ];

  const settingIconMap: Record<string, string> = {
    'dollar-sign': '💵',
    'bell': '🔔',
    'lock': '🔒',
    'help-circle': '❓',
    'info': 'ℹ️',
  };

  return (
    <SafeAreaView style={styles.container}>
      <StatusBar barStyle="dark-content" backgroundColor={colors.background} />
      
      <ScrollView
        style={styles.scrollView}
        contentContainerStyle={styles.scrollContent}
        showsVerticalScrollIndicator={false}
      >
        {/* Profile Header */}
        <View style={styles.profileHeader}>
          <View style={styles.avatarLarge}>
            <Text style={styles.avatarLargeText}>{mockUser.initials}</Text>
          </View>
          <Text style={styles.userName}>{mockUser.name}</Text>
          <Text style={styles.userEmail}>{mockUser.email}</Text>
          <Text style={styles.userPhone}>{mockUser.phone}</Text>
          <View style={styles.joinedBadge}>
            <Text style={styles.joinedBadgeText}>Member since June 2026</Text>
          </View>
        </View>

        {/* AI Financial Memory Viewer */}
        <View style={styles.section}>
          <View style={styles.sectionHeader}>
            <Text style={styles.sectionTitle}>Senti AI Memory</Text>
            <Text style={styles.sectionSubtitle}>
              Fact base memorized to personalize advice
            </Text>
          </View>
          
          <View style={styles.cardOuter}>
            <View style={styles.cardInner}>
              {aiMemories.map((mem, index) => (
                <View
                  key={mem.key}
                  style={[
                    styles.memoryRow,
                    index !== aiMemories.length - 1 && styles.borderBottom,
                  ]}
                >
                  <View style={styles.memoryKeyCol}>
                    <Text style={styles.memoryDot}>⚡</Text>
                    <Text style={styles.memoryKey}>{mem.key}</Text>
                  </View>
                  <Text style={styles.memoryValue}>{mem.value}</Text>
                </View>
              ))}
            </View>
          </View>
        </View>

        {/* Profile Settings */}
        <View style={styles.section}>
          <View style={styles.sectionHeader}>
            <Text style={styles.sectionTitle}>App Preferences</Text>
          </View>
          
          <View style={styles.cardOuter}>
            <View style={styles.cardInner}>
              {profileSettings.map((set, index) => (
                <TouchableOpacity
                  key={set.id}
                  style={[
                    styles.settingRow,
                    index !== profileSettings.length - 1 && styles.borderBottom,
                  ]}
                  activeOpacity={0.7}
                >
                  <View style={styles.settingLabelRow}>
                    <Text style={styles.settingIcon}>
                      {settingIconMap[set.icon] || '⚙️'}
                    </Text>
                    <Text style={styles.settingLabel}>{set.label}</Text>
                  </View>
                  <View style={styles.settingValueRow}>
                    {set.value ? <Text style={styles.settingValue}>{set.value}</Text> : null}
                    <Text style={styles.arrow}>❯</Text>
                  </View>
                </TouchableOpacity>
              ))}
            </View>
          </View>
        </View>

        {/* Sign Out Button */}
        <View style={styles.btnContainer}>
          <TouchableOpacity
            style={styles.signOutButton}
            onPress={handleSignOut}
            activeOpacity={0.8}
            accessibilityLabel="Sign out from application"
          >
            <Text style={styles.signOutButtonText}>Sign Out Account</Text>
          </TouchableOpacity>
        </View>
      </ScrollView>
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
    paddingTop: spacing.xl,
    paddingHorizontal: spacing.lg,
    paddingBottom: spacing['4xl'],
  },
  profileHeader: {
    alignItems: 'center',
    marginBottom: spacing['2xl'],
    paddingBottom: spacing.lg,
    borderBottomWidth: 1.5,
    borderBottomColor: colors.borderLight,
  },
  avatarLarge: {
    width: 84,
    height: 84,
    borderRadius: 42,
    backgroundColor: colors.primary,
    justifyContent: 'center',
    alignItems: 'center',
    shadowColor: colors.primary,
    shadowOffset: { width: 0, height: 6 },
    shadowOpacity: 0.25,
    shadowRadius: 16,
    elevation: 6,
    marginBottom: spacing.md,
  },
  avatarLargeText: {
    fontSize: 32,
    fontWeight: '700',
    color: colors.textOnPrimary,
    letterSpacing: 1,
  },
  userName: {
    ...typography.displayMd,
    color: colors.text,
    marginBottom: spacing.xs,
  },
  userEmail: {
    ...typography.bodyMd,
    color: colors.textSecondary,
    opacity: 0.8,
    marginBottom: 2,
  },
  userPhone: {
    ...typography.bodySm,
    color: colors.textSecondary,
    opacity: 0.6,
    marginBottom: spacing.md,
  },
  joinedBadge: {
    backgroundColor: colors.borderLight,
    borderWidth: 1,
    borderColor: colors.border,
    borderRadius: radii.full,
    paddingHorizontal: spacing.md,
    paddingVertical: spacing.xs,
  },
  joinedBadgeText: {
    ...typography.caption,
    color: colors.primaryDark,
    fontWeight: '600',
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
  sectionSubtitle: {
    ...typography.caption,
    color: colors.textSecondary,
    opacity: 0.7,
    marginTop: 2,
  },
  cardOuter: {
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
  cardInner: {
    backgroundColor: colors.surface,
    borderRadius: radii.lg - 1,
    paddingVertical: spacing.sm,
    margin: 1,
  },
  memoryRow: {
    flexDirection: 'row',
    justifyContent: 'space-between',
    alignItems: 'center',
    paddingVertical: spacing.md,
    paddingHorizontal: spacing.lg,
  },
  memoryKeyCol: {
    flexDirection: 'row',
    alignItems: 'center',
    flex: 0.45,
  },
  memoryDot: {
    marginRight: spacing.sm,
    fontSize: 14,
  },
  memoryKey: {
    ...typography.label,
    color: colors.text,
    fontWeight: '600',
  },
  memoryValue: {
    ...typography.bodySm,
    color: colors.textSecondary,
    textAlign: 'right',
    flex: 0.55,
  },
  settingRow: {
    flexDirection: 'row',
    justifyContent: 'space-between',
    alignItems: 'center',
    paddingVertical: spacing.md,
    paddingHorizontal: spacing.lg,
  },
  borderBottom: {
    borderBottomWidth: 1,
    borderBottomColor: colors.borderLight,
  },
  settingLabelRow: {
    flexDirection: 'row',
    alignItems: 'center',
  },
  settingIcon: {
    marginRight: spacing.md,
    fontSize: 18,
  },
  settingLabel: {
    ...typography.bodyMd,
    color: colors.text,
    fontWeight: '500',
  },
  settingValueRow: {
    flexDirection: 'row',
    alignItems: 'center',
  },
  settingValue: {
    ...typography.bodySm,
    color: colors.textSecondary,
    opacity: 0.7,
    marginRight: spacing.sm,
  },
  arrow: {
    fontSize: 10,
    color: colors.tabBarInactive,
  },
  btnContainer: {
    marginTop: spacing.xl,
  },
  signOutButton: {
    backgroundColor: colors.surface,
    borderColor: colors.error + '40',
    borderWidth: 1.5,
    borderRadius: radii.full,
    paddingVertical: spacing.lg,
    alignItems: 'center',
  },
  signOutButtonText: {
    ...typography.headingMd,
    color: colors.error,
    fontWeight: '700',
  },
});
