import AsyncStorage from '@react-native-async-storage/async-storage';
import * as Keychain from 'react-native-keychain';
import { createSecureTokenStore } from '../secureToken';

const store = createSecureTokenStore('test.session', 'legacy_token_key');

describe('secure token store', () => {
  beforeEach(() => AsyncStorage.clear());

  it('keeps the token in the keystore only', async () => {
    await store.setToken('t1');
    expect(await store.getToken()).toBe('t1');
    expect(await AsyncStorage.getItem('legacy_token_key')).toBeNull();
    expect(Keychain.setGenericPassword).toHaveBeenCalledWith('session', 't1', expect.objectContaining({ service: 'test.session' }));
  });

  it('moves a token left in AsyncStorage by an older build into the keystore', async () => {
    await AsyncStorage.setItem('legacy_token_key', 'old');
    expect(await store.getToken()).toBe('old');
    expect(await AsyncStorage.getItem('legacy_token_key')).toBeNull();
    expect(await store.getToken()).toBe('old'); // now served from the keystore
  });

  it('clear removes it from both places', async () => {
    await store.setToken('t2');
    await AsyncStorage.setItem('legacy_token_key', 'stale');
    await store.clearToken();
    expect(await store.getToken()).toBeNull();
  });
});
