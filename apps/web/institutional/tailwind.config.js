/** @type {import('tailwindcss').Config} */
export default {
  content: [
    "./index.html",
    "./src/**/*.{js,ts,jsx,tsx}",
  ],
  theme: {
    extend: {
      colors: {
        primary: "#1E293B",
        secondary: "#475569",
        gold: "#D97706",
        "gold-light": "#F59E0B",
        "gold-bg": "#FFFBEB",
        background: "#F1F5F9",
        surface: "#FFFFFF",
        sidebar: "#0F172A",
        danger: "#DC2626",
        safe: "#15803D",
        warning: "#B45309",
        textMain: "#0F172A",
        textMuted: "#56657A",
        // muted text on the dark sidebar and sign-in screen
        textMutedOnDark: "#94A3B8",
        border: "#E2E8F0",
        "border-strong": "#CBD5E1",
      },
      fontFamily: {
        sans: ['"Plus Jakarta Sans"', 'system-ui', '-apple-system', 'sans-serif'],
      },
      transitionTimingFunction: {
        'premium': 'cubic-bezier(0.32, 0.72, 0, 1)',
      },
      animation: {
        'fade-in': 'fadeIn 0.4s cubic-bezier(0.32, 0.72, 0, 1) forwards',
        'slide-up': 'slideUp 0.5s cubic-bezier(0.32, 0.72, 0, 1) forwards',
        'scale-in': 'scaleIn 0.3s cubic-bezier(0.32, 0.72, 0, 1) forwards',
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
        scaleIn: {
          '0%': { opacity: '0', transform: 'scale(0.96)' },
          '100%': { opacity: '1', transform: 'scale(1)' },
        },
      },
    },
  },
  plugins: [],
}
