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
        'text-muted': '#4F51C8',
        success: '#15803D',
        warning: '#B45309',
        danger: '#B91C1C',
      },
    },
  },
  plugins: [],
};
