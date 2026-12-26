// Countercheck Engine (Phase 11): the Issues Found queue. Problems the engine found in this workspace's books
// (unbalanced journals, invoices or claims entered twice, money paid without approval, unusual spending, missing KRA
// PINs), worst first. Nothing here interrupts anyone: issues wait in the queue until someone acknowledges, resolves
// or dismisses them, or applies the one-click fix the engine offers for a few of them.
//
//   list    GET   /countercheck/findings            (Manager or higher)
//   run     POST  /countercheck/run                 (Manager or higher)
//   update  PATCH /countercheck/findings/:id        (Manager or higher; dismissing needs a reason)
//   fix     POST  /countercheck/findings/:id/fix    (Accountant or higher)
import React, { useCallback, useEffect, useState } from 'react';
import { applyFindingFix, listFindings, runCountercheck, updateFinding } from '../api';
import {
  Card,
  Empty,
  ErrorNotice,
  Field,
  Loading,
  SuccessNotice,
  formatDate,
  inputClass,
  primaryButton,
  secondaryButton,
  dangerButton,
} from '../components/ui';

export const SEVERITIES = ['critical', 'high', 'medium', 'low'];

const SEVERITY_STYLES = {
  critical: 'bg-red-600 text-white',
  high: 'bg-red-50 text-red-700 border border-red-200',
  medium: 'bg-amber-50 text-amber-800 border border-amber-200',
  low: 'bg-slate-100 text-slate-700 border border-slate-200',
};

export const CHECKER_LABELS = {
  financial: 'Books',
  fraud: 'Fraud watch',
  compliance: 'Compliance',
  policy: 'Approvals',
  history: 'Unusual spending',
  document: 'Documents',
  data_quality: 'Data quality',
};

export const ESCALATION_LABELS = {
  accountant: 'your accountant',
  manager: 'a manager',
  owner: 'the owner',
  compliance: 'compliance',
};

const STATUS_FILTERS = [
  { value: 'active', label: 'Needs attention' },
  { value: 'resolved', label: 'Resolved' },
  { value: 'dismissed', label: 'Dismissed' },
  { value: 'all', label: 'Everything' },
];

// One line for the result of a run, e.g. "Checked 7 areas: 3 new issues, 1 resolved."
export function describeRun(report) {
  if (!report) return '';
  const areas = report.checkers?.length ?? 0;
  const parts = [];
  if (report.new_findings) parts.push(`${report.new_findings} new ${report.new_findings === 1 ? 'issue' : 'issues'}`);
  if (report.refreshed) parts.push(`${report.refreshed} still open`);
  if (report.auto_resolved) parts.push(`${report.auto_resolved} resolved since the last check`);
  const body = parts.length ? parts.join(', ') : 'nothing new found';
  return `Checked ${areas} ${areas === 1 ? 'area' : 'areas'}: ${body}.`;
}

export const failedCheckers = (report) =>
  (report?.checkers || []).filter((c) => !c.ok).map((c) => CHECKER_LABELS[c.checker] || c.checker);

export function SeverityBadge({ severity }) {
  return (
    <span className={`inline-block text-[10px] px-2 py-0.5 rounded font-bold uppercase tracking-wide ${SEVERITY_STYLES[severity] || SEVERITY_STYLES.low}`}>
      {severity}
    </span>
  );
}

function SeverityCounts({ counts }) {
  if (!counts) return null;
  return (
    <dl className="flex flex-wrap gap-2" aria-label="Open issues by severity">
      {SEVERITIES.map((s) => (
        <div key={s} className={`flex items-baseline gap-1.5 rounded-lg px-2.5 py-1 ${counts[s] ? SEVERITY_STYLES[s] : 'bg-slate-50 text-slate-500 border border-slate-100'}`}>
          <dt className="text-[10px] font-semibold uppercase">{s}</dt>
          <dd className="text-xs font-bold font-mono" data-testid={`count-${s}`}>{counts[s] ?? 0}</dd>
        </div>
      ))}
    </dl>
  );
}

function FindingRow({ finding, onChanged }) {
  const [busy, setBusy] = useState('');
  const [error, setError] = useState(null);
  const [dismissing, setDismissing] = useState(false);
  const [note, setNote] = useState('');
  const [confirmFix, setConfirmFix] = useState(false);
  const active = finding.status === 'open' || finding.status === 'acknowledged';

  const act = async (label, fn) => {
    setBusy(label);
    setError(null);
    try {
      const updated = await fn();
      onChanged(updated);
    } catch (err) {
      setError(err);
    } finally {
      setBusy('');
    }
  };

  return (
    <li className="py-4 space-y-2" data-testid="finding">
      <div className="flex items-start gap-3 flex-wrap">
        <SeverityBadge severity={finding.severity} />
        <span className="text-[10px] font-semibold uppercase text-textMuted pt-0.5">
          {CHECKER_LABELS[finding.checker] || finding.checker}
        </span>
        {finding.status !== 'open' && (
          <span className="text-[10px] font-semibold uppercase text-textMuted pt-0.5">· {finding.status}</span>
        )}
      </div>
      <p className="text-sm text-primary font-semibold max-w-[70ch]">{finding.reason}</p>
      <p className="text-xs text-slate-700 max-w-[70ch]">
        <span className="font-semibold">What to do: </span>
        {finding.recommended_fix}
      </p>
      <p className="text-[11px] text-textMuted">
        First found {formatDate(finding.first_seen_at)}
        {finding.seen_count > 1 ? `, seen on ${finding.seen_count} checks` : ''} · {Math.round(finding.confidence * 100)}% confident
        · for {ESCALATION_LABELS[finding.escalation_path] || finding.escalation_path}
      </p>
      {finding.status_note && !active && (
        <p className="text-[11px] text-textMuted">Note: {finding.status_note}</p>
      )}

      {error && <ErrorNotice error={error} />}

      {active && !dismissing && !confirmFix && (
        <div className="flex flex-wrap gap-2 pt-1">
          {finding.one_click_fix_available && (
            <button type="button" className={primaryButton} disabled={!!busy} onClick={() => setConfirmFix(true)}>
              Apply the fix
            </button>
          )}
          {finding.status === 'open' && (
            <button type="button" className={secondaryButton} disabled={!!busy}
              onClick={() => act('ack', () => updateFinding(finding.finding_id, 'acknowledged'))}>
              {busy === 'ack' ? 'Saving…' : 'Acknowledge'}
            </button>
          )}
          <button type="button" className={secondaryButton} disabled={!!busy}
            onClick={() => act('resolve', () => updateFinding(finding.finding_id, 'resolved'))}>
            {busy === 'resolve' ? 'Saving…' : 'Mark resolved'}
          </button>
          <button type="button" className={dangerButton} disabled={!!busy} onClick={() => setDismissing(true)}>
            Dismiss
          </button>
        </div>
      )}

      {active && confirmFix && (
        <div className="p-3 bg-indigo-50/40 border border-indigo-100 rounded-lg space-y-2" role="group" aria-label="Confirm fix">
          <p className="text-xs text-primary">{finding.recommended_fix} This changes the record and cannot be undone from here.</p>
          <div className="flex gap-2">
            <button type="button" className={primaryButton} disabled={!!busy}
              onClick={() => act('fix', () => applyFindingFix(finding.finding_id))}>
              {busy === 'fix' ? 'Applying…' : 'Yes, apply it'}
            </button>
            <button type="button" className={secondaryButton} disabled={!!busy} onClick={() => setConfirmFix(false)}>
              Keep as is
            </button>
          </div>
        </div>
      )}

      {active && dismissing && (
        <form
          className="p-3 bg-red-50/40 border border-red-100 rounded-lg space-y-2"
          onSubmit={(e) => {
            e.preventDefault();
            act('dismiss', () => updateFinding(finding.finding_id, 'dismissed', note.trim()));
          }}
        >
          <Field label="Why is this not a problem?" htmlFor={`dismiss-${finding.finding_id}`}
            hint="A dismissed issue is not raised again, so say why for whoever reads the audit trail.">
            <input id={`dismiss-${finding.finding_id}`} className={inputClass} value={note} maxLength={2000}
              onChange={(e) => setNote(e.target.value)} placeholder="For example: two deliveries, two separate bills" />
          </Field>
          <div className="flex gap-2">
            <button type="submit" className={dangerButton} disabled={!!busy || !note.trim()}>
              {busy === 'dismiss' ? 'Dismissing…' : 'Dismiss issue'}
            </button>
            <button type="button" className={secondaryButton} disabled={!!busy} onClick={() => setDismissing(false)}>
              Cancel
            </button>
          </div>
        </form>
      )}

      {finding.status === 'dismissed' && (
        <button type="button" className={secondaryButton} disabled={!!busy}
          onClick={() => act('reopen', () => updateFinding(finding.finding_id, 'open'))}>
          {busy === 'reopen' ? 'Reopening…' : 'Reopen'}
        </button>
      )}
    </li>
  );
}

export default function IssuesPage() {
  const [status, setStatus] = useState('active');
  const [severity, setSeverity] = useState('');
  const [data, setData] = useState(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState(null);
  const [running, setRunning] = useState(false);
  const [runReport, setRunReport] = useState(null);
  const [runError, setRunError] = useState(null);

  const load = useCallback(() => {
    setLoading(true);
    setError(null);
    listFindings({ status, severity: severity || undefined })
      .then(setData)
      .catch((err) => { setData(null); setError(err); })
      .finally(() => setLoading(false));
  }, [status, severity]);
  useEffect(load, [load]);

  const run = async () => {
    setRunning(true);
    setRunError(null);
    setRunReport(null);
    try {
      setRunReport(await runCountercheck());
      load();
    } catch (err) {
      setRunError(err);
    } finally {
      setRunning(false);
    }
  };

  // A changed finding drops out of the "needs attention" view; elsewhere it is replaced in place. Counts are
  // refreshed from the server rather than recomputed here.
  const onChanged = (updated) => {
    if (!updated) return load();
    const keep = status === 'all' || (status === 'active' ? ['open', 'acknowledged'].includes(updated.status) : updated.status === status);
    setData((prev) => prev && ({
      ...prev,
      findings: keep
        ? prev.findings.map((f) => (f.finding_id === updated.finding_id ? updated : f))
        : prev.findings.filter((f) => f.finding_id !== updated.finding_id),
    }));
    listFindings({ status: 'active', limit: 1 }).then((d) => setData((prev) => prev && { ...prev, active_by_severity: d.active_by_severity })).catch(() => {});
  };

  const failed = failedCheckers(runReport);

  return (
    <div className="space-y-6 animate-fade-in">
      <Card
        title="Issues found"
        actions={(
          <button type="button" className={primaryButton} onClick={run} disabled={running}>
            {running ? 'Checking the books…' : 'Run checks now'}
          </button>
        )}
      >
        <p className="text-xs text-slate-700 max-w-[70ch]">
          Senti checks the books every few hours for things that do not add up: journals that do not balance, bills or
          claims entered twice, payments made without the approval they needed, spending far above an account's usual
          month. Nothing is changed unless you choose a fix.
        </p>
        <SeverityCounts counts={data?.active_by_severity} />
        {runReport && (
          <SuccessNotice>
            {describeRun(runReport)}
            {failed.length > 0 && ` Could not check: ${failed.join(', ')}.`}
          </SuccessNotice>
        )}
        {runError && <ErrorNotice error={runError} />}
        <div className="flex flex-wrap items-end gap-4">
          <Field label="Show" htmlFor="issues-status">
            <select id="issues-status" className={`${inputClass} w-48`} value={status} onChange={(e) => setStatus(e.target.value)}>
              {STATUS_FILTERS.map((f) => <option key={f.value} value={f.value}>{f.label}</option>)}
            </select>
          </Field>
          <Field label="Severity" htmlFor="issues-severity">
            <select id="issues-severity" className={`${inputClass} w-40`} value={severity} onChange={(e) => setSeverity(e.target.value)}>
              <option value="">Any</option>
              {SEVERITIES.map((s) => <option key={s} value={s}>{s}</option>)}
            </select>
          </Field>
        </div>
      </Card>

      <Card>
        {loading && <Loading label="Loading issues…" />}
        {!loading && error && <ErrorNotice error={error} onRetry={load} />}
        {!loading && !error && data && data.findings.length === 0 && (
          <Empty>
            {status === 'active'
              ? 'Nothing needs attention. Run the checks after a busy day of entries to be sure.'
              : 'No issues to show for this filter.'}
          </Empty>
        )}
        {!loading && !error && data && data.findings.length > 0 && (
          <ul className="divide-y divide-indigo-50">
            {data.findings.map((f) => <FindingRow key={f.finding_id} finding={f} onChanged={onChanged} />)}
          </ul>
        )}
      </Card>
    </div>
  );
}
