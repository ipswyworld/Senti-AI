// Session token storage in the platform keystore (iOS Keychain / Android Keystore via react-native-keychain).
//
// The token used to live in AsyncStorage, which is plain, unencrypted app storage: readable from a device backup or a
// rooted/jailbroken phone. The security audit already claimed Keychain; this makes it true. A token left in
// AsyncStorage by an older build is moved into the keystore on first read and deleted from AsyncStorage.
import AsyncStorage from '@react-native-async-storage/async-storage';
import * as Keychain from 'react-native-keychain';

export function createSecureTokenStore(service: string, legacyAsyncStorageKey: string) {
  const options = { service, accessible: Keychain.ACCESSIBLE.WHEN_UNLOCKED_THIS_DEVICE_ONLY };

  async function getToken(): Promise<string | null> {
    const stored = await Keychain.getGenericPassword({ service });
    if (stored) return stored.password;
    // One-time migration from the old plain-storage location.
    const legacy = await AsyncStorage.getItem(legacyAsyncStorageKey);
    if (legacy) {
      await Keychain.setGenericPassword('session', legacy, options);
      await AsyncStorage.removeItem(legacyAsyncStorageKey);
      return legacy;
    }
    return null;
  }

  async function setToken(token: string): Promise<void> {
    await Keychain.setGenericPassword('session', token, options);
    await AsyncStorage.removeItem(legacyAsyncStorageKey);
  }

  async function clearToken(): Promise<void> {
    await Keychain.resetGenericPassword({ service });
    await AsyncStorage.removeItem(legacyAsyncStorageKey);
  }

  return { getToken, setToken, clearToken };
}
