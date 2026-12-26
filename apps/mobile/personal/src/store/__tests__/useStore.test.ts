import AsyncStorage from '@react-native-async-storage/async-storage';
import { useStore } from '../useStore';
import { installFakeApi } from '../../../jest/fakeApi';

const initial = useStore.getState();
const TOKEN_KEY = 'senti_access_token';

const thread = (id: string) => ({
  thread_id: id, title: null, thread_type: 'chat', status: 'active',
  message_count: 1, last_active_at: 'x', created_at: 'x',
});
const detail = {
  thread_id: 't1', title: null, thread_type: 'chat', status: 'active', context_summary: null,
  last_active_at: 'x', created_at: 'x',
  messages: [{ message_id: 'm1', role: 'user', content: 'hi', intent: null, fee_used: false, latency_ms: null, created_at: 'x' }],
};

beforeEach(async () => {
  await AsyncStorage.clear();
  useStore.setState(initial, true);
});

describe('bootstrap', () => {
  it('with no stored token it stops loading without calling the API', async () => {
    const api = installFakeApi({});
    await useStore.getState().bootstrap();
    expect(useStore.getState()).toMatchObject({ isLoading: false, isAuthenticated: false });
    expect(api.calls).toHaveLength(0);
  });

  it('a valid token authenticates and loads the most recent thread', async () => {
    await AsyncStorage.setItem(TOKEN_KEY, 'tok');
    installFakeApi({
      'GET /api/v2/auth/me': { body: {} },
      'GET /api/v2/chat/thread': { body: [thread('t1')] },
      'GET /api/v2/chat/thread/t1': { body: detail },
    });
    await useStore.getState().bootstrap();
    const s = useStore.getState();
    expect(s.isAuthenticated).toBe(true);
    expect(s.activeThreadId).toBe('t1');
    expect(s.chatMessages.map((m) => m.message_id)).toEqual(['m1']);
  });

  it('an expired token (401) is cleared and leaves the user signed out', async () => {
    await AsyncStorage.setItem(TOKEN_KEY, 'old');
    installFakeApi({ 'GET /api/v2/auth/me': 401 });
    await useStore.getState().bootstrap();
    expect(useStore.getState()).toMatchObject({ isAuthenticated: false, isLoading: false });
    expect(await AsyncStorage.getItem(TOKEN_KEY)).toBeNull();
  });
});

describe('bootstrap without a connection', () => {
  it('keeps the session and opens on the saved threads', async () => {
    await AsyncStorage.setItem(TOKEN_KEY, 'tok');
    installFakeApi({ 'GET /api/v2/auth/me': { body: {} }, 'GET /api/v2/chat/thread': { body: [thread('t1')] }, 'GET /api/v2/chat/thread/t1': { body: detail } });
    await useStore.getState().bootstrap();
    useStore.setState({ isAuthenticated: false, threads: [], activeThreadId: null, chatMessages: [] });

    installFakeApi({}); // every request now fails like a dropped connection
    await useStore.getState().bootstrap();
    const s = useStore.getState();
    expect(s.isAuthenticated).toBe(true);
    expect(s.threads).toHaveLength(1);
    expect(s.chatMessages.map((m) => m.message_id)).toEqual(['m1']);
  });
});

describe('signIn / signOut', () => {
  it('records the auth error and rethrows on a failed sign-in', async () => {
    installFakeApi({ 'POST /api/v2/auth/login': { status: 400, body: { error: { code: 'VALIDATION_ERROR', message: 'Bad phone' } } } });
    await expect(useStore.getState().signIn('x')).rejects.toThrow('Bad phone');
    expect(useStore.getState()).toMatchObject({ authError: 'Bad phone', isLoading: false, isAuthenticated: false });
    expect(await AsyncStorage.getItem(TOKEN_KEY)).toBeNull();
  });

  it('signOut clears local state and the token even when the logout call fails', async () => {
    await AsyncStorage.setItem(TOKEN_KEY, 'tok');
    useStore.setState({ isAuthenticated: true, activeThreadId: 't', chatMessages: [{ message_id: 'a', role: 'user', content: 'c', created_at: 'x' }] });
    installFakeApi({ 'POST /api/v2/auth/logout': 500 });
    await useStore.getState().signOut();
    expect(useStore.getState()).toMatchObject({ isAuthenticated: false, activeThreadId: null, chatMessages: [], threads: [] });
    expect(await AsyncStorage.getItem(TOKEN_KEY)).toBeNull();
  });
});

describe('sendMessage', () => {
  it('ignores blank input', async () => {
    const api = installFakeApi({});
    await useStore.getState().sendMessage('   ');
    expect(api.calls).toHaveLength(0);
    expect(useStore.getState().chatMessages).toEqual([]);
  });

  it('adds the optimistic user message, then the assistant reply', async () => {
    installFakeApi({
      'POST /api/v2/chat/message': { body: { message_id: 'a1', thread_id: 't', response: 'ok', blocks: [{ kind: 'x' }] } },
      'GET /api/v2/chat/thread': { body: [] },
    });
    await useStore.getState().sendMessage('hello');
    const msgs = useStore.getState().chatMessages;
    expect(msgs.map((m) => [m.role, m.content])).toEqual([['user', 'hello'], ['assistant', 'ok']]);
    expect(msgs[0].message_id).toMatch(/^pending-/);
    expect(msgs[1].blocks).toEqual([{ kind: 'x' }]);
  });

  it('on failure appends an honest error message including the reason', async () => {
    installFakeApi({ 'POST /api/v2/chat/message': () => { throw new TypeError('offline'); } });
    await useStore.getState().sendMessage('hello');
    const last = useStore.getState().chatMessages.slice(-1)[0];
    expect(last.content).toBe("Couldn't send that (network_error). Please try again.");
  });

  it('a 401 during send surfaces session_expired', async () => {
    await AsyncStorage.setItem(TOKEN_KEY, 'tok');
    installFakeApi({ 'POST /api/v2/chat/message': 401 });
    await useStore.getState().sendMessage('hello');
    expect(useStore.getState().chatMessages.slice(-1)[0].content).toContain('session_expired');
    expect(await AsyncStorage.getItem(TOKEN_KEY)).toBeNull();
  });
});

describe('receiveLiveMessage', () => {
  it('dedupes by message_id and defaults the role to assistant', () => {
    const s = useStore.getState();
    s.receiveLiveMessage({ message_id: 'x', role: '', content: 'one' });
    s.receiveLiveMessage({ message_id: 'x', role: 'assistant', content: 'dup' });
    const msgs = useStore.getState().chatMessages;
    expect(msgs).toHaveLength(1);
    expect(msgs[0]).toMatchObject({ content: 'one', role: 'assistant' });
  });
});

describe('openThread', () => {
  it('a failed load clears the spinner without inventing messages', async () => {
    installFakeApi({ 'GET /api/v2/chat/thread/t9': 500 });
    await useStore.getState().openThread('t9');
    expect(useStore.getState()).toMatchObject({ chatLoading: false, activeThreadId: 't9' });
  });
});
