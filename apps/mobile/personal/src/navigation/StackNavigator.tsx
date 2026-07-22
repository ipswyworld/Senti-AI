import React, { useEffect } from 'react';
import { View, ActivityIndicator } from 'react-native';
import { createNativeStackNavigator } from '@react-navigation/native-stack';
import OnboardingScreen from '../screens/OnboardingScreen';
import AuthScreen from '../screens/AuthScreen';
import TabNavigator from './TabNavigator';
import { useStore } from '../store/useStore';
import { colors } from '../theme/colors';

export type RootStackParamList = {
  Onboarding: undefined;
  Auth: undefined;
  Main: undefined;
};

const Stack = createNativeStackNavigator<RootStackParamList>();

export default function StackNavigator() {
  const isAuthenticated = useStore((state) => state.isAuthenticated);
  const hasCompletedOnboarding = useStore((state) => state.hasCompletedOnboarding);
  const isLoading = useStore((state) => state.isLoading);
  const bootstrap = useStore((state) => state.bootstrap);

  // Real session check on cold start - resolves the stored token (if
  // any) against GET /api/v2/auth/me before deciding which stack to
  // mount, so a returning user with a still-valid session lands
  // straight on Main instead of flashing the Auth screen.
  useEffect(() => { bootstrap(); }, [bootstrap]);

  if (isLoading) {
    return (
      <View className="flex-1 justify-center items-center bg-[#F0FDFA]">
        <ActivityIndicator size="large" color={colors.primary} />
      </View>
    );
  }

  return (
    <Stack.Navigator screenOptions={{ headerShown: false }}>
      {!hasCompletedOnboarding ? (
        <>
          <Stack.Screen name="Onboarding" component={OnboardingScreen} />
          <Stack.Screen name="Auth" component={AuthScreen} />
        </>
      ) : !isAuthenticated ? (
        <Stack.Screen name="Auth" component={AuthScreen} />
      ) : (
        <Stack.Screen name="Main" component={TabNavigator} />
      )}
    </Stack.Navigator>
  );
}
