import React, { useCallback, useEffect, useRef, useState } from 'react';
import { useNavigate, useParams } from 'react-router-dom';
import { useQuery, useQueryClient } from '@tanstack/react-query';
import { IconSparkles } from '@tabler/icons-react';
import type { ChatMessage } from '../types';
import MessageBubble from '../components/MessageBubble';
import ChatComposer from '../components/ChatComposer';
import { useToast } from '../components/Toast';
import useThreadsStore from '../store/useThreadsStore';
import useStore from '../store/useStore';
import {
  getThread,
  renameThread,
  sendMessage,
  replyToMessage,
  processPersonalQuery,
  editMessage,
  regenerateLastMessage,
  API_URL,
} from '../api';
import { errorMessage, isAbort } from '../lib/errors';

const SUGGESTIONS = [
  "What's my PAYE on a KES 80,000 salary?",
  'Break down VAT on a KES 15,000 purchase',
  'What will my loan repayment be on KES 300,000 over 24 months?',
];

function EmptyChatState({ onPick, name }: { onPick: (text: string) => void; name?: string }) {
  return (
    <div className="flex-1 flex flex-col items-center justify-center px-6 text-center">
      <span className="w-11 h-11 rounded-2xl bg-primary-50 flex items-center justify-center mb-4">
        <IconSparkles size={20} className="text-primary-500" stroke={1.8} />
      </span>
      <h2 className="text-xl font-semibold text-text">
        {name ? `What can I help with, ${name}?` : 'What can I help with?'}
      </h2>
      <div className="mt-6 flex flex-col gap-2 w-full max-w-sm">
        {SUGGESTIONS.map((s) => (
          <button
            key={s}
            type="button"
            onClick={() => onPick(s)}
            className="text-left px-4 py-2.5 rounded-xl text-[13px] text-textMuted bg-white border border-borderMuted hover:border-primary-200 hover:text-text transition-colors"
          >
            {s}
          </button>
        ))}
      </div>
    </div>
  );
}

// Real title generation: after the first exchange in a freshly-created
// thread, ask the AI once for a short title (stateless call - no
// thread_id passed, so it never pollutes the real conversation history -
// see core/api/src/api/handlers/query.rs::process_personal, which does
// not write to `messages`), then persist it via the real PATCH endpoint.
async function generateAndApplyTitle(
  threadId: string,
  firstUserMessage: string,
  onRenamed: (threadId: string, title: string) => void,
) {
  try {
    const prompt = `Reply with only a short 3-6 word title (no quotes, no punctuation at the end) summarizing this request: "${firstUserMessage}"`;
    const result = await processPersonalQuery(prompt, null);
    const title = (result?.response || '').trim().replace(/^["']|["']$/g, '').slice(0, 80);
    if (!title) return;
    await renameThread(threadId, title);
    onRenamed(threadId, title);
  } catch {
    // Non-critical - the thread keeps its truncation-based title.
  }
}

export default function Chat() {
  const { threadId } = useParams();
  const navigate = useNavigate();
  const toast = useToast();
  const queryClient = useQueryClient();
  const userName = useStore((s) => s.user?.name);

  const threads = useThreadsStore((s) => s.threads);
  const addThreadLocal = useThreadsStore((s) => s.addThreadLocal);
  const bumpThread = useThreadsStore((s) => s.bumpThread);
  const renameThreadLocal = useThreadsStore((s) => s.renameThreadLocal);

  const [messages, setMessages] = useState<ChatMessage[]>([]);
  const [awaiting, setAwaiting] = useState(false);
  const [regenerating, setRegenerating] = useState(false);
  const [wsConnected, setWsConnected] = useState(false);

  const abortRef = useRef<AbortController | null>(null);
  const scrollEndRef = useRef<HTMLDivElement>(null);
  const freshThreadsRef = useRef(new Set<string>()); // threads created this session -> eligible for auto-naming

  // Load the active thread's messages via react-query (cached per
  // threadId). `messages` stays local mirror state, since it also needs
  // to absorb optimistic sends, WS pushes, edits and regenerates that
  // aren't simple refetches of this query.
  const {
    data: threadData,
    isLoading: messagesLoading,
    error: threadError,
  } = useQuery({
    queryKey: ['chat-thread', threadId],
    queryFn: () => getThread(threadId!), // only runs when enabled
    enabled: !!threadId,
  });

  useEffect(() => {
    if (!threadId) { setMessages([]); return; }
    if (!threadData) return;
    const loaded = threadData.messages || [];
    // A thread just created here loads as empty, before or after its first answer arrives; keep what is on screen.
    const fresh = freshThreadsRef.current.has(threadId);
    setMessages((prev) => (fresh && loaded.length < prev.length ? prev : loaded));
  }, [threadId, threadData]);

  // Once it is left, a new thread is like any other: the empty copy is dropped so that coming back loads it again.
  useEffect(() => () => {
    if (threadId && freshThreadsRef.current.delete(threadId)) queryClient.removeQueries({ queryKey: ['chat-thread', threadId] });
  }, [threadId, queryClient]);

  useEffect(() => {
    if (threadError) toast.error(threadError.message || 'Could not load that conversation.');
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [threadError]);

  // Cross-device sync socket for the active thread (server pushes new
  // messages here; the reply to *this* client's own send still comes
  // back as the direct HTTP response - see sendMessage below).
  useEffect(() => {
    if (!threadId) return undefined;
    const token = localStorage.getItem('senti_token') || '';
    const wsUrl = `${API_URL.replace(/^http/, 'ws')}/api/v2/ws?thread_id=${threadId}&token=${encodeURIComponent(token)}`;
    const ws = new WebSocket(wsUrl);
    ws.onopen = () => setWsConnected(true);
    ws.onclose = () => setWsConnected(false);
    ws.onerror = () => setWsConnected(false);
    ws.onmessage = (event) => {
      try {
        const data = JSON.parse(event.data);
        if (data.event === 'message' && data.payload?.message_id) {
          setMessages((prev) => (prev.some((m) => m.message_id === data.payload.message_id)
            ? prev
            : [...prev, data.payload]));
        }
      } catch { /* ignore malformed frames */ }
    };
    return () => ws.close();
  }, [threadId]);

  useEffect(() => {
    scrollEndRef.current?.scrollIntoView({ behavior: 'smooth' });
  }, [messages, awaiting]);

  const applyRenamedTitle = useCallback((id: string, title: string) => {
    renameThreadLocal(id, title);
  }, [renameThreadLocal]);

  const handleSend = async (content: string) => {
    let activeThreadId = threadId;

    // First message with no thread selected: create one implicitly via
    // the shared threads store (the sidebar's copy stays in sync too).
    if (!activeThreadId) {
      try {
        const { createNewThread } = useThreadsStore.getState();
        const newThread = await createNewThread(content.slice(0, 50));
        freshThreadsRef.current.add(newThread.thread_id);
        activeThreadId = newThread.thread_id;
        navigate(`/chat/${newThread.thread_id}`, { replace: true });
      } catch (err) {
        toast.error(errorMessage(err, 'Could not start a new chat.'));
        return;
      }
    }

    const isFirstExchange = messages.length === 0 && freshThreadsRef.current.has(activeThreadId);
    const userMsg: ChatMessage = { message_id: `local-${Date.now()}`, role: 'user', content };
    setMessages((prev) => [...prev, userMsg]);
    setAwaiting(true);

    const controller = new AbortController();
    abortRef.current = controller;

    try {
      const reply = await sendMessage(activeThreadId, content, { signal: controller.signal });
      setMessages((prev) => [...prev, replyToMessage(reply)]);
      bumpThread(activeThreadId);

      if (isFirstExchange) {
        generateAndApplyTitle(activeThreadId, content, applyRenamedTitle);
      }
    } catch (err) {
      if (isAbort(err)) {
        toast.info('Stopped.');
      } else {
        toast.error(errorMessage(err, "Senti couldn't respond just now. Try again."));
      }
    } finally {
      setAwaiting(false);
      abortRef.current = null;
    }
  };

  const handleStop = () => {
    abortRef.current?.abort();
  };

  // Real edit-and-resubmit: updates the message, drops everything after
  // it (server-side, via core/api's edit_message handler), then shows
  // the fresh reply. Matches ChatGPT/Claude's own edit behavior.
  const handleEdit = async (messageId: string, newContent: string) => {
    const idx = messages.findIndex((m) => m.message_id === messageId);
    if (idx === -1) return;
    setMessages((prev) => [
      ...prev.slice(0, idx),
      { ...prev[idx], content: newContent },
    ]);
    setAwaiting(true);
    try {
      const reply = await editMessage(messageId, newContent);
      setMessages((prev) => [...prev, replyToMessage(reply)]);
      if (threadId) bumpThread(threadId);
    } catch (err) {
      toast.error(errorMessage(err, "Couldn't save that edit. Try again."));
    } finally {
      setAwaiting(false);
    }
  };

  // Real regenerate: re-runs the pipeline for the last user turn and
  // replaces the last assistant reply, rather than appending a duplicate.
  const handleRegenerate = async () => {
    if (!threadId) return;
    setRegenerating(true);
    try {
      const reply = replyToMessage(await regenerateLastMessage(threadId));
      setMessages((prev) => {
        const lastAssistantIdx = [...prev].reverse().findIndex((m) => m.role === 'assistant');
        if (lastAssistantIdx === -1) return [...prev, reply];
        const realIdx = prev.length - 1 - lastAssistantIdx;
        return [...prev.slice(0, realIdx), reply, ...prev.slice(realIdx + 1)];
      });
    } catch (err) {
      toast.error(errorMessage(err, "Couldn't regenerate that reply. Try again."));
    } finally {
      setRegenerating(false);
    }
  };

  const activeTitle = threads.find((t) => t.thread_id === threadId)?.title;
  const lastMessageId = messages.length > 0 ? messages[messages.length - 1].message_id : null;

  return (
    <div className="flex flex-col h-dvh lg:h-screen">
      <div className="h-12 flex-none flex items-center gap-2 px-4 sm:px-6 border-b border-borderMuted bg-white">
        <h1 className="flex-1 text-sm font-semibold text-text truncate">
          {activeTitle || (threadId ? 'Conversation' : 'New chat')}
        </h1>
        {threadId && (
          <span
            className={`w-1.5 h-1.5 rounded-full flex-none ${wsConnected ? 'bg-primary-400' : 'bg-amber-400'}`}
            title={wsConnected ? 'Connected' : 'Reconnecting…'}
          />
        )}
      </div>

      <div className="flex-1 overflow-y-auto">
        <div className="max-w-2xl mx-auto px-4 sm:px-6 py-6 flex flex-col min-h-full">
          {messagesLoading ? (
            <div className="space-y-3">
              {[0, 1].map((i) => (
                <div key={i} className={`h-14 rounded-2xl bg-sidebar animate-pulse-soft ${i === 0 ? 'w-2/3' : 'w-1/2 ml-auto'}`} />
              ))}
            </div>
          ) : messages.length === 0 && !threadId ? (
            <EmptyChatState onPick={handleSend} name={userName?.split(' ')[0]} />
          ) : (
            <div className="space-y-5">
              {messages.map((m) => (
                <MessageBubble
                  key={m.message_id}
                  message={m}
                  isLatest={m.message_id === lastMessageId}
                  onEdit={m.role === 'user' ? handleEdit : undefined}
                  onRegenerate={m.role === 'assistant' ? handleRegenerate : undefined}
                  regenerating={regenerating}
                />
              ))}
              {awaiting && <MessageBubble message={{ message_id: 'pending', role: 'assistant', content: '' }} pending />}
            </div>
          )}
          <div ref={scrollEndRef} />
        </div>
      </div>

      <div className="max-w-2xl w-full mx-auto px-4 sm:px-6 pb-4 sm:pb-6">
        <ChatComposer onSend={handleSend} onStop={handleStop} awaiting={awaiting} disabled={messagesLoading} />
      </div>
    </div>
  );
}
