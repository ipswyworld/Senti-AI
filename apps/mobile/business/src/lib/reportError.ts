// apps/mobile/business/src/lib/reportError.ts (same module as apps/mobile/personal; no shared package exists yet)
//
// Thin crash/error telemetry (audit A-20). There was no crash reporting
// of any kind before this. Deliberately vendor-neutral: no SDK, no DSN,
// no secret in the repo. The default transport writes to the console
// and, only if an endpoint is configured at runtime, POSTs a scrubbed
// JSON event to it. A vendor SDK (Sentry, Crashlytics) can later be
// plugged in by passing its own `transport` to configureErrorReporter().
//
// Guarantees: reportError() never throws and never rejects; duplicate
// errors are rate-limited; obvious secrets (bearer tokens, token=
// query values, JWT-shaped strings, long digit runs such as phone or
// card numbers) are redacted from messages and stacks before leaving
// the process.

export interface ErrorEvent {
  app: string;
  release?: string;
  level: 'fatal' | 'error' | 'warning';
  name: string;
  message: string;
  stack?: string;
  context?: Record<string, unknown>;
  timestamp: string;
  fingerprint: string;
}

export type ErrorTransport = (event: ErrorEvent) => void | Promise<void>;

export interface ReporterConfig {
  app?: string;
  release?: string;
  // Replaces the default console(+endpoint) transport entirely.
  transport?: ErrorTransport;
  // Default transport POSTs here when set. Never hard-code a value.
  endpoint?: string | null;
  fetchImpl?: (url: string, init: { method: string; headers: Record<string, string>; body: string }) => Promise<unknown>;
  getContext?: () => Record<string, unknown>;
  now?: () => number;
  // Identical fingerprints inside this window are dropped.
  dedupeWindowMs?: number;
  // Hard cap per minute across all errors (storm protection).
  maxPerMinute?: number;
  log?: (...args: unknown[]) => void;
}

interface State {
  app: string;
  release?: string;
  transport?: ErrorTransport;
  endpoint: string | null;
  fetchImpl?: ReporterConfig['fetchImpl'];
  getContext?: () => Record<string, unknown>;
  now: () => number;
  dedupeWindowMs: number;
  maxPerMinute: number;
  log: (...args: unknown[]) => void;
  seen: Map<string, number>;
  windowStart: number;
  windowCount: number;
}

function freshState(): State {
  return {
    app: 'senti-mobile-business',
    endpoint: null,
    now: Date.now,
    dedupeWindowMs: 30_000,
    maxPerMinute: 20,
    // eslint-disable-next-line no-console
    log: (...a) => console.error(...a),
    seen: new Map(),
    windowStart: 0,
    windowCount: 0,
  };
}

let state: State = freshState();

export function configureErrorReporter(cfg: ReporterConfig): void {
  if (cfg.app !== undefined) state.app = cfg.app;
  if (cfg.release !== undefined) state.release = cfg.release;
  if (cfg.transport !== undefined) state.transport = cfg.transport;
  if (cfg.endpoint !== undefined) state.endpoint = cfg.endpoint;
  if (cfg.fetchImpl !== undefined) state.fetchImpl = cfg.fetchImpl;
  if (cfg.getContext !== undefined) state.getContext = cfg.getContext;
  if (cfg.now !== undefined) state.now = cfg.now;
  if (cfg.dedupeWindowMs !== undefined) state.dedupeWindowMs = cfg.dedupeWindowMs;
  if (cfg.maxPerMinute !== undefined) state.maxPerMinute = cfg.maxPerMinute;
  if (cfg.log !== undefined) state.log = cfg.log;
}

export function resetErrorReporter(): void {
  state = freshState();
}

const JWT = /eyJ[A-Za-z0-9_-]{5,}\.[A-Za-z0-9_-]{5,}\.[A-Za-z0-9_-]{5,}/g;
const BEARER = /Bearer\s+[A-Za-z0-9._~+/=-]+/gi;
const TOKEN_PARAM = /([?&;](?:token|access_token|refresh_token|key|api_key|password)=)[^&\s"']+/gi;
const LONG_DIGITS = /\b\d{9,}\b/g;

export function scrub(text: string): string {
  return text
    .replace(JWT, '[redacted-jwt]')
    .replace(BEARER, 'Bearer [redacted]')
    .replace(TOKEN_PARAM, '$1[redacted]')
    .replace(LONG_DIGITS, '[redacted-number]');
}

function scrubContext(ctx: Record<string, unknown> | undefined): Record<string, unknown> | undefined {
  if (!ctx) return undefined;
  const out: Record<string, unknown> = {};
  for (const [k, v] of Object.entries(ctx)) {
    if (/token|password|secret|authorization|phone|otp|pin/i.test(k)) {
      out[k] = '[redacted]';
    } else if (typeof v === 'string') {
      out[k] = scrub(v);
    } else if (typeof v === 'number' || typeof v === 'boolean' || v === null) {
      out[k] = v;
    } else {
      try { out[k] = scrub(JSON.stringify(v)); } catch { out[k] = '[unserialisable]'; }
    }
  }
  return out;
}

function normalise(err: unknown): { name: string; message: string; stack?: string } {
  if (err instanceof Error) return { name: err.name || 'Error', message: err.message, stack: err.stack };
  if (typeof err === 'string') return { name: 'Error', message: err };
  try { return { name: 'NonError', message: JSON.stringify(err) }; } catch { return { name: 'NonError', message: String(err) }; }
}

function fingerprintOf(name: string, message: string, stack?: string): string {
  const firstFrame = (stack || '').split('\n').find((l) => /^\s*at\s/.test(l)) || '';
  return `${name}|${message.slice(0, 120)}|${firstFrame.trim().slice(0, 120)}`;
}

function defaultTransport(event: ErrorEvent): Promise<void> | void {
  state.log(`[reportError] ${event.level} ${event.name}: ${event.message}`);
  const url = state.endpoint;
  const f = state.fetchImpl || (typeof fetch === 'function' ? (fetch as any) : undefined);
  if (!url || !f) return;
  return Promise.resolve(
    f(url, { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(event) }),
  ).then(() => undefined);
}

// Returns true if an event was handed to the transport, false if it was
// dropped (duplicate or storm cap). Never throws.
export async function reportError(
  err: unknown,
  context?: Record<string, unknown>,
  level: ErrorEvent['level'] = 'error',
): Promise<boolean> {
  try {
    const { name, message, stack } = normalise(err);
    const fingerprint = fingerprintOf(name, message, stack);
    const t = state.now();

    // Fatal errors are never deduped or capped: the process is dying.
    if (level !== 'fatal') {
      const last = state.seen.get(fingerprint);
      if (last !== undefined && t - last < state.dedupeWindowMs) return false;
      if (t - state.windowStart >= 60_000) { state.windowStart = t; state.windowCount = 0; }
      if (state.windowCount >= state.maxPerMinute) return false;
      state.windowCount += 1;
    }
    state.seen.set(fingerprint, t);
    if (state.seen.size > 200) {
      const oldest = state.seen.keys().next().value;
      if (oldest !== undefined) state.seen.delete(oldest);
    }

    let extra: Record<string, unknown> = {};
    try { extra = state.getContext?.() ?? {}; } catch { /* context must not break reporting */ }

    const event: ErrorEvent = {
      app: state.app,
      release: state.release,
      level,
      name,
      message: scrub(message),
      stack: stack ? scrub(stack) : undefined,
      context: scrubContext({ ...extra, ...(context || {}) }),
      timestamp: new Date(t).toISOString(),
      fingerprint,
    };

    await (state.transport || defaultTransport)(event);
    return true;
  } catch {
    // A failing transport (offline, endpoint down) must never crash the app.
    return false;
  }
}

// ---- global hooks -------------------------------------------------

export interface ErrorUtilsLike {
  getGlobalHandler: () => (error: any, isFatal?: boolean) => void;
  setGlobalHandler: (h: (error: any, isFatal?: boolean) => void) => void;
}

export interface RejectionTrackerLike {
  enable: (opts: { allRejections: boolean; onUnhandled: (id: number, error: unknown) => void }) => void;
  disable?: () => void;
}

// Hooks React Native's global JS error handler (ErrorUtils). Reports
// first, then delegates to the previous handler so RN's red box/native
// crash behaviour is unchanged. Returns an uninstall function.
export function installGlobalErrorHandler(
  errorUtils: ErrorUtilsLike | undefined = (globalThis as any).ErrorUtils,
  rejectionTracker?: RejectionTrackerLike | null,
): () => void {
  let uninstallRejections: (() => void) | undefined;
  let restore: (() => void) | undefined;

  if (errorUtils) {
    const previous = errorUtils.getGlobalHandler();
    const handler = (error: any, isFatal?: boolean) => {
      // Fire and forget; the transport is async but the JS thread may be
      // about to die, so we don't await before delegating.
      void reportError(error, { source: 'globalHandler' }, isFatal ? 'fatal' : 'error');
      try { previous?.(error, isFatal); } catch { /* keep delegating best-effort */ }
    };
    errorUtils.setGlobalHandler(handler);
    restore = () => errorUtils.setGlobalHandler(previous);
  }

  if (rejectionTracker) {
    rejectionTracker.enable({
      allRejections: true,
      onUnhandled: (id, error) => { void reportError(error, { source: 'unhandledRejection', id }); },
    });
    uninstallRejections = () => rejectionTracker.disable?.();
  }

  return () => {
    restore?.();
    uninstallRejections?.();
  };
}

// Resolves RN's internal promise rejection tracker when present (it is a
// private RN module, so failure to load is expected outside RN).
export function getReactNativeRejectionTracker(): RejectionTrackerLike | null {
  try {
    // eslint-disable-next-line @typescript-eslint/no-var-requires
    return require('promise/setimmediate/rejection-tracking');
  } catch {
    return null;
  }
}
