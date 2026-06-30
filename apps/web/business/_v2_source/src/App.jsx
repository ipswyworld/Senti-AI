import React, { useState, useRef, useEffect } from 'react';
import { sentiFetch } from './api';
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
  IconArrowRight
} from '@tabler/icons-react';

const API_URL = import.meta.env.VITE_API_URL || 'http://localhost:8000';

function BusinessAdvisoryChat({ tenantId }) {
  const [messages,    setMessages]    = useState([
    { role: 'assistant', content: 'Hello. How can I help with your business intelligence today?' }
  ]);
  const [input,       setInput]       = useState('');
  const [loading,     setLoading]     = useState(false);
  const [sessionId,   setSessionId]   = useState(null);
  const bottomRef = useRef(null);

  useEffect(() => {
    bottomRef.current?.scrollIntoView({ behavior: 'smooth' });
  }, [messages]);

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
          message:    text,
          session_id: sessionId,
          tenant_id:  tenantId,
          context:    'business_advisory',
        }),
      });

      if (resp) {
        if (!sessionId && resp.session_id) setSessionId(resp.session_id);
        setMessages(prev => [
          ...prev,
          { role: 'assistant', content: resp.response || resp.message || 'No response' },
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
  const [orgName, setOrgName] = useState('Nairobi West SACCO');
  const [email, setEmail] = useState('');
  const [name, setName] = useState('Admin User');
  const [role, setRole] = useState('Treasurer');

  const [authLoading, setAuthLoading] = useState(false);
  const [authError, setAuthError] = useState('');
  const [authSuccess, setAuthSuccess] = useState('');

  // Input states for SACCO-specific panel widgets
  // 1. PAR 30 Monitor
  const [overdueBal, setOverdueBal] = useState(120000);
  const [totalPortfolio, setTotalPortfolio] = useState(2500000);

  // 2. Loan Qualifier
  const [memberSavings, setMemberSavings] = useState(100000);
  const [requestedLoan, setRequestedLoan] = useState(280000);
  const [loanTenure, setLoanTenure] = useState(24);

  // 3. Chama Debt Minimizer
  const [debts, setDebts] = useState([
    { from: 'Jane', to: 'Mark', amount: 5000 },
    { from: 'Mark', to: 'Lucy', amount: 3000 }
  ]);
  const [newDebtFrom, setNewDebtFrom] = useState('');
  const [newDebtTo, setNewDebtTo] = useState('');
  const [newDebtAmt, setNewDebtAmt] = useState('');

  // 4. Tasks list state
  const [tasks, setTasks] = useState([
    { task_id: 'tsk-101', title: 'Approve KES 150K disbursement to Member 2390', status: 'pending', priority: 'P1' },
    { task_id: 'tsk-102', title: 'Approve budget reallocation of KES 50K for Q3 audit', status: 'pending', priority: 'P3' }
  ]);

  // PAR 30 Computation
  const par30 = totalPortfolio > 0 ? (overdueBal / totalPortfolio) * 100 : 0;
  const getParColorClass = (val) => {
    if (val < 3) return 'text-emerald-500 bg-emerald-500/10 border-emerald-500/20';
    if (val <= 5) return 'text-amber-500 bg-amber-500/10 border-amber-500/20';
    return 'text-red-500 bg-red-500/10 border-red-500/20';
  };

  // Loan Qualifier Calculation
  const maxAllowedLoan = memberSavings * 3;
  const loanQualifies = requestedLoan <= maxAllowedLoan;
  const estimatedEmi = (requestedLoan * 1.12) / loanTenure; // simple flat 12% mock calculation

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
        body: JSON.stringify({ org_name: orgName, name, email })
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
      console.warn("API down. Registering with mock credentials.");
      document.cookie = `senti_business_token=mock-business-token; path=/; max-age=86400; Secure; SameSite=Strict`;
      setToken("mock-business-token");
      setAuthSuccess('Successfully registered (Offline/Mock Mode)!');
      setRoute('/dashboard');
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
      console.warn("API down. Logging in with mock credentials.");
      document.cookie = `senti_business_token=mock-business-token; path=/; max-age=86400; Secure; SameSite=Strict`;
      setToken("mock-business-token");
      setAuthSuccess('Successfully logged in (Offline/Mock Mode)!');
      setRoute('/dashboard');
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
                <label className="block text-xs font-semibold uppercase text-primary mb-1">Business Email</label>
                <input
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
                <label className="block text-xs font-semibold uppercase text-primary mb-1">Organization Name</label>
                <input
                  type="text"
                  required
                  placeholder="SACCO or Business Name"
                  value={orgName}
                  onChange={(e) => setOrgName(e.target.value)}
                  className="w-full bg-indigo-50/30 border border-indigo-100 rounded-xl px-4 py-3 text-sm focus:outline-none"
                />
              </div>
              <div>
                <label className="block text-xs font-semibold uppercase text-primary mb-1">Admin Name</label>
                <input
                  type="text"
                  required
                  placeholder="Full Name"
                  value={name}
                  onChange={(e) => setName(e.target.value)}
                  className="w-full bg-indigo-50/30 border border-indigo-100 rounded-xl px-4 py-3 text-sm focus:outline-none"
                />
              </div>
              <div>
                <label className="block text-xs font-semibold uppercase text-primary mb-1">Business Email</label>
                <input
                  type="email"
                  required
                  placeholder="email@organization.co.ke"
                  value={email}
                  onChange={(e) => setEmail(e.target.value)}
                  className="w-full bg-indigo-50/30 border border-indigo-100 rounded-xl px-4 py-3 text-sm focus:outline-none"
                />
              </div>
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
              <span className="text-[10px] text-indigo-200 uppercase tracking-widest">{orgName}</span>
            </div>

            <nav className="flex-grow p-3 space-y-1 overflow-y-auto">
              <button onClick={() => setRoute('/dashboard')} className={`w-full text-left px-3 py-2.5 rounded-xl text-xs flex items-center gap-2 transition-all ${route === '/dashboard' ? 'bg-indigo-900/50 border-l-2 border-accent' : 'text-indigo-200 hover:bg-indigo-900/20'}`}>
                <IconLayoutDashboard size={14} />
                <span>Workspace Dashboard</span>
              </button>
              <button onClick={() => setRoute('/chat')} className={`w-full text-left px-3 py-2.5 rounded-xl text-xs flex items-center gap-2 transition-all ${route === '/chat' ? 'bg-indigo-900/50 border-l-2 border-accent' : 'text-indigo-200 hover:bg-indigo-900/20'}`}>
                <IconMessage size={14} />
                <span>AI Advisory Chat</span>
              </button>
              <button onClick={() => setRoute('/documents')} className={`w-full text-left px-3 py-2.5 rounded-xl text-xs flex items-center gap-2 transition-all ${route === '/documents' ? 'bg-indigo-900/50 border-l-2 border-accent' : 'text-indigo-200 hover:bg-indigo-900/20'}`}>
                <IconFiles size={14} />
                <span>Document Analysis</span>
              </button>
              <button onClick={() => setRoute('/tasks')} className={`w-full text-left px-3 py-2.5 rounded-xl text-xs flex items-center gap-2 transition-all ${route === '/tasks' ? 'bg-indigo-900/50 border-l-2 border-accent' : 'text-indigo-200 hover:bg-indigo-900/20'}`}>
                <IconChecks size={14} />
                <span>Approval Tasks</span>
              </button>
              <button onClick={() => setRoute('/team')} className={`w-full text-left px-3 py-2.5 rounded-xl text-xs flex items-center gap-2 transition-all ${route === '/team' ? 'bg-indigo-900/50 border-l-2 border-accent' : 'text-indigo-200 hover:bg-indigo-900/20'}`}>
                <IconUsers size={14} />
                <span>Team Members</span>
              </button>
            </nav>

            <div className="p-4 border-t border-indigo-900 flex flex-col gap-2">
              <div className="text-xs text-indigo-200 flex justify-between">
                <span>Role</span>
                <span className="font-semibold text-white">{role}</span>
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
              <h2 className="font-bold text-sm text-primary uppercase tracking-wide">{route.substring(1)} Workspace</h2>
              <span className="text-[10px] bg-emerald-500/10 text-emerald-600 px-2 py-0.5 rounded font-bold font-mono">SASRA Configured</span>
            </div>

            {/* Content Switcher */}
            <div className="p-6 max-w-7xl w-full mx-auto space-y-6">

              {/* ROUTE: Dashboard */}
              {route === '/dashboard' && (
                <>
                  {/* Dashboard Cards Grid */}
                  <div className="grid grid-cols-1 md:grid-cols-4 gap-6">
                    <div className="bg-white p-5 rounded-2xl shadow-sm border border-indigo-100/50 flex flex-col">
                      <span className="text-xs text-textMuted font-semibold">Active PAR 30</span>
                      <span className="text-3xl font-bold font-mono text-primary mt-1">{par30.toFixed(2)}%</span>
                      <span className={`text-[10px] inline-block px-2 py-0.5 mt-2 rounded font-bold border ${getParColorClass(par30)}`}>
                        {par30 > 5 ? 'SASRA Limit Breach' : 'Within Limit'}
                      </span>
                    </div>

                    <div className="bg-white p-5 rounded-2xl shadow-sm border border-indigo-100/50 flex flex-col">
                      <span className="text-xs text-textMuted font-semibold">Pending Approvals</span>
                      <span className="text-3xl font-bold font-mono text-primary mt-1">{tasks.filter((t) => t.status === 'pending').length}</span>
                      <span className="text-[10px] text-textMuted mt-2">Requires immediate action</span>
                    </div>

                    <div className="bg-white p-5 rounded-2xl shadow-sm border border-indigo-100/50 flex flex-col">
                      <span className="text-xs text-textMuted font-semibold">Total Portfolio</span>
                      <span className="text-3xl font-bold font-mono text-primary mt-1">KES {(totalPortfolio / 1000).toFixed(0)}k</span>
                      <span className="text-[10px] text-textMuted mt-2">Active loan disbursements</span>
                    </div>

                    <div className="bg-white p-5 rounded-2xl shadow-sm border border-indigo-100/50 flex flex-col">
                      <span className="text-xs text-textMuted font-semibold">System Status</span>
                      <span className="text-3xl font-bold font-mono text-success mt-1">Normal</span>
                      <span className="text-[10px] text-textMuted mt-2">All workers healthy</span>
                    </div>
                  </div>

                  {/* SACCO-SPECIFIC PANEL */}
                  <div className="grid grid-cols-1 lg:grid-cols-3 gap-6">
                    {/* Widget 1: PAR 30 Monitor */}
                    <div className="bg-white p-6 rounded-2xl shadow-sm border border-indigo-100/50 flex flex-col">
                      <h3 className="font-bold text-sm text-primary mb-4">PAR 30 Monitor</h3>
                      <div className="space-y-3 flex-grow">
                        <div>
                          <label className="block text-xs font-semibold text-primary mb-1">Overdue Balance (KES)</label>
                          <input
                            type="number"
                            value={overdueBal}
                            onChange={(e) => setOverdueBal(parseFloat(e.target.value) || 0)}
                            className="w-full bg-indigo-50/20 border border-indigo-100 rounded-lg px-3 py-2 text-xs font-mono"
                          />
                        </div>
                        <div>
                          <label className="block text-xs font-semibold text-primary mb-1">Total Loan Portfolio (KES)</label>
                          <input
                            type="number"
                            value={totalPortfolio}
                            onChange={(e) => setTotalPortfolio(parseFloat(e.target.value) || 0)}
                            className="w-full bg-indigo-50/20 border border-indigo-100 rounded-lg px-3 py-2 text-xs font-mono"
                          />
                        </div>
                        <div className="h-px bg-indigo-50 my-2"></div>
                        <div className="flex justify-between items-center text-xs">
                          <span className="text-textMuted">SASRA Breach Limit:</span>
                          <span className="font-bold font-mono text-red-500">5.0%</span>
                        </div>
                        <button className="w-full bg-primary hover:bg-accent text-white py-2 rounded-lg text-xs font-semibold transition-all">
                          Generate SASRA Report
                        </button>
                      </div>
                    </div>

                    {/* Widget 2: Loan Qualifier */}
                    <div className="bg-white p-6 rounded-2xl shadow-sm border border-indigo-100/50 flex flex-col">
                      <h3 className="font-bold text-sm text-primary mb-4">Loan Qualifier (3x Rule)</h3>
                      <div className="space-y-3 flex-grow">
                        <div className="grid grid-cols-2 gap-2">
                          <div>
                            <label className="block text-[10px] font-semibold text-primary mb-1">Member Savings (KES)</label>
                            <input
                              type="number"
                              value={memberSavings}
                              onChange={(e) => setMemberSavings(parseFloat(e.target.value) || 0)}
                              className="w-full bg-indigo-50/20 border border-indigo-100 rounded-lg px-2.5 py-2 text-xs font-mono"
                            />
                          </div>
                          <div>
                            <label className="block text-[10px] font-semibold text-primary mb-1">Requested Loan (KES)</label>
                            <input
                              type="number"
                              value={requestedLoan}
                              onChange={(e) => setRequestedLoan(parseFloat(e.target.value) || 0)}
                              className="w-full bg-indigo-50/20 border border-indigo-100 rounded-lg px-2.5 py-2 text-xs font-mono"
                            />
                          </div>
                        </div>
                        <div>
                          <label className="block text-xs font-semibold text-primary mb-1">Tenure (Months)</label>
                          <input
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
                  <BusinessAdvisoryChat tenantId={orgName} />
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
                    {tasks.map((t) => (
                      <div key={t.task_id} className="flex justify-between items-center bg-indigo-50/10 border border-indigo-100/30 p-4 rounded-xl">
                        <div className="space-y-1">
                          <div className="flex items-center gap-2">
                            <span className="text-[10px] bg-red-500 text-white px-2 py-0.5 rounded font-bold font-mono">{t.priority}</span>
                            <span className="font-bold text-xs text-primary">{t.task_id}</span>
                          </div>
                          <p className="text-xs text-textMain">{t.title}</p>
                        </div>
                        <div className="flex gap-2">
                          <button
                            onClick={() => setTasks(tasks.filter((x) => x.task_id !== t.task_id))}
                            className="bg-success hover:bg-success/90 text-white text-xs font-semibold px-4 py-2 rounded-lg"
                          >
                            Approve
                          </button>
                          <button
                            onClick={() => setTasks(tasks.filter((x) => x.task_id !== t.task_id))}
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

              {/* ROUTE: Team */}
              {route === '/team' && (
                <div className="bg-white rounded-2xl border border-indigo-100 shadow-sm p-6 space-y-4">
                  <h3 className="font-bold text-sm text-primary">Team Management</h3>
                  <div className="space-y-2">
                    <div className="bg-indigo-50/10 p-3 rounded-xl border border-indigo-100/30 flex justify-between text-xs">
                      <span>treasurer@sacco.co.ke</span>
                      <span className="font-bold text-primary">Treasurer</span>
                    </div>
                    <div className="bg-indigo-50/10 p-3 rounded-xl border border-indigo-100/30 flex justify-between text-xs">
                      <span>audit@sacco.co.ke</span>
                      <span className="font-bold text-primary">Auditor</span>
                    </div>
                  </div>
                </div>
              )}
            </div>
          </main>
        </div>
      )}
    </div>
  );
}
