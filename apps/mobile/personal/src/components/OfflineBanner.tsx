// apps/mobile/personal/src/components/OfflineBanner.tsx
//
// Real, non-intrusive offline indicator using @react-native-community/
// netinfo's real device connectivity events (not a fake/timed banner).
// Mounted once near the root (App.tsx) so no per-screen wiring is
// needed - it renders nothing (null) whenever the device is connected,
// and a real state change from NetInfo.addEventListener is what shows
// it, not a guess.
import React, { useEffect, useState } from 'react';
import { View, Text, StyleSheet } from 'react-native';
import NetInfo from '@react-native-community/netinfo';
import { colors, spacing, typography } from '../theme/colors';

export default function OfflineBanner() {
  // Starts null ("unknown yet") rather than assuming online, so we
  // don't flash a wrong state before NetInfo's first real callback.
  const [isConnected, setIsConnected] = useState<boolean | null>(null);

  useEffect(() => {
    const unsubscribe = NetInfo.addEventListener((state) => {
      setIsConnected(state.isConnected);
    });
    // Also fetch the current state immediately rather than waiting for
    // the next real connectivity change event.
    NetInfo.fetch().then((state) => setIsConnected(state.isConnected));
    return () => unsubscribe();
  }, []);

  if (isConnected !== false) return null;

  return (
    <View style={styles.banner} accessibilityLabel="Offline banner" accessibilityRole="alert">
      <Text style={styles.text}>You're offline — some features may not update</Text>
    </View>
  );
}

const styles = StyleSheet.create({
  banner: {
    backgroundColor: colors.warning,
    paddingVertical: spacing.xs + 2,
    paddingHorizontal: spacing.lg,
    alignItems: 'center',
  },
  text: {
    ...typography.caption,
    color: colors.textOnPrimary,
    fontWeight: '600',
  },
});
