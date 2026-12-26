import '@testing-library/jest-dom/vitest';

interface TurnstileApi {
  render(el: HTMLElement, options: Record<string, unknown>): string;
  remove(id: string): void;
}

declare global {
  interface ImportMetaEnv {
    readonly VITE_API_URL?: string;
    readonly VITE_TURNSTILE_SITE_KEY?: string;
  }
  interface Window {
    TradingView?: { widget: new (options: Record<string, unknown>) => unknown };
    turnstile?: TurnstileApi;
  }
}

// vitest-axe 0.1 types its matcher for an old Vitest namespace, so declare it here.
declare module 'vitest' {
  // eslint-disable-next-line @typescript-eslint/no-unused-vars
  interface Assertion<T = any> {
    toHaveNoViolations(): void;
  }
}
