import React, { useEffect, useRef, useState } from 'react';
import { Link, NavLink, useNavigate, useParams } from 'react-router-dom';
import {
  IconPencil,
  IconCalculator,
  IconArrowsExchange,
  IconMessageCircle2,
  IconSettings,
  IconLogout,
  IconChevronUp,
  IconX,
  IconDots,
  IconTrash,
  IconCheck,
  IconBell,
  IconSearch,
} from '@tabler/icons-react';
import useStore from '../store/useStore';
import useThreadsStore from '../store/useThreadsStore';
import { authLogout } from '../api';
import { groupByRecency } from '../lib/format';
import type { Thread } from '../types';
import { useToast } from './Toast';
import NotificationBell from './NotificationBell';
import ChatSearchModal from './ChatSearchModal';
import { errorMessage } from '../lib/errors';

function ThreadSkeleton() {
  return (
    <div className="space-y-1 px-2">
      {[0, 1, 2].map((i) => (
        <div key={i} className="h-8 rounded-lg bg-sidebar-hover animate-pulse-soft" style={{ animationDelay: `${i * 100}ms` }} />
      ))}
    </div>
  );
}

function ThreadRow({ thread, isActive, onNavigate }: { thread: Thread; isActive: boolean; onNavigate?: () => void }) {
  const navigate = useNavigate();
  const toast = useToast();
  const renameThread = useThreadsStore((s) => s.renameThread);
  const deleteThread = useThreadsStore((s) => s.deleteThread);

  const [menuOpen, setMenuOpen] = useState(false);
  const [editing, setEditing] = useState(false);
  const [draft, setDraft] = useState(thread.title || '');
  const [confirmingDelete, setConfirmingDelete] = useState(false);
  const menuRef = useRef<HTMLDivElement>(null);
  const inputRef = useRef<HTMLInputElement>(null);

  useEffect(() => {
    if (!menuOpen) return undefined;
    const onClick = (e: MouseEvent) => { if (menuRef.current && !menuRef.current.contains(e.target as Node)) { setMenuOpen(false); setConfirmingDelete(false); } };
    document.addEventListener('mousedown', onClick);
    return () => document.removeEventListener('mousedown', onClick);
  }, [menuOpen]);

  useEffect(() => { if (editing) inputRef.current?.focus(); }, [editing]);

  const submitRename = async () => {
    const title = draft.trim();
    setEditing(false);
    if (!title || title === thread.title) return;
    try {
      await renameThread(thread.thread_id, title);
    } catch (err) {
      toast.error(errorMessage(err, 'Could not rename that chat.'));
    }
  };

  const handleDelete = async () => {
    try {
      await deleteThread(thread.thread_id);
      if (isActive) navigate('/chat');
    } catch (err) {
      toast.error(errorMessage(err, 'Could not delete that chat.'));
    }
  };

  if (editing) {
    return (
      <div className="sidebar-item !cursor-default">
        <IconMessageCircle2 size={15} stroke={1.8} className="flex-none opacity-60" />
        <input
          ref={inputRef}
          value={draft}
          onChange={(e) => setDraft(e.target.value)}
          onBlur={submitRename}
          onKeyDown={(e) => {
            if (e.key === 'Enter') submitRename();
            if (e.key === 'Escape') { setDraft(thread.title || ''); setEditing(false); }
          }}
          className="flex-1 min-w-0 bg-transparent text-[13.5px] text-text outline-none border-b border-primary/40"
        />
        <button type="button" onClick={submitRename} aria-label="Save name" className="flex-none text-primary">
          <IconCheck size={14} />
        </button>
      </div>
    );
  }

  return (
    <div className="group relative">
      <Link
        to={`/chat/${thread.thread_id}`}
        onClick={onNavigate}
        aria-current={isActive ? 'true' : undefined}
        className={`sidebar-item pr-7 ${isActive ? 'is-active' : ''}`}
      >
        <IconMessageCircle2 size={15} stroke={1.8} className="flex-none opacity-60" />
        <span className="truncate">{thread.title || 'New chat'}</span>
      </Link>

      <div ref={menuRef} className="absolute right-1 top-1/2 -translate-y-1/2">
        <button
          type="button"
          onClick={(e) => { e.preventDefault(); setMenuOpen((v) => !v); }}
          aria-label="Chat options"
          aria-expanded={menuOpen}
          className={`p-1 rounded-md text-textFaint hover:text-text hover:bg-sidebar-hover transition-opacity ${menuOpen ? 'opacity-100' : 'opacity-0 group-hover:opacity-100'}`}
        >
          <IconDots size={14} />
        </button>

        {menuOpen && (
          <div className="absolute right-0 top-full mt-1 w-40 bg-white rounded-xl border border-borderMuted shadow-elevated overflow-hidden py-1 z-dropdown">
            {!confirmingDelete ? (
              <>
                <button
                  type="button"
                  onClick={() => { setEditing(true); setMenuOpen(false); }}
                  className="w-full flex items-center gap-2.5 px-3 py-2 text-[13px] text-text hover:bg-sidebar transition-colors"
                >
                  <IconPencil size={14} stroke={1.9} /> Rename
                </button>
                <button
                  type="button"
                  onClick={() => setConfirmingDelete(true)}
                  className="w-full flex items-center gap-2.5 px-3 py-2 text-[13px] text-red-600 hover:bg-red-50 transition-colors"
                >
                  <IconTrash size={14} stroke={1.9} /> Delete
                </button>
              </>
            ) : (
              <button
                type="button"
                onClick={handleDelete}
                className="w-full flex items-center gap-2.5 px-3 py-2 text-[13px] font-medium text-red-600 hover:bg-red-50 transition-colors"
              >
                <IconTrash size={14} stroke={1.9} /> Confirm delete
              </button>
            )}
          </div>
        )}
      </div>
    </div>
  );
}

function SidebarBody({ onNavigate }: { onNavigate?: () => void }) {
  const navigate = useNavigate();
  const { threadId: activeThreadId } = useParams();
  const user = useStore((s) => s.user);
  const clearAuth = useStore((s) => s.clearAuth);

  const threads = useThreadsStore((s) => s.threads);
  const loading = useThreadsStore((s) => s.loading);
  const creating = useThreadsStore((s) => s.creating);
  const loadThreads = useThreadsStore((s) => s.loadThreads);
  const createNewThread = useThreadsStore((s) => s.createNewThread);

  const [menuOpen, setMenuOpen] = useState(false);
  const [searchOpen, setSearchOpen] = useState(false);
  const menuRef = useRef<HTMLDivElement>(null);

  useEffect(() => { loadThreads(); }, [loadThreads]);

  useEffect(() => {
    if (!menuOpen) return undefined;
    const onClick = (e: MouseEvent) => { if (menuRef.current && !menuRef.current.contains(e.target as Node)) setMenuOpen(false); };
    document.addEventListener('mousedown', onClick);
    return () => document.removeEventListener('mousedown', onClick);
  }, [menuOpen]);

  // Cmd/Ctrl+K opens chat search, matching ChatGPT/Claude's own shortcut.
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === 'k') {
        e.preventDefault();
        setSearchOpen(true);
      }
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, []);

  const handleNewChat = async () => {
    const thread = await createNewThread(null);
    onNavigate?.();
    navigate(`/chat/${thread.thread_id}`);
  };

  const handleLogout = async () => {
    await authLogout();
    clearAuth();
    navigate('/login', { replace: true });
  };

  const groups = groupByRecency(threads, (t) => t.last_active_at);

  return (
    <>
      <div className="px-3 pt-4 pb-2 flex items-center gap-2">
        <span className="w-7 h-7 rounded-lg bg-primary flex items-center justify-center font-bold text-onPrimary text-[13px] flex-none">S</span>
        <span className="font-semibold text-text tracking-tight text-[14px] truncate flex-1">Senti</span>
        <NotificationBell />
      </div>

      <div className="px-2 pb-1">
        <button
          type="button"
          onClick={handleNewChat}
          disabled={creating}
          className="sidebar-item w-full justify-between !text-text font-medium disabled:opacity-60"
        >
          <span className="flex items-center gap-2.5">
            <IconPencil size={16} stroke={1.9} />
            New chat
          </span>
        </button>

        <button
          type="button"
          onClick={() => setSearchOpen(true)}
          className="sidebar-item w-full"
        >
          <IconSearch size={16} stroke={1.9} />
          <span className="flex-1 text-left">Search chats</span>
          <kbd className="text-[10px] text-textFaint font-mono">⌘K</kbd>
        </button>

        <NavLink to="/calculators" onClick={onNavigate} className={({ isActive }) => `sidebar-item ${isActive ? 'is-active' : ''}`}>
          <IconCalculator size={16} stroke={1.9} />
          Calculators
        </NavLink>

        <NavLink to="/currency" onClick={onNavigate} className={({ isActive }) => `sidebar-item ${isActive ? 'is-active' : ''}`}>
          <IconArrowsExchange size={16} stroke={1.9} />
          Currency
        </NavLink>
      </div>

      <div className="flex-1 overflow-y-auto px-2 pb-2">
        {loading ? (
          <ThreadSkeleton />
        ) : threads.length === 0 ? (
          <p className="px-3 py-3 text-[12.5px] text-textFaint">No conversations yet.</p>
        ) : (
          groups.map((group) => (
            <div key={group.label}>
              <p className="sidebar-section-label">{group.label}</p>
              <div className="space-y-0.5">
                {group.items.map((t) => (
                  <ThreadRow
                    key={t.thread_id}
                    thread={t}
                    isActive={activeThreadId === t.thread_id}
                    onNavigate={onNavigate}
                  />
                ))}
              </div>
            </div>
          ))
        )}
      </div>

      <div ref={menuRef} className="relative px-2 pb-3 pt-2 border-t" style={{ borderColor: 'var(--color-sidebar-border)' }}>
        {menuOpen && (
          <div className="absolute bottom-full left-2 right-2 mb-1.5 bg-white rounded-xl border border-borderMuted shadow-elevated overflow-hidden py-1 z-dropdown">
            <Link
              to="/settings"
              onClick={() => { setMenuOpen(false); onNavigate?.(); }}
              className="flex items-center gap-2.5 px-3 py-2 text-[13px] text-text hover:bg-sidebar transition-colors"
            >
              <IconSettings size={15} stroke={1.9} /> Settings
            </Link>
            <button
              type="button"
              onClick={handleLogout}
              className="w-full flex items-center gap-2.5 px-3 py-2 text-[13px] text-red-600 hover:bg-red-50 transition-colors"
            >
              <IconLogout size={15} stroke={1.9} /> Sign out
            </button>
          </div>
        )}
        <button
          type="button"
          onClick={() => setMenuOpen((v) => !v)}
          aria-expanded={menuOpen}
          className="w-full flex items-center gap-2.5 px-2 py-1.5 rounded-lg hover:bg-sidebar-hover transition-colors"
        >
          <span className="w-7 h-7 rounded-full bg-primary-100 text-primary-800 flex items-center justify-center text-[11px] font-bold flex-none">
            {(user?.initials || '·').slice(0, 2)}
          </span>
          <span className="flex-1 min-w-0 text-left">
            <span className="block text-[13px] font-medium text-text truncate">{user?.name || 'Your account'}</span>
          </span>
          <IconChevronUp size={14} className={`text-textFaint transition-transform ${menuOpen ? '' : 'rotate-180'}`} />
        </button>
      </div>

      {searchOpen && <ChatSearchModal onClose={() => setSearchOpen(false)} onNavigate={onNavigate} />}
    </>
  );
}

export default function Sidebar() {
  const [mobileOpen, setMobileOpen] = useState(false);

  useEffect(() => {
    const onResize = () => { if (window.innerWidth >= 1024) setMobileOpen(false); };
    window.addEventListener('resize', onResize);
    return () => window.removeEventListener('resize', onResize);
  }, []);

  return (
    <>
      <aside className="hidden lg:flex flex-col w-64 flex-none h-dvh sticky top-0 bg-sidebar" style={{ borderRight: '1px solid var(--color-sidebar-border)' }}>
        <SidebarBody />
      </aside>

      <div className="lg:hidden fixed top-0 inset-x-0 z-sticky h-12 bg-white flex items-center justify-between px-3 border-b border-borderMuted">
        <span className="font-semibold text-text text-sm">Senti</span>
        <button type="button" onClick={() => setMobileOpen(true)} aria-label="Open menu" className="p-2 -mr-2 text-text">
          <IconMessageCircle2 size={20} />
        </button>
      </div>

      {mobileOpen && (
        <div className="lg:hidden fixed inset-0 z-modal flex">
          <div className="absolute inset-0 bg-black/30" onClick={() => setMobileOpen(false)} />
          <aside className="relative flex flex-col w-72 h-full bg-sidebar">
            <button type="button" onClick={() => setMobileOpen(false)} aria-label="Close menu" className="absolute top-3 right-3 p-1.5 text-textMuted">
              <IconX size={18} />
            </button>
            <SidebarBody onNavigate={() => setMobileOpen(false)} />
          </aside>
        </div>
      )}
    </>
  );
}
