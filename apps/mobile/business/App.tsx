import React, { useEffect } from 'react';
import { StatusBar } from 'react-native';
import { NavigationContainer } from '@react-navigation/native';
import { SafeAreaProvider } from 'react-native-safe-area-context';
import StackNavigator from './src/navigation/StackNavigator';
import { useStore } from './src/store/useStore';
import { API_BASE_URL, getToken } from './src/lib/api';
import { watchAndFlush } from './src/lib/offlineQueue';
import { configureErrorReporter, installGlobalErrorHandler, getReactNativeRejectionTracker } from './src/lib/reportError';

// Crash/error telemetry (audit A-20): the console, and the gateway's own
// /api/v2/client-errors once someone is signed in.
configureErrorReporter({
  app: 'senti-mobile-business',
  endpoint: `${API_BASE_URL}/api/v2/client-errors`,
  fetchImpl: async (url, init) => {
    const token = await getToken();
    if (!token) return undefined;
    return fetch(url, { ...init, headers: { ...init.headers, Authorization: `Bearer ${token}` } });
  },
  getContext: () => ({ authenticated: useStore.getState().isAuthenticated }),
});
installGlobalErrorHandler(undefined, getReactNativeRejectionTracker());

export default function App() {
  const bootstrap = useStore((state) => state.bootstrap);

  useEffect(() => {
    // Real session restore (task #248) - previously isAuthenticated
    // always started false, so a real signed-in user was thrown back
    // to the login screen on every app restart even though a token
    // may already be stored. Also starts the real offline-queue
    // flush-on-reconnect watcher for the app's lifetime.
    bootstrap();
    const unsubscribe = watchAndFlush();
    return unsubscribe;
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  return (
    <SafeAreaProvider>
      <NavigationContainer>
        <StatusBar barStyle="dark-content" />
        <StackNavigator />
      </NavigationContainer>
    </SafeAreaProvider>
  );
}
