// Ask Senti staff for help and read their answers (core/api/src/platform_ops.rs).
import React, { useCallback, useEffect, useState } from 'react';
import { listAnnouncements, listTickets, openTicket } from '../api';
import { Card, Empty, ErrorNotice, Field, Loading, StatusBadge, SuccessNotice, formatDate, inputClass, primaryButton } from '../components/ui';

export default function HelpPage() {
  const [tickets, setTickets] = useState(null);
  const [notices, setNotices] = useState([]);
  const [error, setError] = useState(null);
  const [subject, setSubject] = useState('');
  const [body, setBody] = useState('');
  const [busy, setBusy] = useState(false);
  const [sent, setSent] = useState(false);
  const [sendError, setSendError] = useState(null);

  const load = useCallback(() => {
    setError(null);
    return listTickets().then((d) => setTickets(d.tickets)).catch(setError);
  }, []);
  useEffect(() => {
    load();
    // Announcements are extra: the page still works without them.
    listAnnouncements().then((d) => setNotices(d.announcements || [])).catch(() => {});
  }, [load]);

  const submit = async (e) => {
    e.preventDefault();
    setBusy(true);
    setSendError(null);
    setSent(false);
    try {
      await openTicket({ subject: subject.trim(), body: body.trim() });
      setSubject('');
      setBody('');
      setSent(true);
      load();
    } catch (err) {
      setSendError(err);
    } finally {
      setBusy(false);
    }
  };

  return (
    <div className="space-y-6 animate-fade-in">
      {notices.length > 0 && (
        <Card title="From Senti">
          <ul className="space-y-3">
            {notices.map((n) => (
              <li key={n.announcement_id} className="text-xs text-slate-700">
                <p className="font-semibold text-primary">{n.title}</p>
                <p className="whitespace-pre-wrap max-w-[70ch]">{n.body}</p>
              </li>
            ))}
          </ul>
        </Card>
      )}
      <Card title="Ask for help">
        <form onSubmit={submit} className="space-y-3 max-w-xl">
          <Field label="Subject" htmlFor="help-subject">
            <input id="help-subject" className={inputClass} maxLength={200} value={subject} onChange={(e) => setSubject(e.target.value)} />
          </Field>
          <Field label="What happened?" htmlFor="help-body" hint="Do not include passwords or PINs.">
            <textarea id="help-body" rows={5} className={inputClass} maxLength={5000} value={body} onChange={(e) => setBody(e.target.value)} />
          </Field>
          {sendError && <ErrorNotice error={sendError} />}
          {sent && <SuccessNotice>Request sent. The answer will appear below.</SuccessNotice>}
          <button type="submit" className={primaryButton} disabled={busy || !subject.trim() || !body.trim()}>{busy ? 'Sending…' : 'Send request'}</button>
        </form>
      </Card>
      <Card title="Your requests">
        {error && <ErrorNotice error={error} onRetry={load} />}
        {!tickets && !error && <Loading label="Loading requests…" />}
        {tickets?.length === 0 && <Empty>You have not asked for help yet.</Empty>}
        {tickets?.length > 0 && (
          <ul className="divide-y divide-indigo-50">
            {tickets.map((t) => (
              <li key={t.ticket_id} className="py-3 space-y-1 text-xs">
                <p className="flex flex-wrap items-center gap-3"><span className="font-semibold text-primary">{t.subject}</span><StatusBadge status={t.status} /><span className="text-textMuted">{formatDate(t.created_at)}</span></p>
                <p className="whitespace-pre-wrap text-slate-700 max-w-[70ch]">{t.body}</p>
                {t.reply && <p className="whitespace-pre-wrap max-w-[70ch] bg-indigo-50/40 rounded-lg p-3"><span className="font-semibold">Senti: </span>{t.reply}</p>}
              </li>
            ))}
          </ul>
        )}
      </Card>
    </div>
  );
}
