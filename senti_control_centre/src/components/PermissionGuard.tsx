import React from 'react';
import { Navigate } from 'react-router-dom';
import { useAuthStore } from '../stores/authStore';
import { usePermissions } from '../hooks/usePermissions';

interface RouteGuardProps {
  children: React.ReactNode;
  requiredCapability?: string;
  requiredSection?: string;
}

export function RouteGuard({ children, requiredCapability, requiredSection }: RouteGuardProps) {
  const token = useAuthStore(s => s.token);
  const user = useAuthStore(s => s.user);
  const { can, canSee } = usePermissions();

  if (!token || !user) {
    return <Navigate to="/login" replace />;
  }

  if (requiredCapability && !can(requiredCapability)) {
    return <AccessDeniedPage requiredCapability={requiredCapability} />;
  }

  if (requiredSection && !canSee(requiredSection)) {
    return <AccessDeniedPage requiredSection={requiredSection} />;
  }

  return <>{children}</>;
}

interface AccessDeniedPageProps {
  requiredCapability?: string;
  requiredSection?: string;
}

export function AccessDeniedPage({ requiredCapability, requiredSection }: AccessDeniedPageProps) {
  const logout = useAuthStore(s => s.logout);

  const missingInfo = requiredCapability 
    ? `capability: ${requiredCapability.toUpperCase()}`
    : requiredSection 
      ? `section: ${requiredSection.toUpperCase()}`
      : 'required permissions';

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
        Your template environment does not possess the required <span style={{ color: 'var(--accent-red-text)', fontWeight: 600 }}>{missingInfo}</span> context.
      </p>
      <div style={{ display: 'flex', gap: '12px' }}>
        <button
          onClick={() => {
            window.location.href = '/';
          }}
          style={{
            background: 'var(--bg-active)',
            border: '1px solid rgba(59, 127, 255, 0.3)',
            color: 'var(--accent-blue-text)',
            padding: '8px 16px',
            borderRadius: '6px',
            fontSize: '11px',
            fontWeight: 600,
            cursor: 'pointer',
            transition: 'background 0.15s'
          }}
        >
          Return to My Day
        </button>
        <button
          onClick={() => logout()}
          style={{
            background: 'rgba(255, 56, 88, 0.1)',
            border: '1px solid rgba(255, 56, 88, 0.25)',
            color: 'var(--accent-red-text)',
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
  const { can } = usePermissions();
  return can(action);
}
