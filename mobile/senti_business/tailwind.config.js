/** @type {import('tailwindcss').Config} */
module.exports = {
  content: [
    './App.{js,jsx,ts,tsx}',
    './src/**/*.{js,jsx,ts,tsx}',
  ],
  theme: {
    extend: {
      colors: {
        primary: '#4F46E5',
        'primary-light': '#A5B4FC',
        violet: '#7C3AED',
        surface: '#FFFFFF',
        background: '#F5F3FF',
        'text-primary': '#1E1B4B',
        'text-muted': '#6366F1',
        success: '#16A34A',
        warning: '#D97706',
        danger: '#DC2626',
      },
    },
  },
  plugins: [],
};
