// Company records and knowledge vault (Phase 12, core/api/src/records/mod.rs). Files are kept as numbered versions; a
// record goes draft -> review -> approved -> archived. Who may do what is decided by the server, and its reason is shown.
import React, { useCallback, useEffect, useState } from 'react';
import {
  addRecordVersion, checkoutRecord, createRecord, deleteRecord, downloadRecord, getRecord, listRecords, releaseRecord,
  setRecordHold, updateRecord,
} from '../api';
import {
  Card, Empty, ErrorNotice, Field, Loading, StatusBadge, SuccessNotice, dangerButton, formatDate, inputClass, primaryButton,
  secondaryButton,
} from '../components/ui';
import { saveBlob } from '../lib/download';

export const DOCUMENT_TYPES = ['invoice', 'receipt', 'purchase_order', 'bank_statement', 'contract', 'payroll', 'tax_filing', 'policy', 'other'];
const ACCEPT = '.pdf,.docx,.xlsx,.txt,.csv,.md,.png,.jpg,.jpeg';
export const MAX_BYTES = 9 * 1024 * 1024;

const words = (s) => (s ? s.replace(/_/g, ' ') : '');

// The status changes the server allows (records/rules.rs can_move), as buttons.
export const NEXT_STEPS = {
  draft: [['review', 'Send for review'], ['archived', 'Archive']],
  review: [['approved', 'Approve'], ['draft', 'Send back to draft']],
  approved: [['draft', 'Reopen as draft'], ['archived', 'Archive']],
  archived: [['draft', 'Restore as draft']],
};

export function formatSize(bytes) {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${Math.round(bytes / 1024)} KB`;
  return `${(bytes / 1024 / 1024).toFixed(1)} MB`;
}

const tooLarge = (file) => (file && file.size > MAX_BYTES ? new Error('Files can be up to 9 MB.') : null);

function UploadForm({ space, folder, onFiled }) {
  const [file, setFile] = useState(null);
  const [title, setTitle] = useState('');
  const [target, setTarget] = useState('');
  const [confidential, setConfidential] = useState(false);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState(null);

  const submit = async (e) => {
    e.preventDefault();
    const form = e.currentTarget;
    const problem = tooLarge(file);
    if (problem) return setError(problem);
    setBusy(true);
    setError(null);
    try {
      const record = await createRecord({ file, space, title, folder: target || (folder === '/' ? '' : folder), confidential });
      form.reset();
      setFile(null); setTitle(''); setTarget(''); setConfidential(false);
      onFiled(record);
    } catch (err) {
      setError(err);
    } finally {
      setBusy(false);
    }
    return undefined;
  };

  return (
    <form onSubmit={submit} className="space-y-3">
      <div className="grid grid-cols-1 md:grid-cols-3 gap-4">
        <Field label="File" htmlFor="record-file" hint="PDF, Word, Excel, text, CSV or image, up to 9 MB">
          <input id="record-file" type="file" accept={ACCEPT} className={inputClass} onChange={(e) => setFile(e.target.files?.[0] || null)} />
        </Field>
        <Field label="Title" htmlFor="record-title" hint="Left empty, the file name is used">
          <input id="record-title" className={inputClass} maxLength={200} value={title} onChange={(e) => setTitle(e.target.value)} />
        </Field>
        <Field label="Folder" htmlFor="record-folder" hint="Left empty, it is filed by type and year">
          <input id="record-folder" className={inputClass} value={target} onChange={(e) => setTarget(e.target.value)} placeholder="/Finance/2026" />
        </Field>
      </div>
      <label className="flex items-center gap-2 text-xs text-primary">
        <input type="checkbox" checked={confidential} onChange={(e) => setConfidential(e.target.checked)} />
        Confidential: only you and managers can see it
      </label>
      {error && <ErrorNotice error={error} />}
      <button type="submit" className={primaryButton} disabled={!file || busy}>{busy ? 'Filing…' : 'File record'}</button>
    </form>
  );
}

function RecordDetail({ id, onClose, onChanged }) {
  const [record, setRecord] = useState(null);
  const [error, setError] = useState(null);
  const [busy, setBusy] = useState(false);
  const [file, setFile] = useState(null);
  const [note, setNote] = useState('');
  const [holdNote, setHoldNote] = useState('');
  const [confirmDelete, setConfirmDelete] = useState(false);

  const load = useCallback(() => getRecord(id).then(setRecord).catch(setError), [id]);
  useEffect(() => { load(); }, [load]);

  const act = async (fn) => {
    setBusy(true);
    setError(null);
    try {
      await fn();
      await load();
      onChanged();
    } catch (err) {
      setError(err);
    } finally {
      setBusy(false);
    }
  };

  const download = async (version) => {
    setError(null);
    try {
      const { blob, filename } = await downloadRecord(id, version);
      saveBlob(blob, filename || 'record');
    } catch (err) {
      setError(err);
    }
  };

  const remove = async () => {
    setBusy(true);
    setError(null);
    try {
      await deleteRecord(id);
      onChanged();
      onClose();
    } catch (err) {
      setError(err);
      setBusy(false);
    }
  };

  const addVersion = (e) => {
    e.preventDefault();
    const form = e.currentTarget;
    const problem = tooLarge(file);
    if (problem) return setError(problem);
    return act(async () => {
      await addRecordVersion(id, { file, note });
      form.reset();
      setFile(null);
      setNote('');
    });
  };

  if (!record) return <Card title="Record">{error ? <ErrorNotice error={error} onRetry={load} /> : <Loading label="Loading record…" />}</Card>;
  const extracted = record.extracted || {};
  return (
    <Card title={record.title} actions={<button type="button" className={secondaryButton} onClick={onClose}>Close</button>}>
      <div className="flex flex-wrap items-center gap-3 text-xs text-slate-700">
        <StatusBadge status={record.status} />
        <span>{words(record.document_type)}</span>
        <span>{record.folder_path}</span>
        {record.confidential && <span className="font-semibold">Confidential</span>}
        {record.retain_until && <span>Keep until {record.retain_until}</span>}
        {record.checked_out && <span className="font-semibold">{record.checked_out_by_me ? 'Checked out by you' : 'Checked out by someone else'}</span>}
      </div>
      {record.legal_hold && <p className="text-xs text-red-700">Legal hold: {record.legal_hold_note}</p>}
      {(extracted.reference || extracted.date || extracted.total != null) && (
        <p className="text-xs text-slate-700">
          Read from the file: {[extracted.reference, extracted.date, extracted.total != null && `total ${Number(extracted.total).toLocaleString('en-KE')}`].filter(Boolean).join(', ')}
          {record.linked_type && `. Matches a ${words(record.linked_type)} in your books.`}
        </p>
      )}
      {error && <ErrorNotice error={error} />}
      <div className="flex flex-wrap gap-2">
        {(NEXT_STEPS[record.status] || []).map(([status, label]) => (
          <button key={status} type="button" disabled={busy} className={status === 'approved' ? primaryButton : secondaryButton}
            onClick={() => act(() => updateRecord(id, { status }))}>{label}</button>
        ))}
        {record.status !== 'archived' && !record.checked_out && (
          <button type="button" disabled={busy} className={secondaryButton} onClick={() => act(() => checkoutRecord(id))}>Check out to edit</button>
        )}
        {record.checked_out && (
          <button type="button" disabled={busy} className={secondaryButton} onClick={() => act(() => releaseRecord(id))}>Release check-out</button>
        )}
        {record.status === 'archived' && !confirmDelete && (
          <button type="button" disabled={busy} className={dangerButton} onClick={() => setConfirmDelete(true)}>Delete record</button>
        )}
      </div>
      {confirmDelete && (
        <div role="group" aria-label="Confirm deletion" className="p-3 bg-red-50/40 border border-red-100 rounded-lg space-y-2">
          <p className="text-xs text-primary">This deletes every version of “{record.title}” and cannot be undone.</p>
          <div className="flex gap-2">
            <button type="button" disabled={busy} className={dangerButton} onClick={remove}>Delete all versions</button>
            <button type="button" disabled={busy} className={secondaryButton} onClick={() => setConfirmDelete(false)}>Keep it</button>
          </div>
        </div>
      )}

      <h4 className="text-xs font-bold text-primary">Versions</h4>
      <ul className="divide-y divide-indigo-50">
        {record.versions.map((v) => (
          <li key={v.version} className="py-2 flex flex-wrap items-center gap-3 text-xs">
            <span className="font-mono">v{v.version}</span>
            <span className="break-all">{v.filename}</span>
            <span className="text-textMuted">{formatSize(v.size_bytes)}, {formatDate(v.created_at)}</span>
            {v.note && <span>{v.note}</span>}
            <button type="button" className="text-accent font-semibold hover:underline" onClick={() => download(v.version)}>Download v{v.version}</button>
          </li>
        ))}
      </ul>
      {record.status !== 'archived' && (
        <form onSubmit={addVersion} className="grid grid-cols-1 md:grid-cols-3 gap-4 items-end">
          <Field label="New version" htmlFor="version-file">
            <input id="version-file" type="file" accept={ACCEPT} className={inputClass} onChange={(e) => setFile(e.target.files?.[0] || null)} />
          </Field>
          <Field label="What changed" htmlFor="version-note">
            <input id="version-note" className={inputClass} value={note} maxLength={500} onChange={(e) => setNote(e.target.value)} />
          </Field>
          <button type="submit" className={secondaryButton} disabled={!file || busy}>Add version</button>
        </form>
      )}

      <details className="text-xs">
        <summary className="cursor-pointer font-semibold text-primary">Legal hold and history</summary>
        <div className="pt-3 space-y-3">
          <form className="flex flex-wrap items-end gap-3" onSubmit={(e) => { e.preventDefault(); act(async () => { await setRecordHold(id, !record.legal_hold, holdNote.trim()); setHoldNote(''); }); }}>
            <Field label={record.legal_hold ? 'Why lift the hold?' : 'Why place a hold?'} htmlFor="hold-note">
              <input id="hold-note" className={`${inputClass} w-72`} value={holdNote} onChange={(e) => setHoldNote(e.target.value)} />
            </Field>
            <button type="submit" className={secondaryButton} disabled={busy || !holdNote.trim()}>{record.legal_hold ? 'Lift hold' : 'Place hold'}</button>
          </form>
          <ul className="space-y-1 text-slate-700">
            {record.history.map((h, i) => <li key={`${h.at}-${i}`}>{formatDate(h.at)}: {words(h.action)}</li>)}
          </ul>
        </div>
      </details>
    </Card>
  );
}

export default function RecordsPage() {
  const [space, setSpace] = useState('operational');
  const [folder, setFolder] = useState('/');
  const [type, setType] = useState('');
  const [status, setStatus] = useState('');
  const [search, setSearch] = useState('');
  const [q, setQ] = useState('');
  const [data, setData] = useState(null);
  const [error, setError] = useState(null);
  const [openId, setOpenId] = useState(null);
  const [filed, setFiled] = useState(null);

  const load = useCallback(() => {
    setError(null);
    return listRecords({ space, folder: folder === '/' ? undefined : folder, document_type: type, status, q })
      .then(setData)
      .catch((err) => { setData(null); setError(err); });
  }, [space, folder, type, status, q]);
  useEffect(() => { load(); }, [load]);

  const changeSpace = (s) => { setSpace(s); setFolder('/'); setOpenId(null); setFiled(null); };

  return (
    <div className="space-y-6 animate-fade-in">
      <Card title={space === 'knowledge' ? 'Add to the knowledge vault' : 'File a record'}
        actions={(
          <div role="group" aria-label="Which records" className="flex gap-2">
            {[['operational', 'Company records'], ['knowledge', 'Knowledge vault']].map(([value, label]) => (
              <button key={value} type="button" aria-pressed={space === value} className={space === value ? primaryButton : secondaryButton} onClick={() => changeSpace(value)}>{label}</button>
            ))}
          </div>
        )}>
        <UploadForm key={space} space={space} folder={folder} onFiled={(r) => { setFiled(r); load(); }} />
        {filed && <SuccessNotice>Filed “{filed.title}” in {filed.folder_path} as {words(filed.document_type)}.</SuccessNotice>}
      </Card>

      {openId && <RecordDetail key={openId} id={openId} onClose={() => setOpenId(null)} onChanged={load} />}

      <Card>
        <form className="flex flex-wrap items-end gap-4" onSubmit={(e) => { e.preventDefault(); setQ(search.trim()); }}>
          <Field label="Search titles and contents" htmlFor="records-q">
            <input id="records-q" type="search" className={`${inputClass} w-64`} value={search} onChange={(e) => setSearch(e.target.value)} />
          </Field>
          <Field label="In folder" htmlFor="records-in-folder">
            <select id="records-in-folder" className={`${inputClass} w-48`} value={folder} onChange={(e) => setFolder(e.target.value)}>
              <option value="/">All folders</option>
              {[...new Set([...(data?.folders || []), folder])].filter((f) => f !== '/').map((f) => <option key={f} value={f}>{f}</option>)}
            </select>
          </Field>
          <Field label="Type" htmlFor="records-type">
            <select id="records-type" className={`${inputClass} w-40`} value={type} onChange={(e) => setType(e.target.value)}>
              <option value="">Any</option>
              {DOCUMENT_TYPES.map((t) => <option key={t} value={t}>{words(t)}</option>)}
            </select>
          </Field>
          <Field label="Status" htmlFor="records-status">
            <select id="records-status" className={`${inputClass} w-40`} value={status} onChange={(e) => setStatus(e.target.value)}>
              <option value="">Not archived</option>
              {Object.keys(NEXT_STEPS).map((s) => <option key={s} value={s}>{s}</option>)}
            </select>
          </Field>
          <button type="submit" className={secondaryButton}>Search</button>
        </form>
        {error && <ErrorNotice error={error} onRetry={load} />}
        {!data && !error && <Loading label="Loading records…" />}
        {data?.records.length === 0 && <Empty>No records match. File one above, or clear the filters.</Empty>}
        {data?.records.length > 0 && (
          <ul className="divide-y divide-indigo-50">
            {data.records.map((r) => (
              <li key={r.record_id} className="py-3 flex flex-wrap items-center gap-3 text-xs">
                <button type="button" className="font-semibold text-primary hover:underline text-left" onClick={() => setOpenId(r.record_id)}>{r.title}</button>
                <StatusBadge status={r.status} />
                <span className="text-textMuted">{words(r.document_type)}, {r.folder_path}, v{r.current_version}, updated {formatDate(r.updated_at)}</span>
                {r.legal_hold && <span className="text-red-700 font-semibold">Legal hold</span>}
              </li>
            ))}
          </ul>
        )}
      </Card>
    </div>
  );
}
