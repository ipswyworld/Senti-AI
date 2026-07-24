/** @type {import('tailwindcss').Config} */
export default {
  content: [
    "./index.html",
    "./src/**/*.{js,ts,jsx,tsx}",
  ],
  theme: {
    extend: {
      colors: {
        // Light, committed theme. Base is tinted a fraction toward the
        // brand's own teal hue (not neutral, not warm cream) so the page
        // reads as colored rather than "just white" - the tint is subtle
        // (chroma stays low) but present throughout bg/surface/border,
        // not just on the accent. One deep, considered teal (not the
        // brighter #0D9488 "AI SaaS" default) carries real weight.
        background: "#F2F7F5",
        surface: "#FFFFFF",
        surfaceRaised: "#E6F0ED",
        surfaceBorder: "#D3E2DE",
        ink: "#15211E",
        inkMuted: "#4A5D58",
        inkFaint: "#7C8F8A",
        primary: "#0E6B5C",
        primaryDeep: "#0A4F44",
        primaryTint: "#DBEFEA",
        onPrimary: "#F2F7F5",
        // Legacy aliases kept during the redesign so any not-yet-updated
        // class reference doesn't silently break; remove once the whole
        // file is confirmed migrated.
        textMain: "#15211E",
        textMuted: "#4A5D58",
      },
      fontFamily: {
        // Public Sans: designed for U.S. federal digital services -
        // genuine institutional/official gravitas without reading as a
        // generic startup grotesk. Body and UI text.
        sans: ['"Public Sans"', 'system-ui', '-apple-system', 'sans-serif'],
        // Source Serif 4: display headlines only, for the
        // serif-gravitas / grotesk-clarity contrast axis. Neither
        // family is a training-data reflex pick.
        serif: ['"Source Serif 4"', 'Georgia', 'serif'],
      },
      borderRadius: {
        '2xl': '14px',
        'pill': '9999px',
      },
      transitionTimingFunction: {
        'smooth': 'cubic-bezier(0.16, 1, 0.3, 1)',
        'spring': 'cubic-bezier(0.32, 0.72, 0, 1)',
      },
    },
  },
  plugins: [],
}
