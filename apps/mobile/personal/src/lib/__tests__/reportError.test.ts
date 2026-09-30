import {
  configureErrorReporter,
  ErrorEvent,
  installGlobalErrorHandler,
  reportError,
  resetErrorReporter,
  scrub,
} from '../reportError';

let events: ErrorEvent[];
let t: number;

beforeEach(() => {
  resetErrorReporter();
  events = [];
  t = 1_700_000_000_000;
  configureErrorReporter({
    app: 'test-app',
    release: '1.2.3',
    transport: (e) => { events.push(e); },
    now: () => t,
  });
});

describe('reportError', () => {
  it('delivers a structured event', async () => {
    const err = new TypeError('boom');
    expect(await reportError(err, { screen: 'Home' })).toBe(true);
    expect(events).toHaveLength(1);
    expect(events[0]).toMatchObject({
      app: 'test-app',
      release: '1.2.3',
      level: 'error',
      name: 'TypeError',
      message: 'boom',
      context: { screen: 'Home' },
      timestamp: new Date(t).toISOString(),
    });
    expect(events[0].stack).toContain('boom');
  });

  it('accepts strings and arbitrary objects', async () => {
    await reportError('plain string');
    await reportError({ code: 7 });
    expect(events[0]).toMatchObject({ name: 'Error', message: 'plain string' });
    expect(events[1]).toMatchObject({ name: 'NonError', message: '{"code":7}' });
  });

  it('redacts bearer tokens, JWTs, token query params and long digit runs', async () => {
    const jwt = 'eyJhbGciOi.eyJzdWIiOiIx.c2lnbmF0dXJl';
    await reportError(new Error(`fail Bearer abc.def-123 at ws://h/ws?token=SECRET123&x=1 jwt ${jwt} phone 0712345678`));
    const m = events[0].message;
    expect(m).not.toContain('abc.def-123');
    expect(m).not.toContain('SECRET123');
    expect(m).not.toContain(jwt);
    expect(m).not.toContain('0712345678');
    expect(m).toContain('x=1');
    expect(scrub('nothing to hide 42')).toBe('nothing to hide 42');
  });

  it('redacts sensitive context keys and scrubs string values', async () => {
    await reportError(new Error('x'), {
      token: 'tok', phone: '0700000000', Authorization: 'Bearer z', note: 'call 0712345678', attempts: 3,
    });
    expect(events[0].context).toEqual({
      token: '[redacted]', phone: '[redacted]', Authorization: '[redacted]',
      note: 'call [redacted-number]', attempts: 3,
    });
  });

  it('merges getContext() and survives it throwing', async () => {
    configureErrorReporter({ getContext: () => ({ authenticated: true }) });
    await reportError(new Error('a'), { screen: 'X' });
    expect(events[0].context).toEqual({ authenticated: true, screen: 'X' });
    configureErrorReporter({ getContext: () => { throw new Error('ctx'); } });
    t += 1;
    await expect(reportError(new Error('b'))).resolves.toBe(true);
  });

  it('drops identical errors inside the dedupe window, then allows them again', async () => {
    const mk = () => new Error('same');
    // same call site => same first stack frame
    const e = mk();
    expect(await reportError(e)).toBe(true);
    expect(await reportError(e)).toBe(false);
    t += 31_000;
    expect(await reportError(e)).toBe(true);
    expect(events).toHaveLength(2);
  });

  it('caps an error storm per minute but never drops fatals', async () => {
    configureErrorReporter({ maxPerMinute: 3 });
    for (let i = 0; i < 10; i++) await reportError(new Error(`distinct ${i}`));
    expect(events).toHaveLength(3);
    await reportError(new Error('fatal one'), undefined, 'fatal');
    expect(events).toHaveLength(4);
    expect(events[3].level).toBe('fatal');
    t += 61_000;
    expect(await reportError(new Error('after window'))).toBe(true);
  });

  it('never throws or rejects when the transport fails', async () => {
    configureErrorReporter({ transport: () => { throw new Error('transport down'); } });
    await expect(reportError(new Error('x'))).resolves.toBe(false);
    configureErrorReporter({ transport: async () => { throw new Error('async down'); } });
    await expect(reportError(new Error('y'))).resolves.toBe(false);
  });
});

describe('default transport', () => {
  it('logs to the console and POSTs to the endpoint only when configured', async () => {
    resetErrorReporter();
    const log = jest.fn();
    const fetchImpl = jest.fn().mockResolvedValue({});
    configureErrorReporter({ app: 'a', log, fetchImpl, now: () => t });

    await reportError(new Error('no endpoint'));
    expect(log).toHaveBeenCalledTimes(1);
    expect(fetchImpl).not.toHaveBeenCalled();

    configureErrorReporter({ endpoint: 'https://errors.example.invalid/ingest' });
    await reportError(new Error('with endpoint'));
    expect(fetchImpl).toHaveBeenCalledTimes(1);
    const [url, init] = fetchImpl.mock.calls[0];
    expect(url).toBe('https://errors.example.invalid/ingest');
    expect(init.method).toBe('POST');
    expect(JSON.parse(init.body)).toMatchObject({ app: 'a', message: 'with endpoint' });
    // no auth header / secret is ever attached
    expect(init.headers).toEqual({ 'Content-Type': 'application/json' });
  });

  it('a failing endpoint does not surface to the caller', async () => {
    resetErrorReporter();
    configureErrorReporter({
      log: jest.fn(), endpoint: 'https://x.invalid', now: () => t,
      fetchImpl: jest.fn().mockRejectedValue(new Error('offline')),
    });
    await expect(reportError(new Error('z'))).resolves.toBe(false);
  });
});

describe('installGlobalErrorHandler', () => {
  function fakeErrorUtils() {
    let handler: any = jest.fn();
    const original = handler;
    return {
      original,
      getGlobalHandler: () => handler,
      setGlobalHandler: (h: any) => { handler = h; },
      fire: (e: any, fatal?: boolean) => handler(e, fatal),
      current: () => handler,
    };
  }
  const flush = () => new Promise((r) => setImmediate(r));

  it('reports, then delegates to the previous handler; fatal flag maps to level', async () => {
    const eu = fakeErrorUtils();
    installGlobalErrorHandler(eu as any);
    eu.fire(new Error('render crash'), true);
    await flush();
    expect(events[0]).toMatchObject({ level: 'fatal', message: 'render crash', context: { source: 'globalHandler' } });
    expect(eu.original).toHaveBeenCalledWith(expect.any(Error), true);

    eu.fire(new Error('non fatal'), false);
    await flush();
    expect(events[1].level).toBe('error');
  });

  it('uninstall restores the previous handler', () => {
    const eu = fakeErrorUtils();
    const uninstall = installGlobalErrorHandler(eu as any);
    expect(eu.current()).not.toBe(eu.original);
    uninstall();
    expect(eu.current()).toBe(eu.original);
  });

  it('still delegates if the previous handler throws', async () => {
    const eu = fakeErrorUtils();
    eu.original.mockImplementation(() => { throw new Error('prev'); });
    installGlobalErrorHandler(eu as any);
    expect(() => eu.fire(new Error('x'), false)).not.toThrow();
    await flush();
    expect(events).toHaveLength(1);
  });

  it('reports unhandled promise rejections via the tracker and disables it on uninstall', async () => {
    const eu = fakeErrorUtils();
    let onUnhandled: any;
    const tracker = { enable: jest.fn((o: any) => { onUnhandled = o.onUnhandled; }), disable: jest.fn() };
    const uninstall = installGlobalErrorHandler(eu as any, tracker);
    onUnhandled(3, new Error('rejected'));
    await flush();
    expect(events[0]).toMatchObject({ message: 'rejected', context: { source: 'unhandledRejection', id: 3 } });
    uninstall();
    expect(tracker.disable).toHaveBeenCalled();
  });

  it('is a safe no-op when ErrorUtils is absent', () => {
    expect(() => installGlobalErrorHandler(undefined, null)()).not.toThrow();
  });
});
