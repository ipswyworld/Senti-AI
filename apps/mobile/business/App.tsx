import React, { useEffect } from 'react';
import { StatusBar } from 'react-native';
import { NavigationContainer } from '@react-navigation/native';
import { SafeAreaProvider } from 'react-native-safe-area-context';
import StackNavigator from './src/navigation/StackNavigator';
import { useStore } from './src/store/useStore';
import { watchAndFlush } from './src/lib/offlineQueue';
import { configureErrorReporter, installGlobalErrorHandler, getReactNativeRejectionTracker } from './src/lib/reportError';

// Crash/error telemetry (audit A-20): console by default. Set `endpoint`
// (no DSN or secret belongs in the repo) to also POST scrubbed events.
configureErrorReporter({
  app: 'senti-mobile-business',
  endpoint: null,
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
