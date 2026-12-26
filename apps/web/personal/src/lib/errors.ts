// A caught value is `unknown`. These read it without assuming it is an Error: aborts are DOMExceptions, which not
// every runtime makes an instance of Error.
const field = (err: unknown, name: string): unknown =>
  (typeof err === 'object' && err !== null ? (err as Record<string, unknown>)[name] : undefined);

export function errorMessage(err: unknown, fallback: string): string {
  const message = field(err, 'message');
  return typeof message === 'string' && message ? message : fallback;
}

export const errorName = (err: unknown) => field(err, 'name');
export const errorStatus = (err: unknown) => field(err, 'status');
export const isAbort = (err: unknown) => errorName(err) === 'AbortError';
