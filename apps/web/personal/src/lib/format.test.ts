import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { formatDateFull, formatRelativeTime, getGreeting, groupByRecency } from './format';

describe('getGreeting', () => {
  it.each([
    [0, 'Good morning'],
    [11, 'Good morning'],
    [12, 'Good afternoon'],
    [16, 'Good afternoon'],
    [17, 'Good evening'],
    [23, 'Good evening'],
  ])('hour %i -> %s', (hour, expected) => {
    expect(getGreeting(new Date(2026, 0, 5, hour, 30))).toBe(expected);
  });
});

describe('date helpers (clock frozen at 2026-03-15 12:00 local)', () => {
  beforeEach(() => {
    vi.useFakeTimers();
    vi.setSystemTime(new Date(2026, 2, 15, 12, 0, 0));
  });
  afterEach(() => vi.useRealTimers());

  const H = 3_600_000;
  const D = 24 * H;
  const ago = (ms: number) => new Date(Date.now() - ms).toISOString();

  it('formatRelativeTime buckets', () => {
    expect(formatRelativeTime('')).toBe('');
    expect(formatRelativeTime(null)).toBe('');
    expect(formatRelativeTime(ago(5 * 60_000))).toBe('Just now');
    expect(formatRelativeTime(ago(3 * H))).toBe('3h ago');
    expect(formatRelativeTime(ago(30 * H))).toBe('Yesterday');
    expect(formatRelativeTime(ago(3 * D))).toBe('3d ago');
    expect(formatRelativeTime(ago(20 * D))).toMatch(/Feb/);
  });

  it('formatRelativeTime treats a future timestamp (clock skew) as "Just now"', () => {
    expect(formatRelativeTime(ago(-2 * H))).toBe('Just now');
  });

  it('formatDateFull renders a long date and tolerates empty input', () => {
    expect(formatDateFull('')).toBe('');
    expect(formatDateFull('2026-03-15T09:00:00')).toMatch(/2026/);
  });

  it('groupByRecency drops empty buckets and keeps the recency order', () => {
    const items = [
      { id: 'today', at: new Date(2026, 2, 15, 8).toISOString() },
      { id: 'yesterday', at: new Date(2026, 2, 14, 23).toISOString() },
      { id: 'week', at: new Date(2026, 2, 10, 9).toISOString() },
      { id: 'month', at: new Date(2026, 1, 25, 9).toISOString() },
      { id: 'old', at: new Date(2025, 0, 1).toISOString() },
      { id: 'missing', at: null },
    ];
    const groups = groupByRecency(items, (i) => i.at);
    expect(groups.map((g) => g.label)).toEqual(['Today', 'Yesterday', 'Previous 7 days', 'Previous 30 days', 'Older']);
    expect(groups.map((g) => g.items.map((i) => i.id))).toEqual([['today'], ['yesterday'], ['week'], ['month'], ['old', 'missing']]);
  });

  it('groupByRecency returns [] for an empty list', () => {
    expect(groupByRecency([], (i) => i)).toEqual([]);
  });
});
