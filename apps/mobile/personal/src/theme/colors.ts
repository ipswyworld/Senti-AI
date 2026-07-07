export const colors = {
  primary: '#0D9488',
  primaryLight: '#14B8A6',
  primaryDark: '#0F766E',
  gradientStart: '#0D9488',
  gradientEnd: '#0891B2',
  background: '#F0FDFA',
  surface: '#FFFFFF',
  surfaceElevated: '#F8FFFE',
  text: '#134E4A',
  textSecondary: '#115E59',
  textMuted: '#5EEAD4',
  textOnPrimary: '#FFFFFF',
  border: '#CCFBF1',
  borderLight: '#E6FAF5',
  muted: '#5EEAD4',
  success: '#059669',
  warning: '#D97706',
  error: '#DC2626',
  mpesa: '#4CAF50',
  tabBarActive: '#0D9488',
  tabBarInactive: '#99F6E4',
  inputBg: '#F0FDFA',
  shadow: 'rgba(13, 148, 136, 0.08)',
  overlay: 'rgba(19, 78, 74, 0.5)',
} as const;

export const gradients = {
  primary: ['#0D9488', '#0891B2'] as const,
  card: ['#0D9488', '#0AA8A0', '#0891B2'] as const,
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
