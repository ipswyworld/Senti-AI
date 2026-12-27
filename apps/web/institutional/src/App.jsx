// apps/web/institutional/src/App.jsx
//
// Real rebuild (task #250). The previous 907-line version had zero API
// calls anywhere (confirmed: no fetch/axios, no data import beyond
// React itself - it was pure static UI, not even reading its own
// src/data/mockData.js). This version is small but entirely real: every
// page calls the real endpoints this session built or discovered
// already-real (auth, workspaces, tenant admin, compliance cases,
// Sentinel, loan origination, branches) - see api.js for the full,
// grounded endpoint list.
//
// Deliberately does not pull in react-router-dom (not a dependency of
// this app, and adding one wasn't asked for) - navigation is a plain
// `page` state string, the same pattern apps/web/business's App.jsx
// already uses successfully.

import { useState, useEffect, useCallback } from 'react';
import * as api from './api';

// ── AUTH GATE ─────────────────────────────────────────────────

function LoginScreen({ onAuthed }) {
  const [mode, setMode] = useState('login'); // 'login' | 'register'
  const [email, setEmail] = useState('');
  const [orgName, setOrgName] = useState('');
  const [name, setName] = useState('');
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState('');

  const submit = async (e) => {
    e.preventDefault();
    setError('');
    setLoading(true);
    try {
      const resp = mode === 'login'
        ? await api.authLogin(email)
        : await api.authRegister(orgName, name, email);
      api.setToken(resp.token);
      onAuthed();
    } catch (err) {
      setError(err.message || 'Something went wrong');
    } finally {
      setLoading(false);
    }
  };

  return (
    <div className="min-h-screen bg-sidebar flex items-center justify-center px-4">
      <form onSubmit={submit} className="w-full max-w-sm bg-primary rounded-xl border border-border-strong/20 p-8 space-y-5">
        <div>
          <div className="text-gold font-semibold text-sm tracking-wide">SENTI INSTITUTIONAL</div>
          <h1 className="text-white text-xl font-bold mt-1">{mode === 'login' ? 'Sign in' : 'Register your institution'}</h1>
        </div>

        {mode === 'register' && (
          <>
            <div>
              <label htmlFor="inst-org-name" className="text-xs text-textMutedOnDark block mb-1">Institution name</label>
              <input id="inst-org-name" value={orgName} onChange={(e) => setOrgName(e.target.value)} required
                className="w-full bg-sidebar border border-border-strong/30 rounded-lg px-3 py-2 text-white text-sm outline-none focus:border-gold" />
            </div>
            <div>
              <label htmlFor="inst-name" className="text-xs text-textMutedOnDark block mb-1">Your name</label>
              <input id="inst-name" value={name} onChange={(e) => setName(e.target.value)} required
                className="w-full bg-sidebar border border-border-strong/30 rounded-lg px-3 py-2 text-white text-sm outline-none focus:border-gold" />
            </div>
          </>
        )}

        <div>
          <label htmlFor="inst-email" className="text-xs text-textMutedOnDark block mb-1">Email</label>
          <input id="inst-email" type="email" value={email} onChange={(e) => setEmail(e.target.value)} required
            className="w-full bg-sidebar border border-border-strong/30 rounded-lg px-3 py-2 text-white text-sm outline-none focus:border-gold" />
        </div>

        {error && <div className="text-red-400 text-xs">{error}</div>}

        <button type="submit" disabled={loading}
          className="w-full bg-gold hover:bg-gold-light text-sidebar font-semibold rounded-lg py-2.5 text-sm transition disabled:opacity-50">
          {loading ? 'Please wait…' : mode === 'login' ? 'Sign in' : 'Create workspace'}
        </button>

        <button type="button" onClick={() => setMode(mode === 'login' ? 'register' : 'login')}
          className="w-full text-textMutedOnDark text-xs hover:text-white transition">
          {mode === 'login' ? "New institution? Register" : 'Already registered? Sign in'}
        </button>
      </form>
    </div>
  );
}

// ── SHARED UI ─────────────────────────────────────────────────

function Card({ title, action, children }) {
  return (
    <div className="bg-surface border border-border rounded-xl p-5">
      {title && (
        <div className="flex items-center justify-between mb-4">
          <h3 className="text-sm font-semibold text-textMain">{title}</h3>
          {action}
        </div>
      )}
      {children}
    </div>
  );
}

function EmptyState({ label }) {
  return <div className="text-textMuted text-sm py-8 text-center">{label}</div>;
}

function ErrorState({ message }) {
  return <div className="text-danger text-sm py-4">{message}</div>;
}

function useAsync(fn, deps) {
  const [state, setState] = useState({ loading: true, error: null, data: null });
  const reload = useCallback(() => {
    setState((s) => ({ ...s, loading: true, error: null }));
    fn().then((data) => setState({ loading: false, error: null, data }))
        .catch((err) => setState({ loading: false, error: err.message || 'Failed to load', data: null }));
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, deps);
  useEffect(() => { reload(); }, [reload]);
  return { ...state, reload };
}

// ── DASHBOARD ─────────────────────────────────────────────────

function Dashboard({ me, workspaces }) {
  const portal = useAsync(() => api.getPortalConfig().catch(() => null), []);
  const cases = useAsync(() => api.listCases('open'), []);
  const alerts = useAsync(() => api.listSentinelAlerts(), []);
  const loans = useAsync(() => api.listLoanApplications('submitted'), []);

  return (
    <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-4">
      <Card title="Workspace">
        <div className="text-sm text-textMain">{me?.name_display || 'Institution'}</div>
        <div className="text-xs text-textMuted mt-1">{workspaces.length} workspace{workspaces.length === 1 ? '' : 's'} on this login</div>
      </Card>
      <Card title="Open compliance cases">
        {cases.loading ? <EmptyState label="Loading…" /> : cases.error ? <ErrorState message={cases.error} />
          : <div className="text-3xl font-bold text-textMain">{cases.data?.length ?? 0}</div>}
      </Card>
      <Card title="Open Sentinel alerts">
        {alerts.loading ? <EmptyState label="Loading…" /> : alerts.error ? <ErrorState message={alerts.error} />
          : <div className="text-3xl font-bold text-textMain">{alerts.data?.length ?? 0}</div>}
      </Card>
      <Card title="Pending loan applications">
        {loans.loading ? <EmptyState label="Loading…" /> : loans.error ? <ErrorState message={loans.error} />
          : <div className="text-3xl font-bold text-textMain">{loans.data?.length ?? 0}</div>}
      </Card>

      <div className="md:col-span-2 lg:col-span-4">
        <Card title="Portal configuration">
          {portal.loading ? <EmptyState label="Loading…" />
            : !portal.data ? <EmptyState label="No portal config assigned yet - set one up under Settings." />
            : <pre className="text-xs text-textMuted overflow-auto max-h-64">{JSON.stringify(portal.data, null, 2)}</pre>}
        </Card>
      </div>
    </div>
  );
}

// ── COMPLIANCE CASES (#244) ──────────────────────────────────

function CompliancePage() {
  const [status, setStatus] = useState('open');
  const cases = useAsync(() => api.listCases(status), [status]);
  const [subjectRef, setSubjectRef] = useState('');
  const [caseType, setCaseType] = useState('aml');
  const [creating, setCreating] = useState(false);

  const create = async (e) => {
    e.preventDefault();
    setCreating(true);
    try {
      await api.createCase(subjectRef, caseType);
      setSubjectRef('');
      cases.reload();
    } catch (err) { alert(err.message); }
    finally { setCreating(false); }
  };

  return (
    <div className="space-y-4">
      <Card title="Open a new case">
        <form onSubmit={create} className="flex flex-wrap gap-3 items-end">
          <div>
            <label htmlFor="inst-subject-reference" className="text-xs text-textMuted block mb-1">Subject reference</label>
            <input id="inst-subject-reference" value={subjectRef} onChange={(e) => setSubjectRef(e.target.value)} required
              className="border border-border rounded-lg px-3 py-2 text-sm w-56" placeholder="Customer/account ref" />
          </div>
          <div>
            <label htmlFor="inst-case-type" className="text-xs text-textMuted block mb-1">Case type</label>
            <select id="inst-case-type" value={caseType} onChange={(e) => setCaseType(e.target.value)}
              className="border border-border rounded-lg px-3 py-2 text-sm">
              <option value="aml">AML</option>
              <option value="kyc_review">KYC review</option>
              <option value="fraud">Fraud</option>
              <option value="onboarding_edd">Onboarding EDD</option>
            </select>
          </div>
          <button disabled={creating} className="bg-primary text-white text-sm font-semibold rounded-lg px-4 py-2 disabled:opacity-50">
            {creating ? 'Opening…' : 'Open case'}
          </button>
        </form>
      </Card>

      <Card
        title="Cases"
        action={
          <select aria-label="Case status" value={status} onChange={(e) => setStatus(e.target.value)} className="border border-border rounded-lg px-2 py-1 text-xs">
            <option value="open">Open</option>
            <option value="closed">Closed</option>
          </select>
        }
      >
        {cases.loading ? <EmptyState label="Loading…" />
          : cases.error ? <ErrorState message={cases.error} />
          : !cases.data?.length ? <EmptyState label={`No ${status} cases.`} />
          : (
            <table className="w-full text-sm">
              <thead><tr className="text-left text-textMuted text-xs border-b border-border">
                <th className="py-2">Subject</th><th>Type</th><th>Investigator</th><th>Opened</th>
              </tr></thead>
              <tbody>
                {cases.data.map((c) => (
                  <tr key={c.case_id} className="border-b border-border/50">
                    <td className="py-2">{c.subject_ref}</td>
                    <td>{c.case_type}</td>
                    <td>{c.assigned_investigator || '—'}</td>
                    <td className="text-textMuted text-xs">{new Date(c.opened_at).toLocaleDateString()}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          )}
      </Card>
    </div>
  );
}

// ── SENTINEL (#245) ───────────────────────────────────────────

function SentinelPage() {
  const alerts = useAsync(() => api.listSentinelAlerts(), []);
  const [running, setRunning] = useState(false);

  const runDetections = async () => {
    setRunning(true);
    try { await api.runSentinelDetections(); alerts.reload(); }
    catch (err) { alert(err.message); }
    finally { setRunning(false); }
  };

  return (
    <Card
      title="Sentinel alerts"
      action={
        <button onClick={runDetections} disabled={running}
          className="bg-primary text-white text-xs font-semibold rounded-lg px-3 py-1.5 disabled:opacity-50">
          {running ? 'Scanning…' : 'Run detections'}
        </button>
      }
    >
      {alerts.loading ? <EmptyState label="Loading…" />
        : alerts.error ? <ErrorState message={alerts.error} />
        : !alerts.data?.length ? <EmptyState label="No open alerts." />
        : (
          <table className="w-full text-sm">
            <thead><tr className="text-left text-textMuted text-xs border-b border-border">
              <th className="py-2">Domain</th><th>Status</th><th>Assigned</th><th>Opened</th>
            </tr></thead>
            <tbody>
              {alerts.data.map((a) => (
                <tr key={a.alert_id} className="border-b border-border/50">
                  <td className="py-2">{a.domain}</td>
                  <td><span className="text-xs px-2 py-0.5 rounded-full bg-warning/10 text-warning">{a.status}</span></td>
                  <td>{a.assigned_to || '—'}</td>
                  <td className="text-textMuted text-xs">{new Date(a.created_at).toLocaleDateString()}</td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
    </Card>
  );
}

// ── LOAN ORIGINATION (#246) ───────────────────────────────────

function LoansPage() {
  const [status, setStatus] = useState('submitted');
  const loans = useAsync(() => api.listLoanApplications(status), [status]);
  const [form, setForm] = useState({ borrower_name: '', requested_amount: '', term_months: '24', declared_monthly_income: '' });
  const [submitting, setSubmitting] = useState(false);

  const submit = async (e) => {
    e.preventDefault();
    setSubmitting(true);
    try {
      await api.submitLoanApplication({
        borrower_name: form.borrower_name,
        requested_amount: parseFloat(form.requested_amount),
        term_months: parseInt(form.term_months, 10),
        declared_monthly_income: form.declared_monthly_income ? parseFloat(form.declared_monthly_income) : null,
      });
      setForm({ borrower_name: '', requested_amount: '', term_months: '24', declared_monthly_income: '' });
      loans.reload();
    } catch (err) { alert(err.message); }
    finally { setSubmitting(false); }
  };

  const decide = async (id, decision) => {
    try { await api.decideLoanApplication(id, decision); loans.reload(); }
    catch (err) { alert(err.message); }
  };

  return (
    <div className="space-y-4">
      <Card title="New application">
        <form onSubmit={submit} className="flex flex-wrap gap-3 items-end">
          <div>
            <label htmlFor="inst-borrower" className="text-xs text-textMuted block mb-1">Borrower</label>
            <input id="inst-borrower" required value={form.borrower_name} onChange={(e) => setForm({ ...form, borrower_name: e.target.value })}
              className="border border-border rounded-lg px-3 py-2 text-sm w-48" />
          </div>
          <div>
            <label htmlFor="inst-amount-kes" className="text-xs text-textMuted block mb-1">Amount (KES)</label>
            <input id="inst-amount-kes" required type="number" value={form.requested_amount} onChange={(e) => setForm({ ...form, requested_amount: e.target.value })}
              className="border border-border rounded-lg px-3 py-2 text-sm w-32" />
          </div>
          <div>
            <label htmlFor="inst-term-months" className="text-xs text-textMuted block mb-1">Term (months)</label>
            <input id="inst-term-months" required type="number" value={form.term_months} onChange={(e) => setForm({ ...form, term_months: e.target.value })}
              className="border border-border rounded-lg px-3 py-2 text-sm w-24" />
          </div>
          <div>
            <label htmlFor="inst-declared-monthly-income" className="text-xs text-textMuted block mb-1">Declared monthly income</label>
            <input id="inst-declared-monthly-income" type="number" value={form.declared_monthly_income} onChange={(e) => setForm({ ...form, declared_monthly_income: e.target.value })}
              className="border border-border rounded-lg px-3 py-2 text-sm w-40" />
          </div>
          <button disabled={submitting} className="bg-primary text-white text-sm font-semibold rounded-lg px-4 py-2 disabled:opacity-50">
            {submitting ? 'Submitting…' : 'Submit'}
          </button>
        </form>
      </Card>

      <Card
        title="Applications"
        action={
          <select aria-label="Application status" value={status} onChange={(e) => setStatus(e.target.value)} className="border border-border rounded-lg px-2 py-1 text-xs">
            <option value="submitted">Submitted</option>
            <option value="under_review">Under review</option>
            <option value="approved">Approved</option>
            <option value="declined">Declined</option>
          </select>
        }
      >
        {loans.loading ? <EmptyState label="Loading…" />
          : loans.error ? <ErrorState message={loans.error} />
          : !loans.data?.length ? <EmptyState label={`No ${status.replace('_', ' ')} applications.`} />
          : (
            <table className="w-full text-sm">
              <thead><tr className="text-left text-textMuted text-xs border-b border-border">
                <th className="py-2">Borrower</th><th>Amount</th><th>DTI</th><th>Risk score</th><th>Monthly payment</th><th></th>
              </tr></thead>
              <tbody>
                {loans.data.map((l) => (
                  <tr key={l.application_id} className="border-b border-border/50">
                    <td className="py-2">{l.borrower_name}</td>
                    <td>KES {l.requested_amount.toLocaleString()}</td>
                    <td>{l.dti_ratio != null ? `${(l.dti_ratio * 100).toFixed(0)}%` : '—'}</td>
                    <td>{l.risk_score != null ? l.risk_score.toFixed(0) : '—'}</td>
                    <td>{l.monthly_payment != null ? `KES ${l.monthly_payment.toLocaleString(undefined, { maximumFractionDigits: 0 })}` : '—'}</td>
                    <td className="text-right space-x-2">
                      {status === 'submitted' || status === 'under_review' ? (
                        <>
                          <button onClick={() => decide(l.application_id, 'approved')} className="text-safe text-xs font-semibold">Approve</button>
                          <button onClick={() => decide(l.application_id, 'declined')} className="text-danger text-xs font-semibold">Decline</button>
                        </>
                      ) : null}
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          )}
      </Card>
    </div>
  );
}

// ── BRANCHES (#243/#247) ──────────────────────────────────────

function BranchesPage() {
  const branches = useAsync(() => api.listBranches(), []);
  const [form, setForm] = useState({ branch_name: '', branch_code: '', region: '' });
  const [creating, setCreating] = useState(false);
  const [selected, setSelected] = useState(null);
  const summary = useAsync(() => selected ? api.tellerBranchSummary(selected) : Promise.resolve(null), [selected]);

  const create = async (e) => {
    e.preventDefault();
    setCreating(true);
    try {
      await api.createBranch(form.branch_name, form.branch_code, form.region || null);
      setForm({ branch_name: '', branch_code: '', region: '' });
      branches.reload();
    } catch (err) { alert(err.message); }
    finally { setCreating(false); }
  };

  return (
    <div className="space-y-4">
      <Card title="Add a branch">
        <form onSubmit={create} className="flex flex-wrap gap-3 items-end">
          <div>
            <label htmlFor="inst-branch-name" className="text-xs text-textMuted block mb-1">Branch name</label>
            <input id="inst-branch-name" required value={form.branch_name} onChange={(e) => setForm({ ...form, branch_name: e.target.value })}
              className="border border-border rounded-lg px-3 py-2 text-sm w-48" />
          </div>
          <div>
            <label htmlFor="inst-code" className="text-xs text-textMuted block mb-1">Code</label>
            <input id="inst-code" required value={form.branch_code} onChange={(e) => setForm({ ...form, branch_code: e.target.value })}
              className="border border-border rounded-lg px-3 py-2 text-sm w-28" />
          </div>
          <div>
            <label htmlFor="inst-region" className="text-xs text-textMuted block mb-1">Region</label>
            <input id="inst-region" value={form.region} onChange={(e) => setForm({ ...form, region: e.target.value })}
              className="border border-border rounded-lg px-3 py-2 text-sm w-40" />
          </div>
          <button disabled={creating} className="bg-primary text-white text-sm font-semibold rounded-lg px-4 py-2 disabled:opacity-50">
            {creating ? 'Adding…' : 'Add branch'}
          </button>
        </form>
      </Card>

      <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
        <Card title="Branches">
          {branches.loading ? <EmptyState label="Loading…" />
            : branches.error ? <ErrorState message={branches.error} />
            : !branches.data?.length ? <EmptyState label="No branches yet." />
            : (
              <ul className="divide-y divide-border">
                {branches.data.map((b) => (
                  <li key={b.branch_id}
                      onClick={() => setSelected(b.branch_id)}
                      className={`py-2.5 cursor-pointer hover:bg-background/60 px-2 -mx-2 rounded-lg ${selected === b.branch_id ? 'bg-gold-bg' : ''}`}>
                    <div className="text-sm font-medium text-textMain">{b.branch_name}</div>
                    <div className="text-xs text-textMuted">{b.branch_code}{b.region ? ` · ${b.region}` : ''}</div>
                  </li>
                ))}
              </ul>
            )}
        </Card>

        <Card title="Teller till summary (today)">
          {!selected ? <EmptyState label="Select a branch to see its till summary." />
            : summary.loading ? <EmptyState label="Loading…" />
            : summary.error ? <ErrorState message={summary.error} />
            : (
              <div className="space-y-2">
                <div className="text-3xl font-bold text-textMain">KES {summary.data.expected_total.toLocaleString()}</div>
                <div className="text-xs text-textMuted">{summary.data.transaction_count} transactions since {new Date(summary.data.since).toLocaleTimeString()}</div>
              </div>
            )}
        </Card>
      </div>
    </div>
  );
}

// ── SETTINGS / BRANDING (#243) ───────────────────────────────

function SettingsPage() {
  const branding = useAsync(() => api.getBranding(), []);
  const [form, setForm] = useState(null);
  const [saving, setSaving] = useState(false);

  useEffect(() => { if (branding.data) setForm(branding.data); }, [branding.data]);

  const save = async (e) => {
    e.preventDefault();
    setSaving(true);
    try {
      await api.updateBranding({
        display_name: form.display_name || 'Institution',
        short_name: form.short_name || null,
        logo_url: form.logo_url || null,
        logo_dark_url: null,
        favicon_url: null,
        primary_color: form.primary_color || '#1E293B',
        secondary_color: null,
        accent_color: null,
        font_heading: form.font_heading || 'Inter',
        font_body: form.font_body || 'Inter',
        subdomain: form.subdomain || null,
        custom_domain: null,
        login_background_url: null,
        welcome_message: form.welcome_message || null,
        footer_text: null,
        support_email: form.support_email || null,
        support_phone: null,
      });
      branding.reload();
    } catch (err) { alert(err.message); }
    finally { setSaving(false); }
  };

  return (
    <Card title="Branding">
      {branding.loading || !form ? <EmptyState label="Loading…" /> : (
        <form onSubmit={save} className="grid grid-cols-1 md:grid-cols-2 gap-4 max-w-2xl">
          <div>
            <label htmlFor="inst-display-name" className="text-xs text-textMuted block mb-1">Display name</label>
            <input id="inst-display-name" value={form.display_name || ''} onChange={(e) => setForm({ ...form, display_name: e.target.value })}
              className="border border-border rounded-lg px-3 py-2 text-sm w-full" />
          </div>
          <div>
            <label htmlFor="inst-short-name" className="text-xs text-textMuted block mb-1">Short name</label>
            <input id="inst-short-name" value={form.short_name || ''} onChange={(e) => setForm({ ...form, short_name: e.target.value })}
              className="border border-border rounded-lg px-3 py-2 text-sm w-full" />
          </div>
          <div>
            <label htmlFor="inst-primary-color" className="text-xs text-textMuted block mb-1">Primary color</label>
            <input id="inst-primary-color" type="color" value={form.primary_color || '#1E293B'} onChange={(e) => setForm({ ...form, primary_color: e.target.value })}
              className="border border-border rounded-lg h-10 w-full" />
          </div>
          <div>
            <label htmlFor="inst-support-email" className="text-xs text-textMuted block mb-1">Support email</label>
            <input id="inst-support-email" type="email" value={form.support_email || ''} onChange={(e) => setForm({ ...form, support_email: e.target.value })}
              className="border border-border rounded-lg px-3 py-2 text-sm w-full" />
          </div>
          <div className="md:col-span-2">
            <label htmlFor="inst-welcome-message" className="text-xs text-textMuted block mb-1">Welcome message</label>
            <textarea id="inst-welcome-message" value={form.welcome_message || ''} onChange={(e) => setForm({ ...form, welcome_message: e.target.value })}
              className="border border-border rounded-lg px-3 py-2 text-sm w-full" rows={3} />
          </div>
          <div className="md:col-span-2">
            <button disabled={saving} className="bg-primary text-white text-sm font-semibold rounded-lg px-4 py-2 disabled:opacity-50">
              {saving ? 'Saving…' : 'Save branding'}
            </button>
          </div>
        </form>
      )}
    </Card>
  );
}

// ── APP SHELL ─────────────────────────────────────────────────

const NAV = [
  { key: 'dashboard', label: 'Dashboard' },
  { key: 'compliance', label: 'Compliance' },
  { key: 'sentinel', label: 'Sentinel' },
  { key: 'loans', label: 'Loans' },
  { key: 'branches', label: 'Branches' },
  { key: 'settings', label: 'Settings' },
];

function AppShell({ onLogout }) {
  const [page, setPage] = useState('dashboard');
  const [me, setMe] = useState(null);
  const [workspaces, setWorkspaces] = useState([]);

  useEffect(() => {
    api.authMe().then(setMe).catch(() => {});
    api.listWorkspaces().then((r) => setWorkspaces(r.workspaces || [])).catch(() => {});
  }, []);

  const switchWorkspace = async (tenantId) => {
    try { await api.switchWorkspace(tenantId); window.location.reload(); }
    catch (err) { alert(err.message); }
  };

  return (
    <div className="min-h-screen bg-background flex">
      <aside className="w-56 bg-sidebar flex-shrink-0 flex flex-col">
        <div className="px-5 py-5 border-b border-white/10">
          <div className="text-gold font-bold text-sm tracking-wide">SENTI</div>
          <div className="text-white text-xs">Institutional</div>
        </div>
        <nav className="flex-1 py-3">
          {NAV.map((n) => (
            <button key={n.key} onClick={() => setPage(n.key)}
              className={`w-full text-left px-5 py-2.5 text-sm transition ${page === n.key ? 'bg-white/10 text-gold-light font-semibold' : 'text-textMutedOnDark hover:text-white'}`}>
              {n.label}
            </button>
          ))}
        </nav>
        <div className="px-5 py-4 border-t border-white/10">
          <button onClick={onLogout} className="text-textMutedOnDark text-xs hover:text-white transition">Sign out</button>
        </div>
      </aside>

      <main className="flex-1 flex flex-col">
        <header className="h-14 bg-surface border-b border-border flex items-center justify-between px-6">
          <div className="text-sm font-semibold text-textMain capitalize">{page}</div>
          {workspaces.length > 1 && (
            <select aria-label="Switch workspace" onChange={(e) => switchWorkspace(e.target.value || null)} defaultValue=""
              className="border border-border rounded-lg px-2 py-1 text-xs">
              <option value="" disabled>Switch workspace…</option>
              {workspaces.map((w) => (
                <option key={w.tenant_id || 'personal'} value={w.tenant_id || ''}>{w.name} ({w.tier})</option>
              ))}
            </select>
          )}
        </header>
        <div className="flex-1 overflow-auto p-6">
          {page === 'dashboard' && <Dashboard me={me} workspaces={workspaces} />}
          {page === 'compliance' && <CompliancePage />}
          {page === 'sentinel' && <SentinelPage />}
          {page === 'loans' && <LoansPage />}
          {page === 'branches' && <BranchesPage />}
          {page === 'settings' && <SettingsPage />}
        </div>
      </main>
    </div>
  );
}

export default function App() {
  const [authed, setAuthed] = useState(() => !!api.getToken());

  if (!authed) return <LoginScreen onAuthed={() => setAuthed(true)} />;

  // Revoke the server-side session too (authLogout never rejects); clearing the
  // local token alone left the JWT valid until it expired.
  const logout = () => {
    api.authLogout();
    api.clearToken();
    setAuthed(false);
  };

  return <AppShell onLogout={logout} />;
}
