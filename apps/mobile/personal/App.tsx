import React, { useEffect } from 'react';
import { StatusBar } from 'react-native';
import { NavigationContainer } from '@react-navigation/native';
import { SafeAreaProvider } from 'react-native-safe-area-context';
import StackNavigator from './src/navigation/StackNavigator';
import OfflineBanner from './src/components/OfflineBanner';
import { useStore } from './src/store/useStore';
import Config from 'react-native-config';
import { API_BASE_URL, getToken } from './src/lib/api';
import { watchSync } from './src/lib/offlineSync';
import {
  configureErrorReporter,
  installGlobalErrorHandler,
  getReactNativeRejectionTracker,
} from './src/lib/reportError';

// Crash/error telemetry (audit A-20). No vendor SDK and no DSN in the
// repo: errors go to the console and to the gateway's own
// /api/v2/client-errors, which needs a session, so nothing is sent before
// sign-in. ERROR_REPORT_URL (react-native-config, from .env at build
// time) sends them elsewhere instead, without the session token.
const errorReportUrl: string | undefined = (Config as any).ERROR_REPORT_URL;

configureErrorReporter({
  app: 'senti-mobile-personal',
  endpoint: errorReportUrl || `${API_BASE_URL}/api/v2/client-errors`,
  fetchImpl: async (url, init) => {
    if (errorReportUrl) return fetch(url, init);
    const token = await getToken();
    if (!token) return undefined;
    return fetch(url, { ...init, headers: { ...init.headers, Authorization: `Bearer ${token}` } });
  },
  getContext: () => ({ authenticated: useStore.getState().isAuthenticated }),
});
installGlobalErrorHandler(undefined, getReactNativeRejectionTracker());

// Real bootsplash wiring: react-native-bootsplash's native side keeps
// the launch screen visible until RNBootSplash.hide() is called from
// JS - here that's gated on the real auth bootstrap() resolving (see
// useStore.ts's isLoading, which only flips false after the real
// GET /api/v2/auth/me check completes), not an arbitrary timeout. This
// is what actually fixes the "flash of Auth screen before redirecting"
// symptom: the splash now stays up for exactly as long as the real
// session check takes.
//
// REMAINING MANUAL STEP (native assets, not code): this repo's
// apps/mobile/personal/android/ and ios/ native project folders do not
// exist yet (confirmed via directory check before writing this file) -
// react-native-bootsplash's actual splash asset/layout
// (android/app/src/main/res/drawable/bootsplash.xml,
// ios/.../LaunchScreen.storyboard, and the native AppDelegate/
// MainActivity hookup) must be generated once a logo asset is
// available and the native projects are scaffolded, via:
//   npx react-native generate-bootsplash <logo-path>
// Until then this JS-side hide() call is inert (there is no native
// splash to hide) but is safely wrapped so it never crashes if the
// native module isn't linked.
let RNBootSplash: { hide: (opts?: { fade?: boolean }) => Promise<void> } | null = null;
try {
  // eslint-disable-next-line @typescript-eslint/no-var-requires
  RNBootSplash = require('react-native-bootsplash').default;
} catch {
  // Native module not linked (expected until android/ios projects and
  // generate-bootsplash assets exist) - degrade to a no-op rather than
  // crashing the app.
  RNBootSplash = null;
}

export default function App() {
  const isLoading = useStore((state) => state.isLoading);

  useEffect(() => watchSync(), []);

  useEffect(() => {
    if (!isLoading && RNBootSplash) {
      RNBootSplash.hide({ fade: true }).catch(() => {
        // Real native call failure (e.g. module present but no splash
        // view active) - non-fatal, the app continues rendering.
      });
    }
  }, [isLoading]);

  return (
    <SafeAreaProvider>
      <NavigationContainer>
        <StatusBar barStyle="dark-content" />
        <OfflineBanner />
        <StackNavigator />
      </NavigationContainer>
    </SafeAreaProvider>
  );
}
