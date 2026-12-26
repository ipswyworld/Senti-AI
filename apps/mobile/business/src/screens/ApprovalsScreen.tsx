import React, { useEffect } from 'react';
import { View, Text, SafeAreaView, ScrollView, TouchableOpacity, StatusBar, RefreshControl } from 'react-native';
import Ionicons from 'react-native-vector-icons/Ionicons';
import { Colors } from '../theme/colors';
import { useStore } from '../store/useStore';
import { savedLabel } from '../lib/savedReads';

// Real gap closed (task #248): the previous version rendered
// ApprovalCard against a mockData `ApprovalItem` shape with fields the
// real backend simply doesn't track (type, priority, requesterRole,
// department - all invented). approval_requests (approvals.rs) only
// really has: request_id, operation_type, operation_data (whatever the
// submitter attached), source_id, requested_by, requested_at, status.
// Rather than fabricate the richer fields to keep the old swipe-card
// component working, this renders only what's real.
export default function ApprovalsScreen() {
  const approvals = useStore((state) => state.approvals);
  const approvalsLoading = useStore((state) => state.approvalsLoading);
  const approvalsTab = useStore((state) => state.approvalsTab);
  const setApprovalsTab = useStore((state) => state.setApprovalsTab);
  const approveItem = useStore((state) => state.approveItem);
  const rejectItem = useStore((state) => state.rejectItem);
  const loadApprovals = useStore((state) => state.loadApprovals);
  const approvalsError = useStore((state) => state.approvalsError);
  const approvalsSavedAt = useStore((state) => state.approvalsSavedAt);
  const stale = approvalsSavedAt !== null;

  useEffect(() => {
    loadApprovals();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  const pendingTotal = approvals.reduce((acc, a) => acc + (Number(a.operation_data?.amount) || 0), 0);

  return (
    <SafeAreaView className="flex-1" style={{ backgroundColor: Colors.background }}>
      <StatusBar barStyle="dark-content" />

      <View className="px-6 py-4 flex-row justify-between items-center border-b" style={{ backgroundColor: Colors.surface, borderColor: Colors.border }}>
        <View>
          <Text className="text-xs font-semibold uppercase tracking-wider" style={{ color: Colors.textMuted }}>Corporate Audit</Text>
          <Text className="text-xl font-extrabold tracking-tight" style={{ color: Colors.textPrimary }}>Approval Queue</Text>
        </View>
      </View>

      <View className="px-6 pt-5 pb-3">
        <View className="flex-row p-1 rounded-xl border" style={{ backgroundColor: Colors.surface, borderColor: Colors.border }}>
          {(['pending', 'history'] as const).map((tab) => (
            <TouchableOpacity
              key={tab}
              onPress={() => setApprovalsTab(tab)}
              activeOpacity={0.8}
              className="flex-1 py-2.5 rounded-lg items-center justify-center"
              style={{ backgroundColor: approvalsTab === tab ? Colors.primary : 'transparent' }}
            >
              <Text className="text-xs font-bold" style={{ color: approvalsTab === tab ? Colors.textOnPrimary : Colors.textMuted }}>
                {tab === 'pending' ? `Queue (${approvals.length})` : 'History'}
              </Text>
            </TouchableOpacity>
          ))}
        </View>
      </View>

      {approvalsTab === 'pending' && approvals.length > 0 && (
        <View className="px-6 mb-2">
          <View className="p-4 rounded-2xl border" style={{ backgroundColor: Colors.surface, borderColor: Colors.border }}>
            <Text className="text-xs font-semibold" style={{ color: Colors.textMuted }}>Total pending (where an amount was submitted)</Text>
            <Text className="text-lg font-black tracking-tight" style={{ color: Colors.textPrimary }}>KES {pendingTotal.toLocaleString()}</Text>
          </View>
        </View>
      )}

      {approvalsSavedAt !== null && (
        <View className="px-6 mb-2">
          <Text className="text-xs" style={{ color: Colors.textMuted }}>
            {savedLabel(approvalsSavedAt)}. You can approve or reject once you are back online.
          </Text>
        </View>
      )}

      {approvalsError && (
        <View className="px-6 mb-2">
          <Text className="text-xs font-semibold" style={{ color: Colors.danger }} accessibilityRole="alert">{approvalsError}</Text>
        </View>
      )}

      <ScrollView
        className="flex-1 px-6"
        contentContainerStyle={{ paddingBottom: 30, paddingTop: 10 }}
        refreshControl={<RefreshControl refreshing={approvalsLoading} onRefresh={loadApprovals} />}
      >
        {!approvalsLoading && !approvalsError && approvals.length === 0 && (
          <View className="items-center justify-center px-8 gap-3 mt-16">
            <View className="w-16 h-16 rounded-full items-center justify-center" style={{ backgroundColor: Colors.successLight }}>
              <Ionicons name="checkmark-done" size={32} color={Colors.success} />
            </View>
            <Text className="text-base font-bold text-center" style={{ color: Colors.textPrimary }}>
              {approvalsTab === 'pending' ? 'Nothing pending' : 'No history yet'}
            </Text>
          </View>
        )}

        {approvals.map((item) => (
          <View key={item.request_id} className="mb-2.5 p-4 rounded-2xl border" style={{ backgroundColor: Colors.surface, borderColor: Colors.border }}>
            <View className="flex-row justify-between items-start">
              <View className="flex-1 pr-3">
                <Text className="text-[10px] font-bold uppercase tracking-wider" style={{ color: Colors.primary }}>{item.operation_type}</Text>
                <Text className="text-sm font-semibold mt-0.5" style={{ color: Colors.textPrimary }}>
                  {item.operation_data?.description || item.source_id || 'Approval request'}
                </Text>
                <Text className="text-xs mt-1" style={{ color: Colors.textMuted }}>
                  {item.requested_by} · {new Date(item.requested_at).toLocaleDateString()}
                </Text>
              </View>
              {item.operation_data?.amount != null && (
                <Text className="text-sm font-bold" style={{ color: Colors.textPrimary }}>
                  KES {Number(item.operation_data.amount).toLocaleString()}
                </Text>
              )}
            </View>

            {approvalsTab === 'pending' && (
              <View className="flex-row gap-2 mt-3">
                <TouchableOpacity
                  onPress={() => approveItem(item.request_id)}
                  disabled={stale}
                  accessibilityState={{ disabled: stale }}
                  className="flex-1 py-2.5 rounded-lg items-center"
                  style={{ backgroundColor: Colors.success, opacity: stale ? 0.4 : 1 }}
                >
                  <Text className="text-xs font-bold text-white">Approve</Text>
                </TouchableOpacity>
                <TouchableOpacity
                  onPress={() => rejectItem(item.request_id)}
                  disabled={stale}
                  accessibilityState={{ disabled: stale }}
                  className="flex-1 py-2.5 rounded-lg items-center border"
                  style={{ borderColor: Colors.danger, opacity: stale ? 0.4 : 1 }}
                >
                  <Text className="text-xs font-bold" style={{ color: Colors.danger }}>Reject</Text>
                </TouchableOpacity>
              </View>
            )}
          </View>
        ))}
      </ScrollView>
    </SafeAreaView>
  );
}
