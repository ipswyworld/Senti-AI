// senti_control_centre/src/pages/operations/Team.tsx (stale pre-merge path fixed; real current path)

import { useState } from 'react';
import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query';
import { adminApi } from '../../lib/api';
import { PageHeader, Btn } from '../../components/common/PageHeader';
import { DataTable, Badge } from '../../components/common/DataTable';
import { useNotificationStore } from '../../stores/notificationStore';
import { ROLES, ONBOARDING_ROLES, getRoleByKey } from '../../lib/roles';
import { useApprovalGate } from '../../lib/useApprovalGate';

// Roles eligible to be assigned as a NEW hire's primary role at invite time
// — canOnboard is about who can be brought on as staff, distinct from the
// full role catalog used elsewhere (e.g. assigning additional roles to an
// already-onboarded member, which isn't gated by this flag).
const INVITABLE_ROLES = ROLES.filter(r => ONBOARDING_ROLES.includes(r.key));

export default function Team() {
  const qc = useQueryClient();
  const addNotif = useNotificationStore(s => s.add);
  const { gate } = useApprovalGate();
  const [email, setEmail] = useState('');
  const [firstName, setFirstName] = useState('');
  const [lastName, setLastName] = useState('');
  const [role, setRole] = useState('superadmin');
  const [managingMember, setManagingMember] = useState<any | null>(null);

  const { data: responseData, isLoading } = useQuery({
    queryKey: ['team-members'],
    queryFn: () => adminApi.teamMembers(),
  });

  const inviteMut = useMutation({
    mutationFn: () => adminApi.inviteMember({
      work_email: email,
      first_name: firstName,
      last_name: lastName,
      role_keys: [role],
      invited_by: 'mock-admin',
    }),
    onSuccess: () => {
      addNotif({ type: 'success', title: 'Invitation Sent', message: `Invited ${email} successfully.` });
      setEmail('');
      setFirstName('');
      setLastName('');
      qc.invalidateQueries({ queryKey: ['team-members'] });
    },
    onError: (e: any) => addNotif({ type: 'error', title: 'Invitation Failed', message: e.message }),
  });

  const assignMut = useMutation({
    mutationFn: ({ userId, role }: { userId: string; role: string }) => 
      adminApi.assignRole(userId, { role_key: role, granted_by: 'mock-admin' }),
    onSuccess: (_, variables) => {
      addNotif({ type: 'success', title: 'Role Assigned', message: 'User role updated.' });
      setManagingMember((prev: any) => {
        if (!prev) return null;
        const updatedRoles = [...(prev.roles || [])];
        if (!updatedRoles.some((r: any) => (r.role_key || r) === variables.role)) {
          const roleDef = getRoleByKey(variables.role);
          updatedRoles.push({
            role_key: variables.role,
            display_name: roleDef ? roleDef.name : variables.role
          });
        }
        return { ...prev, roles: updatedRoles };
      });
      qc.invalidateQueries({ queryKey: ['team-members'] });
    },
    onError: (e: any) => addNotif({ type: 'error', title: 'Assignment Failed', message: e.message }),
  });

  const revokeMut = useMutation({
    mutationFn: ({ userId, roleKey }: { userId: string; roleKey: string }) => 
      adminApi.revokeRole(userId, roleKey),
    onSuccess: (_, variables) => {
      addNotif({ type: 'success', title: 'Role Revoked', message: 'User role revoked.' });
      setManagingMember((prev: any) => {
        if (!prev) return null;
        const updatedRoles = (prev.roles || []).filter((r: any) => (r.role_key || r) !== variables.roleKey);
        return { ...prev, roles: updatedRoles };
      });
      qc.invalidateQueries({ queryKey: ['team-members'] });
    },
    onError: (e: any) => addNotif({ type: 'error', title: 'Revocation Failed', message: e.message }),
  });

  const members = responseData?.members || responseData || [];

  const { data: teamData, isError: teamsFailed } = useQuery({ queryKey: ['staff-teams'], queryFn: () => adminApi.teams() });
  const teams = teamData?.teams ?? [];
  const [teamName, setTeamName] = useState('');
  const refreshTeams = () => {
    qc.invalidateQueries({ queryKey: ['staff-teams'] });
    qc.invalidateQueries({ queryKey: ['team-members'] });
  };
  const createTeamMut = useMutation({
    mutationFn: () => adminApi.createTeam({ name: teamName.trim() }),
    onSuccess: () => { setTeamName(''); refreshTeams(); },
    onError: (e: any) => addNotif({ type: 'error', title: 'Team not created', message: e.message }),
  });
  const moveMut = useMutation({
    mutationFn: ({ userId, teamId }: { userId: string; teamId: string | null }) => adminApi.setMemberTeam(userId, teamId),
    onSuccess: refreshTeams,
    onError: (e: any) => addNotif({ type: 'error', title: 'Team not changed', message: e.message }),
  });

  return (
    <>
      <PageHeader title="Internal Operations Staff" subtitle="Manage internal team members and platform access permissions" />
      
      <div className="card" style={{ marginBottom: 18 }}>
        <div style={{ fontSize: 11, fontWeight: 700, color: 'var(--text-primary)', marginBottom: 12 }}>Invite Operations Staff</div>
        <div style={{ display: 'flex', gap: 10, alignItems: 'flex-end', flexWrap: 'wrap' }}>
          <div style={{ display: 'flex', flexDirection: 'column', gap: 4 }}>
            <span style={{ fontSize: 10, color: 'var(--text-muted)' }}>First Name</span>
            <input
              type="text"
              value={firstName}
              onChange={e => setFirstName(e.target.value)}
              placeholder="John"
              style={{ background: 'var(--bg-primary)', border: '1px solid var(--border-color)', color: 'var(--text-primary)', padding: '6px 10px', borderRadius: 6, outline: 'none', width: 140 }}
            />
          </div>
          <div style={{ display: 'flex', flexDirection: 'column', gap: 4 }}>
            <span style={{ fontSize: 10, color: 'var(--text-muted)' }}>Last Name</span>
            <input
              type="text"
              value={lastName}
              onChange={e => setLastName(e.target.value)}
              placeholder="Doe"
              style={{ background: 'var(--bg-primary)', border: '1px solid var(--border-color)', color: 'var(--text-primary)', padding: '6px 10px', borderRadius: 6, outline: 'none', width: 140 }}
            />
          </div>
          <div style={{ display: 'flex', flexDirection: 'column', gap: 4 }}>
            <span style={{ fontSize: 10, color: 'var(--text-muted)' }}>Staff Email</span>
            <input
              type="email"
              value={email}
              onChange={e => setEmail(e.target.value)}
              placeholder="john.doe@senti.ai"
              style={{ background: 'var(--bg-primary)', border: '1px solid var(--border-color)', color: 'var(--text-primary)', padding: '6px 10px', borderRadius: 6, outline: 'none', width: 220 }}
            />
          </div>
          <div style={{ display: 'flex', flexDirection: 'column', gap: 4 }}>
            <span style={{ fontSize: 10, color: 'var(--text-muted)' }}>Primary Role</span>
            <select
              value={role}
              onChange={e => setRole(e.target.value)}
              style={{ background: 'var(--bg-primary)', border: '1px solid var(--border-color)', color: 'var(--text-primary)', padding: '6px 10px', borderRadius: 6, outline: 'none', height: 32, fontSize: 11 }}
            >
              {INVITABLE_ROLES.map(r => (
                <option key={r.key} value={r.key}>{r.name}</option>
              ))}
            </select>
          </div>
          <Btn onClick={() => inviteMut.mutate()} disabled={!email || !firstName || inviteMut.isPending}>Invite Member</Btn>
        </div>
      </div>

      <div className="card" style={{ marginBottom: 18 }}>
        <h2 style={{ fontSize: 13, margin: '0 0 12px', color: 'var(--text-primary)' }}>Teams</h2>
        {teamsFailed && <p role="alert" style={{ fontSize: 12, color: 'var(--accent-red-text)' }}>Teams could not be loaded.</p>}
        <ul style={{ listStyle: 'none', margin: '0 0 12px', padding: 0, display: 'flex', gap: 8, flexWrap: 'wrap' }}>
          {teams.filter(t => t.is_active).map(t => (
            <li key={t.team_id} style={{ border: '1px solid var(--border-color)', borderRadius: 6, padding: '6px 10px', fontSize: 12, color: 'var(--text-primary)' }}>
              {t.name}{' '}
              <span style={{ color: 'var(--text-muted)' }}>
                {t.member_count} {t.member_count === 1 ? 'member' : 'members'}{t.lead_name ? `, led by ${t.lead_name}` : ''}
              </span>
            </li>
          ))}
        </ul>
        <form onSubmit={e => { e.preventDefault(); if (teamName.trim()) createTeamMut.mutate(); }} style={{ display: 'flex', gap: 10 }}>
          <input
            aria-label="New team name"
            value={teamName}
            onChange={e => setTeamName(e.target.value)}
            placeholder="New team name"
            style={{ background: 'var(--bg-primary)', border: '1px solid var(--border-color)', color: 'var(--text-primary)', padding: '6px 10px', borderRadius: 6, width: 220 }}
          />
          <Btn onClick={() => createTeamMut.mutate()} disabled={!teamName.trim() || createTeamMut.isPending}>Add team</Btn>
        </form>
      </div>

      <DataTable
        data={members}
        loading={isLoading}
        columns={[
          { key: 'employee_id', header: 'Staff ID', type: 'text', sortable: true },
          { key: 'display_name', header: 'Name', type: 'text', sortable: true },
          { key: 'work_email', header: 'Email', type: 'text' },
          {
            key: 'team',
            header: 'Team',
            render: (v: any, row: any) => (
              <select
                aria-label={`Team for ${row.display_name}`}
                value={teams.find(t => t.name === v)?.team_id ?? ''}
                onChange={e => moveMut.mutate({ userId: row.user_id, teamId: e.target.value || null })}
                disabled={moveMut.isPending}
                style={{ background: 'var(--bg-primary)', border: '1px solid var(--border-color)', color: 'var(--text-primary)', borderRadius: 6, padding: '4px 6px', fontSize: 11 }}
              >
                <option value="">No team</option>
                {teams.map(t => <option key={t.team_id} value={t.team_id}>{t.name}</option>)}
              </select>
            )
          },
          { 
            key: 'roles', 
            header: 'Roles', 
            render: (v: any) => {
              const rolesList = Array.isArray(v) ? v : [];
              if (rolesList.length === 0) return <span style={{ color: 'var(--text-muted)' }}>No Roles</span>;
              return (
                <div style={{ display: 'flex', gap: 4, flexWrap: 'wrap' }}>
                  {rolesList.map((r: any) => {
                    const key = r.role_key || r;
                    const roleDef = getRoleByKey(key);
                    const name = r.display_name || (roleDef ? roleDef.name : key);
                    const risk = roleDef?.riskLevel || 'medium';
                    const variant = risk === 'critical' ? 'red' : risk === 'high' ? 'purple' : risk === 'medium' ? 'blue' : 'green';
                    return <Badge key={key} variant={variant}>{name}</Badge>;
                  })}
                </div>
              );
            }
          },
          { 
            key: 'status', 
            header: 'Status', 
            render: (v: any) => {
              if (v === 'active') return <span style={{ color: 'var(--accent-green-text)', fontWeight: 600 }}>Active</span>;
              if (v === 'pending') return <span style={{ color: 'var(--accent-amber-text)', fontWeight: 600 }}>Pending Setup</span>;
              return <span style={{ color: 'var(--accent-red-text)' }}>Inactive</span>;
            }
          }
        ]}
        actions={[
          { label: 'Roles', variant: 'ghost', onClick: (row) => setManagingMember(row) }
        ]}
      />

      {managingMember && (
        <div style={{
          position: 'fixed', inset: 0, background: 'rgba(0,0,0,0.6)',
          display: 'flex', alignItems: 'center', justifyContent: 'center', zIndex: 1000
        }}>
          <div style={{
            background: 'var(--bg-card)', border: '1px solid var(--border-color)',
            borderRadius: 12, padding: 24, width: 400, maxWidth: '90%'
          }}>
            <div style={{ display: 'flex', justifyContent: 'space-between', marginBottom: 16, alignItems: 'center' }}>
              <h3 style={{ margin: 0, color: 'var(--text-primary)', fontFamily: '"Syne", sans-serif', fontSize: 15 }}>
                Manage Roles: {managingMember.display_name}
              </h3>
              <button onClick={() => setManagingMember(null)} style={{ background: 'none', border: 'none', color: 'var(--text-muted)', cursor: 'pointer', fontSize: 18 }}>✕</button>
            </div>
            
            <div style={{ display: 'flex', flexDirection: 'column', gap: 10, marginBottom: 20, maxHeight: 280, overflowY: 'auto', paddingRight: 4 }}>
              {ROLES.map(roleItem => {
                const hasRole = managingMember.roles?.some((r: any) => (r.role_key || r) === roleItem.key);
                return (
                  <div key={roleItem.key} style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', padding: '8px 12px', background: 'var(--bg-primary)', borderRadius: 8, border: '1px solid var(--border-color)' }}>
                    <div style={{ flex: 1, marginRight: 10 }}>
                      <div style={{ fontSize: 11, fontWeight: 600, color: 'var(--text-primary)' }}>{roleItem.name}</div>
                      <div style={{ fontSize: 9, color: 'var(--text-muted)', lineHeight: '1.2', marginTop: 2 }}>{roleItem.description}</div>
                    </div>
                    <button
                      onClick={() => {
                        if (hasRole) {
                          revokeMut.mutate({ userId: managingMember.user_id, roleKey: roleItem.key });
                        } else {
                          // #223: staged approval gate — assigning a
                          // role is a real privilege-escalation action;
                          // if the acting staff member's own role
                          // requires approval, this queues a pending
                          // approval_requests row instead of assigning
                          // immediately.
                          gate(
                            {
                              operationType: 'staff_role_assign',
                              description: `Assign role "${roleItem.name}" to ${managingMember.display_name}`,
                              data: { user_id: managingMember.user_id, role_key: roleItem.key },
                              sourceId: managingMember.user_id,
                            },
                            () => assignMut.mutate({ userId: managingMember.user_id, role: roleItem.key }),
                          );
                        }
                      }}
                      disabled={assignMut.isPending || revokeMut.isPending}
                      style={{
                        fontSize: 9, fontWeight: 700, padding: '4px 10px', borderRadius: 6, cursor: 'pointer', border: 'none',
                        background: hasRole ? 'rgba(255,56,88,.15)' : '#3B7FFF',
                        color: hasRole ? 'var(--accent-red-text)' : 'var(--ink-on-accent)', width: 70, flexShrink: 0
                      }}
                    >
                      {hasRole ? 'Revoke' : 'Assign'}
                    </button>
                  </div>
                );
              })}
            </div>
            
            <div style={{ display: 'flex', justifyContent: 'flex-end' }}>
              <Btn onClick={() => setManagingMember(null)}>Done</Btn>
            </div>
          </div>
        </div>
      )}
    </>
  );
}
