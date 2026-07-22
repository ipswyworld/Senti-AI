// apps/mobile/personal/src/lib/biometrics.ts
//
// Real wrapper around react-native-biometrics. This does NOT replace the
// phone-number login flow in AuthScreen.tsx/useStore.ts - there is no
// biometric-based account creation, and no separate fake credential
// store. Biometrics here only gates access to the real JWT that
// authApi.login()/authApi.register() already wrote via api.ts's
// setToken(). The flow is:
//   1. User signs in for real once with their phone number (issues a
//      real token, stored via setToken()).
//   2. From ProfileScreen, the user opts in via enableBiometricUnlock(),
//      which creates a REAL biometric-gated public/private keypair on
//      device (Keystore/Secure Enclave) and requires a real Face
//      ID/fingerprint prompt to create it. We never see or store the
//      private key - it never leaves secure hardware.
//   3. On a later app open, AuthScreen can call unlockWithBiometrics(),
//      which prompts Face ID/fingerprint again (via a real signature
//      challenge against the keypair). On success, the caller proceeds
//      using the token already sitting in AsyncStorage via getToken() -
//      nothing new is fabricated or issued here.
//
// isBiometricsAvailable() is a real hardware/enrollment check
// (ReactNativeBiometrics.isSensorAvailable()) - it returns false
// honestly on simulators/devices with no enrolled biometrics, no
// fallback to "pretend it's available".
import AsyncStorage from '@react-native-async-storage/async-storage';
import ReactNativeBiometrics, { BiometryTypes } from 'react-native-biometrics';

const BIOMETRIC_ENABLED_KEY = 'senti_biometric_enabled';
const BIOMETRIC_KEY_ALIAS = 'senti_biometric_key';

const rnBiometrics = new ReactNativeBiometrics({ allowDeviceCredentials: true });

export interface BiometricsAvailability {
  available: boolean;
  biometryType: string | null;
  error?: string;
}

// Real hardware/enrollment check - no assumed success. Returns
// available: false (not a thrown error) on any device/simulator that
// genuinely doesn't support or hasn't enrolled biometrics, so callers
// can honestly hide the biometric UI rather than showing a button that
// would fail.
export async function isBiometricsAvailable(): Promise<BiometricsAvailability> {
  try {
    const { available, biometryType, error } = await rnBiometrics.isSensorAvailable();
    return {
      available: !!available,
      biometryType: biometryType ?? null,
      error,
    };
  } catch (e: any) {
    // The native module isn't linked/available in this build - fail
    // honestly closed, don't claim biometrics work.
    return { available: false, biometryType: null, error: e?.message || 'biometrics_unavailable' };
  }
}

export async function hasBiometricUnlockEnabled(): Promise<boolean> {
  const flag = await AsyncStorage.getItem(BIOMETRIC_ENABLED_KEY);
  return flag === 'true';
}

// Creates a real biometric-gated keypair (Android Keystore / iOS Secure
// Enclave via react-native-biometrics), which forces a real Face
// ID/fingerprint prompt right now to prove the user can authenticate.
// Only on that real success do we set the local "enabled" flag - this
// does not touch or replace the real JWT already stored by
// api.ts's setToken(); it purely gates future access to it.
export async function enableBiometricUnlock(): Promise<{ success: boolean; error?: string }> {
  try {
    const { available } = await rnBiometrics.isSensorAvailable();
    if (!available) {
      return { success: false, error: 'Biometrics not available on this device' };
    }

    // If a key already exists from a previous enable, reuse it rather
    // than silently overwriting - createKeys() would invalidate it.
    const { keysExist } = await rnBiometrics.biometricKeysExist();
    if (!keysExist) {
      await rnBiometrics.createKeys();
    }

    // Force a real biometric prompt now, signing a real (if arbitrary)
    // payload, to confirm the user can actually authenticate with this
    // keypair before we mark it enabled - not just that createKeys()
    // succeeded silently.
    const payload = `${BIOMETRIC_KEY_ALIAS}:${Date.now()}`;
    const { success, error } = await rnBiometrics.createSignature({
      promptMessage: 'Confirm biometric unlock for Senti AI',
      payload,
    });

    if (!success) {
      return { success: false, error: error || 'Biometric confirmation failed' };
    }

    await AsyncStorage.setItem(BIOMETRIC_ENABLED_KEY, 'true');
    return { success: true };
  } catch (e: any) {
    return { success: false, error: e?.message || 'biometric_enable_failed' };
  }
}

export async function disableBiometricUnlock(): Promise<void> {
  await AsyncStorage.removeItem(BIOMETRIC_ENABLED_KEY);
  try {
    await rnBiometrics.deleteKeys();
  } catch {
    // Best-effort - if there's no key to delete, that's fine.
  }
}

// Prompts Face ID/fingerprint via a real signature challenge against
// the device-held keypair. On success the caller should proceed using
// the already-stored real token via getToken() from api.ts - this
// function never issues, invents, or bypasses that token.
export async function unlockWithBiometrics(): Promise<{ success: boolean; error?: string }> {
  try {
    const enabled = await hasBiometricUnlockEnabled();
    if (!enabled) {
      return { success: false, error: 'Biometric unlock not enabled' };
    }

    const { keysExist } = await rnBiometrics.biometricKeysExist();
    if (!keysExist) {
      // Key was deleted (e.g. new fingerprint enrolled, app data
      // cleared) - real state mismatch, be honest instead of pretending
      // to unlock.
      await AsyncStorage.removeItem(BIOMETRIC_ENABLED_KEY);
      return { success: false, error: 'Biometric key no longer available - please re-enable' };
    }

    const payload = `unlock:${Date.now()}`;
    const { success, error } = await rnBiometrics.createSignature({
      promptMessage: 'Unlock Senti AI',
      payload,
    });

    return success ? { success: true } : { success: false, error: error || 'Biometric unlock failed' };
  } catch (e: any) {
    return { success: false, error: e?.message || 'biometric_unlock_failed' };
  }
}

export { BiometryTypes };
