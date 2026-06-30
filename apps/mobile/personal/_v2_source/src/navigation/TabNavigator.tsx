import React from 'react';
import { StyleSheet, Text, View, Platform } from 'react-native';
import { createBottomTabNavigator } from '@react-navigation/bottom-tabs';
import { useSafeAreaInsets } from 'react-native-safe-area-context';
import HomeScreen from '../screens/HomeScreen';
import ChatScreen from '../screens/ChatScreen';
import BudgetScreen from '../screens/BudgetScreen';
import ProfileScreen from '../screens/ProfileScreen';
import { colors, spacing, typography, radii } from '../theme/colors';

export type RootTabParamList = {
  Home: undefined;
  Chat: undefined;
  Budget: undefined;
  Profile: undefined;
};

const Tab = createBottomTabNavigator<RootTabParamList>();

const tabIcons: Record<keyof RootTabParamList, string> = {
  Home: '🏠',
  Chat: '💬',
  Budget: '📊',
  Profile: '👤',
};

export default function TabNavigator() {
  const insets = useSafeAreaInsets();

  return (
    <Tab.Navigator
      screenOptions={({ route }) => ({
        headerShown: false,
        tabBarIcon: ({ focused }) => {
          const emoji = tabIcons[route.name];
          return (
            <View style={[
              styles.iconWrapper,
              focused && styles.iconWrapperActive
            ]}>
              <Text style={[
                styles.iconEmoji,
                !focused && styles.iconEmojiInactive
              ]}>
                {emoji}
              </Text>
            </View>
          );
        },
        tabBarLabel: ({ focused }) => (
          <Text style={[
            styles.tabLabel,
            focused ? styles.tabLabelActive : styles.tabLabelInactive
          ]}>
            {route.name}
          </Text>
        ),
        tabBarStyle: [
          styles.tabBar,
          {
            height: 64 + (Platform.OS === 'ios' ? insets.bottom : 0),
            paddingBottom: Platform.OS === 'ios' ? insets.bottom : spacing.xs,
            paddingTop: spacing.xs,
          }
        ],
        tabBarActiveTintColor: colors.tabBarActive,
        tabBarInactiveTintColor: colors.tabBarInactive,
      })}
    >
      <Tab.Screen name="Home" component={HomeScreen} />
      <Tab.Screen name="Chat" component={ChatScreen} />
      <Tab.Screen name="Budget" component={BudgetScreen} />
      <Tab.Screen name="Profile" component={ProfileScreen} />
    </Tab.Navigator>
  );
}

const styles = StyleSheet.create({
  tabBar: {
    backgroundColor: colors.surface,
    borderTopWidth: 1.5,
    borderTopColor: colors.borderLight,
    shadowColor: colors.shadow,
    shadowOffset: { width: 0, height: -4 },
    shadowOpacity: 0.8,
    shadowRadius: 16,
    elevation: 8,
  },
  iconWrapper: {
    width: 44,
    height: 30,
    borderRadius: radii.md,
    justifyContent: 'center',
    alignItems: 'center',
    marginBottom: 2,
  },
  iconWrapperActive: {
    backgroundColor: colors.borderLight,
  },
  iconEmoji: {
    fontSize: 20,
  },
  iconEmojiInactive: {
    opacity: 0.6,
  },
  tabLabel: {
    ...typography.caption,
    fontWeight: '600',
    fontSize: 11,
    marginTop: 2,
  },
  tabLabelActive: {
    color: colors.primary,
  },
  tabLabelInactive: {
    color: colors.textSecondary,
    opacity: 0.5,
  },
});
