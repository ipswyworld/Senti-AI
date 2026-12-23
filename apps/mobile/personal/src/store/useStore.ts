// apps/mobile/personal/src/store/useStore.ts
//
// Real store, wired to the real API client (src/lib/api.ts). Replaces
// two fabrications: signIn() used to be a bare setTimeout that always
// "succeeded" after 800ms regardless of what was typed; addChatMessage's
// assistant reply used to come from generateAutoReply(), a hardcoded
// keyword-matcher returning invented KES figures and bank rates. Both
// are now real calls against core/api, matching apps/web/personal's
// actual behavior (phone-based login, no password/email; thread-based
// chat with real send/edit/regenerate).

import { create } from 'zustand';
import { ApiError, authApi, chatApi, setToken, clearToken, getToken, ThreadSummary, MessageResponse } from '../lib/api';
import { cachedGet, clearOfflineData, useOfflineSync } from '../lib/offlineSync';

const WEEK_MS = 7 * 24 * 60 * 60 * 1000;

interface AuthState {
  isAuthenticated: boolean;
  hasCompletedOnboarding: boolean;
  isLoading: boolean;
  authError: string | null;
}

export interface StoreChatMessage {
  message_id: string;
  role: 'user' | 'assistant';
  content: string;
  created_at: string;
  blocks?: unknown[] | null;
}

interface AppState extends AuthState {
  threads: ThreadSummary[];
  activeThreadId: string | null;
  chatMessages: StoreChatMessage[];
  chatLoading: boolean;

  bootstrap: () => Promise<void>;
  signIn: (phone: string) => Promise<void>;
  signOut: () => Promise<void>;
  completeOnboarding: () => void;

  loadThreads: () => Promise<void>;
  openThread: (threadId: string) => Promise<void>;
  sendMessage: (content: string) => Promise<void>;
  receiveLiveMessage: (payload: {
    message_id: string;
    role: string;
    content: string;
    blocks?: unknown[] | null;
  }) => void;
}

export const useStore = create<AppState>((set, get) => ({
  isAuthenticated: false,
  hasCompletedOnboarding: false,
  // Starts true: StackNavigator shows a spinner until bootstrap() (see
  // App.tsx) resolves the real /api/v2/auth/me check, so a returning
  // user with a still-valid stored token never flashes the Auth screen
  // before landing on Main.
  isLoading: true,
  authError: null,

  threads: [],
  activeThreadId: null,
  chatMessages: [],
  chatLoading: false,

  // Real session check on app start - if a token is already stored and
  // still valid, /api/v2/auth/me succeeds and we skip straight past the
  // auth screen (the "continue where you left off" behavior real on
  // web). No token or a refused one leaves isAuthenticated false. No
  // connection does not: the stored session is kept and the app opens
  // on saved data, because the server checks the token on every request.
  bootstrap: async () => {
    const token = await getToken();
    if (!token) { set({ isLoading: false }); return; }
    try {
      await authApi.me();
    } catch (e) {
      const unreachable = e instanceof ApiError && (e.status === 0 || e.status === 429 || e.status >= 500);
      if (!unreachable) {
        await clearToken();
        set({ isAuthenticated: false, isLoading: false });
        return;
      }
    }
    set({ isAuthenticated: true, isLoading: false });
    useOfflineSync.getState().flush().catch(() => undefined);
    await get().loadThreads();
  },

  signIn: async (phone: string) => {
    set({ isLoading: true, authError: null });
    try {
      const resp = await authApi.login(phone);
      await setToken(resp.token);
      set({ isAuthenticated: true, isLoading: false });
      useOfflineSync.getState().flush().catch(() => undefined);
      await get().loadThreads();
    } catch (e: any) {
      set({ isLoading: false, authError: e?.message || 'Sign-in failed' });
      throw e;
    }
  },

  signOut: async () => {
    const token = await getToken();
    // Last chance for writes still waiting; whatever cannot be sent is removed with the rest of the account's data
    // (the Profile screen warns first).
    await useOfflineSync.getState().flush(true).catch(() => undefined);
    try { await authApi.logout(); } catch { /* best-effort - clear local state regardless */ }
    await clearOfflineData(token).catch(() => undefined);
    await clearToken();
    set({ isAuthenticated: false, threads: [], activeThreadId: null, chatMessages: [] });
  },

  completeOnboarding: () => {
    set({ hasCompletedOnboarding: true });
  },

  loadThreads: async () => {
    try {
      const { data: threads } = await cachedGet('threads', WEEK_MS, () => chatApi.listThreads());
      set({ threads });
      // "Continue where you left off": default to the most recently
      // active thread rather than a blank state, matching web.
      if (threads.length > 0 && !get().activeThreadId) {
        await get().openThread(threads[0].thread_id);
      }
    } catch {
      // Leave threads empty - the screen renders a real empty state,
      // not fabricated conversation history.
    }
  },

  openThread: async (threadId: string) => {
    set({ activeThreadId: threadId, chatLoading: true });
    try {
      // One saved thread, the last opened. Blocks are not saved: they can hold account numbers.
      const { data: detail } = await cachedGet(
        'last_thread', WEEK_MS,
        async () => ({ ...(await chatApi.getThread(threadId)), thread_id: threadId }),
        (d) => ({ ...d, messages: (d.messages || []).map((m: MessageResponse) => ({ ...m, blocks: null })) }),
      );
      if (detail.thread_id !== threadId) throw new Error('not saved on this phone');
      const messages: StoreChatMessage[] = (detail.messages || []).map((m: MessageResponse) => ({
        message_id: m.message_id,
        role: m.role as 'user' | 'assistant',
        content: m.content,
        created_at: m.created_at,
        blocks: m.blocks,
      }));
      set({ chatMessages: messages, chatLoading: false });
    } catch {
      set({ chatLoading: false });
    }
  },

  sendMessage: async (content: string) => {
    const trimmed = content.trim();
    if (!trimmed) return;

    const optimisticId = `pending-${Date.now()}`;
    set((state) => ({
      chatMessages: [
        ...state.chatMessages,
        { message_id: optimisticId, role: 'user', content: trimmed, created_at: new Date().toISOString() },
      ],
    }));

    try {
      const resp = await chatApi.sendMessage(trimmed, get().activeThreadId || undefined);
      const wasNewThread = !get().activeThreadId;
      set((state) => ({
        activeThreadId: resp.thread_id,
        chatMessages: [
          ...state.chatMessages,
          {
            message_id: resp.message_id,
            role: 'assistant',
            content: resp.response,
            created_at: new Date().toISOString(),
            blocks: resp.blocks,
          },
        ],
      }));
      if (wasNewThread) {
        // A new thread was auto-created server-side by this first
        // message - refresh the real thread list so it shows up in
        // navigation instead of only existing in local chat state.
        await get().loadThreads();
      }
    } catch (e: any) {
      // Real failure - mark the optimistic user message honestly
      // rather than showing a fabricated assistant reply.
      set((state) => ({
        chatMessages: [
          ...state.chatMessages,
          {
            message_id: `error-${Date.now()}`,
            role: 'assistant',
            content: `Couldn't send that (${e?.message || 'network error'}). Please try again.`,
            created_at: new Date().toISOString(),
          },
        ],
      }));
    }
  },

  // Cross-device sync: a message pushed via src/lib/threadSocket.ts's
  // thread-scoped WebSocket (mirrors apps/web/personal/src/pages/
  // Chat.jsx's real cross-device sync socket). Dedupes by message_id
  // the same way web does, since the reply to *this* device's own send
  // already arrives via sendMessage()'s direct HTTP response above -
  // without the dedupe check, sending a message from this device would
  // show it twice once the server echoes it back over the socket too.
  receiveLiveMessage: (payload) => {
    set((state) => (
      state.chatMessages.some((m) => m.message_id === payload.message_id)
        ? state
        : {
            chatMessages: [
              ...state.chatMessages,
              {
                message_id: payload.message_id,
                role: (payload.role as 'user' | 'assistant') || 'assistant',
                content: payload.content,
                created_at: new Date().toISOString(),
                blocks: payload.blocks,
              },
            ],
          }
    ));
  },
}));
