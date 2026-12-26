import { create } from 'zustand';

// Real theme state - Light / Dark / System, persisted in localStorage,
// applied by toggling the .dark class on <html> (index.css's
// :root.dark block defines every dark-mode CSS variable; tailwind.config.js
// points its color utilities at those same variables, so this one class
// toggle is enough to re-theme the whole app, not just a few components).
const STORAGE_KEY = 'senti_theme';
const VALID = ['light', 'dark', 'system'] as const;
export type Theme = (typeof VALID)[number];

const isTheme = (value: unknown): value is Theme => (VALID as readonly unknown[]).includes(value);

const systemPrefersDark = () =>
  typeof window !== 'undefined' && window.matchMedia?.('(prefers-color-scheme: dark)').matches;

const resolve = (theme: Theme) => (theme === 'system' ? (systemPrefersDark() ? 'dark' : 'light') : theme);

const applyToDom = (theme: Theme) => {
  const resolved = resolve(theme);
  document.documentElement.classList.toggle('dark', resolved === 'dark');
  document.documentElement.style.colorScheme = resolved;
};

const getInitial = (): Theme => {
  const stored = localStorage.getItem(STORAGE_KEY);
  return isTheme(stored) ? stored : 'system';
};

// Apply immediately on module load, before React's first paint, so
// there's no flash of the wrong theme.
const initialTheme = getInitial();
if (typeof document !== 'undefined') applyToDom(initialTheme);

const useThemeStore = create<{ theme: Theme; setTheme: (theme: Theme) => void }>()((set) => ({
  theme: initialTheme,

  setTheme: (theme) => {
    if (!isTheme(theme)) return;
    localStorage.setItem(STORAGE_KEY, theme);
    applyToDom(theme);
    set({ theme });
  },
}));

// Keep "System" live if the OS-level preference changes while the app
// is open (e.g. sunset auto dark mode).
if (typeof window !== 'undefined' && window.matchMedia) {
  window.matchMedia('(prefers-color-scheme: dark)').addEventListener('change', () => {
    if (useThemeStore.getState().theme === 'system') applyToDom('system');
  });
}

export default useThemeStore;
