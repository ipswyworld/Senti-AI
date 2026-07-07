import { useQuery } from '@tanstack/react-query';
import { useAuthStore } from '../stores/authStore';
import { api } from '../lib/api';

export function usePermissions() {
  const user = useAuthStore(s => s.user);
  const roles = user?.roles || [user?.role || ''];

  // Retrieve resolved workspace metrics cached by layout query
  const { data: workspace } = useQuery<any>({
    queryKey: ['workspace', user?.user_id],
    queryFn:  () => api.get(`/api/v2/workspace/compose`, { user_id: user?.user_id }),
    enabled:  !!user?.user_id,
  });

  const capabilities = workspace?.capabilities || [];
  const navSections = workspace?.nav_sections || [];

  const can = (action: string): boolean => {
    if (roles.includes('superadmin')) return true;
    return capabilities.includes(action);
  };

  const canSee = (section: string): boolean => {
    if (roles.includes('superadmin')) return true;
    return navSections.includes(section) || navSections.some((s: string) => section.startsWith(s + '.'));
  };

  return { can, canSee, roles, user };
}
