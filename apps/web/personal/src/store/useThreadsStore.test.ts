import { beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('../api', () => ({
  listThreads: vi.fn(),
  createThread: vi.fn(),
  renameThread: vi.fn(),
  archiveThread: vi.fn(),
}));

import * as api from '../api';
import type { Thread } from '../types';
import useThreadsStore from './useThreadsStore';

const t = (id: string, extra: Partial<Thread> = {}): Thread => ({ thread_id: id, title: id, last_active_at: '2026-01-01T00:00:00Z', ...extra });

beforeEach(() => {
  vi.clearAllMocks();
  useThreadsStore.setState({ threads: [], loaded: false, loading: false, creating: false });
});

describe('threads store', () => {
  it('loadThreads fetches once and then serves the cache unless forced', async () => {
    vi.mocked(api.listThreads).mockResolvedValue([t('a'), t('b')]);
    await useThreadsStore.getState().loadThreads();
    await useThreadsStore.getState().loadThreads();
    expect(api.listThreads).toHaveBeenCalledTimes(1);
    await useThreadsStore.getState().loadThreads({ force: true });
    expect(api.listThreads).toHaveBeenCalledTimes(2);
    expect(useThreadsStore.getState().threads.map((x) => x.thread_id)).toEqual(['a', 'b']);
  });

  it('a failed load propagates the error, resets loading, and is not marked as loaded', async () => {
    vi.mocked(api.listThreads).mockRejectedValue(Object.assign(new Error('boom'), { status: 500 }));
    await expect(useThreadsStore.getState().loadThreads()).rejects.toThrow('boom');
    expect(useThreadsStore.getState()).toMatchObject({ loading: false, loaded: false });
  });

  it('a null list from the API becomes an empty list', async () => {
    vi.mocked(api.listThreads).mockResolvedValue(null as never);
    await useThreadsStore.getState().loadThreads();
    expect(useThreadsStore.getState().threads).toEqual([]);
  });

  it('createNewThread prepends the thread and clears the creating flag even on failure', async () => {
    vi.mocked(api.createThread).mockResolvedValueOnce(t('new'));
    useThreadsStore.setState({ threads: [t('old')] });
    const created = await useThreadsStore.getState().createNewThread('Budget');
    expect(created.thread_id).toBe('new');
    expect(api.createThread).toHaveBeenCalledWith('Budget');
    expect(useThreadsStore.getState().threads.map((x) => x.thread_id)).toEqual(['new', 'old']);

    vi.mocked(api.createThread).mockRejectedValueOnce(new Error('429'));
    await expect(useThreadsStore.getState().createNewThread()).rejects.toThrow('429');
    expect(useThreadsStore.getState().creating).toBe(false);
    expect(useThreadsStore.getState().threads).toHaveLength(2);
  });

  it('bumpThread moves an active thread to the top and is a no-op for the top thread or an unknown id', () => {
    useThreadsStore.setState({ threads: [t('a'), t('b'), t('c')] });
    useThreadsStore.getState().bumpThread('c');
    expect(useThreadsStore.getState().threads.map((x) => x.thread_id)).toEqual(['c', 'a', 'b']);
    const before = useThreadsStore.getState().threads;
    useThreadsStore.getState().bumpThread('c');
    useThreadsStore.getState().bumpThread('zzz');
    expect(useThreadsStore.getState().threads).toBe(before);
  });

  it('renameThread only updates the local title after the API accepts it', async () => {
    useThreadsStore.setState({ threads: [t('a', { title: 'old' })] });
    vi.mocked(api.renameThread).mockRejectedValueOnce(new Error('403'));
    await expect(useThreadsStore.getState().renameThread('a', 'new')).rejects.toThrow('403');
    expect(useThreadsStore.getState().threads[0].title).toBe('old');

    vi.mocked(api.renameThread).mockResolvedValueOnce(null);
    await useThreadsStore.getState().renameThread('a', 'new');
    expect(useThreadsStore.getState().threads[0].title).toBe('new');
  });

  it('deleteThread only removes the thread locally after the API accepts it', async () => {
    useThreadsStore.setState({ threads: [t('a'), t('b')] });
    vi.mocked(api.archiveThread).mockRejectedValueOnce(new Error('409'));
    await expect(useThreadsStore.getState().deleteThread('a')).rejects.toThrow('409');
    expect(useThreadsStore.getState().threads).toHaveLength(2);

    vi.mocked(api.archiveThread).mockResolvedValueOnce(null);
    await useThreadsStore.getState().deleteThread('a');
    expect(useThreadsStore.getState().threads.map((x) => x.thread_id)).toEqual(['b']);
  });
});
