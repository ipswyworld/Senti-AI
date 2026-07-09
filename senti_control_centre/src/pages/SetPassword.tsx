import { useState, useEffect } from 'react';
import { useParams, useNavigate } from 'react-router-dom';

export default function SetPassword() {
  const { token } = useParams<{ token: string }>();
  const navigate = useNavigate();
  const [password, setPassword] = useState('');
  const [confirmPassword, setConfirmPassword] = useState('');
  const [error, setError] = useState('');
  const [success, setSuccess] = useState(false);
  const [invitation, setInvitation] = useState<any | null>(null);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    // Look up invitation
    const invitationsRaw = localStorage.getItem('senti_mock_invitations');
    const invitations = invitationsRaw ? JSON.parse(invitationsRaw) : [];
    const found = invitations.find((i: any) => i.token === token);

    if (found) {
      setInvitation(found);
    } else {
      setError('Invalid or expired invitation token.');
    }
    setLoading(false);
  }, [token]);

  const handleSubmit = (e: React.FormEvent) => {
    e.preventDefault();
    if (!password || !confirmPassword) {
      setError('All fields are required.');
      return;
    }
    if (password.length < 8) {
      setError('Password must be at least 8 characters long.');
      return;
    }
    if (password !== confirmPassword) {
      setError('Passwords do not match.');
      return;
    }

    setError('');

    // Update invitation status
    const invitationsRaw = localStorage.getItem('senti_mock_invitations');
    const invitations = invitationsRaw ? JSON.parse(invitationsRaw) : [];
    const foundIndex = invitations.findIndex((i: any) => i.token === token);

    if (foundIndex === -1 || invitations[foundIndex].status === 'completed') {
      setError('This invitation has already been completed or is invalid.');
      return;
    }

    invitations[foundIndex].status = 'completed';
    localStorage.setItem('senti_mock_invitations', JSON.stringify(invitations));

    // Save to credentials database
    const credentialsRaw = localStorage.getItem('senti_mock_credentials');
    const credentials = credentialsRaw ? JSON.parse(credentialsRaw) : [];
    credentials.push({
      email: invitation.email,
      password: password,
      role: invitation.role,
      display_name: invitation.display_name,
      employee_id: invitation.employee_id,
      user_id: invitation.user_id
    });
    localStorage.setItem('senti_mock_credentials', JSON.stringify(credentials));

    // Update team member status to 'active'
    const teamRaw = localStorage.getItem('senti_mock_team_members');
    if (teamRaw) {
      const team = JSON.parse(teamRaw);
      const memberIndex = team.findIndex((m: any) => m.user_id === invitation.user_id);
      if (memberIndex !== -1) {
        team[memberIndex].status = 'active';
        localStorage.setItem('senti_mock_team_members', JSON.stringify(team));
      }
    }

    setSuccess(true);
    setTimeout(() => {
      navigate('/login', { replace: true });
    }, 2000);
  };

  if (loading) {
    return (
      <div style={{ minHeight: '100vh', background: 'var(--bg-primary)', display: 'flex', alignItems: 'center', justifyContent: 'center', color: 'var(--text-secondary)' }}>
        Loading invitation...
      </div>
    );
  }

  return (
    <div style={{ minHeight: '100vh', background: 'var(--bg-primary)', display: 'flex', alignItems: 'center', justifyContent: 'center', fontFamily: '"Inter", sans-serif' }}>
      <div style={{ width: 420 }}>
        {/* Logo */}
        <div style={{ textAlign: 'center', marginBottom: 32 }}>
          <div style={{ fontFamily: '"Syne", sans-serif', fontSize: 28, fontWeight: 800, color: 'var(--text-primary)' }}>
            Senti AI
          </div>
          <div style={{ fontSize: 11, color: 'var(--accent-amber-text)', fontWeight: 700, textTransform: 'uppercase', letterSpacing: '.12em', marginTop: 4 }}>
            Account Provisioning
          </div>
        </div>

        <div style={{ background: 'var(--bg-card)', border: '1px solid var(--border-color)', borderRadius: 12, padding: 28 }}>
          {error && !invitation ? (
            <div style={{ textAlign: 'center' }}>
              <div style={{ fontSize: '36px', marginBottom: '12px' }}>⚠️</div>
              <h3 style={{ fontSize: 16, fontWeight: 700, color: 'var(--accent-red-text)', marginBottom: 8, fontFamily: '"Syne", sans-serif' }}>Invalid Invitation Link</h3>
              <p style={{ fontSize: 12, color: 'var(--text-muted)', marginBottom: 20 }}>
                This link is expired, invalid, or has already been used to set a password. Please request another invitation.
              </p>
              <button onClick={() => navigate('/login')} style={{ width: '100%', padding: '11px', background: 'transparent', color: 'var(--text-secondary)', border: '1px solid var(--border-color)', borderRadius: 8, fontSize: 12, fontWeight: 700, cursor: 'pointer' }}>
                Back to Login
              </button>
            </div>
          ) : success ? (
            <div style={{ textAlign: 'center', padding: '10px 0' }}>
              <div style={{ fontSize: '36px', marginBottom: '12px' }}>🎉</div>
              <h3 style={{ fontSize: 16, fontWeight: 700, color: 'var(--accent-green-text)', marginBottom: 8, fontFamily: '"Syne", sans-serif' }}>Password Created!</h3>
              <p style={{ fontSize: 12, color: 'var(--text-muted)' }}>
                Your account is now active. Redirecting to login...
              </p>
            </div>
          ) : (
            <form onSubmit={handleSubmit}>
              <h2 style={{ fontSize: 18, fontWeight: 700, color: 'var(--text-primary)', marginBottom: 4, fontFamily: '"Syne", sans-serif' }}>
                Set Password
              </h2>
              <p style={{ fontSize: 11, color: 'var(--text-muted)', marginBottom: 20 }}>
                Set password for <span style={{ color: 'var(--text-primary)', fontWeight: 600 }}>{invitation?.display_name}</span> ({invitation?.email}).
              </p>

              {invitation && (
                <div style={{ background: 'var(--bg-hover)', borderRadius: 8, padding: '10px 12px', fontSize: 11, border: '1px solid var(--border-color)', marginBottom: 16 }}>
                  <div style={{ display: 'flex', justifyContent: 'space-between', marginBottom: 4 }}>
                    <span style={{ color: 'var(--text-muted)' }}>Staff Role:</span>
                    <span style={{ color: 'var(--accent-blue-text)', fontWeight: 600 }}>{invitation.role.toUpperCase()}</span>
                  </div>
                  <div style={{ display: 'flex', justifyContent: 'space-between' }}>
                    <span style={{ color: 'var(--text-muted)' }}>Employee ID:</span>
                    <span style={{ color: 'var(--text-primary)', fontFamily: 'monospace' }}>{invitation.employee_id}</span>
                  </div>
                </div>
              )}

              <div style={{ marginBottom: 14 }}>
                <label style={{ display: 'block', fontSize: 9, fontWeight: 700, textTransform: 'uppercase', letterSpacing: '.08em', color: 'var(--text-muted)', marginBottom: 5 }}>New Password</label>
                <input type="password" value={password} onChange={e => setPassword(e.target.value)}
                  placeholder="••••••••••••"
                  style={{ width: '100%', background: 'var(--bg-primary)', border: '1px solid var(--border-color)', borderRadius: 7, color: 'var(--text-primary)', fontSize: 13, padding: '10px 12px', outline: 'none', fontFamily: 'inherit', boxSizing: 'border-box' }} />
              </div>

              <div style={{ marginBottom: 20 }}>
                <label style={{ display: 'block', fontSize: 9, fontWeight: 700, textTransform: 'uppercase', letterSpacing: '.08em', color: 'var(--text-muted)', marginBottom: 5 }}>Confirm Password</label>
                <input type="password" value={confirmPassword} onChange={e => setConfirmPassword(e.target.value)}
                  placeholder="••••••••••••"
                  style={{ width: '100%', background: 'var(--bg-primary)', border: '1px solid var(--border-color)', borderRadius: 7, color: 'var(--text-primary)', fontSize: 13, padding: '10px 12px', outline: 'none', fontFamily: 'inherit', boxSizing: 'border-box' }} />
              </div>

              {error && (
                <div style={{ background: 'rgba(255,56,88,.1)', border: '1px solid rgba(255,56,88,.2)', borderRadius: 6, padding: '10px 12px', fontSize: 12, color: 'var(--accent-red-text)', marginBottom: 16 }}>
                  {error}
                </div>
              )}

              <button type="submit"
                style={{ width: '100%', padding: '11px', background: '#3B7FFF', color: 'var(--ink-on-accent)', border: 'none', borderRadius: 8, fontSize: 13, fontWeight: 700, cursor: 'pointer', fontFamily: 'inherit' }}>
                Activate Account
              </button>
            </form>
          )}
        </div>
      </div>
    </div>
  );
}
