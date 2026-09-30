import AsyncStorage from '@react-native-async-storage/async-storage';
import {
  disableBiometricUnlock,
  enableBiometricUnlock,
  hasBiometricUnlockEnabled,
  isBiometricsAvailable,
  unlockWithBiometrics,
} from '../biometrics';

const bio = (jest.requireMock('react-native-biometrics') as any).__instance;
const FLAG = 'senti_biometric_enabled';

beforeEach(async () => {
  await AsyncStorage.clear();
  bio.isSensorAvailable.mockResolvedValue({ available: true, biometryType: 'FaceID' });
  bio.biometricKeysExist.mockResolvedValue({ keysExist: true });
  bio.createKeys.mockResolvedValue({ publicKey: 'pk' });
  bio.createSignature.mockResolvedValue({ success: true, signature: 's' });
  bio.deleteKeys.mockResolvedValue({ keysDeleted: true });
});

describe('isBiometricsAvailable', () => {
  it('reports the hardware result', async () => {
    expect(await isBiometricsAvailable()).toMatchObject({ available: true, biometryType: 'FaceID' });
  });
  it('fails closed (not thrown) when the native module errors', async () => {
    bio.isSensorAvailable.mockRejectedValue(new Error('module missing'));
    expect(await isBiometricsAvailable()).toEqual({ available: false, biometryType: null, error: 'module missing' });
  });
});

describe('enableBiometricUnlock', () => {
  it('refuses when no sensor is available and sets no flag', async () => {
    bio.isSensorAvailable.mockResolvedValue({ available: false });
    expect(await enableBiometricUnlock()).toEqual({ success: false, error: 'Biometrics not available on this device' });
    expect(await hasBiometricUnlockEnabled()).toBe(false);
  });

  it('creates keys only if none exist, requires a real prompt, then sets the flag', async () => {
    bio.biometricKeysExist.mockResolvedValue({ keysExist: false });
    expect(await enableBiometricUnlock()).toEqual({ success: true });
    expect(bio.createKeys).toHaveBeenCalledTimes(1);
    expect(bio.createSignature).toHaveBeenCalledTimes(1);
    expect(await hasBiometricUnlockEnabled()).toBe(true);
  });

  it('reuses existing keys rather than invalidating them', async () => {
    await enableBiometricUnlock();
    expect(bio.createKeys).not.toHaveBeenCalled();
  });

  it('does NOT enable when the user cancels the prompt', async () => {
    bio.createSignature.mockResolvedValue({ success: false, error: 'User cancelled' });
    expect(await enableBiometricUnlock()).toEqual({ success: false, error: 'User cancelled' });
    expect(await hasBiometricUnlockEnabled()).toBe(false);
  });
});

describe('unlockWithBiometrics', () => {
  it('requires opt-in first', async () => {
    expect(await unlockWithBiometrics()).toEqual({ success: false, error: 'Biometric unlock not enabled' });
    expect(bio.createSignature).not.toHaveBeenCalled();
  });

  it('succeeds after opt-in with a successful prompt', async () => {
    await AsyncStorage.setItem(FLAG, 'true');
    expect(await unlockWithBiometrics()).toEqual({ success: true });
  });

  it('resets the flag and is honest when the key is gone (e.g. new fingerprint enrolled)', async () => {
    await AsyncStorage.setItem(FLAG, 'true');
    bio.biometricKeysExist.mockResolvedValue({ keysExist: false });
    const out = await unlockWithBiometrics();
    expect(out.success).toBe(false);
    expect(out.error).toMatch(/re-enable/);
    expect(await hasBiometricUnlockEnabled()).toBe(false);
  });

  it('propagates a failed prompt and a thrown native error', async () => {
    await AsyncStorage.setItem(FLAG, 'true');
    bio.createSignature.mockResolvedValueOnce({ success: false });
    expect(await unlockWithBiometrics()).toEqual({ success: false, error: 'Biometric unlock failed' });
    bio.createSignature.mockRejectedValueOnce(new Error('native'));
    expect(await unlockWithBiometrics()).toEqual({ success: false, error: 'native' });
  });
});

describe('disableBiometricUnlock', () => {
  it('clears the flag and tolerates deleteKeys failing', async () => {
    await AsyncStorage.setItem(FLAG, 'true');
    bio.deleteKeys.mockRejectedValue(new Error('none'));
    await expect(disableBiometricUnlock()).resolves.toBeUndefined();
    expect(await hasBiometricUnlockEnabled()).toBe(false);
  });
});
