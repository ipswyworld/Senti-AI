import React from 'react';
import { Navigate } from 'react-router-dom';
import { useAuthStore } from '../stores/authStore';
import { getRoleByKey } from '../lib/roles';

interface RouteGuardProps {
  children: React.ReactNode;
  allowedWorkstation?: string;
}

export function RouteGuard({ children, allowedWorkstation }: RouteGuardProps) {
  const token = useAuthStore(s => s.token);
  const user = useAuthStore(s => s.user);

  if (!token || !user) {
    return <Navigate to="/login" replace />;
  }

  // Superadmins can bypass any workstation guard
  if (user.role === 'superadmin') {
    return <>{children}</>;
  }

  if (allowedWorkstation) {
    const roleInfo = getRoleByKey(user.role);
    const userWorkstation = roleInfo?.workstation || 'superadmin';

    if (userWorkstation !== allowedWorkstation) {
      return <AccessDeniedPage requiredWorkstation={allowedWorkstation} currentRole={user.role} />;
    }
  }

  return <>{children}</>;
}

interface AccessDeniedPageProps {
  requiredWorkstation: string;
  currentRole: string;
}

export function AccessDeniedPage({ requiredWorkstation, currentRole }: AccessDeniedPageProps) {
  const user = useAuthStore(s => s.user);
  const logout = useAuthStore(s => s.logout);

  return (
    <div
      style={{
        display: 'flex',
        flexDirection: 'column',
        alignItems: 'center',
        justifyContent: 'center',
        height: '80vh',
        fontFamily: '"Inter", sans-serif',
        color: 'var(--text-secondary)',
        padding: '24px',
        textAlign: 'center'
      }}
    >
      <div
        style={{
          fontSize: '48px',
          marginBottom: '16px',
          filter: 'drop-shadow(0 0 10px rgba(255, 56, 88, 0.4))'
        }}
      >
        🔒
      </div>
      <h1
        style={{
          fontFamily: '"Syne", sans-serif',
          fontSize: '24px',
          fontWeight: 800,
          color: 'var(--text-primary)',
          marginBottom: '8px'
        }}
      >
        Access Denied
      </h1>
      <p style={{ fontSize: '13px', maxWidth: '400px', color: 'var(--text-muted)', marginBottom: '24px', lineHeight: 1.5 }}>
        Your role <span style={{ color: '#FF3858', fontWeight: 600 }}>{currentRole.toUpperCase()}</span> does not have permissions to access the <span style={{ color: '#3B7FFF', fontWeight: 600 }}>{requiredWorkstation.toUpperCase()}</span> workstation.
      </p>
      <div style={{ display: 'flex', gap: '12px' }}>
        <button
          onClick={() => {
            const roleInfo = getRoleByKey(user?.role || '');
            const defaultWorkstation = roleInfo?.workstation || 'superadmin';
            window.location.href = '/';
          }}
          style={{
            background: 'var(--bg-active)',
            border: '1px solid rgba(59, 127, 255, 0.3)',
            color: '#3B7FFF',
            padding: '8px 16px',
            borderRadius: '6px',
            fontSize: '11px',
            fontWeight: 600,
            cursor: 'pointer',
            transition: 'background 0.15s'
          }}
        >
          Return to My Workstation
        </button>
        <button
          onClick={() => logout()}
          style={{
            background: 'rgba(255, 56, 88, 0.1)',
            border: '1px solid rgba(255, 56, 88, 0.25)',
            color: '#FF3858',
            padding: '8px 16px',
            borderRadius: '6px',
            fontSize: '11px',
            fontWeight: 600,
            cursor: 'pointer',
            transition: 'background 0.15s'
          }}
        >
          Switch Account
        </button>
      </div>
    </div>
  );
}

export function usePermission(action: string) {
  const user = useAuthStore(s => s.user);
  if (!user) return false;

  // Superadmin always has permission
  if (user.role === 'superadmin') return true;

  // Map of basic action permissions per role category
  const roleInfo = getRoleByKey(user.role);
  if (!roleInfo) return false;

  // Read-only configurations for auditors
  if (roleInfo.key === 'auditor') {
    if (action.startsWith('write:') || action.startsWith('delete:') || action.startsWith('onboard:')) {
      return false;
    }
    return action.startsWith('read:');
  }

  // Onboarding permissions
  if (action === 'onboard:users') {
    return roleInfo.canOnboard;
  }

  // Default fallback is true for normal actions unless specified
  return true;
}
