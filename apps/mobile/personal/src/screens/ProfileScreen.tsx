// Real profile screen. The previous version hardcoded a 7-item
// "aiMemories" list with specific invented figures (KES 185,000 salary,
// KES 300,000 emergency fund target, named bank products) presented as
// if Senti had actually learned them - it hadn't; nothing ever wrote or
// read real memory data here. Now pulls the real account identity from
// GET /api/v2/auth/me and the real personalization facts from GET
// /api/v2/me/memory (core/api/src/me.rs, same endpoints already
// real and used by apps/web/personal's Settings > Memory section).
import React, { useCallback, useEffect, useState } from 'react';
import {
  View,
  Text,
  StyleSheet,
  ScrollView,
  SafeAreaView,
  StatusBar,
  TouchableOpacity,
  Alert,
  ActivityIndicator,
  Switch,
} from 'react-native';
import { colors, radii, spacing, typography } from '../theme/colors';
import { useStore } from '../store/useStore';
import { useOfflineSync } from '../lib/offlineSync';
import { authApi, memoryApi } from '../lib/api';
import {
  isBiometricsAvailable,
  hasBiometricUnlockEnabled,
  enableBiometricUnlock,
  disableBiometricUnlock,
} from '../lib/biometrics';

interface MeResponse {
  user_hash_prefix: string;
  tier: string;
  name_display: string | null;
  member_since: string;
}

export default function ProfileScreen() {
  const signOut = useStore((s) => s.signOut);
  const pending = useOfflineSync((s) => s.pending);
  const failed = useOfflineSync((s) => s.failed);
  const [me, setMe] = useState<MeResponse | null>(null);
  const [memory, setMemory] = useState<Record<string, any> | null>(null);
  const [loading, setLoading] = useState(true);

  // Real biometric-unlock toggle state: only ever surfaced if this
  // device's hardware genuinely supports it (isBiometricsAvailable()) -
  // no toggle shown, let alone enabled, on devices/simulators without
  // real biometric hardware/enrollment.
  const [biometricSupported, setBiometricSupported] = useState(false);
  const [biometricEnabled, setBiometricEnabled] = useState(false);
  const [biometricBusy, setBiometricBusy] = useState(false);

  const load = useCallback(async () => {
    try {
      const [meResp, memResp, bioAvail, bioEnabled] = await Promise.all([
        authApi.me().catch(() => null),
        memoryApi.get().catch(() => null),
        isBiometricsAvailable(),
        hasBiometricUnlockEnabled(),
      ]);
      setMe(meResp as MeResponse);
      setMemory(memResp);
      setBiometricSupported(bioAvail.available);
      setBiometricEnabled(bioEnabled);
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => { load(); }, [load]);

  const handleToggleBiometric = async (next: boolean) => {
    setBiometricBusy(true);
    try {
      if (next) {
        const { success, error } = await enableBiometricUnlock();
        if (success) {
          setBiometricEnabled(true);
        } else {
          Alert.alert('Couldn\'t enable biometric unlock', error || 'Please try again');
        }
      } else {
        await disableBiometricUnlock();
        setBiometricEnabled(false);
      }
    } finally {
      setBiometricBusy(false);
    }
  };

  const handleSignOut = () => {
    const waiting = pending.length + failed.length;
    Alert.alert(
      'Sign Out',
      waiting > 0
        ? `${waiting} ${waiting === 1 ? 'expense has' : 'expenses have'} not reached Senti yet. Signing out while offline deletes ${waiting === 1 ? 'it' : 'them'} from this phone.`
        : 'Are you sure you want to sign out of Senti AI?',
      [
        { text: 'Cancel', style: 'cancel' },
        { text: 'Sign Out', style: 'destructive', onPress: signOut },
      ],
      { cancelable: true }
    );
  };

  const memoryEntries = memory
    ? Object.entries(memory).filter(([k, v]) => v !== null && v !== undefined && v !== '' && k !== 'updated_at')
    : [];

  const joinedLabel = me?.member_since
    ? new Date(me.member_since).toLocaleDateString('en-KE', { month: 'long', year: 'numeric' })
    : null;

  return (
    <SafeAreaView style={styles.container}>
      <StatusBar barStyle="dark-content" backgroundColor={colors.background} />

      <ScrollView
        style={styles.scrollView}
        contentContainerStyle={styles.scrollContent}
        showsVerticalScrollIndicator={false}
      >
        {loading ? (
          <View style={styles.centerState}>
            <ActivityIndicator color={colors.primary} />
          </View>
        ) : (
          <>
            <View style={styles.profileHeader}>
              <View style={styles.avatarLarge}>
                <Text style={styles.avatarLargeText}>
                  {(me?.name_display || me?.user_hash_prefix || '?').slice(0, 2).toUpperCase()}
                </Text>
              </View>
              <Text style={styles.userName}>{me?.name_display || 'Senti user'}</Text>
              <Text style={styles.userPhone}>{me?.tier ? `${me.tier} tier` : ''}</Text>
              {joinedLabel && (
                <View style={styles.joinedBadge}>
                  <Text style={styles.joinedBadgeText}>Member since {joinedLabel}</Text>
                </View>
              )}
            </View>

            <View style={styles.section}>
              <View style={styles.sectionHeader}>
                <Text style={styles.sectionTitle}>Senti AI Memory</Text>
                <Text style={styles.sectionSubtitle}>
                  What Senti has actually learned to personalize advice
                </Text>
              </View>

              <View style={styles.cardOuter}>
                <View style={styles.cardInner}>
                  {memoryEntries.length === 0 ? (
                    <View style={styles.emptyMemory}>
                      <Text style={styles.emptyMemoryText}>
                        Nothing memorized yet — Senti learns as you chat and add settings.
                      </Text>
                    </View>
                  ) : (
                    memoryEntries.map(([key, value], index) => (
                      <View
                        key={key}
                        style={[
                          styles.memoryRow,
                          index !== memoryEntries.length - 1 && styles.borderBottom,
                        ]}
                      >
                        <View style={styles.memoryKeyCol}>
                          <Text style={styles.memoryDot}>⚡</Text>
                          <Text style={styles.memoryKey}>{key.replace(/_/g, ' ')}</Text>
                        </View>
                        <Text style={styles.memoryValue} numberOfLines={2}>
                          {typeof value === 'string' ? value : JSON.stringify(value)}
                        </Text>
                      </View>
                    ))
                  )}
                </View>
              </View>
            </View>

            {biometricSupported && (
              <View style={styles.section}>
                <View style={styles.sectionHeader}>
                  <Text style={styles.sectionTitle}>Security</Text>
                </View>
                <View style={styles.cardOuter}>
                  <View style={[styles.cardInner, styles.biometricRow]}>
                    <View style={{ flex: 1 }}>
                      <Text style={styles.memoryKey}>Biometric unlock</Text>
                      <Text style={styles.sectionSubtitle}>
                        Use Face ID / fingerprint to unlock your existing session
                      </Text>
                    </View>
                    {biometricBusy ? (
                      <ActivityIndicator color={colors.primary} />
                    ) : (
                      <Switch
                        value={biometricEnabled}
                        onValueChange={handleToggleBiometric}
                        trackColor={{ true: colors.primary, false: colors.border }}
                        accessibilityLabel="Enable biometric unlock"
                      />
                    )}
                  </View>
                </View>
              </View>
            )}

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
          </>
        )}
      </ScrollView>
    </SafeAreaView>
  );
}

const styles = StyleSheet.create({
  container: { flex: 1, backgroundColor: colors.background },
  scrollView: { flex: 1 },
  scrollContent: { paddingTop: spacing.xl, paddingHorizontal: spacing.lg, paddingBottom: spacing['4xl'] },
  centerState: { paddingVertical: spacing['4xl'], alignItems: 'center' },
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
  avatarLargeText: { fontSize: 32, fontWeight: '700', color: colors.textOnPrimary, letterSpacing: 1 },
  userName: { ...typography.displayMd, color: colors.text, marginBottom: spacing.xs },
  userPhone: { ...typography.bodySm, color: colors.textSecondary, opacity: 0.6, marginBottom: spacing.md, textTransform: 'capitalize' },
  joinedBadge: {
    backgroundColor: colors.borderLight,
    borderWidth: 1,
    borderColor: colors.border,
    borderRadius: radii.full,
    paddingHorizontal: spacing.md,
    paddingVertical: spacing.xs,
  },
  joinedBadgeText: { ...typography.caption, color: colors.primaryDark, fontWeight: '600' },
  section: { marginBottom: spacing.xl },
  sectionHeader: { paddingHorizontal: spacing.sm, marginBottom: spacing.md },
  sectionTitle: { ...typography.headingLg, color: colors.text },
  sectionSubtitle: { ...typography.caption, color: colors.textSecondary, opacity: 0.7, marginTop: 2 },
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
  cardInner: { backgroundColor: colors.surface, borderRadius: radii.lg - 1, paddingVertical: spacing.sm, margin: 1 },
  biometricRow: {
    flexDirection: 'row',
    alignItems: 'center',
    justifyContent: 'space-between',
    paddingHorizontal: spacing.lg,
    paddingVertical: spacing.sm,
  },
  emptyMemory: { paddingVertical: spacing['2xl'], paddingHorizontal: spacing.lg, alignItems: 'center' },
  emptyMemoryText: { ...typography.bodySm, color: colors.textSecondary, opacity: 0.7, textAlign: 'center' },
  memoryRow: {
    flexDirection: 'row',
    justifyContent: 'space-between',
    alignItems: 'center',
    paddingVertical: spacing.md,
    paddingHorizontal: spacing.lg,
  },
  memoryKeyCol: { flexDirection: 'row', alignItems: 'center', flex: 0.45 },
  memoryDot: { marginRight: spacing.sm, fontSize: 14 },
  memoryKey: { ...typography.label, color: colors.text, fontWeight: '600', textTransform: 'capitalize' },
  memoryValue: { ...typography.bodySm, color: colors.textSecondary, textAlign: 'right', flex: 0.55 },
  borderBottom: { borderBottomWidth: 1, borderBottomColor: colors.borderLight },
  btnContainer: { marginTop: spacing.xl },
  signOutButton: {
    backgroundColor: colors.surface,
    borderColor: colors.error + '40',
    borderWidth: 1.5,
    borderRadius: radii.full,
    paddingVertical: spacing.lg,
    alignItems: 'center',
  },
  signOutButtonText: { ...typography.headingMd, color: colors.error, fontWeight: '700' },
});
