import AsyncStorage from '@react-native-async-storage/async-storage';
import { clearToken, setToken } from '../api';
import { accountOf, cachedGet, clearOfflineData, useOfflineSync } from '../offlineSync';
import { installFakeApi } from '../../../jest/fakeApi';

const jwt = (sub: string) => `h.${Buffer.from(JSON.stringify({ sub })).toString('base64url')}.s`;
const PATH = '/api/v2/me/transactions';
const offline = () => { throw new TypeError('Network request failed'); };

beforeEach(async () => {
  await AsyncStorage.clear();
  useOfflineSync.setState({ pending: [], failed: [], syncedAt: 0 });
});

it('reads the account from the session token', () => {
  expect(accountOf(jwt('alice'))).toBe('alice');
  expect(accountOf('not-a-jwt')).toBe('unknown');
  expect(accountOf(null)).toBeNull();
});

it("never sends one account's queued write with another account's session", async () => {
  await setToken(jwt('alice'));
  installFakeApi({ [`POST ${PATH}`]: offline });
  expect(await useOfflineSync.getState().submit('POST', PATH, { amount_kes: 5 })).toBe('queued');

  await setToken(jwt('bob'));
  const bob = installFakeApi({ [`POST ${PATH}`]: { body: {} } });
  await useOfflineSync.getState().flush(true);
  expect(bob.calls).toHaveLength(0);
  expect(useOfflineSync.getState().pending).toHaveLength(0);

  await setToken(jwt('alice'));
  const alice = installFakeApi({ [`POST ${PATH}`]: { body: {} } });
  await useOfflineSync.getState().flush(true);
  expect(alice.calls).toHaveLength(1);
  expect(useOfflineSync.getState()).toMatchObject({ pending: [], syncedAt: 1 });
});

it('a refused write is reported and not kept', async () => {
  await setToken(jwt('alice'));
  installFakeApi({ [`POST ${PATH}`]: { status: 400, body: { error: { code: 'V', message: 'Bad amount' } } } });
  await expect(useOfflineSync.getState().submit('POST', PATH, { amount_kes: 5 })).rejects.toThrow('Bad amount');
  expect(useOfflineSync.getState()).toMatchObject({ pending: [], failed: [] });
});

it('needs a session', async () => {
  await clearToken();
  await expect(useOfflineSync.getState().submit('POST', PATH, {})).rejects.toThrow('session_expired');
});

describe('cachedGet', () => {
  const { ApiError } = jest.requireActual('../api');
  const down = async () => { throw new ApiError('network_error', 0); };

  it('answers from the saved copy only when the server is unreachable, for the same account, while young', async () => {
    await setToken(jwt('alice'));
    expect(await cachedGet('n', 1000, async () => [1])).toEqual({ data: [1], savedAt: null });
    expect(await cachedGet('n', 1000, down)).toMatchObject({ data: [1], savedAt: expect.any(Number) });
    await expect(cachedGet('n', -1, down)).rejects.toThrow('network_error');
    await expect(cachedGet('n', 1000, async () => { throw new ApiError('no', 403); })).rejects.toThrow('no');
    await setToken(jwt('bob'));
    await expect(cachedGet('n', 1000, down)).rejects.toThrow('network_error');
  });

  it('sign-out removes the queue and the saved copies', async () => {
    await setToken(jwt('alice'));
    await cachedGet('n', 1000, async () => [1]);
    installFakeApi({ [`POST ${PATH}`]: offline });
    await useOfflineSync.getState().submit('POST', PATH, { amount_kes: 5 });
    await clearOfflineData(jwt('alice'));
    expect((await AsyncStorage.getAllKeys()).filter((k) => k.includes('alice'))).toEqual([]);
  });
});
