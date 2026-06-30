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
      if (resp.user?.mfa_required && resp.access_token) {
        setMfaToken(resp.access_token);  // Temp token for MFA step
      } else {
        setAuth(resp.user, resp.access_token);
        navigate('/', { replace: true });
      }
    } catch (e: any) {
      setError(e.message || 'Login failed');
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
    <div style={{minHeight:'100vh',background:'#040810',display:'flex',
      alignItems:'center',justifyContent:'center',fontFamily:'"Inter",sans-serif'}}>
      <div style={{width:420}}>
        {/* Logo */}
        <div style={{textAlign:'center',marginBottom:32}}>
          <div style={{fontFamily:'"Syne",sans-serif',fontSize:28,fontWeight:800,color:'#D0E8FF'}}>
            Senti AI
          </div>
          <div style={{fontSize:11,color:'#F5A000',fontWeight:700,textTransform:'uppercase',
            letterSpacing:'.12em',marginTop:4}}>
            Superadmin Control Room
          </div>
        </div>

        <div style={{background:'#060C18',border:'1px solid #0A1828',borderRadius:12,padding:28}}>
          {!mfaToken ? (
            <>
              <h2 style={{fontSize:18,fontWeight:700,color:'#D0E8FF',marginBottom:20,
                fontFamily:'"Syne",sans-serif'}}>
                Sign in
              </h2>

              <div style={{marginBottom:14}}>
                <label style={{display:'block',fontSize:9,fontWeight:700,textTransform:'uppercase',
                  letterSpacing:'.08em',color:'#3A5570',marginBottom:5}}>Work Email</label>
                <input type="email" value={email} onChange={e => setEmail(e.target.value)}
                  onKeyDown={e => e.key === 'Enter' && handleLogin()}
                  placeholder="you@senti.ai"
                  style={{width:'100%',background:'#040810',border:'1px solid #0A1828',borderRadius:7,
                    color:'#D0E8FF',fontSize:13,padding:'10px 12px',outline:'none',fontFamily:'inherit',
                    boxSizing:'border-box'}} />
              </div>

              <div style={{marginBottom:20}}>
                <label style={{display:'block',fontSize:9,fontWeight:700,textTransform:'uppercase',
                  letterSpacing:'.08em',color:'#3A5570',marginBottom:5}}>Password</label>
                <input type="password" value={password} onChange={e => setPassword(e.target.value)}
                  onKeyDown={e => e.key === 'Enter' && handleLogin()}
                  placeholder="••••••••••••"
                  style={{width:'100%',background:'#040810',border:'1px solid #0A1828',borderRadius:7,
                    color:'#D0E8FF',fontSize:13,padding:'10px 12px',outline:'none',fontFamily:'inherit',
                    boxSizing:'border-box'}} />
              </div>

              {error && (
                <div style={{background:'rgba(255,56,88,.1)',border:'1px solid rgba(255,56,88,.2)',
                  borderRadius:6,padding:'10px 12px',fontSize:12,color:'#FF3858',marginBottom:16}}>
                  {error}
                </div>
              )}

              <button onClick={handleLogin} disabled={loading}
                style={{width:'100%',padding:'11px',background:'#3B7FFF',color:'white',border:'none',
                  borderRadius:8,fontSize:13,fontWeight:700,cursor:loading?'not-allowed':'pointer',
                  fontFamily:'inherit',opacity:loading?.7:1}}>
                {loading ? 'Signing in...' : 'Sign In'}
              </button>

              <div style={{marginTop:16,fontSize:11,color:'#3A5570',textAlign:'center'}}>
                Superadmin access only. MFA required for critical operations.
              </div>
            </>
          ) : (
            <>
              <h2 style={{fontSize:18,fontWeight:700,color:'#D0E8FF',marginBottom:8,
                fontFamily:'"Syne",sans-serif'}}>Two-factor authentication</h2>
              <p style={{fontSize:12,color:'#3A5570',marginBottom:20}}>
                Enter the 6-digit code from your authenticator app.
              </p>
              <div style={{marginBottom:20}}>
                <input value={mfaCode} onChange={e => setMfaCode(e.target.value)}
                  onKeyDown={e => e.key === 'Enter' && handleMfa()}
                  placeholder="000 000" maxLength={6}
                  style={{width:'100%',background:'#040810',border:'1px solid #0A1828',borderRadius:7,
                    color:'#D0E8FF',fontSize:24,padding:'12px',outline:'none',fontFamily:'monospace',
                    letterSpacing:'0.3em',textAlign:'center',boxSizing:'border-box'}} />
              </div>
              {error && (
                <div style={{background:'rgba(255,56,88,.1)',border:'1px solid rgba(255,56,88,.2)',
                  borderRadius:6,padding:'10px 12px',fontSize:12,color:'#FF3858',marginBottom:16}}>
                  {error}
                </div>
              )}
              <button onClick={handleMfa} disabled={loading || mfaCode.length < 6}
                style={{width:'100%',padding:'11px',background:'#3B7FFF',color:'white',border:'none',
                  borderRadius:8,fontSize:13,fontWeight:700,
                  cursor:(loading||mfaCode.length<6)?'not-allowed':'pointer',
                  fontFamily:'inherit',opacity:(loading||mfaCode.length<6)?.5:1}}>
                {loading ? 'Verifying...' : 'Verify'}
              </button>
              <button onClick={() => { setMfaToken(null); setMfaCode(''); setError(''); }}
                style={{width:'100%',marginTop:8,padding:'9px',background:'transparent',
                  color:'#3A5570',border:'1px solid #0A1828',borderRadius:8,fontSize:12,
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
