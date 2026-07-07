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
  textMuted: '#6366F1',
  textLight: '#A5B4FC',
  textOnPrimary: '#FFFFFF',

  success: '#16A34A',
  successLight: '#DCFCE7',
  warning: '#D97706',
  warningLight: '#FEF3C7',
  danger: '#DC2626',
  dangerLight: '#FEE2E2',
  info: '#0EA5E9',
  infoLight: '#E0F2FE',

  tabInactive: '#94A3B8',
  tabActive: '#4F46E5',
  tabBar: '#FFFFFF',

  shadow: 'rgba(79, 70, 229, 0.08)',
  shadowDark: 'rgba(30, 27, 75, 0.12)',
  overlay: 'rgba(30, 27, 75, 0.5)',
} as const;

export type ColorKey = keyof typeof Colors;
