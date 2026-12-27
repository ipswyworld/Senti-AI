import React, { useEffect } from 'react';
import { View, Text, ScrollView, SafeAreaView, TouchableOpacity, StatusBar, RefreshControl } from 'react-native';
import Ionicons from 'react-native-vector-icons/Ionicons';
import { Colors } from '../theme/colors';
import { useStore } from '../store/useStore';
import { savedLabel } from '../lib/savedReads';
import MetricCard from '../components/MetricCard';

// Real gap closed (task #248): dashboardMetrics/recentActivity were a
// static mockData array (fabricated KPI trend percentages, a fake
// "Marketing dept anomaly" AI insight, hardcoded "June 2026 • Live
// Data" and "SASRA Compliant" badges). Replaced with real figures from
// this session's workspace/capacity + business_entities endpoints, and
// the real offline queue length instead of an invented activity feed.
export default function DashboardScreen() {
  const userNameDisplay = useStore((state) => state.userNameDisplay);
  const totalOutstandingMadeni = useStore((state) => state.totalOutstandingMadeni);
  const capacity = useStore((state) => state.capacity);
  const dashboardSavedAt = useStore((state) => state.dashboardSavedAt);
  const dashboardError = useStore((state) => state.dashboardError);
  const dashboardLoading = useStore((state) => state.dashboardLoading);
  const loadDashboard = useStore((state) => state.loadDashboard);
  const approvals = useStore((state) => state.approvals);
  const loadApprovals = useStore((state) => state.loadApprovals);
  const offlineQueueLength = useStore((state) => state.offlineQueueLength);
  const refreshOfflineQueueLength = useStore((state) => state.refreshOfflineQueueLength);

  useEffect(() => {
    loadDashboard();
    loadApprovals();
    refreshOfflineQueueLength();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  const crewResource = capacity?.resources?.find((r: any) => r.resource === 'max_active_crew');
  const txnResource = capacity?.resources?.find((r: any) => r.resource === 'max_daily_transactions');

  return (
    <SafeAreaView className="flex-1" style={{ backgroundColor: Colors.background }}>
      <StatusBar barStyle="dark-content" />

      <View className="px-6 py-4 flex-row justify-between items-center border-b" style={{ backgroundColor: Colors.surface, borderColor: Colors.border }}>
        <View className="gap-0.5">
          <Text className="text-xs font-semibold uppercase tracking-wider" style={{ color: Colors.textMuted }}>
            {userNameDisplay || 'Business workspace'}
          </Text>
          <Text className="text-xl font-extrabold tracking-tight" style={{ color: Colors.textPrimary }}>
            Dashboard
          </Text>
        </View>
      </View>

      <ScrollView
        className="flex-1 px-6"
        showsVerticalScrollIndicator={false}
        contentContainerStyle={{ paddingVertical: 20, gap: 20 }}
        refreshControl={<RefreshControl refreshing={dashboardLoading} onRefresh={() => { loadDashboard(); refreshOfflineQueueLength(); }} />}
      >
        {offlineQueueLength > 0 && (
          <View className="p-3 rounded-xl flex-row items-center gap-2" style={{ backgroundColor: Colors.warningLight }}>
            <Ionicons name="cloud-offline-outline" size={16} color={Colors.warning} />
            <Text className="text-xs font-semibold" style={{ color: Colors.warning }}>
              {offlineQueueLength} sale{offlineQueueLength === 1 ? '' : 's'} queued locally, waiting to sync
            </Text>
          </View>
        )}

        {dashboardError && (
          <Text className="text-xs font-semibold" style={{ color: Colors.danger }} accessibilityRole="alert">{dashboardError}</Text>
        )}
        {dashboardSavedAt !== null && (
          <Text className="text-xs" style={{ color: Colors.textMuted }}>{savedLabel(dashboardSavedAt)}</Text>
        )}

        <View className="flex-row flex-wrap justify-between gap-y-4">
          <MetricCard
            label="Outstanding Madeni"
            value={totalOutstandingMadeni === null ? '-' : `KES ${totalOutstandingMadeni.toLocaleString()}`}
            trend={0}
            trendDirection="flat"
            icon="trending-up"
            color={Colors.primary}
          />
          <MetricCard
            label="Pending Approvals"
            value={String(approvals.length)}
            trend={0}
            trendDirection="flat"
            icon="trending-up"
            color={Colors.warning}
          />
          {crewResource && (
            <MetricCard
              label="Crew Used"
              value={`${crewResource.current}${crewResource.limit ? ` / ${crewResource.limit}` : ''}`}
              trend={0}
              trendDirection="flat"
              icon="trending-up"
              color={Colors.info}
            />
          )}
          {txnResource && (
            <MetricCard
              label="Transactions Today"
              value={String(txnResource.current)}
              trend={0}
              trendDirection="flat"
              icon="trending-up"
              color={Colors.success}
            />
          )}
        </View>
      </ScrollView>
    </SafeAreaView>
  );
}
