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
import { reportData } from '../data/mockData';
import ReportSummary from '../components/ReportSummary';

type ReportType = 'pnl' | 'balance' | 'cashflow';

export default function ReportsScreen() {
  const activeReportType = useStore((state) => state.activeReportType);
  const setActiveReportType = useStore((state) => state.setActiveReportType);

  const currentReport = reportData[activeReportType];

  const handleExport = (format: 'pdf' | 'excel') => {
    Alert.alert(
      'Export Initiated',
      `Your ${currentReport.title} report is being compiled in ${format.toUpperCase()} format. You will receive a notification when it is ready.`,
      [{ text: 'Dismiss' }]
    );
  };

  const tabs: { id: ReportType; label: string }[] = [
    { id: 'pnl', label: 'P&L Statement' },
    { id: 'balance', label: 'Balance Sheet' },
    { id: 'cashflow', label: 'Cash Flow' },
  ];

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
            Financial Intelligence
          </Text>
          <Text className="text-xl font-extrabold tracking-tight" style={{ color: Colors.textPrimary }}>
            Company Reports
          </Text>
        </View>

        <View className="flex-row gap-2">
          <TouchableOpacity 
            className="w-10 h-10 rounded-full items-center justify-center border"
            style={{ borderColor: Colors.border, backgroundColor: Colors.borderLight }}
            onPress={() => handleExport('pdf')}
            activeOpacity={0.7}
            accessibilityLabel="Export report as PDF"
          >
            <Ionicons name="document-outline" size={18} color={Colors.primary} />
          </TouchableOpacity>
          <TouchableOpacity 
            className="w-10 h-10 rounded-full items-center justify-center border"
            style={{ borderColor: Colors.border, backgroundColor: Colors.borderLight }}
            onPress={() => handleExport('excel')}
            activeOpacity={0.7}
            accessibilityLabel="Export report as Excel"
          >
            <Ionicons name="download-outline" size={18} color={Colors.primary} />
          </TouchableOpacity>
        </View>
      </View>

      {/* Segmented Controller Tab Bar */}
      <View className="px-6 pt-5 pb-3">
        <View 
          className="flex-row p-1 rounded-xl border"
          style={{ backgroundColor: Colors.surface, borderColor: Colors.border }}
        >
          {tabs.map((tab) => {
            const isActive = tab.id === activeReportType;
            return (
              <TouchableOpacity
                key={tab.id}
                onPress={() => setActiveReportType(tab.id)}
                activeOpacity={0.8}
                className="flex-1 py-2.5 rounded-lg items-center justify-center"
                style={{
                  backgroundColor: isActive ? Colors.primary : 'transparent',
                }}
              >
                <Text 
                  className="text-xs font-bold transition-colors duration-200"
                  style={{
                    color: isActive ? Colors.textOnPrimary : Colors.textMuted,
                  }}
                >
                  {tab.label}
                </Text>
              </TouchableOpacity>
            );
          })}
        </View>
      </View>

      {/* Report Summary Scroll Content */}
      <ScrollView 
        className="flex-1 px-6"
        showsVerticalScrollIndicator={false}
        contentContainerStyle={{ paddingBottom: 30, paddingTop: 10, gap: 16 }}
      >
        {/* Title and Date description */}
        <View className="flex-row justify-between items-end mb-2">
          <View>
            <Text className="text-lg font-bold" style={{ color: Colors.textPrimary }}>
              {currentReport.title}
            </Text>
            <Text className="text-xs font-medium" style={{ color: Colors.textLight }}>
              {currentReport.period}
            </Text>
          </View>
          <View className="flex-row items-center gap-1">
            <Ionicons name="sync-outline" size={12} color={Colors.textMuted} />
            <Text className="text-[11px] font-semibold" style={{ color: Colors.textMuted }}>
              Updated 2h ago
            </Text>
          </View>
        </View>

        {/* Custom component render */}
        <ReportSummary 
          summaryCards={currentReport.summary}
          sections={currentReport.sections}
        />

        {/* AI Advisory Note at the bottom */}
        <View 
          className="p-4 rounded-xl border-dashed border"
          style={{ borderColor: Colors.primaryLight, backgroundColor: Colors.borderLight + '50' }}
        >
          <View className="flex-row items-center gap-2 mb-1">
            <Ionicons name="sparkles" size={14} color={Colors.primary} />
            <Text className="text-xs font-bold" style={{ color: Colors.primary }}>
              Senti Auditor Advisory
            </Text>
          </View>
          <Text className="text-xs leading-relaxed" style={{ color: Colors.textMuted }}>
            All segments align with the standard East African tax code for PVT corporations. Payroll deductions are auto-matched against registered KRA PAYE tax schedules.
          </Text>
        </View>
      </ScrollView>
    </SafeAreaView>
  );
}
