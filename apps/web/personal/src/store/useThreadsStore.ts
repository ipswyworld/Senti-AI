import { create } from 'zustand';
import { listThreads, createThread, renameThread as apiRenameThread, archiveThread } from '../api';
import type { Thread } from '../types';

interface ThreadsState {
  threads: Thread[];
  loaded: boolean;
  loading: boolean;
  creating: boolean;
  loadThreads: (options?: { force?: boolean }) => Promise<void>;
  createNewThread: (title?: string | null) => Promise<Thread>;
  addThreadLocal: (thread: Thread) => void;
  bumpThread: (threadId: string) => void;
  renameThreadLocal: (threadId: string, title: string) => void;
  renameThread: (threadId: string, title: string) => Promise<void>;
  deleteThread: (threadId: string) => Promise<void>;
}

// Real chat-thread state, lifted out of the Chat page so the sidebar
// (which now shows chat history on every route, ChatGPT/Claude-style,
// not just within /chat) and the Chat page itself stay in sync without
// prop drilling. Both read/write this single source of truth.
const useThreadsStore = create<ThreadsState>()((set, get) => ({
  threads: [],
  loaded: false,
  loading: false,
  creating: false,

  loadThreads: async ({ force = false } = {}) => {
    if (get().loading || (get().loaded && !force)) return;
    set({ loading: true });
    try {
      const data = await listThreads();
      set({ threads: data || [], loaded: true });
    } finally {
      set({ loading: false });
    }
  },

  createNewThread: async (title = null) => {
    set({ creating: true });
    try {
      const thread = await createThread(title);
      set((state) => ({ threads: [thread, ...state.threads] }));
      return thread;
    } finally {
      set({ creating: false });
    }
  },

  // Called locally right after createThread() elsewhere (e.g. Chat.tsx's
  // implicit first-message thread creation) so the sidebar picks it up
  // without a second network round-trip.
  addThreadLocal: (thread) => set((state) => ({ threads: [thread, ...state.threads] })),

  bumpThread: (threadId) => set((state) => {
    const idx = state.threads.findIndex((t) => t.thread_id === threadId);
    if (idx <= 0) return state;
    const next = [...state.threads];
    const [t] = next.splice(idx, 1);
    next.unshift({ ...t, last_active_at: new Date().toISOString() });
    return { threads: next };
  }),

  renameThreadLocal: (threadId, title) => set((state) => ({
    threads: state.threads.map((t) => (t.thread_id === threadId ? { ...t, title } : t)),
  })),

  renameThread: async (threadId, title) => {
    await apiRenameThread(threadId, title);
    get().renameThreadLocal(threadId, title);
  },

  // Real delete - wraps the existing archiveThread endpoint (DELETE
  // /api/v2/chat/thread/:id), which was already live but had no UI
  // trigger anywhere before the sidebar's thread actions menu.
  deleteThread: async (threadId) => {
    await archiveThread(threadId);
    set((state) => ({ threads: state.threads.filter((t) => t.thread_id !== threadId) }));
  },
}));

export default useThreadsStore;
