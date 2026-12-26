import React, { useEffect, useRef, useState } from 'react';
import { useNavigate } from 'react-router-dom';
import { IconSearch, IconMessageCircle2, IconX } from '@tabler/icons-react';
import { searchChat } from '../api';
import type { ChatSearchHit } from '../types';

// Real Cmd/Ctrl+K search over the caller's own chat history - wraps
// core/api/src/me.rs::search_chat (real ILIKE over threads.title and
// messages.content, scoped to the caller). Deliberately separate from
// universal_search.rs, which was confirmed Control-Centre-only scope.
export default function ChatSearchModal({ onClose, onNavigate }: { onClose: () => void; onNavigate?: () => void }) {
  const navigate = useNavigate();
  const [query, setQuery] = useState('');
  const [results, setResults] = useState<ChatSearchHit[]>([]);
  const [loading, setLoading] = useState(false);
  const inputRef = useRef<HTMLInputElement>(null);
  const debounceRef = useRef<ReturnType<typeof setTimeout>>();

  useEffect(() => { inputRef.current?.focus(); }, []);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => { if (e.key === 'Escape') onClose(); };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [onClose]);

  useEffect(() => {
    clearTimeout(debounceRef.current);
    if (query.trim().length < 2) { setResults([]); return; }
    debounceRef.current = setTimeout(async () => {
      setLoading(true);
      try {
        const data = await searchChat(query.trim());
        setResults(data || []);
      } catch { setResults([]); }
      finally { setLoading(false); }
    }, 250);
    return () => clearTimeout(debounceRef.current);
  }, [query]);

  const goTo = (threadId: string) => {
    navigate(`/chat/${threadId}`);
    onNavigate?.();
    onClose();
  };

  return (
    <div className="fixed inset-0 z-modal flex items-start justify-center pt-[12vh] px-4" role="dialog" aria-modal="true" aria-label="Search chats">
      <div className="absolute inset-0 bg-black/30" onClick={onClose} />
      <div className="relative w-full max-w-lg bg-white rounded-2xl border border-borderMuted shadow-elevated overflow-hidden animate-slide-up">
        <div className="flex items-center gap-2.5 px-4 py-3 border-b border-primary-50">
          <IconSearch size={16} className="text-textFaint flex-none" />
          <input
            ref={inputRef}
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            placeholder="Search your conversations…"
            className="flex-1 bg-transparent text-[14px] text-text placeholder:text-textFaint outline-none"
          />
          <button type="button" onClick={onClose} aria-label="Close search" className="text-textFaint hover:text-text p-1 -mr-1">
            <IconX size={16} />
          </button>
        </div>

        <div className="max-h-80 overflow-y-auto">
          {loading ? (
            <div className="p-4 space-y-2">
              {[0, 1].map((i) => <div key={i} className="h-11 rounded-lg bg-primary-50 animate-pulse-soft" />)}
            </div>
          ) : query.trim().length < 2 ? (
            <p className="px-4 py-8 text-center text-[12.5px] text-textFaint">Type at least 2 characters to search.</p>
          ) : results.length === 0 ? (
            <p className="px-4 py-8 text-center text-[12.5px] text-textFaint">No conversations match "{query.trim()}".</p>
          ) : (
            <div className="py-1.5">
              {results.map((r) => (
                <button
                  key={r.thread_id}
                  type="button"
                  onClick={() => goTo(r.thread_id)}
                  className="w-full text-left px-4 py-2.5 flex items-start gap-2.5 hover:bg-sidebar transition-colors"
                >
                  <IconMessageCircle2 size={15} className="text-primary-400 flex-none mt-0.5" stroke={1.9} />
                  <span className="min-w-0">
                    <span className="block text-[13px] font-medium text-text truncate">{r.title || 'New chat'}</span>
                    <span className="block text-[12px] text-textMuted mt-0.5 line-clamp-1">{r.snippet}</span>
                  </span>
                </button>
              ))}
            </div>
          )}
        </div>
      </div>
    </div>
  );
}
