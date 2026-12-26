export const Colors = {
  primary: '#4F46E5',
  primaryLight: '#A5B4FC',
  primaryDark: '#3730A3',
  violet: '#7C3AED',
  gradientStart: '#4F46E5',
  gradientEnd: '#7C3AED',

  background: '#F5F3FF',
  surface: '#FFFFFF',
  surfaceElevated: '#FEFEFE',
  border: '#E0E7FF',
  borderLight: '#EEF2FF',

  textPrimary: '#1E1B4B',
  textSecondary: '#4338CA',
  textMuted: '#4F51C8',
  textLight: '#5F62B8',
  textOnPrimary: '#FFFFFF',

  success: '#15803D',
  successLight: '#DCFCE7',
  warning: '#B45309',
  warningLight: '#FEF3C7',
  danger: '#B91C1C',
  dangerLight: '#FEE2E2',
  info: '#0369A1',
  infoLight: '#E0F2FE',

  tabInactive: '#64748B',
  tabActive: '#4F46E5',
  tabBar: '#FFFFFF',

  shadow: 'rgba(79, 70, 229, 0.08)',
  shadowDark: 'rgba(30, 27, 75, 0.12)',
  overlay: 'rgba(30, 27, 75, 0.5)',
} as const;

export type ColorKey = keyof typeof Colors;
