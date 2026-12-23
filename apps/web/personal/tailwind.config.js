/** @type {import('tailwindcss').Config} */
export default {
  content: [
    "./index.html",
    "./src/**/*.{js,ts,jsx,tsx}",
  ],
  theme: {
    extend: {
      // Real fix for dark mode (Settings > Appearance): these were
      // previously hardcoded hex, which Tailwind's JIT bakes into fixed
      // static CSS at build time - a .dark class toggle at runtime could
      // never have affected bg-background/text-text/bg-sidebar/etc.
      // utilities. Pointing them at the same --color-* custom properties
      // index.css's :root / :root.dark define makes every Tailwind
      // utility class used across the app dark-mode-aware automatically,
      // no per-component overrides needed. The 50-900 primary steps stay
      // literal (they're used for specific fixed accents like badges,
      // not swapped between themes).
      colors: {
        primary: {
          DEFAULT: "var(--color-primary)",
          dark: "var(--color-primary-dark)",
          light: "var(--color-primary-light)",
          50: "#F0FDFA",
          100: "#CCFBF1",
          200: "#99F6E4",
          300: "#5EEAD4",
          400: "#2DD4BF",
          500: "#14B8A6",
          600: "#0D9488",
          700: "#0F766E",
          800: "#115E59",
          900: "#134E4A",
        },
        surface: "var(--color-surface)",
        background: "var(--color-background)",
        sidebar: {
          DEFAULT: "var(--color-sidebar)",
          hover: "var(--color-sidebar-hover)",
          active: "var(--color-sidebar-active)",
          border: "var(--color-sidebar-border)",
        },
        text: "var(--color-text)",
        textMuted: "var(--color-text-muted)",
        textFaint: "var(--color-text-faint)",
        onPrimary: "var(--color-on-primary)",
        borderMuted: "var(--color-border)",
      },
      fontFamily: {
        sans: ['"Plus Jakarta Sans"', 'system-ui', '-apple-system', 'sans-serif'],
      },
      borderRadius: {
        '2xl': '16px',
      },
      transitionTimingFunction: {
        'premium': 'cubic-bezier(0.32, 0.72, 0, 1)',
      },
      boxShadow: {
        'card': '0 1px 3px 0 rgba(15, 23, 22, 0.05), 0 1px 2px -1px rgba(15, 23, 22, 0.04)',
        'card-hover': '0 4px 12px 0 rgba(15, 23, 22, 0.07), 0 2px 4px -2px rgba(15, 23, 22, 0.04)',
        'elevated': '0 8px 24px -4px rgba(15, 23, 22, 0.1), 0 4px 8px -4px rgba(15, 23, 22, 0.05)',
      },
      // Semantic z-index scale (never arbitrary 999/9999 values).
      zIndex: {
        'sticky': '20',
        'dropdown': '30',
        'modal-backdrop': '40',
        'modal': '50',
        'toast': '60',
        'tooltip': '70',
      },
      animation: {
        'fade-in': 'fadeIn 0.5s cubic-bezier(0.32, 0.72, 0, 1) forwards',
        'slide-up': 'slideUp 0.5s cubic-bezier(0.32, 0.72, 0, 1) forwards',
        'pulse-soft': 'pulseSoft 2s ease-in-out infinite',
      },
      keyframes: {
        fadeIn: {
          '0%': { opacity: '0' },
          '100%': { opacity: '1' },
        },
        slideUp: {
          '0%': { opacity: '0', transform: 'translateY(12px)' },
          '100%': { opacity: '1', transform: 'translateY(0)' },
        },
        pulseSoft: {
          '0%, 100%': { opacity: '1' },
          '50%': { opacity: '0.6' },
        },
      },
    },
  },
  plugins: [],
}
