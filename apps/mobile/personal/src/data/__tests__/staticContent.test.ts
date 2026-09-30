import { formatKES, formatRelativeDate, getTimeGreeting } from '../staticContent';

describe('formatKES', () => {
  it('groups thousands with commas and rounds to whole shillings', () => {
    expect(formatKES(0)).toBe('KES 0');
    expect(formatKES(999)).toBe('KES 999');
    expect(formatKES(1000)).toBe('KES 1,000');
    expect(formatKES(1234567)).toBe('KES 1,234,567');
    expect(formatKES(1234.56)).toBe('KES 1,235');
    expect(formatKES(0.4)).toBe('KES 0');
  });

  it('keeps the sign of negative amounts (regression: Math.abs hid overspend)', () => {
    expect(formatKES(-500)).toBe('-KES 500');
    expect(formatKES(-1234567)).toBe('-KES 1,234,567');
  });

  it('does not render negative zero', () => {
    expect(formatKES(-0.2)).toBe('KES 0');
    expect(formatKES(-0)).toBe('KES 0');
  });

  it('treats non-finite input as zero instead of "KES NaN"', () => {
    expect(formatKES(NaN)).toBe('KES 0');
    expect(formatKES(Infinity)).toBe('KES 0');
  });
});

describe('formatRelativeDate', () => {
  const NOW = new Date('2026-06-15T12:00:00Z');
  beforeEach(() => {
    jest.useFakeTimers();
    jest.setSystemTime(NOW);
  });
  afterEach(() => jest.useRealTimers());

  const ago = (ms: number) => new Date(NOW.getTime() - ms).toISOString();

  it('buckets into just now / minutes / hours / days', () => {
    expect(formatRelativeDate(ago(10_000))).toBe('Just now');
    expect(formatRelativeDate(ago(5 * 60_000))).toBe('5m ago');
    expect(formatRelativeDate(ago(3 * 3_600_000))).toBe('3h ago');
    expect(formatRelativeDate(ago(2 * 86_400_000))).toBe('2d ago');
  });

  it('falls back to a short calendar date after a week', () => {
    const out = formatRelativeDate(ago(10 * 86_400_000));
    expect(out).not.toMatch(/ago$/);
    expect(out).toMatch(/Jun|5/);
  });

  it('treats a future timestamp (clock skew) as just now', () => {
    expect(formatRelativeDate(new Date(NOW.getTime() + 60_000).toISOString())).toBe('Just now');
  });
});

describe('getTimeGreeting', () => {
  afterEach(() => jest.useRealTimers());
  const at = (h: number) => {
    jest.useFakeTimers();
    jest.setSystemTime(new Date(2026, 5, 15, h, 0, 0));
    return getTimeGreeting();
  };
  it('switches at noon and 17:00 local time', () => {
    expect(at(6)).toBe('Good morning');
    expect(at(12)).toBe('Good afternoon');
    expect(at(16)).toBe('Good afternoon');
    expect(at(17)).toBe('Good evening');
  });
});
