import { describe, expect, it } from 'vitest';
import { ONBOARDING_ROLES, ROLES, ROLE_CATEGORIES, getRoleByKey, getRolesByCategory } from './roles';

describe('role catalogue integrity', () => {
  it('has unique keys (a duplicate would shadow another role in getRoleByKey)', () => {
    const keys = ROLES.map((r) => r.key);
    const dupes = keys.filter((k, i) => keys.indexOf(k) !== i);
    expect(dupes).toEqual([]);
  });

  it('every role belongs to a declared category', () => {
    const categories = new Set(ROLE_CATEGORIES.map((c) => c.key));
    expect(ROLES.filter((r) => !categories.has(r.category)).map((r) => r.key)).toEqual([]);
  });

  it('every role has a name, description, risk level and explicit booleans', () => {
    for (const r of ROLES) {
      expect(r.name, r.key).toBeTruthy();
      expect(r.description, r.key).toBeTruthy();
      expect(['critical', 'high', 'medium', 'low'], r.key).toContain(r.riskLevel);
      expect(typeof r.canOnboard, r.key).toBe('boolean');
      expect(typeof r.requiresApproval, r.key).toBe('boolean');
    }
  });

  it('every critical-risk role requires second-person approval', () => {
    expect(ROLES.filter((r) => r.riskLevel === 'critical' && !r.requiresApproval).map((r) => r.key)).toEqual([]);
  });

  it('getRoleByKey / getRolesByCategory / ONBOARDING_ROLES agree with the data', () => {
    expect(getRoleByKey('superadmin')?.name).toBe('Super Administrator');
    expect(getRoleByKey('no-such-role')).toBeUndefined();
    expect(getRolesByCategory('leadership').every((r) => r.category === 'leadership')).toBe(true);
    expect(ONBOARDING_ROLES).toEqual(ROLES.filter((r) => r.canOnboard).map((r) => r.key));
    expect(ONBOARDING_ROLES).toContain('superadmin');
  });
});
