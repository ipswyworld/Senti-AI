// A-45 Members & roles: who is in this workspace and what they may do.
//   list    GET    /tenant/users            (Manager or higher)
//   invite  POST   /tenant/users/invite     (Admin or higher; never above your own role; only owners make owners)
//   change  PATCH  /tenant/users/:hash/role (Admin or higher; admins manage only members below them)
//   remove  DELETE /tenant/users/:hash      (same rule; the last owner cannot be removed)
// The screen offers only what lib/roles.js (a copy of workspace_roles.rs) says the backend will accept, and shows the
// backend's own 403/409 message when it refuses anyway.
import React, { useCallback, useEffect, useState } from 'react';
import { authMe, changeMemberRole, inviteMember, listMembers, removeMember } from '../api';
import { ROLE_OPTIONS, canGrant, canManage, isOwner, rank, roleLabel } from '../lib/roles';
import {
  Card, Empty, ErrorNotice, Field, Loading, SuccessNotice, dangerButton, inputClass, primaryButton, secondaryButton,
} from '../components/ui';

// The owner role is stored as 'org_admin' for whoever registered the workspace; show and compare it as owner.
const normaliseRole = (role) => (role === 'org_admin' ? 'owner' : role);

function RoleRules() {
  return (
    <ul className="text-[11px] text-textMuted list-disc pl-4 space-y-0.5">
      <li>Only an owner can make someone an owner.</li>
      <li>Admins invite and manage only members below admin (they cannot change or remove another admin or an owner).</li>
      <li>Nobody can grant a role higher than their own. A workspace always keeps at least one owner.</li>
    </ul>
  );
}

function InviteForm({ myRole, onInvited }) {
  const grantable = myRole ? ROLE_OPTIONS.filter((r) => canGrant(myRole, r)) : ROLE_OPTIONS;
  const [email, setEmail] = useState('');
  const [name, setName] = useState('');
  const [role, setRole] = useState(() => (grantable.includes('member') ? 'member' : grantable[grantable.length - 1] || 'member'));
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState(null);

  if (myRole && grantable.length === 0) {
    return (
      <p className="text-xs text-textMuted">
        Inviting members needs the Admin role or higher. You are {roleLabel(myRole)}.
      </p>
    );
  }

  const submit = async (e) => {
    e.preventDefault();
    setBusy(true);
    setError(null);
    try {
      await inviteMember({ email: email.trim(), name: name.trim(), role });
      onInvited(`${name.trim() || email.trim()} was added as ${roleLabel(role)}.`);
      setEmail('');
      setName('');
    } catch (err) {
      setError(err);
    } finally {
      setBusy(false);
    }
  };

  return (
    <form onSubmit={submit} className="space-y-3">
      <div className="grid grid-cols-1 md:grid-cols-4 gap-3 items-end">
        <Field label="Email" htmlFor="invite-email">
          <input id="invite-email" type="email" required className={inputClass} value={email} onChange={(e) => setEmail(e.target.value)} />
        </Field>
        <Field label="Name" htmlFor="invite-name">
          <input id="invite-name" required className={inputClass} value={name} onChange={(e) => setName(e.target.value)} />
        </Field>
        <Field label="Role" htmlFor="invite-role">
          <select id="invite-role" className={inputClass} value={role} onChange={(e) => setRole(e.target.value)}>
            {grantable.map((r) => <option key={r} value={r}>{roleLabel(r)}</option>)}
          </select>
        </Field>
        <button type="submit" className={primaryButton} disabled={busy || !email.trim() || !name.trim()}>
          {busy ? 'Inviting…' : 'Invite'}
        </button>
      </div>
      <ErrorNotice error={error} />
    </form>
  );
}

function MemberRow({ member, myRole, isMe, onChanged }) {
  const current = normaliseRole(member.role);
  const manageable = isMe || !myRole || canManage(myRole, member.role);
  const options = ROLE_OPTIONS.filter((r) => r === current || !myRole || canGrant(myRole, r));
  const [role, setRole] = useState(current);
  const [confirmRemove, setConfirmRemove] = useState(false);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState(null);

  const why = !manageable
    ? (isOwner(member.role)
      ? 'Only an owner can change an owner.'
      : `Your role (${roleLabel(myRole)}) can only manage members below it.`)
    : '';

  const saveRole = async () => {
    setBusy(true);
    setError(null);
    try {
      await changeMemberRole(member.user_hash, role);
      onChanged(`${member.name_display || 'Member'} is now ${roleLabel(role)}.`);
    } catch (err) {
      setError(err);
      setRole(current);
    } finally {
      setBusy(false);
    }
  };

  const remove = async () => {
    setBusy(true);
    setError(null);
    try {
      await removeMember(member.user_hash);
      onChanged(`${member.name_display || 'Member'} was removed from the workspace.`);
    } catch (err) {
      setError(err);
      setConfirmRemove(false);
    } finally {
      setBusy(false);
    }
  };

  const label = member.name_display || `${member.user_hash.slice(0, 8)}…`;
  return (
    <li className="bg-indigo-50/10 p-3 rounded-xl border border-indigo-100/30 space-y-2">
      <div className="flex items-center justify-between gap-3 flex-wrap text-xs">
        <div>
          <span className="font-semibold text-primary">{label}</span>
          {isMe && <span className="ml-2 text-[10px] bg-accent/10 text-accent px-1.5 py-0.5 rounded font-bold">You</span>}
          <span className="block text-[10px] text-textMuted font-mono">{member.user_hash.slice(0, 12)}…</span>
        </div>
        <div className="flex items-center gap-2 flex-wrap">
          <label htmlFor={`role-${member.user_hash}`} className="sr-only">Role for {label}</label>
          <select
            id={`role-${member.user_hash}`}
            className={`${inputClass} w-36`}
            value={role}
            disabled={!manageable || busy}
            title={why || undefined}
            onChange={(e) => setRole(e.target.value)}
          >
            {(options.includes(current) ? options : [current, ...options]).map((r) => (
              <option key={r} value={r}>{roleLabel(r)}</option>
            ))}
          </select>
          {role !== current && (
            <>
              <button type="button" className={primaryButton} onClick={saveRole} disabled={busy}>Save role</button>
              <button type="button" className={secondaryButton} onClick={() => setRole(current)} disabled={busy}>Cancel</button>
            </>
          )}
          {role === current && !confirmRemove && (
            <button type="button" className={dangerButton} onClick={() => setConfirmRemove(true)} disabled={!manageable || busy}
              aria-label={`Remove ${label}`}>
              {isMe ? 'Leave' : 'Remove'}
            </button>
          )}
          {confirmRemove && (
            <>
              <span className="text-[11px] text-red-700">{isMe ? 'Leave this workspace?' : `Remove ${label}?`}</span>
              <button type="button" className={dangerButton} onClick={remove} disabled={busy}>{busy ? 'Removing…' : 'Yes, remove'}</button>
              <button type="button" className={secondaryButton} onClick={() => setConfirmRemove(false)} disabled={busy}>Cancel</button>
            </>
          )}
        </div>
      </div>
      {why && <p className="text-[10px] text-textMuted">{why}</p>}
      <ErrorNotice error={error} />
    </li>
  );
}

export default function MembersPage() {
  const [members, setMembers] = useState([]);
  const [myPrefix, setMyPrefix] = useState(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState(null);
  const [notice, setNotice] = useState('');

  const load = useCallback(() => {
    setLoading(true);
    setError(null);
    listMembers()
      .then((rows) => setMembers(Array.isArray(rows) ? rows : []))
      .catch(setError)
      .finally(() => setLoading(false));
  }, []);

  useEffect(() => {
    load();
    // /auth/me gives the first 8 characters of the caller's user hash ("abcd1234..."), enough to find their row.
    authMe()
      .then((me) => setMyPrefix(String(me?.user_hash_prefix || '').replace(/\.+$/, '') || null))
      .catch(() => setMyPrefix(null));
  }, [load]);

  const me = myPrefix ? members.find((m) => m.user_hash?.startsWith(myPrefix)) : null;
  const myRole = me?.role || null;
  const sorted = [...members].sort((a, b) => rank(b.role) - rank(a.role) || String(a.name_display).localeCompare(String(b.name_display)));

  const changed = (message) => {
    setNotice(message);
    load();
  };

  return (
    <div className="space-y-6 animate-fade-in">
      <Card title="Members & roles">
        <RoleRules />
        <SuccessNotice>{notice}</SuccessNotice>
        {loading && <Loading label="Loading members…" />}
        {!loading && error && <ErrorNotice error={error} onRetry={load} />}
        {!loading && !error && members.length === 0 && <Empty>No members found.</Empty>}
        {!loading && !error && members.length > 0 && (
          <>
            {myRole && <p className="text-xs text-textMuted">Your role: <strong className="text-primary">{roleLabel(myRole)}</strong></p>}
            <ul className="space-y-2" aria-label="Workspace members">
              {sorted.map((m) => (
                <MemberRow
                  key={`${m.user_hash}:${m.role}`}
                  member={m}
                  myRole={myRole}
                  isMe={me?.user_hash === m.user_hash}
                  onChanged={changed}
                />
              ))}
            </ul>
          </>
        )}
      </Card>

      {!error && (
        <Card title="Invite a member">
          <InviteForm key={myRole || 'unknown'} myRole={myRole} onInvited={changed} />
        </Card>
      )}
    </div>
  );
}
