import React, { useState } from 'react';
import {
  View,
  Text,
  TextInput,
  TouchableOpacity,
  SafeAreaView,
  ScrollView,
  KeyboardAvoidingView,
  Platform,
  Alert,
} from 'react-native';
import Ionicons from 'react-native-vector-icons/Ionicons';
import LinearGradient from 'react-native-linear-gradient';
import { Colors } from '../theme/colors';
import { useStore } from '../store/useStore';

// Real gap closed (task #248): this previously had a password field, a
// separate "company code" field, and two SSO buttons - none of which
// are real. The actual backend (core/api/src/api/handlers/auth.rs) is
// email-only for business tier: business_login takes just {email},
// business_register takes {org_name, name, email}. No password, no
// company code, no OIDC wiring exists for this app. Rebuilt to match
// the real contract instead of a fabricated one.
export default function AuthScreen() {
  const [mode, setMode] = useState<'login' | 'register'>('login');
  const [email, setEmail] = useState('');
  const [orgName, setOrgName] = useState('');
  const [name, setName] = useState('');

  const signIn = useStore((state) => state.signIn);
  const signUp = useStore((state) => state.signUp);
  const authLoading = useStore((state) => state.authLoading);

  const handleSubmit = async () => {
    if (!email.includes('@')) {
      Alert.alert('Error', 'Please enter a valid work email.');
      return;
    }
    try {
      if (mode === 'login') {
        await signIn(email);
      } else {
        if (!orgName || !name) {
          Alert.alert('Error', 'Please fill in your business name and your name.');
          return;
        }
        await signUp(orgName, name, email);
      }
    } catch (err: any) {
      Alert.alert('Sign-in failed', err?.message || 'Something went wrong');
    }
  };

  return (
    <SafeAreaView className="flex-1" style={{ backgroundColor: Colors.background }}>
      <KeyboardAvoidingView behavior={Platform.OS === 'ios' ? 'padding' : 'height'} className="flex-1">
        <ScrollView
          contentContainerStyle={{ flexGrow: 1 }}
          showsVerticalScrollIndicator={false}
          className="px-6 py-6 justify-center"
        >
          <View className="items-center mb-8">
            <View className="p-1 rounded-2xl mb-4" style={{ backgroundColor: Colors.border }}>
              <View
                className="w-16 h-16 rounded-[14px] items-center justify-center"
                style={{ backgroundColor: Colors.surface }}
              >
                <Ionicons name="wallet" size={32} color={Colors.primary} />
              </View>
            </View>
            <Text className="text-2xl font-extrabold tracking-tight mb-1" style={{ color: Colors.textPrimary }}>
              Senti AI Business
            </Text>
            <Text className="text-sm text-center" style={{ color: Colors.textMuted }}>
              {mode === 'login' ? 'Sign in to your business workspace' : 'Set up your business workspace'}
            </Text>
          </View>

          <View className="p-0.5 rounded-2xl mb-6" style={{ backgroundColor: Colors.border }}>
            <View className="px-5 py-6 rounded-[15px] gap-4" style={{ backgroundColor: Colors.surface }}>
              {mode === 'register' && (
                <>
                  <View className="gap-1.5">
                    <Text className="text-xs font-semibold" style={{ color: Colors.textMuted }}>Business name</Text>
                    <View className="flex-row items-center border rounded-xl px-3 h-12" style={{ borderColor: Colors.border, backgroundColor: Colors.borderLight }}>
                      <Ionicons name="business" size={16} color={Colors.textMuted} className="mr-2" />
                      <TextInput
                        placeholder="e.g. Acacia Hardware Ltd"
                        placeholderTextColor={Colors.textLight}
                        className="flex-1 text-sm font-medium"
                        style={{ color: Colors.textPrimary }}
                        value={orgName}
                        onChangeText={setOrgName}
                      />
                    </View>
                  </View>
                  <View className="gap-1.5">
                    <Text className="text-xs font-semibold" style={{ color: Colors.textMuted }}>Your name</Text>
                    <View className="flex-row items-center border rounded-xl px-3 h-12" style={{ borderColor: Colors.border, backgroundColor: Colors.borderLight }}>
                      <Ionicons name="person" size={16} color={Colors.textMuted} className="mr-2" />
                      <TextInput
                        placeholder="Your name"
                        placeholderTextColor={Colors.textLight}
                        className="flex-1 text-sm font-medium"
                        style={{ color: Colors.textPrimary }}
                        value={name}
                        onChangeText={setName}
                      />
                    </View>
                  </View>
                </>
              )}

              <View className="gap-1.5">
                <Text className="text-xs font-semibold" style={{ color: Colors.textMuted }}>Work email</Text>
                <View className="flex-row items-center border rounded-xl px-3 h-12" style={{ borderColor: Colors.border, backgroundColor: Colors.borderLight }}>
                  <Ionicons name="mail" size={16} color={Colors.textMuted} className="mr-2" />
                  <TextInput
                    placeholder="email@company.com"
                    placeholderTextColor={Colors.textLight}
                    className="flex-1 text-sm font-medium"
                    style={{ color: Colors.textPrimary }}
                    value={email}
                    onChangeText={setEmail}
                    keyboardType="email-address"
                    autoCapitalize="none"
                    autoCorrect={false}
                  />
                </View>
              </View>

              <TouchableOpacity
                onPress={handleSubmit}
                activeOpacity={0.8}
                disabled={authLoading}
                className="w-full rounded-xl overflow-hidden mt-2 shadow"
                style={{ shadowColor: Colors.primary, shadowOpacity: 0.2, shadowOffset: { width: 0, height: 4 }, shadowRadius: 8 }}
              >
                <LinearGradient
                  colors={[Colors.gradientStart, Colors.gradientEnd]}
                  start={{ x: 0, y: 0 }}
                  end={{ x: 1, y: 0 }}
                  className="py-3.5 items-center justify-center flex-row gap-2 h-12"
                >
                  <Text className="text-white text-sm font-bold">
                    {authLoading ? 'Please wait…' : mode === 'login' ? 'Sign In' : 'Create workspace'}
                  </Text>
                  {!authLoading && <Ionicons name="arrow-forward" size={16} color="#FFFFFF" />}
                </LinearGradient>
              </TouchableOpacity>
            </View>
          </View>

          <TouchableOpacity onPress={() => setMode(mode === 'login' ? 'register' : 'login')} activeOpacity={0.7}>
            <Text className="text-center text-xs font-semibold" style={{ color: Colors.textMuted }}>
              {mode === 'login' ? "New business? Set up a workspace" : 'Already registered? Sign in'}
            </Text>
          </TouchableOpacity>
        </ScrollView>
      </KeyboardAvoidingView>
    </SafeAreaView>
  );
}
