import React, { useEffect, useState } from 'react';
import { Link } from 'react-router-dom';
import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query';
import {
  IconMessageCircle2,
  IconCalculator,
  IconUserCircle,
  IconArrowRight,
  IconMessage2,
  IconPlus,
  IconLoader2,
  IconArrowDownRight,
  IconArrowUpRight,
} from '@tabler/icons-react';
import useStore from '../store/useStore';
import { listThreads, listTransactions, createTransaction, getTransactionSummary } from '../api';
import type { Direction } from '../types';
import { useToast } from '../components/Toast';
import { getGreeting, formatRelativeTime } from '../lib/format';
import { errorMessage } from '../lib/errors';

const QUICK_ACTIONS = [
  { to: '/chat', label: 'Ask Senti', desc: 'Money questions, in plain English', icon: IconMessageCircle2, accent: true },
  { to: '/calculators', label: 'Run a calculation', desc: 'PAYE, loan repayments, VAT', icon: IconCalculator },
  { to: '/settings/profile', label: 'Your profile', desc: 'Account details & session', icon: IconUserCircle },
];

const DIRECTIONS: Direction[] = ['expense', 'income'];
const EXPENSE_CATEGORIES = ['food', 'transport', 'rent', 'utilities', 'airtime', 'shopping', 'health', 'education', 'entertainment', 'other'];
const INCOME_CATEGORIES = ['salary', 'business', 'gift', 'other'];

function fmtKes(n?: number | null) {
  return `KES ${Number(n || 0).toLocaleString('en-KE', { maximumFractionDigits: 0 })}`;
}

// Real v1 ledger UI - wired to core/api/src/me.rs's personal_transactions
// endpoints (migrations/20250101000060_personal_transactions.sql).
// Manual entry only, not a bank/M-Pesa statement importer - that stays a
// separate, named, larger project. Replaces the earlier honest "not
// connected yet" placeholder now that the backend is real.
interface TransactionForm {
  amount_kes: string;
  direction: Direction;
  category: string;
  description: string;
}

const EMPTY_FORM: TransactionForm = { amount_kes: '', direction: 'expense', category: 'food', description: '' };

function TransactionsCard() {
  const toast = useToast();
  const queryClient = useQueryClient();
  const [showForm, setShowForm] = useState(false);
  const [form, setForm] = useState(EMPTY_FORM);

  const { data: summary, isLoading: summaryLoading, error: summaryError } = useQuery({
    queryKey: ['transaction-summary'],
    queryFn: getTransactionSummary,
  });

  const { data: allTransactions, isLoading: txnsLoading, error: txnsError } = useQuery({
    queryKey: ['transactions'],
    queryFn: listTransactions,
  });

  // react-query v5 dropped the useQuery onError callback - surface fetch
  // failures the same way the rest of this app does (toast), via effect.
  useEffect(() => {
    const err = summaryError || txnsError;
    if (err) toast.error(errorMessage(err, 'Could not load your transactions.'));
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [summaryError, txnsError]);

  const loading = summaryLoading || txnsLoading;
  const recent = (allTransactions || []).slice(0, 5);

  const addTransaction = useMutation({
    mutationFn: createTransaction,
    onSuccess: () => {
      toast.success('Added.');
      setForm(EMPTY_FORM);
      setShowForm(false);
      queryClient.invalidateQueries({ queryKey: ['transaction-summary'] });
      queryClient.invalidateQueries({ queryKey: ['transactions'] });
    },
    onError: (err) => toast.error(errorMessage(err, 'Could not add that transaction.')),
  });
  const saving = addTransaction.isPending;

  const setField = (name: 'amount_kes' | 'category' | 'description', value: string) => setForm((prev) => ({ ...prev, [name]: value }));

  const handleDirectionChange = (direction: Direction) => {
    setForm((prev) => ({
      ...prev,
      direction,
      category: direction === 'income' ? INCOME_CATEGORIES[0] : EXPENSE_CATEGORIES[0],
    }));
  };

  const handleAdd = (e: React.FormEvent) => {
    e.preventDefault();
    const amount = Number(form.amount_kes);
    if (!amount || amount <= 0) { toast.error('Enter an amount greater than 0.'); return; }
    addTransaction.mutate({
      amount_kes: amount,
      direction: form.direction,
      category: form.category,
      description: form.description.trim() || undefined,
    });
  };

  const categories = form.direction === 'income' ? INCOME_CATEGORIES : EXPENSE_CATEGORIES;
  const maxCat = Math.max(1, ...(summary?.by_category || []).map((c) => c.total_kes));

  return (
    <div className="card-bezel p-5">
      <div className="flex items-start justify-between gap-3 mb-4">
        <div>
          <p className="text-xs font-medium text-textMuted">This month</p>
          {loading ? (
            <div className="h-7 w-32 rounded bg-sidebar animate-pulse-soft mt-1" />
          ) : (
            <p className="text-xl font-semibold text-text mt-0.5">
              {fmtKes(summary?.month_total_expense_kes)}
              <span className="text-xs font-normal text-textMuted ml-1.5">spent</span>
            </p>
          )}
        </div>
        <button type="button" onClick={() => setShowForm((v) => !v)} className="btn-secondary !py-1.5 !px-3 text-xs flex-none">
          <IconPlus size={14} /> Add
        </button>
      </div>

      {showForm && (
        <form onSubmit={handleAdd} className="rounded-xl bg-sidebar p-3.5 mb-4 space-y-3">
          <div className="flex gap-1.5">
            {DIRECTIONS.map((d) => (
              <button
                key={d}
                type="button"
                onClick={() => handleDirectionChange(d)}
                className={`flex-1 py-1.5 rounded-lg text-xs font-semibold capitalize transition-colors ${
                  form.direction === d ? 'bg-primary text-onPrimary' : 'bg-white text-textMuted border border-borderMuted'
                }`}
              >
                {d}
              </button>
            ))}
          </div>

          <div className="grid grid-cols-2 gap-2">
            <input
              type="number"
              min="0"
              step="1"
              placeholder="Amount (KES)"
              value={form.amount_kes}
              onChange={(e) => setField('amount_kes', e.target.value)}
              className="input font-mono !py-1.5 text-sm"
              autoFocus
            />
            <select value={form.category} onChange={(e) => setField('category', e.target.value)} className="input !py-1.5 text-sm capitalize">
              {categories.map((c) => <option key={c} value={c}>{c}</option>)}
            </select>
          </div>

          <input
            type="text"
            placeholder="Description (optional)"
            value={form.description}
            onChange={(e) => setField('description', e.target.value)}
            className="input !py-1.5 text-sm"
          />

          <button type="submit" disabled={saving} className="btn-primary !py-1.5 text-xs w-full disabled:opacity-60">
            {saving ? <><IconLoader2 size={14} className="animate-spin" /> Saving…</> : 'Save transaction'}
          </button>
        </form>
      )}

      {!loading && summary && summary.by_category?.length > 0 && (
        <div className="space-y-2 mb-4">
          {summary.by_category.slice(0, 5).map((c) => (
            <div key={c.category} className="flex items-center gap-2.5">
              <span className="text-xs text-textMuted capitalize w-20 flex-none truncate">{c.category}</span>
              <div className="flex-1 h-1.5 rounded-full bg-sidebar overflow-hidden">
                <div className="h-full bg-primary/70 rounded-full" style={{ width: `${(c.total_kes / maxCat) * 100}%` }} />
              </div>
              <span className="text-xs font-mono text-textMuted flex-none">{fmtKes(c.total_kes)}</span>
            </div>
          ))}
        </div>
      )}

      {!loading && recent.length > 0 ? (
        <div className="border-t border-borderMuted pt-3 space-y-2">
          {recent.map((t) => (
            <div key={t.transaction_id} className="flex items-center gap-2.5">
              <span className={`w-6 h-6 rounded-md flex items-center justify-center flex-none ${t.direction === 'income' ? 'bg-emerald-50 text-emerald-600' : 'bg-red-50 text-red-500'}`}>
                {t.direction === 'income' ? <IconArrowDownRight size={12} /> : <IconArrowUpRight size={12} />}
              </span>
              <span className="text-xs text-text truncate flex-1 capitalize">{t.description || t.category}</span>
              <span className="text-xs font-mono text-textMuted flex-none">{fmtKes(t.amount_kes)}</span>
            </div>
          ))}
        </div>
      ) : !loading && !showForm ? (
        <p className="text-xs text-textMuted">No transactions logged yet — add one, or ask Senti in chat to log it for you.</p>
      ) : null}
    </div>
  );
}

function RecentThreadsSkeleton() {
  return (
    <div className="space-y-2">
      {[0, 1, 2].map((i) => (
        <div key={i} className="h-14 rounded-xl bg-sidebar animate-pulse-soft" style={{ animationDelay: `${i * 100}ms` }} />
      ))}
    </div>
  );
}

export default function Dashboard() {
  const user = useStore((s) => s.user);
  const toast = useToast();

  const { data: threadsData, isLoading: loading, error: threadsError } = useQuery({
    queryKey: ['threads'],
    queryFn: listThreads,
  });
  const threads = (threadsData || []).slice(0, 5);

  useEffect(() => {
    if (threadsError) toast.error(threadsError.message || 'Could not load recent activity.');
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [threadsError]);

  const firstName = user?.name ? user.name.split(' ')[0] : null;

  return (
    <div className="max-w-3xl mx-auto px-4 sm:px-6 py-8 sm:py-10 space-y-8">
      <div className="animate-slide-up">
        <h1 className="text-2xl font-semibold text-text">
          {getGreeting()}{firstName ? `, ${firstName}` : ''}.
        </h1>
        <p className="text-sm text-textMuted mt-1">What would you like to sort out today?</p>
      </div>

      <div className="grid sm:grid-cols-3 gap-3">
        {QUICK_ACTIONS.map((action, i) => (
          <Link
            key={action.to}
            to={action.to}
            className={`card-interactive p-4 flex flex-col gap-2.5 stagger-${i + 1} animate-slide-up`}
          >
            <span className={`w-9 h-9 rounded-xl flex items-center justify-center ${action.accent ? 'bg-primary text-onPrimary' : 'bg-sidebar text-textMuted'}`}>
              <action.icon size={18} stroke={1.9} />
            </span>
            <div>
              <p className="text-sm font-semibold text-text">{action.label}</p>
              <p className="text-xs text-textMuted mt-0.5">{action.desc}</p>
            </div>
          </Link>
        ))}
      </div>

      <TransactionsCard />

      <div className="animate-slide-up stagger-4">
        <div className="flex items-center justify-between mb-3">
          <h2 className="text-sm font-semibold text-text">Recent conversations</h2>
          {threads.length > 0 && (
            <Link to="/chat" className="text-xs font-medium text-primary hover:underline flex items-center gap-1">
              View all <IconArrowRight size={12} />
            </Link>
          )}
        </div>

        {loading ? (
          <RecentThreadsSkeleton />
        ) : threads.length === 0 ? (
          <div className="card-bezel p-6 text-center">
            <IconMessage2 size={22} className="mx-auto text-textFaint mb-2" stroke={1.7} />
            <p className="text-sm text-textMuted">No conversations yet — start one whenever you're ready.</p>
          </div>
        ) : (
          <div className="space-y-2">
            {threads.map((t) => (
              <Link
                key={t.thread_id}
                to={`/chat/${t.thread_id}`}
                className="card-interactive p-3.5 flex items-center justify-between gap-3"
              >
                <div className="flex items-center gap-3 min-w-0">
                  <span className="w-8 h-8 rounded-lg bg-sidebar text-textMuted flex items-center justify-center flex-none">
                    <IconMessageCircle2 size={15} stroke={1.9} />
                  </span>
                  <span className="text-sm font-medium text-text truncate">{t.title || 'New chat'}</span>
                </div>
                <span className="text-xs text-textMuted flex-none">{formatRelativeTime(t.last_active_at)}</span>
              </Link>
            ))}
          </div>
        )}
      </div>
    </div>
  );
}
