import React from 'react';
import {
  View,
  Text,
  ScrollView,
  SafeAreaView,
  TouchableOpacity,
  StatusBar,
} from 'react-native';
import Ionicons from 'react-native-vector-icons/Ionicons';
import { Colors } from '../theme/colors';
import { useStore } from '../store/useStore';
import { dashboardMetrics, recentActivity } from '../data/mockData';
import MetricCard from '../components/MetricCard';
import ActivityItem from '../components/ActivityItem';

export default function DashboardScreen() {
  const userName = useStore((state) => state.userName);
  const userRole = useStore((state) => state.userRole);
  const companyName = useStore((state) => state.companyName);

  return (
    <SafeAreaView className="flex-1" style={{ backgroundColor: Colors.background }}>
      <StatusBar barStyle="dark-content" />
      
      {/* Header */}
      <View 
        className="px-6 py-4 flex-row justify-between items-center border-b"
        style={{ backgroundColor: Colors.surface, borderColor: Colors.border }}
      >
        <View className="gap-0.5">
          <Text className="text-xs font-semibold uppercase tracking-wider" style={{ color: Colors.textMuted }}>
            {companyName}
          </Text>
          <Text className="text-xl font-extrabold tracking-tight" style={{ color: Colors.textPrimary }}>
            Hello, {userName.split(' ')[0]}
          </Text>
        </View>

        <TouchableOpacity 
          className="w-10 h-10 rounded-full items-center justify-center border"
          style={{ borderColor: Colors.border, backgroundColor: Colors.borderLight }}
          activeOpacity={0.7}
        >
          <Ionicons name="notifications-outline" size={20} color={Colors.primary} />
          {/* Badge indicator */}
          <View 
            className="absolute top-2.5 right-2.5 w-2.5 h-2.5 rounded-full border-2 border-white"
            style={{ backgroundColor: Colors.danger }}
          />
        </TouchableOpacity>
      </View>

      <ScrollView 
        className="flex-1 px-6"
        showsVerticalScrollIndicator={false}
        contentContainerStyle={{ paddingVertical: 20, gap: 20 }}
      >
        {/* Subheader and Role */}
        <View className="flex-row justify-between items-center">
          <View>
            <Text className="text-[13px] font-bold" style={{ color: Colors.textMuted }}>
              {userRole} Overview
            </Text>
            <Text className="text-xs font-medium" style={{ color: Colors.textLight }}>
              June 2026 • Live Data
            </Text>
          </View>
          <View className="flex-row items-center gap-1.5 px-2.5 py-1 rounded-full" style={{ backgroundColor: Colors.successLight }}>
            <View className="w-1.5 h-1.5 rounded-full" style={{ backgroundColor: Colors.success }} />
            <Text className="text-[10px] font-bold" style={{ color: Colors.success }}>
              SASRA Compliant
            </Text>
          </View>
        </View>

        {/* 2x2 Metric Cards Grid */}
        <View className="flex-row flex-wrap justify-between gap-y-4">
          {dashboardMetrics.map((metric) => (
            <MetricCard
              key={metric.id}
              label={metric.label}
              value={metric.value}
              trend={metric.trend}
              trendDirection={metric.trendDirection}
              icon={metric.icon}
              color={metric.color}
            />
          ))}
        </View>

        {/* AI Insight Box (Premium Bezel) */}
        <View 
          className="p-0.5 rounded-2xl"
          style={{ backgroundColor: Colors.border }}
        >
          <View 
            className="p-4 rounded-[15px] flex-row gap-3 items-start"
            style={{ backgroundColor: Colors.surface }}
          >
            <View 
              className="p-2 rounded-xl"
              style={{ backgroundColor: Colors.primaryLight + '25' }}
            >
              <Ionicons name="sparkles" size={18} color={Colors.violet} />
            </View>
            <View className="flex-1 gap-1">
              <Text className="text-xs font-bold" style={{ color: Colors.textPrimary }}>
                Senti AI Insight
              </Text>
              <Text className="text-xs leading-relaxed" style={{ color: Colors.textMuted }}>
                Unusual expense pattern flagged in <Text className="font-bold" style={{ color: Colors.violet }}>Marketing</Text> dept. An increase of 15% vs target is awaiting validation.
              </Text>
            </View>
          </View>
        </View>

        {/* Recent Activity Section */}
        <View className="gap-3">
          <View className="flex-row justify-between items-center">
            <Text className="text-sm font-extrabold uppercase tracking-wider" style={{ color: Colors.textPrimary }}>
              Recent Activity
            </Text>
            <TouchableOpacity activeOpacity={0.7}>
              <Text className="text-xs font-bold" style={{ color: Colors.primary }}>
                View All
              </Text>
            </TouchableOpacity>
          </View>

          {/* Activities List */}
          <View 
            className="p-0.5 rounded-2xl"
            style={{ backgroundColor: Colors.border }}
          >
            <View 
              className="px-4 py-1 rounded-[15px]"
              style={{ backgroundColor: Colors.surface }}
            >
              {recentActivity.map((activity, idx) => (
                <ActivityItem 
                  key={activity.id} 
                  event={activity} 
                />
              ))}
            </View>
          </View>
        </View>
      </ScrollView>
    </SafeAreaView>
  );
}
