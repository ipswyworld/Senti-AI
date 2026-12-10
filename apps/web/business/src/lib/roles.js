// Workspace roles, mirrored from core/api/src/middleware/workspace_roles.rs so the Members screen only offers what
// the backend will accept. The backend still decides: every refusal it sends (403) is shown as it is.

export const ROLE_OPTIONS = ['owner', 'admin', 'accountant', 'manager', 'cashier', 'member', 'viewer'];

const LABELS = {
  owner: 'Owner',
  org_admin: 'Owner',
  admin: 'Admin',
  institutional_admin: 'Admin',
  ict_admin: 'Admin',
  accountant: 'Accountant',
  manager: 'Manager',
  cashier: 'Cashier',
  member: 'Member',
  viewer: 'Viewer',
};

export function roleLabel(role) {
  if (!role) return 'Unknown';
  return LABELS[role] || role.replace(/_/g, ' ').replace(/^\w/, (c) => c.toUpperCase());
}

export function rank(role) {
  switch (role) {
    case 'owner':
    case 'org_admin':
      return 100;
    case 'admin':
    case 'institutional_admin':
    case 'ict_admin':
      return 80;
    case 'accountant':
      return 60;
    case 'manager':
      return 50;
    case 'viewer':
      return 5;
    default: // cashier, member and custom role keys
      return 20;
  }
}

export const isOwner = (role) => rank(role) === 100;

export const allows = (role, required) => rank(role) >= rank(required);

// May `granter` give someone the role `target`? Up to their own level; only an owner makes owners.
export function canGrant(granter, target) {
  return rank(granter) >= rank('admin') && rank(target) <= rank(granter) && (!isOwner(target) || isOwner(granter));
}

// May `actor` change or remove a member whose current role is `targetCurrent`? Owners manage everyone; admins only
// members strictly below them.
export function canManage(actor, targetCurrent) {
  return isOwner(actor) || (rank(actor) >= rank('admin') && rank(targetCurrent) < rank(actor));
}
