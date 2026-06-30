import React from 'react';
import { View, StyleSheet, ViewStyle } from 'react-native';
import LinearGradient from 'react-native-linear-gradient';
import { colors, gradients, radii, spacing } from '../theme/colors';

interface GradientCardProps {
  children: React.ReactNode;
  variant?: 'primary' | 'subtle' | 'dark';
  style?: ViewStyle;
  padding?: number;
}

export default function GradientCard({
  children,
  variant = 'primary',
  style,
  padding = spacing['2xl'],
}: GradientCardProps) {
  const gradientColors = gradients[variant] as unknown as [string, string, ...string[]];

  return (
    <View style={[styles.outerShell, style]}>
      <LinearGradient
        colors={gradientColors}
        start={{ x: 0, y: 0 }}
        end={{ x: 1, y: 1 }}
        style={[styles.gradient, { padding }]}
      >
        {children}
      </LinearGradient>
    </View>
  );
}

const styles = StyleSheet.create({
  outerShell: {
    borderRadius: radii.lg,
    overflow: 'hidden',
    shadowColor: colors.primary,
    shadowOffset: { width: 0, height: 8 },
    shadowOpacity: 0.18,
    shadowRadius: 24,
    elevation: 8,
  },
  gradient: {
    borderRadius: radii.lg,
  },
});
