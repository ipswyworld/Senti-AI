import React, { useState, useRef } from 'react';
import {
  View,
  Text,
  FlatList,
  Dimensions,
  TouchableOpacity,
  SafeAreaView,
  NativeSyntheticEvent,
  NativeScrollEvent,
} from 'react-native';
import Ionicons from 'react-native-vector-icons/Ionicons';
import LinearGradient from 'react-native-linear-gradient';
import { Colors } from '../theme/colors';
import { useStore } from '../store/useStore';
import { onboardingSlides } from '../data/staticContent';

const { width: SCREEN_WIDTH } = Dimensions.get('window');

const iconMap: Record<string, keyof typeof Ionicons.glyphMap> = {
  'bar-chart-2': 'stats-chart',
  'cpu': 'hardware-chip',
  'users': 'people',
};

export default function OnboardingScreen() {
  const [activeIndex, setActiveIndex] = useState(0);
  const flatListRef = useRef<FlatList>(null);
  const completeOnboarding = useStore((state) => state.completeOnboarding);

  const handleScroll = (event: NativeSyntheticEvent<NativeScrollEvent>) => {
    const scrollOffset = event.nativeEvent.contentOffset.x;
    const index = Math.round(scrollOffset / SCREEN_WIDTH);
    setActiveIndex(index);
  };

  const handleNext = () => {
    if (activeIndex < onboardingSlides.length - 1) {
      flatListRef.current?.scrollToIndex({
        index: activeIndex + 1,
        animated: true,
      });
    } else {
      completeOnboarding();
    }
  };

  const handleSkip = () => {
    completeOnboarding();
  };

  const renderSlide = ({ item }: { item: typeof onboardingSlides[0] }) => {
    const iconName = iconMap[item.icon] || 'help-circle';
    return (
      <View style={{ width: SCREEN_WIDTH }} className="flex-1 justify-center px-6">
        <View className="items-center justify-center mb-12">
          {/* Double-Bezel Icon Container */}
          <View 
            className="p-1 rounded-3xl"
            style={{ backgroundColor: Colors.border }}
          >
            <View 
              className="w-24 h-24 rounded-[22px] items-center justify-center shadow-lg"
              style={{ 
                backgroundColor: Colors.surface,
                shadowColor: item.accentColor,
                shadowOpacity: 0.15,
                shadowOffset: { width: 0, height: 8 },
                shadowRadius: 16,
              }}
            >
              <Ionicons name={iconName} size={44} color={item.accentColor} />
            </View>
          </View>
        </View>

        {/* Text content with balanced wrap and display-quality font styling */}
        <Text 
          className="text-3xl font-extrabold text-center mb-4 tracking-tight"
          style={{ color: Colors.textPrimary, lineHeight: 38 }}
        >
          {item.title}
        </Text>
        
        <Text 
          className="text-base text-center leading-relaxed px-4"
          style={{ color: Colors.textMuted }}
        >
          {item.subtitle}
        </Text>
      </View>
    );
  };

  return (
    <SafeAreaView className="flex-1" style={{ backgroundColor: Colors.background }}>
      {/* Top Header Row with Skip Button */}
      <View className="flex-row justify-end items-center px-6 py-4 h-14">
        {activeIndex < onboardingSlides.length - 1 && (
          <TouchableOpacity 
            onPress={handleSkip}
            activeOpacity={0.7}
            className="px-3 py-1.5 rounded-full"
            style={{ backgroundColor: Colors.borderLight }}
          >
            <Text className="text-sm font-semibold" style={{ color: Colors.primary }}>
              Skip
            </Text>
          </TouchableOpacity>
        )}
      </View>

      {/* Sliding Content */}
      <FlatList
        ref={flatListRef}
        data={onboardingSlides}
        renderItem={renderSlide}
        horizontal
        pagingEnabled
        showsHorizontalScrollIndicator={false}
        onScroll={handleScroll}
        scrollEventThrottle={16}
        keyExtractor={(item) => item.id}
        className="flex-1"
      />

      {/* Bottom controls */}
      <View className="px-6 pb-10 pt-4 gap-8">
        {/* Pagination Indicator Dots */}
        <View className="flex-row justify-center items-center gap-2">
          {onboardingSlides.map((_, index) => {
            const isActive = index === activeIndex;
            return (
              <View
                key={index}
                className="h-2 rounded-full transition-all duration-300"
                style={{
                  width: isActive ? 20 : 8,
                  backgroundColor: isActive ? Colors.primary : Colors.primaryLight,
                }}
              />
            );
          })}
        </View>

        {/* Action Button */}
        <TouchableOpacity
          onPress={handleNext}
          activeOpacity={0.8}
          className="w-full rounded-2xl overflow-hidden shadow-lg"
          style={{
            shadowColor: Colors.primary,
            shadowOpacity: 0.25,
            shadowOffset: { width: 0, height: 6 },
            shadowRadius: 12,
            transform: [{ scale: 1 }],
          }}
        >
          <LinearGradient
            colors={[Colors.gradientStart, Colors.gradientEnd]}
            start={{ x: 0, y: 0 }}
            end={{ x: 1, y: 0 }}
            className="py-4 items-center justify-center flex-row gap-2"
          >
            <Text className="text-white text-base font-bold">
              {activeIndex === onboardingSlides.length - 1 ? 'Get Started' : 'Next'}
            </Text>
            <Ionicons 
              name={activeIndex === onboardingSlides.length - 1 ? 'arrow-forward' : 'chevron-forward'} 
              size={18} 
              color="#FFFFFF" 
            />
          </LinearGradient>
        </TouchableOpacity>
      </View>
    </SafeAreaView>
  );
}
