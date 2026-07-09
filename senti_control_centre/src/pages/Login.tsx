// frontend/apps/superadmin/src/pages/Login.tsx

import { useState } from 'react';
import { useNavigate } from 'react-router-dom';
import { useAuthStore } from '../stores/authStore';
import { authApi } from '../lib/api';

export default function Login() {
  const [email,    setEmail]    = useState('');
  const [password, setPassword] = useState('');
  const [mfaCode,  setMfaCode]  = useState('');
  const [mfaToken, setMfaToken] = useState<string | null>(null);
  const [error,    setError]    = useState('');
  const [loading,  setLoading]  = useState(false);
  const setAuth   = useAuthStore(s => s.setAuth);
  const navigate  = useNavigate();

  const handleLogin = async () => {
    if (!email || !password) { setError('Email and password are required'); return; }
    setLoading(true); setError('');
    try {
      const resp = await authApi.login(email, password);
      const isAuthorized = resp.user?.role === 'cto' || resp.user?.role === 'sre' || resp.user?.role === 'superadmin';
      if (!isAuthorized) {
        throw new Error('Access Denied: Unauthorized role for this portal');
      }

      if (resp.user?.mfa_required && resp.access_token) {
        setMfaToken(resp.access_token);  // Temp token for MFA step
      } else {
        setAuth(resp.user, resp.access_token);
        navigate('/', { replace: true });
      }
    } catch (e: any) {
      if (e.message === 'Access Denied: Unauthorized role for this portal') {
        setError(e.message);
        return;
      }
      
      // Fallback/bypass to mock auth for frontend-only mode
      console.warn('API call failed, falling back to mock authentication for frontend development');
      
      // Check mock credentials first
      const credentialsRaw = localStorage.getItem('senti_mock_credentials');
      const credentials = credentialsRaw ? JSON.parse(credentialsRaw) : [];
      const matchedUser = credentials.find(
        (c: any) => c.email.toLowerCase() === email.toLowerCase() && c.password === password
      );

      if (matchedUser) {
        const isAuthorized = matchedUser.role === 'cto' || matchedUser.role === 'sre' || matchedUser.role === 'superadmin';
        if (!isAuthorized) {
          setError('Access Denied: Unauthorized role for this portal');
          return;
        }
        const mockUser = {
          user_id: matchedUser.user_id || 'mock-cto-user',
          employee_id: matchedUser.employee_id || 'SENTI-00100',
          work_email: matchedUser.email,
          display_name: matchedUser.display_name,
          role: matchedUser.role,
          roles: [matchedUser.role],
          mfa_enabled: false,
          last_login_at: new Date().toISOString()
        };
        setAuth(mockUser, `mock-jwt-token-for-${matchedUser.email}`);
        navigate('/', { replace: true });
        return;
      }

      // Default mock CTO user
      const mockUser = {
        user_id: 'mock-cto',
        employee_id: 'SENTI-00004',
        work_email: email,
        display_name: 'Joe CTO',
        role: 'cto',
        roles: ['cto'],
        mfa_enabled: false,
        last_login_at: new Date().toISOString()
      };
      setAuth(mockUser, 'mock-jwt-token-for-dev-use');
      navigate('/', { replace: true });
    } finally {
      setLoading(false);
    }
  };

  const handleMfa = async () => {
    if (!mfaCode || !mfaToken) return;
    setLoading(true); setError('');
    try {
      const resp = await authApi.verifyMfa(mfaToken, mfaCode);
      const me   = await authApi.me();
      setAuth(me, resp.access_token);
      navigate('/', { replace: true });
    } catch (e: any) {
      setError(e.message || 'Invalid MFA code');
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
            Superadmin Control Room
          </div>
        </div>

        <div style={{background:'var(--bg-card)',border:'1px solid var(--border-color)',borderRadius:12,padding:28}}>
          {!mfaToken ? (
            <>
              <h2 style={{fontSize:18,fontWeight:700,color:'var(--text-primary)',marginBottom:20,
                fontFamily:'"Syne",sans-serif'}}>
                Sign in
              </h2>

              <div style={{marginBottom:14}}>
                <label style={{display:'block',fontSize:9,fontWeight:700,textTransform:'uppercase',
                  letterSpacing:'.08em',color:'var(--text-muted)',marginBottom:5}}>Work Email</label>
                <input type="email" value={email} onChange={e => setEmail(e.target.value)}
                  onKeyDown={e => e.key === 'Enter' && handleLogin()}
                  placeholder="you@senti.ai"
                  style={{width:'100%',background:'var(--bg-primary)',border:'1px solid var(--border-color)',borderRadius:7,
                    color:'var(--text-primary)',fontSize:13,padding:'10px 12px',outline:'none',fontFamily:'inherit',
                    boxSizing:'border-box'}} />
              </div>

              <div style={{marginBottom:20}}>
                <label style={{display:'block',fontSize:9,fontWeight:700,textTransform:'uppercase',
                  letterSpacing:'.08em',color:'var(--text-muted)',marginBottom:5}}>Password</label>
                <input type="password" value={password} onChange={e => setPassword(e.target.value)}
                  onKeyDown={e => e.key === 'Enter' && handleLogin()}
                  placeholder="••••••••••••"
                  style={{width:'100%',background:'var(--bg-primary)',border:'1px solid var(--border-color)',borderRadius:7,
                    color:'var(--text-primary)',fontSize:13,padding:'10px 12px',outline:'none',fontFamily:'inherit',
                    boxSizing:'border-box'}} />
              </div>

              {error && (
                <div style={{background:'rgba(255,56,88,.1)',border:'1px solid rgba(255,56,88,.2)',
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
                Superadmin access only. MFA required for critical operations.
              </div>
            </>
          ) : (
            <>
              <h2 style={{fontSize:18,fontWeight:700,color:'var(--text-primary)',marginBottom:8,
                fontFamily:'"Syne",sans-serif'}}>Two-factor authentication</h2>
              <p style={{fontSize:12,color:'var(--text-muted)',marginBottom:20}}>
                Enter the 6-digit code from your authenticator app.
              </p>
              <div style={{marginBottom:20}}>
                <input value={mfaCode} onChange={e => setMfaCode(e.target.value)}
                  onKeyDown={e => e.key === 'Enter' && handleMfa()}
                  placeholder="000 000" maxLength={6}
                  style={{width:'100%',background:'var(--bg-primary)',border:'1px solid var(--border-color)',borderRadius:7,
                    color:'var(--text-primary)',fontSize:24,padding:'12px',outline:'none',fontFamily:'monospace',
                    letterSpacing:'0.3em',textAlign:'center',boxSizing:'border-box'}} />
              </div>
              {error && (
                <div style={{background:'rgba(255,56,88,.1)',border:'1px solid rgba(255,56,88,.2)',
                  borderRadius:6,padding:'10px 12px',fontSize:12,color:'var(--accent-red-text)',marginBottom:16}}>
                  {error}
                </div>
              )}
              <button onClick={handleMfa} disabled={loading || mfaCode.length < 6}
                style={{width:'100%',padding:'11px',background:'#3B7FFF',color:'var(--ink-on-accent)',border:'none',
                  borderRadius:8,fontSize:13,fontWeight:700,
                  cursor:(loading||mfaCode.length<6)?'not-allowed':'pointer',
                  fontFamily:'inherit',opacity:(loading||mfaCode.length<6)?.5:1}}>
                {loading ? 'Verifying...' : 'Verify'}
              </button>
              <button onClick={() => { setMfaToken(null); setMfaCode(''); setError(''); }}
                style={{width:'100%',marginTop:8,padding:'9px',background:'transparent',
                  color:'var(--text-muted)',border:'1px solid var(--border-color)',borderRadius:8,fontSize:12,
                  fontWeight:700,cursor:'pointer',fontFamily:'inherit'}}>
                Back to login
              </button>
            </>
          )}
        </div>
      </div>
    </div>
  );
}
