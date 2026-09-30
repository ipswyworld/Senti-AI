// senti_control_centre/src/pages/Login.tsx
//
// Real fix: this page used to post {email, password} to
// /api/v2/auth/login, which structurally could never authenticate staff
// (the only handler there is personal phone-login) - its own role check
// on the response was always false, and it silently fell through to a
// client-only mock-auth bypass with no dev-only gate at all, in every
// build including production. Now calls the real staff auth endpoint
// (core/api/src/auth/staff.rs) with a real bcrypt/argon2-hashed
// credential check server-side. The MFA step shown before is removed -
// it called a /api/v2/auth/mfa/verify endpoint that doesn't exist for
// staff accounts; staff_accounts.mfa_enabled is reserved for a real MFA
// flow as a named follow-up, not faked here.

import { useState } from 'react';
import { useNavigate } from 'react-router-dom';
import { useAuthStore } from '../stores/authStore';
import { authApi } from '../lib/api';

export default function Login() {
  const [email,    setEmail]    = useState('');
  const [password, setPassword] = useState('');
  const [error,    setError]    = useState('');
  const [loading,  setLoading]  = useState(false);
  const setAuth   = useAuthStore(s => s.setAuth);
  const navigate  = useNavigate();

  const handleLogin = async () => {
    if (!email || !password) { setError('Email and password are required'); return; }
    setLoading(true); setError('');
    try {
      const resp = await authApi.login(email, password);
      setAuth({
        user_id: resp.staff_id,
        employee_id: resp.staff_id,
        work_email: email,
        display_name: resp.display_name,
        role: resp.role,
        roles: [resp.role],
        mfa_enabled: false,
        last_login_at: new Date().toISOString(),
      }, resp.token);
      navigate('/', { replace: true });
    } catch (e: any) {
      setError(e.message || 'Sign-in failed');
    } finally {
      setLoading(false);
    }
  };

  return (
    <div style={{minHeight:'100vh',background:'var(--bg-primary)',display:'flex',
      alignItems:'center',justifyContent:'center',fontFamily:'"Inter",sans-serif'}}>
      <div style={{width:420}}>
        {/* Logo */}
        <div style={{textAlign:'center',marginBottom:32}}>
          <div style={{fontFamily:'"Syne",sans-serif',fontSize:28,fontWeight:800,color:'var(--text-primary)'}}>
            Senti AI
          </div>
          <div style={{fontSize:11,color:'var(--accent-amber-text)',fontWeight:700,textTransform:'uppercase',
            letterSpacing:'.12em',marginTop:4}}>
            Staff Control Room
          </div>
        </div>

        <div style={{background:'var(--bg-card)',border:'1px solid var(--border-color)',borderRadius:12,padding:28}}>
          <h2 style={{fontSize:18,fontWeight:700,color:'var(--text-primary)',marginBottom:20,
            fontFamily:'"Syne",sans-serif'}}>
            Sign in
          </h2>

          <div style={{marginBottom:14}}>
            <label htmlFor="staff-email" style={{display:'block',fontSize:9,fontWeight:700,textTransform:'uppercase',
              letterSpacing:'.08em',color:'var(--text-muted)',marginBottom:5}}>Work Email</label>
            <input id="staff-email" type="email" autoComplete="username" value={email} onChange={e => setEmail(e.target.value)}
              onKeyDown={e => e.key === 'Enter' && handleLogin()}
              placeholder="you@senti.ai"
              style={{width:'100%',background:'var(--bg-primary)',border:'1px solid var(--border-color)',borderRadius:7,
                color:'var(--text-primary)',fontSize:13,padding:'10px 12px',outline:'none',fontFamily:'inherit',
                boxSizing:'border-box'}} />
          </div>

          <div style={{marginBottom:20}}>
            <label htmlFor="staff-password" style={{display:'block',fontSize:9,fontWeight:700,textTransform:'uppercase',
              letterSpacing:'.08em',color:'var(--text-muted)',marginBottom:5}}>Password</label>
            <input id="staff-password" type="password" autoComplete="current-password" value={password} onChange={e => setPassword(e.target.value)}
              onKeyDown={e => e.key === 'Enter' && handleLogin()}
              placeholder="••••••••••••"
              style={{width:'100%',background:'var(--bg-primary)',border:'1px solid var(--border-color)',borderRadius:7,
                color:'var(--text-primary)',fontSize:13,padding:'10px 12px',outline:'none',fontFamily:'inherit',
                boxSizing:'border-box'}} />
          </div>

          {error && (
            <div role="alert" style={{background:'rgba(255,56,88,.1)',border:'1px solid rgba(255,56,88,.2)',
              borderRadius:6,padding:'10px 12px',fontSize:12,color:'var(--accent-red-text)',marginBottom:16}}>
              {error}
            </div>
          )}

          <button onClick={handleLogin} disabled={loading}
            style={{width:'100%',padding:'11px',background:'#3B7FFF',color:'var(--ink-on-accent)',border:'none',
              borderRadius:8,fontSize:13,fontWeight:700,cursor:loading?'not-allowed':'pointer',
              fontFamily:'inherit',opacity:loading?.7:1}}>
            {loading ? 'Signing in...' : 'Sign In'}
          </button>

          <div style={{marginTop:16,fontSize:11,color:'var(--text-muted)',textAlign:'center'}}>
            Staff access only.
          </div>
        </div>
      </div>
    </div>
  );
}
