/** @type {import('tailwindcss').Config} */
export default {
  content: [
    "./index.html",
    "./src/**/*.{js,ts,jsx,tsx}",
  ],
  theme: {
    extend: {
      colors: {
        primary: "#1E3A5F",
        accent: "#3B82F6",
        secondary: "#6366F1",
        background: "#EEF2FF",
        surface: "#FFFFFF",
        success: "#059669",
        warning: "#D97706",
        danger: "#DC2626",
        textMain: "#1E293B",
        textMuted: "#64748B",
        sidebar: "#1E293B",
        sidebarActive: "#3B82F6",
        border: "#E2E8F0",
      },
      fontFamily: {
        sans: ['"Plus Jakarta Sans"', 'system-ui', '-apple-system', 'sans-serif'],
      },
      borderRadius: {
        'card': '12px',
        'button': '9999px',
      },
      boxShadow: {
        'card': '0 1px 3px 0 rgba(30, 58, 95, 0.06), 0 1px 2px -1px rgba(30, 58, 95, 0.06)',
        'card-hover': '0 4px 12px -2px rgba(30, 58, 95, 0.1), 0 2px 4px -2px rgba(30, 58, 95, 0.06)',
        'elevated': '0 8px 24px -4px rgba(30, 58, 95, 0.12), 0 4px 8px -4px rgba(30, 58, 95, 0.06)',
      },
      transitionTimingFunction: {
        'premium': 'cubic-bezier(0.32, 0.72, 0, 1)',
      },
      animation: {
        'fade-in': 'fadeIn 0.4s cubic-bezier(0.32, 0.72, 0, 1) forwards',
        'slide-up': 'slideUp 0.5s cubic-bezier(0.32, 0.72, 0, 1) forwards',
        'slide-right': 'slideRight 0.3s cubic-bezier(0.32, 0.72, 0, 1) forwards',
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
        slideRight: {
          '0%': { opacity: '0', transform: 'translateX(-8px)' },
          '100%': { opacity: '1', transform: 'translateX(0)' },
        },
      },
    },
  },
  plugins: [],
}
