import React from 'react';
import {
  View,
  Text,
  SafeAreaView,
  ScrollView,
  TouchableOpacity,
  StatusBar,
  Alert,
} from 'react-native';
import Ionicons from 'react-native-vector-icons/Ionicons';
import { Colors } from '../theme/colors';
import { useStore } from '../store/useStore';
import { settingsMenuItems, companyInfo } from '../data/staticContent';

const iconMap: Record<string, keyof typeof Ionicons.glyphMap> = {
  building: 'business-outline',
  users: 'people-outline',
  shield: 'shield-outline',
  smartphone: 'phone-portrait-outline',
  'file-text': 'document-text-outline',
  landmark: 'card-outline',
  'heart-pulse': 'pulse-outline',
  bell: 'notifications-outline',
  banknote: 'cash-outline',
  calendar: 'calendar-outline',
  lock: 'lock-closed-outline',
  'shield-check': 'shield-checkmark-outline',
  monitor: 'desktop-outline',
  'scroll-text': 'receipt-outline',
};

export default function SettingsScreen() {
  const signOut = useStore((state) => state.signOut);
  // Real gap closed (task #248): userName/userRole no longer exist on
  // the store (they were hardcoded to "John Barasa"/"Finance Director"
  // regardless of who actually signed in). userNameDisplay comes from
  // the real /api/v2/auth/me response; there is no real "role" concept
  // tracked for business-tier users yet, so that line is dropped
  // rather than shown as an invented value.
  const userNameDisplay = useStore((state) => state.userNameDisplay);
  const initials = (userNameDisplay || '?').trim().split(/\s+/).map((w) => w[0]).slice(0, 2).join('').toUpperCase();

  const handlePressItem = (label: string, detail: string) => {
    Alert.alert(
      label,
      detail ? `Current status: ${detail}` : `Configure ${label} settings.`,
      [{ text: 'Dismiss' }]
    );
  };

  const handleSignOut = () => {
    Alert.alert(
      'Sign Out',
      'Are you sure you want to terminate your active session?',
      [
        { text: 'Cancel', style: 'cancel' },
        { text: 'Sign Out', style: 'destructive', onPress: signOut },
      ]
    );
  };

  return (
    <SafeAreaView className="flex-1" style={{ backgroundColor: Colors.background }}>
      <StatusBar barStyle="dark-content" />

      {/* Header */}
      <View 
        className="px-6 py-4 flex-row justify-between items-center border-b"
        style={{ backgroundColor: Colors.surface, borderColor: Colors.border }}
      >
        <View>
          <Text className="text-xs font-semibold uppercase tracking-wider" style={{ color: Colors.textMuted }}>
            System Settings
          </Text>
          <Text className="text-xl font-extrabold tracking-tight" style={{ color: Colors.textPrimary }}>
            Configuration
          </Text>
        </View>

        <TouchableOpacity 
          className="w-10 h-10 rounded-full items-center justify-center border"
          style={{ borderColor: Colors.border, backgroundColor: Colors.borderLight }}
          onPress={handleSignOut}
          activeOpacity={0.7}
          accessibilityLabel="Sign out of system"
        >
          <Ionicons name="log-out-outline" size={20} color={Colors.danger} />
        </TouchableOpacity>
      </View>

      <ScrollView 
        className="flex-1"
        showsVerticalScrollIndicator={false}
        contentContainerStyle={{ paddingHorizontal: 24, paddingVertical: 20, gap: 24 }}
      >
        {/* User Card */}
        <View 
          className="p-0.5 rounded-2xl"
          style={{ backgroundColor: Colors.border }}
        >
          <View 
            className="p-4 rounded-[15px] flex-row gap-4 items-center"
            style={{ backgroundColor: Colors.surface }}
          >
            <View 
              className="w-12 h-12 rounded-xl items-center justify-center"
              style={{ backgroundColor: Colors.primaryLight + '25' }}
            >
              <Text className="text-base font-bold" style={{ color: Colors.primary }}>
                {initials}
              </Text>
            </View>
            <View className="flex-1">
              <Text className="text-sm font-bold" style={{ color: Colors.textPrimary }}>
                {userNameDisplay || 'Team member'}
              </Text>
            </View>
            <View className="px-2.5 py-1 rounded-md" style={{ backgroundColor: Colors.borderLight }}>
              <Text className="text-[10px] font-bold uppercase tracking-wider" style={{ color: Colors.primary }}>
                Active
              </Text>
            </View>
          </View>
        </View>

        {/* Company Identity Double-Bezel Card */}
        <View className="gap-2">
          <Text className="text-xs font-bold uppercase tracking-wider px-1" style={{ color: Colors.textMuted }}>
            Corporate Registry
          </Text>
          <View 
            className="p-0.5 rounded-2xl"
            style={{ backgroundColor: Colors.border }}
          >
            <View 
              className="p-4 rounded-[15px] gap-3"
              style={{ backgroundColor: Colors.surface }}
            >
              <View className="flex-row justify-between items-center pb-2 border-b" style={{ borderColor: Colors.borderLight }}>
                <Text className="text-xs font-bold" style={{ color: Colors.textPrimary }}>{companyInfo.name}</Text>
                <Text className="text-[11px] font-semibold" style={{ color: Colors.textMuted }}>{companyInfo.industry}</Text>
              </View>
              <View className="flex-row justify-between items-center">
                <Text className="text-xs" style={{ color: Colors.textMuted }}>Reg Number</Text>
                <Text className="text-xs font-bold" style={{ color: Colors.textPrimary }}>{companyInfo.registration}</Text>
              </View>
              <View className="flex-row justify-between items-center">
                <Text className="text-xs" style={{ color: Colors.textMuted }}>KRA PIN</Text>
                <Text className="text-xs font-bold" style={{ color: Colors.textPrimary }}>{companyInfo.kraPin}</Text>
              </View>
              <View className="flex-row justify-between items-center">
                <Text className="text-xs" style={{ color: Colors.textMuted }}>Corporate Headquarters</Text>
                <Text className="text-xs font-bold" style={{ color: Colors.textPrimary }}>{companyInfo.location}</Text>
              </View>
            </View>
          </View>
        </View>

        {/* Settings Sections */}
        {settingsMenuItems.map((section, sIdx) => (
          <View key={sIdx} className="gap-2">
            <Text className="text-xs font-bold uppercase tracking-wider px-1" style={{ color: Colors.textMuted }}>
              {section.section}
            </Text>
            
            <View 
              className="p-0.5 rounded-2xl"
              style={{ backgroundColor: Colors.border }}
            >
              <View 
                className="rounded-[15px] overflow-hidden"
                style={{ backgroundColor: Colors.surface }}
              >
                {section.items.map((item, iIdx) => {
                  const isLast = iIdx === section.items.length - 1;
                  return (
                    <TouchableOpacity
                      key={item.id}
                      onPress={() => handlePressItem(item.label, item.detail)}
                      activeOpacity={0.7}
                      className="flex-row items-center justify-between p-4"
                      style={{
                        borderBottomWidth: isLast ? 0 : 1,
                        borderBottomColor: Colors.borderLight,
                      }}
                    >
                      <View className="flex-row items-center gap-3">
                        <Ionicons 
                          name={iconMap[item.icon] || 'cube-outline'} 
                          size={18} 
                          color={Colors.primary} 
                        />
                        <Text className="text-xs font-bold" style={{ color: Colors.textPrimary }}>
                          {item.label}
                        </Text>
                      </View>
                      
                      <View className="flex-row items-center gap-1.5">
                        {item.detail ? (
                          <Text className="text-xs font-semibold" style={{ color: Colors.textMuted }}>
                            {item.detail}
                          </Text>
                        ) : null}
                        <Ionicons 
                          name="chevron-forward" 
                          size={14} 
                          color={Colors.textLight} 
                        />
                      </View>
                    </TouchableOpacity>
                  );
                })}
              </View>
            </View>
          </View>
        ))}

        {/* System Version info */}
        <View className="items-center mt-4 mb-8">
          <Text className="text-[10px] font-bold tracking-widest uppercase" style={{ color: Colors.textLight }}>
            Senti AI Core v2.4.0-pro
          </Text>
          <Text className="text-[9px] mt-1" style={{ color: Colors.textLight }}>
            Secure End-to-End Encryption
          </Text>
        </View>
      </ScrollView>
    </SafeAreaView>
  );
}
