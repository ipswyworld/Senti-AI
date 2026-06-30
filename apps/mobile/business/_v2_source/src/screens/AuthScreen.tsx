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

export default function AuthScreen() {
  const [email, setEmail] = useState('');
  const [companyCode, setCompanyCode] = useState('');
  const [password, setPassword] = useState('');
  const [showPassword, setShowPassword] = useState(false);
  const [isLoading, setIsLoading] = useState(false);

  const signIn = useStore((state) => state.signIn);

  const handleLogin = () => {
    if (!email || !companyCode || !password) {
      Alert.alert('Error', 'Please fill in all fields.');
      return;
    }

    if (!email.includes('@')) {
      Alert.alert('Error', 'Please enter a valid company email.');
      return;
    }

    setIsLoading(true);
    // Simulate API request
    setTimeout(() => {
      setIsLoading(false);
      signIn(email, companyCode);
    }, 1200);
  };

  const handleSSO = (provider: string) => {
    setIsLoading(true);
    setTimeout(() => {
      setIsLoading(false);
      signIn(`sso_user@${provider.toLowerCase()}.com`, 'Acacia Technologies');
    }, 800);
  };

  return (
    <SafeAreaView className="flex-1" style={{ backgroundColor: Colors.background }}>
      <KeyboardAvoidingView
        behavior={Platform.OS === 'ios' ? 'padding' : 'height'}
        className="flex-1"
      >
        <ScrollView 
          contentContainerStyle={{ flexGrow: 1 }}
          showsVerticalScrollIndicator={false}
          className="px-6 py-6 justify-center"
        >
          {/* Logo Brand Header */}
          <View className="items-center mb-8">
            <View 
              className="p-1 rounded-2xl mb-4"
              style={{ backgroundColor: Colors.border }}
            >
              <View 
                className="w-16 h-16 rounded-[14px] items-center justify-center"
                style={{ backgroundColor: Colors.surface }}
              >
                <Ionicons name="wallet" size={32} color={Colors.primary} />
              </View>
            </View>
            <Text 
              className="text-2xl font-extrabold tracking-tight mb-1"
              style={{ color: Colors.textPrimary }}
            >
              Senti AI Business
            </Text>
            <Text 
              className="text-sm text-center"
              style={{ color: Colors.textMuted }}
            >
              Authorized access to corporate finance controls
            </Text>
          </View>

          {/* Double-Bezel Form Card */}
          <View 
            className="p-0.5 rounded-2xl mb-6"
            style={{ backgroundColor: Colors.border }}
          >
            <View 
              className="px-5 py-6 rounded-[15px] gap-4"
              style={{ backgroundColor: Colors.surface }}
            >
              <Text 
                className="text-base font-bold mb-1"
                style={{ color: Colors.textPrimary }}
              >
                Corporate Credentials
              </Text>

              {/* Company Code Input */}
              <View className="gap-1.5">
                <Text className="text-xs font-semibold" style={{ color: Colors.textMuted }}>
                  Company Code
                </Text>
                <View 
                  className="flex-row items-center border rounded-xl px-3 h-12"
                  style={{ borderColor: Colors.border, backgroundColor: Colors.borderLight }}
                >
                  <Ionicons name="business" size={16} color={Colors.textMuted} className="mr-2" />
                  <TextInput
                    placeholder="e.g. ACACIA-KE"
                    placeholderTextColor={Colors.textLight}
                    className="flex-1 text-sm font-medium"
                    style={{ color: Colors.textPrimary }}
                    value={companyCode}
                    onChangeText={setCompanyCode}
                    autoCapitalize="characters"
                    autoCorrect={false}
                  />
                </View>
              </View>

              {/* Company Email Input */}
              <View className="gap-1.5">
                <Text className="text-xs font-semibold" style={{ color: Colors.textMuted }}>
                  Corporate Email
                </Text>
                <View 
                  className="flex-row items-center border rounded-xl px-3 h-12"
                  style={{ borderColor: Colors.border, backgroundColor: Colors.borderLight }}
                >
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

              {/* Password Input */}
              <View className="gap-1.5">
                <Text className="text-xs font-semibold" style={{ color: Colors.textMuted }}>
                  Password
                </Text>
                <View 
                  className="flex-row items-center border rounded-xl px-3 h-12"
                  style={{ borderColor: Colors.border, backgroundColor: Colors.borderLight }}
                >
                  <Ionicons name="lock-closed" size={16} color={Colors.textMuted} className="mr-2" />
                  <TextInput
                    placeholder="Enter your security credentials"
                    placeholderTextColor={Colors.textLight}
                    secureTextEntry={!showPassword}
                    className="flex-1 text-sm font-medium"
                    style={{ color: Colors.textPrimary }}
                    value={password}
                    onChangeText={setPassword}
                    autoCapitalize="none"
                    autoCorrect={false}
                  />
                  <TouchableOpacity 
                    onPress={() => setShowPassword(!showPassword)}
                    activeOpacity={0.7}
                    className="p-1"
                  >
                    <Ionicons 
                      name={showPassword ? 'eye-off' : 'eye'} 
                      size={18} 
                      color={Colors.textMuted} 
                    />
                  </TouchableOpacity>
                </View>
              </View>

              {/* Sign In Button */}
              <TouchableOpacity
                onPress={handleLogin}
                activeOpacity={0.8}
                disabled={isLoading}
                className="w-full rounded-xl overflow-hidden mt-2 shadow"
                style={{
                  shadowColor: Colors.primary,
                  shadowOpacity: 0.2,
                  shadowOffset: { width: 0, height: 4 },
                  shadowRadius: 8,
                }}
              >
                <LinearGradient
                  colors={[Colors.gradientStart, Colors.gradientEnd]}
                  start={{ x: 0, y: 0 }}
                  end={{ x: 1, y: 0 }}
                  className="py-3.5 items-center justify-center flex-row gap-2 h-12"
                >
                  <Text className="text-white text-sm font-bold">
                    {isLoading ? 'Authenticating...' : 'Sign In'}
                  </Text>
                  {!isLoading && <Ionicons name="arrow-forward" size={16} color="#FFFFFF" />}
                </LinearGradient>
              </TouchableOpacity>
            </View>
          </View>

          {/* Divider */}
          <View className="flex-row items-center my-4">
            <View className="flex-1 h-[1px]" style={{ backgroundColor: Colors.border }} />
            <Text className="text-xs px-3 font-semibold" style={{ color: Colors.textLight }}>
              OR SIGN IN WITH
            </Text>
            <View className="flex-1 h-[1px]" style={{ backgroundColor: Colors.border }} />
          </View>

          {/* SSO Options */}
          <View className="gap-3">
            <TouchableOpacity
              onPress={() => handleSSO('Google')}
              activeOpacity={0.7}
              className="flex-row items-center justify-center border rounded-xl h-12 gap-3"
              style={{ borderColor: Colors.border, backgroundColor: Colors.surface }}
            >
              <Ionicons name="logo-google" size={16} color={Colors.textPrimary} />
              <Text className="text-sm font-bold" style={{ color: Colors.textPrimary }}>
                Google Workspace
              </Text>
            </TouchableOpacity>

            <TouchableOpacity
              onPress={() => handleSSO('Microsoft')}
              activeOpacity={0.7}
              className="flex-row items-center justify-center border rounded-xl h-12 gap-3"
              style={{ borderColor: Colors.border, backgroundColor: Colors.surface }}
            >
              <Ionicons name="logo-windows" size={16} color={Colors.textPrimary} />
              <Text className="text-sm font-bold" style={{ color: Colors.textPrimary }}>
                Microsoft Entra ID
              </Text>
            </TouchableOpacity>
          </View>
        </ScrollView>
      </KeyboardAvoidingView>
    </SafeAreaView>
  );
}
