// Encrypted app storage: the same interface as AsyncStorage, with every value sealed by AES-256-GCM. The key is made on
// this phone and kept in the platform keystore, which is built for small secrets and too small for the data itself.
//
// A value written by an older build is plain; it is read as it is and sealed the next time it is written.
import 'react-native-get-random-values'; // crypto.getRandomValues; must come before anything that needs it
import AsyncStorage from '@react-native-async-storage/async-storage';
import { gcm } from '@noble/ciphers/aes';
import { bytesToHex, hexToBytes } from '@noble/ciphers/utils';
import { randomBytes } from '@noble/ciphers/webcrypto';
import * as Keychain from 'react-native-keychain';

const SEALED = 'enc1:';
const NONCE_BYTES = 12;

// JSON with every non-ASCII character escaped, so one character is one byte (Hermes has had no TextDecoder).
const toBytes = (text: string) =>
  Uint8Array.from(
    JSON.stringify(text).replace(/[\u0080-\uffff]/g, (c) => '\\u' + c.charCodeAt(0).toString(16).padStart(4, '0')),
    (c) => c.charCodeAt(0),
  );
const fromBytes = (bytes: Uint8Array): string => {
  let out = '';
  for (let i = 0; i < bytes.length; i += 1) out += String.fromCharCode(bytes[i]);
  return JSON.parse(out);
};

export function createEncryptedStorage(service: string) {
  let key: Promise<Uint8Array> | null = null;

  async function loadKey(): Promise<Uint8Array> {
    const stored = await Keychain.getGenericPassword({ service });
    if (stored) return hexToBytes(stored.password);
    const fresh = randomBytes(32);
    await Keychain.setGenericPassword('storage', bytesToHex(fresh), {
      service,
      accessible: Keychain.ACCESSIBLE.WHEN_UNLOCKED_THIS_DEVICE_ONLY,
    });
    return fresh;
  }

  // One key for everybody who asks at once; a failed read of the keystore is tried again next time.
  const getKey = () => {
    if (!key) key = loadKey().catch((e) => { key = null; throw e; });
    return key;
  };

  // The entry's name is authenticated too, so a value copied to another account's entry does not open.
  const cipher = async (name: string, nonce: Uint8Array) => gcm(await getKey(), nonce, toBytes(name));

  return {
    async setItem(name: string, value: string): Promise<void> {
      const nonce = randomBytes(NONCE_BYTES);
      const sealed = (await cipher(name, nonce)).encrypt(toBytes(value));
      await AsyncStorage.setItem(name, SEALED + bytesToHex(nonce) + bytesToHex(sealed));
    },

    /** Null when there is no entry, or when it cannot be opened: the key is gone or the entry was altered. */
    async getItem(name: string): Promise<string | null> {
      const raw = await AsyncStorage.getItem(name);
      if (raw === null || !raw.startsWith(SEALED)) return raw;
      const nonceEnd = SEALED.length + NONCE_BYTES * 2;
      // Outside the try: a keystore that cannot be read right now is an error, not an empty entry.
      await getKey();
      try {
        const open = await cipher(name, hexToBytes(raw.slice(SEALED.length, nonceEnd)));
        return fromBytes(open.decrypt(hexToBytes(raw.slice(nonceEnd))));
      } catch {
        return null;
      }
    },

    removeItem: (name: string): Promise<void> => AsyncStorage.removeItem(name),
    getAllKeys: (): Promise<readonly string[]> => AsyncStorage.getAllKeys(),
  };
}
