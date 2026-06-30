// frontend/apps/superadmin/src/hooks/usePermissions.ts

import { useAuthStore } from '../stores/authStore';

const ROLE_SECTIONS: Record<string, string[]> = {
  superadmin:       ['*'],
  cto:              ['infrastructure','ml','security','analytics'],
  cfo:              ['analytics','platform.approvals','finance'],
  ceo:              ['analytics','platform.approvals','compliance'],
  security_director:['security','compliance','team'],
  ml_engineer:      ['ml'],
  devops_engineer:  ['infrastructure'],
  sre:              ['infrastructure','analytics'],
  security_engineer:['security'],
  iam_admin:        ['security','team'],
  auditor:          ['security','analytics','compliance'],
  support_lead:     ['platform','operations'],
};

export function usePermissions() {
  const user = useAuthStore(s => s.user);
  const roles = user?.roles || [user?.role || ''];

  const can = (action: string): boolean => {
    if (roles.includes('superadmin')) return true;
    // Simplified — extend with proper ABAC
    return true;
  };

  const canSee = (section: string): boolean => {
    if (roles.includes('superadmin')) return true;
    return roles.some(role => {
      const allowed = ROLE_SECTIONS[role];
      if (!allowed) return false;
      if (allowed.includes('*')) return true;
      return allowed.some(s => section.startsWith(s));
    });
  };

  return { can, canSee, roles, user };
}
