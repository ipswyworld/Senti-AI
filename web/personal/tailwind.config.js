/** @type {import('tailwindcss').Config} */
export default {
  content: [
    "./index.html",
    "./src/**/*.{js,ts,jsx,tsx}",
  ],
  theme: {
    extend: {
      colors: {
        primary: {
          DEFAULT: "#0D9488",
          dark: "#064E3B",
          light: "#5EEAD4",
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
        surface: "#FFFFFF",
        background: "#F0FDFA",
        sidebar: {
          DEFAULT: "#0F766E",
          hover: "#115E59",
          active: "#0D9488",
        },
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
        'card': '0 1px 3px 0 rgba(13, 148, 136, 0.06), 0 1px 2px -1px rgba(13, 148, 136, 0.06)',
        'card-hover': '0 4px 12px 0 rgba(13, 148, 136, 0.1), 0 2px 4px -2px rgba(13, 148, 136, 0.06)',
        'elevated': '0 8px 24px -4px rgba(13, 148, 136, 0.12), 0 4px 8px -4px rgba(13, 148, 136, 0.06)',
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
