import AsyncStorage from '@react-native-async-storage/async-storage';
import * as Keychain from 'react-native-keychain';
import { createEncryptedStorage } from '../encryptedStorage';

beforeEach(() => AsyncStorage.clear());

it('gives back what was stored, and nothing readable reaches app storage', async () => {
  const storage = createEncryptedStorage('test.storage');
  const value = JSON.stringify({ note: 'Chakula \u{1F35B} café', amount: 1500 });
  await storage.setItem('a', value);
  const raw = (await AsyncStorage.getItem('a'))!;
  expect(raw).toMatch(/^enc1:[0-9a-f]+$/);
  expect(raw).not.toContain('Chakula');
  expect(await storage.getItem('a')).toBe(value);
});

it('uses the key kept in the keystore after a restart, and a new nonce for every write', async () => {
  await createEncryptedStorage('test.storage').setItem('a', 'same');
  const first = await AsyncStorage.getItem('a');
  const restarted = createEncryptedStorage('test.storage');
  expect(await restarted.getItem('a')).toBe('same');
  await restarted.setItem('a', 'same');
  expect(await AsyncStorage.getItem('a')).not.toBe(first);
  expect(Keychain.setGenericPassword).toHaveBeenCalledTimes(1);
});

it('reads a plain value left by an older build, and seals it on the next write', async () => {
  const storage = createEncryptedStorage('test.storage');
  await AsyncStorage.setItem('a', '[1]');
  expect(await storage.getItem('a')).toBe('[1]');
  await storage.setItem('a', '[1,2]');
  expect(await AsyncStorage.getItem('a')).toMatch(/^enc1:/);
});

it('does not open an altered entry, one moved to another name, or one whose key is gone', async () => {
  const storage = createEncryptedStorage('test.storage');
  await storage.setItem('a', 'secret');
  const raw = (await AsyncStorage.getItem('a'))!;
  await AsyncStorage.setItem('b', raw);
  expect(await storage.getItem('b')).toBeNull();
  await AsyncStorage.setItem('a', raw.slice(0, -1) + (raw.endsWith('0') ? '1' : '0'));
  expect(await storage.getItem('a')).toBeNull();
  await AsyncStorage.setItem('a', raw);
  (Keychain as any).__store.clear();
  expect(await createEncryptedStorage('test.storage').getItem('a')).toBeNull();
});

it('a keystore that cannot be read is an error, and works again once it can', async () => {
  const storage = createEncryptedStorage('test.storage');
  (Keychain.getGenericPassword as jest.Mock).mockRejectedValueOnce(new Error('locked'));
  await expect(storage.setItem('a', '1')).rejects.toThrow('locked');
  await storage.setItem('a', '1');
  expect(await storage.getItem('a')).toBe('1');
});
