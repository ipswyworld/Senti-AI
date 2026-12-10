import { describe, expect, it } from 'vitest';
import { canGrant, canManage, roleLabel } from './roles.js';

// Same cases as core/api/src/middleware/workspace_roles.rs's unit tests.
describe('workspace role rules (mirror of workspace_roles.rs)', () => {
  it('granting is capped at your own level and only owners make owners', () => {
    expect(canGrant('org_admin', 'owner')).toBe(true);
    expect(canGrant('admin', 'admin')).toBe(true);
    expect(canGrant('admin', 'accountant')).toBe(true);
    expect(canGrant('admin', 'owner')).toBe(false);
    expect(canGrant('accountant', 'cashier')).toBe(false);
    expect(canGrant('member', 'member')).toBe(false);
  });

  it('admins manage only members below them', () => {
    expect(canManage('owner', 'org_admin')).toBe(true);
    expect(canManage('admin', 'accountant')).toBe(true);
    expect(canManage('admin', 'admin')).toBe(false);
    expect(canManage('admin', 'org_admin')).toBe(false);
    expect(canManage('manager', 'cashier')).toBe(false);
  });

  it('labels the registered creator as Owner', () => {
    expect(roleLabel('org_admin')).toBe('Owner');
    expect(roleLabel('some_custom_role')).toBe('Some custom role');
  });
});
