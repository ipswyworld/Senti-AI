export const colors = {
  primary: '#0F766E',
  primaryLight: '#14B8A6',
  primaryDark: '#115E59',
  gradientStart: '#0F766E',
  gradientEnd: '#0E7490',
  background: '#F0FDFA',
  surface: '#FFFFFF',
  surfaceElevated: '#F8FFFE',
  text: '#134E4A',
  textSecondary: '#115E59',
  textMuted: '#3F736D',
  textOnPrimary: '#FFFFFF',
  border: '#CCFBF1',
  borderLight: '#E6FAF5',
  muted: '#3F736D',
  success: '#047857',
  warning: '#B45309',
  error: '#DC2626',
  mpesa: '#4CAF50',
  tabBarActive: '#0F766E',
  tabBarInactive: '#5B726F',
  inputBg: '#F0FDFA',
  shadow: 'rgba(13, 148, 136, 0.08)',
  overlay: 'rgba(19, 78, 74, 0.5)',
} as const;

export const gradients = {
  primary: ['#0F766E', '#0E7490'] as const,
  card: ['#0F766E', '#0D7F78', '#0E7490'] as const,
  subtle: ['#F0FDFA', '#CCFBF1'] as const,
  dark: ['#134E4A', '#115E59'] as const,
} as const;

export const spacing = {
  xs: 4,
  sm: 8,
  md: 12,
  lg: 16,
  xl: 20,
  '2xl': 24,
  '3xl': 32,
  '4xl': 40,
  '5xl': 48,
} as const;

export const radii = {
  sm: 8,
  md: 12,
  lg: 16,
  xl: 20,
  '2xl': 24,
  full: 9999,
} as const;

export const typography = {
  displayLg: { fontSize: 30, lineHeight: 36, fontWeight: '700' as const },
  displayMd: { fontSize: 24, lineHeight: 30, fontWeight: '700' as const },
  displaySm: { fontSize: 20, lineHeight: 26, fontWeight: '600' as const },
  headingLg: { fontSize: 18, lineHeight: 24, fontWeight: '600' as const },
  headingMd: { fontSize: 16, lineHeight: 22, fontWeight: '600' as const },
  bodyLg: { fontSize: 16, lineHeight: 24, fontWeight: '400' as const },
  bodyMd: { fontSize: 14, lineHeight: 20, fontWeight: '400' as const },
  bodySm: { fontSize: 12, lineHeight: 16, fontWeight: '400' as const },
  label: { fontSize: 13, lineHeight: 18, fontWeight: '500' as const },
  caption: { fontSize: 11, lineHeight: 14, fontWeight: '400' as const },
} as const;

export type ColorKey = keyof typeof colors;
