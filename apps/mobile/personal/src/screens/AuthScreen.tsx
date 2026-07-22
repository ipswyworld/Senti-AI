// Real phone-based auth, matching core/api's actual personal-tier
// contract (PersonalLoginRequest{phone}/PersonalRegisterRequest{phone,
// name?} - no password, no email, no OTP in beta mode - confirmed by
// reading core/api/src/api/handlers/auth.rs before writing this). The
// previous version collected email/password/fullName and never
// forwarded any of it anywhere; both buttons just called the store's
// fake signIn(). Now the phone number entered is what's actually sent.
import React, { useEffect, useState } from 'react';
import {
  View,
  Text,
  StyleSheet,
  TextInput,
  TouchableOpacity,
  SafeAreaView,
  StatusBar,
  KeyboardAvoidingView,
  Platform,
  ScrollView,
  ActivityIndicator,
} from 'react-native';
import LinearGradient from 'react-native-linear-gradient';
import { colors, gradients, radii, spacing, typography } from '../theme/colors';
import { useStore } from '../store/useStore';
import { authApi, getToken } from '../lib/api';
import { isBiometricsAvailable, hasBiometricUnlockEnabled, unlockWithBiometrics } from '../lib/biometrics';

interface AuthScreenProps {
  navigation: any;
}

export default function AuthScreen({ navigation }: AuthScreenProps) {
  const [mode, setMode] = useState<'login' | 'register'>('login');
  const [phone, setPhone] = useState('');
  const [fullName, setFullName] = useState('');
  const { signIn, isLoading, authError, bootstrap } = useStore();
  const [localError, setLocalError] = useState<string | null>(null);

  // Real, honestly-gated check: biometric login only ever shows for a
  // RETURNING user - hardware must support it, a real token from a
  // previous phone sign-in must still be sitting in storage, and the
  // user must have previously opted in via ProfileScreen's toggle.
  // First-time sign-in/registration still requires the real phone
  // number - there is no biometric account creation path.
  const [canUseBiometrics, setCanUseBiometrics] = useState(false);
  const [biometricBusy, setBiometricBusy] = useState(false);
  const [biometricError, setBiometricError] = useState<string | null>(null);

  useEffect(() => {
    (async () => {
      const [{ available }, enabled, token] = await Promise.all([
        isBiometricsAvailable(),
        hasBiometricUnlockEnabled(),
        getToken(),
      ]);
      setCanUseBiometrics(available && enabled && !!token);
    })();
  }, []);

  const handleBiometricLogin = async () => {
    setBiometricError(null);
    setBiometricBusy(true);
    try {
      const { success, error } = await unlockWithBiometrics();
      if (!success) {
        setBiometricError(error || 'Biometric unlock failed');
        return;
      }
      // Real success path: proceed with the already-stored real JWT by
      // re-running the same bootstrap() check StackNavigator relies on
      // (GET /api/v2/auth/me) - not a fabricated signed-in state.
      await bootstrap();
    } finally {
      setBiometricBusy(false);
    }
  };

  const isLogin = mode === 'login';

  const handleAuth = async () => {
    setLocalError(null);
    const trimmedPhone = phone.trim();
    if (!trimmedPhone) {
      setLocalError('Enter your phone number');
      return;
    }
    try {
      if (!isLogin) {
        // Registration issues its own token same as login; sign in
        // immediately with the same phone afterward via the store so
        // both paths land in the same authenticated state.
        await authApi.register(trimmedPhone, fullName.trim() || undefined);
      }
      await signIn(trimmedPhone);
    } catch (e: any) {
      setLocalError(e?.message || 'Sign-in failed');
    }
  };

  const toggleMode = () => {
    setMode(isLogin ? 'register' : 'login');
    setPhone('');
    setFullName('');
    setLocalError(null);
  };

  const errorText = localError || authError;

  return (
    <SafeAreaView style={styles.screen}>
      <StatusBar barStyle="dark-content" backgroundColor={colors.surface} />
      <KeyboardAvoidingView
        behavior={Platform.OS === 'ios' ? 'padding' : 'height'}
        style={styles.flex}
      >
        <ScrollView
          contentContainerStyle={styles.scrollContent}
          showsVerticalScrollIndicator={false}
          keyboardShouldPersistTaps="handled"
        >
          {/* Brand Header */}
          <View style={styles.brandSection}>
            <View style={styles.logoContainer}>
              <LinearGradient
                colors={gradients.primary as unknown as [string, string]}
                start={{ x: 0, y: 0 }}
                end={{ x: 1, y: 1 }}
                style={styles.logoGradient}
              >
                <Text style={styles.logoText}>S</Text>
              </LinearGradient>
            </View>
            <Text style={styles.brandName}>Senti AI</Text>
            <Text style={styles.brandTagline}>
              {isLogin ? 'Welcome back' : 'Create your account'}
            </Text>
          </View>

          {/* Form */}
          <View style={styles.formSection}>
            {!isLogin && (
              <View style={styles.inputGroup}>
                <Text style={styles.inputLabel}>Full Name (optional)</Text>
                <View style={styles.inputWrapper}>
                  <TextInput
                    style={styles.input}
                    placeholder="James Mwangi"
                    placeholderTextColor={colors.muted}
                    value={fullName}
                    onChangeText={setFullName}
                    autoCapitalize="words"
                    accessibilityLabel="Full name"
                  />
                </View>
              </View>
            )}

            <View style={styles.inputGroup}>
              <Text style={styles.inputLabel}>Phone number</Text>
              <View style={styles.inputWrapper}>
                <TextInput
                  style={styles.input}
                  placeholder="0712345678"
                  placeholderTextColor={colors.muted}
                  value={phone}
                  onChangeText={setPhone}
                  keyboardType="phone-pad"
                  autoCorrect={false}
                  accessibilityLabel="Phone number"
                  onSubmitEditing={handleAuth}
                />
              </View>
            </View>

            {errorText && (
              <Text style={styles.errorText} accessibilityLabel="Sign-in error">
                {errorText}
              </Text>
            )}

            {/* Primary Auth Button */}
            <TouchableOpacity
              style={styles.primaryButton}
              onPress={handleAuth}
              activeOpacity={0.85}
              disabled={isLoading}
              accessibilityLabel={isLogin ? 'Sign in' : 'Create account'}
            >
              <LinearGradient
                colors={gradients.primary as unknown as [string, string]}
                start={{ x: 0, y: 0 }}
                end={{ x: 1, y: 0 }}
                style={styles.primaryButtonGradient}
              >
                {isLoading ? (
                  <ActivityIndicator color={colors.textOnPrimary} />
                ) : (
                  <Text style={styles.primaryButtonText}>
                    {isLogin ? 'Sign In' : 'Create Account'}
                  </Text>
                )}
              </LinearGradient>
            </TouchableOpacity>

            {canUseBiometrics && (
              <>
                {biometricError && (
                  <Text style={styles.errorText} accessibilityLabel="Biometric error">
                    {biometricError}
                  </Text>
                )}
                <TouchableOpacity
                  style={styles.biometricButton}
                  onPress={handleBiometricLogin}
                  activeOpacity={0.8}
                  disabled={biometricBusy}
                  accessibilityLabel="Use biometric login"
                >
                  {biometricBusy ? (
                    <ActivityIndicator color={colors.primary} />
                  ) : (
                    <Text style={styles.biometricButtonText}>Use biometric login</Text>
                  )}
                </TouchableOpacity>
              </>
            )}
          </View>

          {/* Toggle Mode */}
          <View style={styles.toggleContainer}>
            <Text style={styles.toggleText}>
              {isLogin ? "Don't have an account? " : 'Already have an account? '}
            </Text>
            <TouchableOpacity onPress={toggleMode} accessibilityLabel={isLogin ? 'Switch to register' : 'Switch to login'}>
              <Text style={styles.toggleLink}>
                {isLogin ? 'Sign Up' : 'Sign In'}
              </Text>
            </TouchableOpacity>
          </View>
        </ScrollView>
      </KeyboardAvoidingView>
    </SafeAreaView>
  );
}

const styles = StyleSheet.create({
  screen: {
    flex: 1,
    backgroundColor: colors.surface,
  },
  flex: {
    flex: 1,
  },
  scrollContent: {
    flexGrow: 1,
    paddingHorizontal: spacing['2xl'],
    paddingBottom: spacing['3xl'],
  },
  brandSection: {
    alignItems: 'center',
    paddingTop: spacing['4xl'],
    paddingBottom: spacing['3xl'],
  },
  logoContainer: {
    marginBottom: spacing.lg,
    shadowColor: colors.primary,
    shadowOffset: { width: 0, height: 6 },
    shadowOpacity: 0.2,
    shadowRadius: 16,
    elevation: 6,
  },
  logoGradient: {
    width: 64,
    height: 64,
    borderRadius: radii.xl,
    justifyContent: 'center',
    alignItems: 'center',
  },
  logoText: {
    fontSize: 28,
    fontWeight: '700',
    color: colors.textOnPrimary,
    letterSpacing: -0.5,
  },
  brandName: {
    ...typography.displayMd,
    color: colors.text,
    marginBottom: spacing.xs,
  },
  brandTagline: {
    ...typography.bodyLg,
    color: colors.textSecondary,
    opacity: 0.7,
  },
  formSection: {
    flex: 1,
  },
  inputGroup: {
    marginBottom: spacing.xl,
  },
  inputLabel: {
    ...typography.label,
    color: colors.text,
    marginBottom: spacing.sm,
  },
  inputWrapper: {
    flexDirection: 'row',
    alignItems: 'center',
    backgroundColor: colors.inputBg,
    borderRadius: radii.md,
    borderWidth: 1.5,
    borderColor: colors.border,
  },
  input: {
    flex: 1,
    ...typography.bodyLg,
    color: colors.text,
    paddingHorizontal: spacing.lg,
    paddingVertical: spacing.md + 2,
  },
  errorText: {
    ...typography.bodySm,
    color: colors.error,
    marginBottom: spacing.lg,
    marginTop: -spacing.sm,
  },
  primaryButton: {
    borderRadius: radii.full,
    overflow: 'hidden',
    marginBottom: spacing['2xl'],
    shadowColor: colors.primary,
    shadowOffset: { width: 0, height: 6 },
    shadowOpacity: 0.25,
    shadowRadius: 16,
    elevation: 6,
  },
  primaryButtonGradient: {
    paddingVertical: spacing.lg,
    alignItems: 'center',
    borderRadius: radii.full,
  },
  primaryButtonText: {
    ...typography.headingMd,
    color: colors.textOnPrimary,
    letterSpacing: 0.3,
  },
  biometricButton: {
    borderRadius: radii.full,
    borderWidth: 1.5,
    borderColor: colors.border,
    paddingVertical: spacing.md + 2,
    alignItems: 'center',
    marginBottom: spacing.lg,
  },
  biometricButtonText: {
    ...typography.headingMd,
    color: colors.primary,
    letterSpacing: 0.3,
  },
  toggleContainer: {
    flexDirection: 'row',
    justifyContent: 'center',
    paddingTop: spacing['2xl'],
  },
  toggleText: {
    ...typography.bodyMd,
    color: colors.textSecondary,
    opacity: 0.7,
  },
  toggleLink: {
    ...typography.bodyMd,
    color: colors.primary,
    fontWeight: '600',
  },
});
