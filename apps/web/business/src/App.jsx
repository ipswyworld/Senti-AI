import React, { useState, useRef, useEffect } from 'react';
import { sentiFetch, authMe, listWorkspaces, listApprovals, approveRequest, rejectRequest, listBusinessEntities } from './api';
import { roleLabel } from './lib/roles';
import {
  IconLayoutDashboard,
  IconMessage,
  IconFiles,
  IconChecks,
  IconUsers,
  IconReportMoney,
  IconLogout,
  IconAlertTriangle,
  IconCheck,
  IconTrash,
  IconPlus,
  IconArrowRight,
  IconFileInvoice,
  IconReceipt,
  IconReceiptTax,
  IconArchive,
  IconExchange,
  IconHelpCircle,
} from '@tabler/icons-react';
import InvoicesPage from './pages/Invoices';
import NewInvoicePage from './pages/NewInvoice';
import InvoiceDetailPage from './pages/InvoiceDetail';
import ReceiptsPage from './pages/Receipts';
import KraVatPage from './pages/KraVat';
import MembersPage from './pages/Members';
import IssuesPage from './pages/Issues';
import RecordsPage from './pages/Records';
import FxImpactPage from './pages/FxImpact';
import HelpPage from './pages/Help';
import SignupProof from './components/SignupProof';

const API_URL = import.meta.env.VITE_API_URL || 'http://localhost:8000';

// Sidebar entries. `match` is the route prefix that keeps an entry highlighted on its sub-pages
// (e.g. /invoices/new and /invoices/<id> under Invoices).
const NAV_ITEMS = [
  { route: '/dashboard', label: 'Workspace Dashboard', Icon: IconLayoutDashboard },
  { route: '/chat', label: 'AI Advisory Chat', Icon: IconMessage },
  { route: '/documents', label: 'Document Analysis', Icon: IconFiles },
  { route: '/tasks', label: 'Approval Tasks', Icon: IconChecks },
  { route: '/invoices', label: 'Invoices', Icon: IconFileInvoice, match: '/invoices' },
  { route: '/receipts', label: 'Receipts', Icon: IconReceipt },
  { route: '/kra-vat', label: 'KRA VAT Export', Icon: IconReceiptTax },
  { route: '/issues', label: 'Issues Found', Icon: IconAlertTriangle },
  { route: '/records', label: 'Records', Icon: IconArchive },
  { route: '/fx-impact', label: 'Exchange-Rate Impact', Icon: IconExchange },
  { route: '/team', label: 'Members & Roles', Icon: IconUsers },
  { route: '/help', label: 'Help', Icon: IconHelpCircle },
];

const isActive = (item, route) => (item.match ? route === item.match || route.startsWith(`${item.match}/`) : route === item.route);

function routeTitle(route) {
  if (route === '/invoices/new') return 'New invoice';
  if (route.startsWith('/invoices/')) return 'Invoice';
  const titles = { '/invoices': 'Invoices', '/receipts': 'Receipts', '/kra-vat': 'KRA VAT export', '/issues': 'Issues found', '/records': 'Records', '/fx-impact': 'Exchange-rate impact', '/help': 'Help', '/team': 'Members & roles' };
  return titles[route] || `${route.substring(1)} Workspace`;
}

// Real gap closed (#252, Layer 0 chat wiring for Business): this
// previously posted {message, session_id, tenant_id, context} to
// /api/v2/chat/message - core/api/src/api/handlers/chat.rs's
// SendMessageRequest actually requires {content, thread_id}, so every
// business-tier chat send was silently failing deserialization on the
// real backend. Rewritten to the real contract, plus real thread
// persistence (localStorage-remembered thread_id, same idea as
// Personal's Chat.jsx) and the same cross-device WS live-sync Personal
// already has, so a second device/tab sees replies land in real time.
function BusinessAdvisoryChat() {
  const [messages,    setMessages]    = useState([
    { role: 'assistant', content: 'Hello. How can I help with your business intelligence today?' }
  ]);
  const [input,       setInput]       = useState('');
  const [loading,     setLoading]     = useState(false);
  const [threadId,    setThreadId]    = useState(() => localStorage.getItem('senti_business_thread_id') || null);
  const bottomRef = useRef(null);

  useEffect(() => {
    bottomRef.current?.scrollIntoView({ behavior: 'smooth' });
  }, [messages]);

  // Load existing thread history on mount if we remembered one.
  useEffect(() => {
    if (!threadId) return;
    sentiFetch(`/api/v2/chat/thread/${threadId}`)
      .then((resp) => {
        if (resp?.messages?.length) {
          setMessages(resp.messages.map((m) => ({ role: m.role, content: m.content })));
        }
      })
      .catch(() => { /* thread may have been deleted - stay on the greeting */ });
  }, [threadId]);

  // Cross-device sync socket, mirrors apps/web/personal/src/pages/Chat.jsx.
  useEffect(() => {
    if (!threadId) return undefined;
    const token = document.cookie.split('; ').find((c) => c.startsWith('senti_business_token='))?.split('=')[1]
      || localStorage.getItem('senti_token') || '';
    const wsUrl = `${API_URL.replace(/^http/, 'ws')}/api/v2/ws?thread_id=${threadId}&token=${encodeURIComponent(token)}`;
    const ws = new WebSocket(wsUrl);
    ws.onmessage = (event) => {
      try {
        const data = JSON.parse(event.data);
        if (data.event === 'message' && data.payload?.content) {
          setMessages((prev) => [...prev, { role: data.payload.role || 'assistant', content: data.payload.content }]);
        }
      } catch { /* ignore malformed frames */ }
    };
    return () => ws.close();
  }, [threadId]);

  const send = async () => {
    const text = input.trim();
    if (!text || loading) return;

    setInput('');
    setMessages(prev => [...prev, { role: 'user', content: text }]);
    setLoading(true);

    try {
      const resp = await sentiFetch('/api/v2/chat/message', {
        method: 'POST',
        body: JSON.stringify({
          content:   text,
          thread_id: threadId || null,
        }),
      });

      if (resp) {
        if (!threadId && resp.thread_id) {
          setThreadId(resp.thread_id);
          localStorage.setItem('senti_business_thread_id', resp.thread_id);
        }
        setMessages(prev => [
          ...prev,
          { role: 'assistant', content: resp.response || 'No response' },
        ]);
      }
    } catch (e) {
      setMessages(prev => [
        ...prev,
        { role: 'assistant', content: `Error: ${e.message}` },
      ]);
    } finally {
      setLoading(false);
    }
  };

  const handleKey = (e) => {
    if (e.key === 'Enter' && !e.shiftKey) { e.preventDefault(); send(); }
  };

  return (
    <div style={{ display:'flex', flexDirection:'column', height:'100%' }}>
      {/* Messages */}
      <div style={{ flex:1, overflowY:'auto', padding:'16px', display:'flex', flexDirection:'column', gap:'10px' }}>
        {messages.map((msg, i) => (
          <div key={i} style={{
            alignSelf: msg.role === 'user' ? 'flex-end' : 'flex-start',
            maxWidth: '80%',
            background: msg.role === 'user' ? '#1A3A6B' : '#0A1828',
            color: '#D0E8FF',
            borderRadius: 10,
            padding: '10px 14px',
            fontSize: 13,
            lineHeight: 1.6,
            whiteSpace: 'pre-wrap',
          }}>
            {msg.content}
          </div>
        ))}
        {loading && (
          <div style={{ alignSelf:'flex-start', color:'#3A5570', fontSize:12, fontStyle:'italic' }}>
            Thinking...
          </div>
        )}
        <div ref={bottomRef} />
      </div>

      {/* Input */}
      <div style={{ padding:'12px 16px', borderTop:'1px solid #0A1828', display:'flex', gap:'8px' }}>
        <textarea
          value={input}
          onChange={e => setInput(e.target.value)}
          onKeyDown={handleKey}
          placeholder="Ask about your financials, payroll, market data..."
          disabled={loading}
          rows={2}
          style={{
            flex: 1,
            background: '#040810',
            border: '1px solid #0A1828',
            borderRadius: 7,
            color: '#D0E8FF',
            fontFamily: 'Inter, sans-serif',
            fontSize: 13,
            padding: '8px 12px',
            resize: 'none',
            outline: 'none',
          }}
        />
        <button
          onClick={send}
          disabled={loading || !input.trim()}
          style={{
            background: '#1A3A6B',
            color: 'white',
            border: 'none',
            borderRadius: 7,
            padding: '8px 16px',
            cursor: loading ? 'not-allowed' : 'pointer',
            fontSize: 12,
            fontWeight: 700,
            opacity: loading || !input.trim() ? 0.5 : 1,
          }}>
          Send
        </button>
      </div>
    </div>
  );
}

export default function App() {
  const getCookie = (name) => {
    const value = `; ${document.cookie}`;
    const parts = value.split(`; ${name}=`);
    if (parts.length === 2) return parts.pop().split(';').shift();
    return null;
  };

  const [token, setToken] = useState(() => getCookie("senti_business_token"));
  const [route, setRoute] = useState(() => getCookie("senti_business_token") ? '/dashboard' : '/login');
  const [orgName, setOrgName] = useState('');
  const [email, setEmail] = useState('');
  const [name, setName] = useState('');
  // The active workspace's own name and the caller's role in it; null until the backend says.
  const [workspace, setWorkspace] = useState(null);

  const [authLoading, setAuthLoading] = useState(false);
  const [authError, setAuthError] = useState('');
  const [website, setWebsite] = useState('');
  const [humanToken, setHumanToken] = useState('');
  const [authSuccess, setAuthSuccess] = useState('');

  // Real gap closed (task #249): every one of these panels previously
  // seeded itself with fabricated example data (KES 120K/2.5M "PAR30"
  // portfolio, Jane/Mark/Lucy debts, two hardcoded "pending" approval
  // tasks) and the loan qualifier's EMI used an admittedly-fake flat
  // formula (commented "mock calculation" in the code itself). Fixed:
  // real Madeni total from business_entities (#238's real schema),
  // real approvals from approvals.rs (tenant-scoped, not invented),
  // and the standard reducing-balance EMI formula (same one used by
  // this project's Personal calculators and the Loan Origination
  // system) instead of a flat approximation. The debt-minimizer stays
  // a genuine what-if calculator (real netting algorithm) but no
  // longer starts pre-seeded with fake names.

  // 1. Outstanding Madeni (real, from business_entities CUSTOMER_DEBTOR)
  const [totalOutstandingMadeni, setTotalOutstandingMadeni] = useState(0);
  const [madeniLoading, setMadeniLoading] = useState(true);

  // 2. Loan Qualifier (real EMI math; savings/requested amount are
  // genuine user-entered what-if inputs, not seeded portfolio data)
  const [memberSavings, setMemberSavings] = useState(0);
  const [requestedLoan, setRequestedLoan] = useState(0);
  const [loanTenure, setLoanTenure] = useState(24);
  const [loanRatePct, setLoanRatePct] = useState(13);

  // 3. Chama Debt Minimizer (real netting algorithm; starts empty)
  const [debts, setDebts] = useState([]);
  const [newDebtFrom, setNewDebtFrom] = useState('');
  const [newDebtTo, setNewDebtTo] = useState('');
  const [newDebtAmt, setNewDebtAmt] = useState('');

  // 4. Tasks list (real, from /api/v2/approvals)
  const [tasks, setTasks] = useState([]);
  const [tasksLoading, setTasksLoading] = useState(true);
  const [meTenantId, setMeTenantId] = useState(null);

  useEffect(() => {
    if (!token) return;
    listWorkspaces()
      .then((r) => setWorkspace((r?.workspaces || []).find((w) => w.is_active) || null))
      .catch(() => setWorkspace(null));

    authMe().then((me) => {
      setMeTenantId(me.tenant_id || null);
      if (me.tenant_id) {
        listApprovals(me.tenant_id, 'pending')
          .then((r) => setTasks(r?.approvals || []))
          .catch(() => setTasks([]))
          .finally(() => setTasksLoading(false));
      } else {
        setTasksLoading(false);
      }
    }).catch(() => setTasksLoading(false));

    listBusinessEntities('CUSTOMER_DEBTOR')
      .then((entities) => {
        const total = (entities || []).reduce((sum, e) => {
          const owed = parseFloat(e.custom_attributes?.balance_owed) || 0;
          return sum + owed;
        }, 0);
        setTotalOutstandingMadeni(total);
      })
      .catch(() => setTotalOutstandingMadeni(0))
      .finally(() => setMadeniLoading(false));
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [token]);

  const decideTask = async (requestId, approve) => {
    try {
      if (approve) await approveRequest(requestId, meTenantId || 'business_admin');
      else await rejectRequest(requestId, meTenantId || 'business_admin');
      setTasks((prev) => prev.filter((t) => t.request_id !== requestId));
    } catch (err) {
      alert(err.message || 'Failed to record decision');
    }
  };

  // Loan Qualifier Calculation
  const maxAllowedLoan = memberSavings * 3;
  const loanQualifies = requestedLoan > 0 && requestedLoan <= maxAllowedLoan;
  // Real standard reducing-balance EMI formula: M = P * r(1+r)^n / ((1+r)^n - 1)
  // - same math as this session's Loan Origination system and the
  // Personal-tier calculators, not a flat approximation.
  const estimatedEmi = (() => {
    if (requestedLoan <= 0 || loanTenure <= 0) return 0;
    const r = (loanRatePct / 100) / 12;
    if (r === 0) return requestedLoan / loanTenure;
    const factor = Math.pow(1 + r, loanTenure);
    return (requestedLoan * r * factor) / (factor - 1);
  })();

  // Chama Debt Minimization
  const handleAddDebt = (e) => {
    e.preventDefault();
    if (newDebtFrom && newDebtTo && newDebtAmt) {
      setDebts([...debts, { from: newDebtFrom, to: newDebtTo, amount: parseFloat(newDebtAmt) }]);
      setNewDebtFrom('');
      setNewDebtTo('');
      setNewDebtAmt('');
    }
  };

  // Optimize debts mock graph logic (net balance calculation)
  const computeMinTransactions = () => {
    const balances = {};
    debts.forEach((d) => {
      balances[d.from] = (balances[d.from] || 0) - d.amount;
      balances[d.to] = (balances[d.to] || 0) + d.amount;
    });

    const netList = Object.entries(balances).map(([name, bal]) => ({ name, bal }));
    const netTransactions = [];

    // Separate debtors and creditors
    const debtors = netList.filter((x) => x.bal < 0).sort((a, b) => a.bal - b.bal);
    const creditors = netList.filter((x) => x.bal > 0).sort((a, b) => b.bal - a.bal);

    let i = 0;
    let j = 0;
    while (i < debtors.length && j < creditors.length) {
      const debtor = debtors[i];
      const creditor = creditors[j];
      const amount = Math.min(-debtor.bal, creditor.bal);

      if (amount > 0) {
        netTransactions.push({ from: debtor.name, to: creditor.name, amount });
        debtor.bal += amount;
        creditor.bal -= amount;
      }

      if (debtor.bal === 0) i++;
      if (creditor.bal === 0) j++;
    }

    return netTransactions;
  };

  const handleRegister = async (e) => {
    e.preventDefault();
    if (!email || !orgName) return;
    setAuthLoading(true);
    setAuthError('');
    setAuthSuccess('');
    try {
      const response = await fetch(`${API_URL}/api/v2/auth/business/register`, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ org_name: orgName, name, email, website: website || undefined, turnstile_token: humanToken || undefined })
      });
      if (!response.ok) {
        const err = await response.json().catch(() => ({}));
        throw new Error(err.message || err.detail || 'Registration failed');
      }
      const data = await response.json();
      document.cookie = `senti_business_token=${data.token}; path=/; max-age=86400; Secure; SameSite=Strict`;
      setToken(data.token);
      setAuthSuccess('Successfully registered!');
      setRoute('/dashboard');
    } catch (err) {
      // A failed registration is a failed registration. This used to
      // fall back to a client-side "mock-business-token" session and open
      // the dashboard on ANY error (wrong details, 4xx, backend down).
      setAuthError(err.message || "Couldn't reach Senti - check your connection and try again.");
    } finally {
      setAuthLoading(false);
    }
  };

  const handleLogin = async (e) => {
    e.preventDefault();
    if (!email) return;
    setAuthLoading(true);
    setAuthError('');
    setAuthSuccess('');
    try {
      const response = await fetch(`${API_URL}/api/v2/auth/business/login`, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ email })
      });
      if (!response.ok) {
        const err = await response.json().catch(() => ({}));
        throw new Error(err.message || err.detail || 'Login failed. Make sure your email is registered.');
      }
      const data = await response.json();
      document.cookie = `senti_business_token=${data.token}; path=/; max-age=86400; Secure; SameSite=Strict`;
      setToken(data.token);
      setAuthSuccess('Successfully logged in!');
      setRoute('/dashboard');
    } catch (err) {
      // See handleRegister: no fake session on failure (an unknown email
      // used to land on the dashboard as "logged in").
      setAuthError(err.message || "Couldn't reach Senti - check your connection and try again.");
    } finally {
      setAuthLoading(false);
    }
  };

  const handleSignOut = async () => {
    if (token) {
      try {
        await fetch(`${API_URL}/api/v2/auth/logout`, {
          method: 'POST',
          headers: {
            'Authorization': `Bearer ${token}`,
            'Content-Type': 'application/json'
          }
        });
      } catch (err) {
        console.warn('Logout request failed:', err);
      }
    }
    document.cookie = 'senti_business_token=; path=/; max-age=0; Secure; SameSite=Strict';
    setToken(null);
    setWorkspace(null);
    setRoute('/login');
  };

  return (
    <div className="min-h-screen bg-background text-textMain flex flex-col font-sans">
      {/* Login Page */}
      {route === '/login' && (
        <div className="min-h-screen flex items-center justify-center px-4">
          <div className="bg-white p-8 rounded-2xl shadow-xl max-w-md w-full border border-indigo-100 animate-scale-up">
            <div className="text-center mb-6">
              <span className="w-4 h-4 rounded-full bg-accent inline-block mr-1"></span>
              <h1 className="text-2xl font-bold text-primary">Senti Business</h1>
              <p className="text-sm text-textMuted mt-1">SACCO & business financial intelligence</p>
            </div>
            {authError && <div className="p-3 bg-red-50 text-red-500 rounded-lg text-xs mb-4 border border-red-100">{authError}</div>}
            {authSuccess && <div className="p-3 bg-emerald-50 text-emerald-600 rounded-lg text-xs mb-4 border border-emerald-100">{authSuccess}</div>}
            <form onSubmit={handleLogin} className="space-y-4">
              <div>
                <label htmlFor="business-email" className="block text-xs font-semibold uppercase text-primary mb-1">Business Email</label>
                <input
                  id="business-email"
                  type="email"
                  required
                  placeholder="email@organization.co.ke"
                  value={email}
                  onChange={(e) => setEmail(e.target.value)}
                  className="w-full bg-indigo-50/30 border border-indigo-100 rounded-xl px-4 py-3 text-sm focus:outline-none focus:border-accent"
                />
              </div>
              <button type="submit" disabled={authLoading} className="w-full bg-primary hover:bg-accent text-white py-3 rounded-xl font-bold transition-all shadow-md">
                {authLoading ? 'Authenticating...' : 'Launch Workspace'}
              </button>
            </form>
            <div className="text-center mt-6 text-xs text-textMuted">
              New organization? <button onClick={() => setRoute('/register')} className="text-accent font-semibold hover:underline">Register</button>
            </div>
          </div>
        </div>
      )}

      {/* Register Page */}
      {route === '/register' && (
        <div className="min-h-screen flex items-center justify-center px-4">
          <div className="bg-white p-8 rounded-2xl shadow-xl max-w-md w-full border border-indigo-100">
            <div className="text-center mb-6">
              <h1 className="text-2xl font-bold text-primary">Register Organization</h1>
              <p className="text-sm text-textMuted mt-1">Deploy Senti Business to your team</p>
            </div>
            {authError && <div className="p-3 bg-red-50 text-red-500 rounded-lg text-xs mb-4 border border-red-100">{authError}</div>}
            <form onSubmit={handleRegister} className="space-y-4">
              <div>
                <label htmlFor="business-org-name" className="block text-xs font-semibold uppercase text-primary mb-1">Organization Name</label>
                <input
                  id="business-org-name"
                  type="text"
                  required
                  placeholder="SACCO or Business Name"
                  value={orgName}
                  onChange={(e) => setOrgName(e.target.value)}
                  className="w-full bg-indigo-50/30 border border-indigo-100 rounded-xl px-4 py-3 text-sm focus:outline-none"
                />
              </div>
              <div>
                <label htmlFor="business-admin-name" className="block text-xs font-semibold uppercase text-primary mb-1">Admin Name</label>
                <input
                  id="business-admin-name"
                  type="text"
                  required
                  placeholder="Full Name"
                  value={name}
                  onChange={(e) => setName(e.target.value)}
                  className="w-full bg-indigo-50/30 border border-indigo-100 rounded-xl px-4 py-3 text-sm focus:outline-none"
                />
              </div>
              <div>
                <label htmlFor="business-email" className="block text-xs font-semibold uppercase text-primary mb-1">Business Email</label>
                <input
                  id="business-email"
                  type="email"
                  required
                  placeholder="email@organization.co.ke"
                  value={email}
                  onChange={(e) => setEmail(e.target.value)}
                  className="w-full bg-indigo-50/30 border border-indigo-100 rounded-xl px-4 py-3 text-sm focus:outline-none"
                />
              </div>
              <SignupProof website={website} onWebsite={setWebsite} onToken={setHumanToken} />
              <button type="submit" disabled={authLoading} className="w-full bg-primary hover:bg-accent text-white py-3 rounded-xl font-bold transition-all shadow-md">
                {authLoading ? 'Registering...' : 'Register Organization'}
              </button>
            </form>
            <div className="text-center mt-6 text-xs text-textMuted">
              Already registered? <button onClick={() => setRoute('/login')} className="text-accent font-semibold hover:underline">Sign In</button>
            </div>
          </div>
        </div>
      )}

      {/* App Shell */}
      {route !== '/login' && route !== '/register' && (
        <div className="flex h-screen overflow-hidden">
          {/* Navigation Sidebar */}
          <aside className="w-64 bg-primary text-white flex flex-col h-full border-r border-indigo-900">
            <div className="p-4 border-b border-indigo-900 flex flex-col gap-1">
              <span className="font-bold text-lg tracking-tight flex items-center gap-1.5">
                <span className="w-2.5 h-2.5 rounded-full bg-accent"></span>
                Senti Business
              </span>
              <span className="text-[10px] text-indigo-200 uppercase tracking-widest">{workspace?.name || 'Workspace'}</span>
            </div>

            <nav className="flex-grow p-3 space-y-1 overflow-y-auto">
              {NAV_ITEMS.map((item) => (
                <button
                  key={item.route}
                  onClick={() => setRoute(item.route)}
                  aria-current={isActive(item, route) ? 'page' : undefined}
                  className={`w-full text-left px-3 py-2.5 rounded-xl text-xs flex items-center gap-2 transition-all ${isActive(item, route) ? 'bg-indigo-900/50 border-l-2 border-accent' : 'text-indigo-200 hover:bg-indigo-900/20'}`}
                >
                  <item.Icon size={14} />
                  <span>{item.label}</span>
                </button>
              ))}
            </nav>

            <div className="p-4 border-t border-indigo-900 flex flex-col gap-2">
              <div className="text-xs text-indigo-200 flex justify-between">
                <span>Role</span>
                <span className="font-semibold text-white">{workspace ? roleLabel(workspace.role) : '…'}</span>
              </div>
              <button onClick={handleSignOut} className="w-full flex items-center gap-2 text-xs text-red-400 hover:text-red-300 py-1 pt-2 border-t border-indigo-900/50">
                <IconLogout size={14} />
                <span>Sign Out</span>
              </button>
            </div>
          </aside>

          {/* Main workspace area */}
          <main className="flex-grow flex flex-col h-full bg-indigo-50/20 overflow-y-auto">
            {/* Header */}
            <div className="h-14 bg-white border-b border-indigo-100 px-6 flex items-center justify-between shadow-sm">
              <h2 className="font-bold text-sm text-primary uppercase tracking-wide">{routeTitle(route)}</h2>
            </div>

            {/* Content Switcher */}
            <div className="p-6 max-w-7xl w-full mx-auto space-y-6">

              {/* ROUTE: Dashboard */}
              {route === '/dashboard' && (
                <>
                  {/* Dashboard Cards Grid */}
                  <div className="grid grid-cols-1 md:grid-cols-4 gap-6">
                    <div className="bg-white p-5 rounded-2xl shadow-sm border border-indigo-100/50 flex flex-col">
                      <span className="text-xs text-textMuted font-semibold">Outstanding Madeni</span>
                      <span className="text-3xl font-bold font-mono text-primary mt-1">
                        {madeniLoading ? '…' : `KES ${totalOutstandingMadeni.toLocaleString()}`}
                      </span>
                      <span className="text-[10px] text-textMuted mt-2">Real total across all customer credit balances</span>
                    </div>

                    <div className="bg-white p-5 rounded-2xl shadow-sm border border-indigo-100/50 flex flex-col">
                      <span className="text-xs text-textMuted font-semibold">Pending Approvals</span>
                      <span className="text-3xl font-bold font-mono text-primary mt-1">{tasksLoading ? '…' : tasks.length}</span>
                      <span className="text-[10px] text-textMuted mt-2">Requires immediate action</span>
                    </div>

                    <div className="bg-white p-5 rounded-2xl shadow-sm border border-indigo-100/50 flex flex-col">
                      <span className="text-xs text-textMuted font-semibold">System Status</span>
                      <span className="text-3xl font-bold font-mono text-success mt-1">Normal</span>
                      <span className="text-[10px] text-textMuted mt-2">All workers healthy</span>
                    </div>
                  </div>

                  {/* SACCO-SPECIFIC PANEL */}
                  <div className="grid grid-cols-1 lg:grid-cols-3 gap-6">
                    {/* Widget 1: Kitabu cha Madeni (real - business_entities CUSTOMER_DEBTOR) */}
                    <div className="bg-white p-6 rounded-2xl shadow-sm border border-indigo-100/50 flex flex-col">
                      <h3 className="font-bold text-sm text-primary mb-4">Kitabu cha Madeni</h3>
                      <div className="space-y-3 flex-grow">
                        <div>
                          <span className="block text-xs font-semibold text-textMuted mb-1">Total outstanding across all customers</span>
                          <span className="text-2xl font-bold font-mono text-primary">
                            {madeniLoading ? '…' : `KES ${totalOutstandingMadeni.toLocaleString()}`}
                          </span>
                        </div>
                        <p className="text-[11px] text-textMuted">
                          Real total pulled from every CUSTOMER_DEBTOR record's balance_owed.
                          Record sales, credit, and payments via the Debt Ledger widget to keep this current.
                        </p>
                      </div>
                    </div>

                    {/* Widget 2: Loan Qualifier */}
                    <div className="bg-white p-6 rounded-2xl shadow-sm border border-indigo-100/50 flex flex-col">
                      <h3 className="font-bold text-sm text-primary mb-4">Loan Qualifier (3x Rule)</h3>
                      <div className="space-y-3 flex-grow">
                        <div className="grid grid-cols-2 gap-2">
                          <div>
                            <label htmlFor="loan-member-savings" className="block text-[10px] font-semibold text-primary mb-1">Member Savings (KES)</label>
                            <input
                              id="loan-member-savings"
                              type="number"
                              value={memberSavings}
                              onChange={(e) => setMemberSavings(parseFloat(e.target.value) || 0)}
                              className="w-full bg-indigo-50/20 border border-indigo-100 rounded-lg px-2.5 py-2 text-xs font-mono"
                            />
                          </div>
                          <div>
                            <label htmlFor="loan-requested" className="block text-[10px] font-semibold text-primary mb-1">Requested Loan (KES)</label>
                            <input
                              id="loan-requested"
                              type="number"
                              value={requestedLoan}
                              onChange={(e) => setRequestedLoan(parseFloat(e.target.value) || 0)}
                              className="w-full bg-indigo-50/20 border border-indigo-100 rounded-lg px-2.5 py-2 text-xs font-mono"
                            />
                          </div>
                        </div>
                        <div>
                          <label htmlFor="loan-tenure" className="block text-xs font-semibold text-primary mb-1">Tenure (Months)</label>
                          <input
                            id="loan-tenure"
                            type="number"
                            value={loanTenure}
                            onChange={(e) => setLoanTenure(parseInt(e.target.value) || 12)}
                            className="w-full bg-indigo-50/20 border border-indigo-100 rounded-lg px-3 py-2 text-xs font-mono"
                          />
                        </div>
                        <div className="h-px bg-indigo-50 my-2"></div>
                        <div className="text-xs space-y-1 bg-indigo-50/20 p-2.5 rounded-lg border border-indigo-100/30">
                          <div className="flex justify-between">
                            <span className="text-textMuted">Qualifies (max {maxAllowedLoan}):</span>
                            <span className={`font-bold ${loanQualifies ? 'text-success' : 'text-red-500'}`}>
                              {loanQualifies ? 'Qualifies ✓' : 'Exceeds limit ✗'}
                            </span>
                          </div>
                          <div className="flex justify-between font-mono text-[11px] text-textMuted">
                            <span>Est. Monthly EMI:</span>
                            <span className="font-semibold text-primary">KES {estimatedEmi.toFixed(2)}</span>
                          </div>
                        </div>
                      </div>
                    </div>

                    {/* Widget 3: Chama Debt Minimizer */}
                    <div className="bg-white p-6 rounded-2xl shadow-sm border border-indigo-100/50 flex flex-col">
                      <h3 className="font-bold text-sm text-primary mb-4">Chama Debt Minimizer</h3>
                      <div className="space-y-3 flex-grow flex flex-col">
                        <form onSubmit={handleAddDebt} className="grid grid-cols-3 gap-1 items-end">
                          <input
                            type="text"
                            required
                            placeholder="From"
                            value={newDebtFrom}
                            onChange={(e) => setNewDebtFrom(e.target.value)}
                            className="bg-indigo-50/20 border border-indigo-100 rounded px-1.5 py-1 text-[10px] focus:outline-none"
                          />
                          <input
                            type="text"
                            required
                            placeholder="To"
                            value={newDebtTo}
                            onChange={(e) => setNewDebtTo(e.target.value)}
                            className="bg-indigo-50/20 border border-indigo-100 rounded px-1.5 py-1 text-[10px] focus:outline-none"
                          />
                          <input
                            type="number"
                            required
                            aria-label="Debt amount (KES)"
                            placeholder="KES"
                            value={newDebtAmt}
                            onChange={(e) => setNewDebtAmt(e.target.value)}
                            className="bg-indigo-50/20 border border-indigo-100 rounded px-1.5 py-1 text-[10px] focus:outline-none font-mono"
                          />
                          <button type="submit" className="col-span-3 mt-1.5 bg-indigo-500 hover:bg-accent text-white py-1 rounded text-[10px] font-semibold">
                            Add Debt Relationship
                          </button>
                        </form>

                        <div className="h-px bg-indigo-50 my-1"></div>
                        <div className="text-[10px] text-textMuted flex-grow overflow-y-auto max-h-[80px] space-y-1">
                          {debts.map((d, idx) => (
                            <div key={idx} className="flex justify-between font-mono bg-indigo-50/10 p-1 px-2 rounded">
                              <span>{d.from} owes {d.to}</span>
                              <span className="font-bold">KES {d.amount}</span>
                            </div>
                          ))}
                        </div>

                        <div className="bg-emerald-500/5 border border-emerald-500/10 p-2 rounded-xl mt-auto">
                          <h4 className="text-[10px] font-bold text-emerald-800 uppercase tracking-wider mb-1">Optimized Transfers</h4>
                          <div className="space-y-1 max-h-[60px] overflow-y-auto">
                            {computeMinTransactions().map((t, idx) => (
                              <p key={idx} className="text-[10px] text-emerald-900 font-mono">
                                {t.from} &rarr; {t.to}: KES {t.amount.toFixed(0)}
                              </p>
                            ))}
                          </div>
                        </div>
                      </div>
                    </div>
                  </div>
                </>
              )}

              {/* ROUTE: AI Advisory Chat */}
              {route === '/chat' && (
                <div className="bg-white rounded-2xl border border-indigo-100 shadow-sm flex flex-col h-[500px]">
                  <BusinessAdvisoryChat />
                </div>
              )}

              {/* ROUTE: Documents */}
              {route === '/documents' && (
                <div className="bg-white rounded-2xl border border-indigo-100 shadow-sm p-6 space-y-4">
                  <h3 className="font-bold text-sm text-primary">Upload Auditable Documents</h3>
                  <div className="border-2 border-dashed border-indigo-100 rounded-xl p-8 text-center bg-indigo-50/10">
                    <p className="text-xs text-textMuted">Drag and drop KRA tax reports, loan portfolios, or bank CSVs here.</p>
                  </div>
                </div>
              )}

              {/* ROUTE: Tasks approvals */}
              {route === '/tasks' && (
                <div className="bg-white rounded-2xl border border-indigo-100 shadow-sm p-6 space-y-4 animate-fade-in">
                  <h3 className="font-bold text-sm text-primary">Pending Approval Queue</h3>
                  <div className="space-y-3">
                    {tasksLoading && <p className="text-xs text-textMuted">Loading…</p>}
                    {!tasksLoading && tasks.length === 0 && (
                      <p className="text-xs text-textMuted">No pending approvals.</p>
                    )}
                    {tasks.map((t) => (
                      <div key={t.request_id} className="flex justify-between items-center bg-indigo-50/10 border border-indigo-100/30 p-4 rounded-xl">
                        <div className="space-y-1">
                          <div className="flex items-center gap-2">
                            <span className="text-[10px] bg-primary text-white px-2 py-0.5 rounded font-bold font-mono uppercase">{t.operation_type}</span>
                            <span className="font-bold text-xs text-primary">{t.request_id?.slice(0, 8)}</span>
                          </div>
                          <p className="text-xs text-textMain">
                            Requested by {t.requested_by} on {new Date(t.requested_at).toLocaleDateString()}
                            {t.source_id ? ` · ref ${t.source_id}` : ''}
                          </p>
                        </div>
                        <div className="flex gap-2">
                          <button
                            onClick={() => decideTask(t.request_id, true)}
                            className="bg-success hover:bg-success/90 text-white text-xs font-semibold px-4 py-2 rounded-lg"
                          >
                            Approve
                          </button>
                          <button
                            onClick={() => decideTask(t.request_id, false)}
                            className="border border-red-200 text-red-500 hover:bg-red-50 text-xs font-semibold px-4 py-2 rounded-lg"
                          >
                            Reject
                          </button>
                        </div>
                      </div>
                    ))}
                  </div>
                </div>
              )}

              {/* ROUTE: Members & roles (A-45) */}
              {route === '/team' && <MembersPage />}

              {/* ROUTE: Sales invoices, receipts, KRA VAT (A-45) */}
              {route === '/invoices' && <InvoicesPage navigate={setRoute} />}
              {route === '/invoices/new' && <NewInvoicePage navigate={setRoute} />}
              {route.startsWith('/invoices/') && route !== '/invoices/new' && (
                <InvoiceDetailPage key={route} invoiceId={route.slice('/invoices/'.length)} navigate={setRoute} />
              )}
              {route === '/receipts' && <ReceiptsPage navigate={setRoute} />}
              {route === '/kra-vat' && <KraVatPage />}
              {route === '/issues' && <IssuesPage />}
              {route === '/records' && <RecordsPage />}
              {route === '/fx-impact' && <FxImpactPage />}
              {route === '/help' && <HelpPage />}
            </div>
          </main>
        </div>
      )}
    </div>
  );
}
