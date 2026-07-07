import React, { useRef } from 'react';
import {
  View,
  Text,
  SafeAreaView,
  ScrollView,
  TouchableOpacity,
  Animated,
  PanResponder,
  StatusBar,
  Dimensions,
} from 'react-native';
import Ionicons from 'react-native-vector-icons/Ionicons';
import { Colors } from '../theme/colors';
import { useStore } from '../store/useStore';
import { ApprovalItem } from '../data/mockData';
import ApprovalCard from '../components/ApprovalCard';

const { width: SCREEN_WIDTH } = Dimensions.get('window');

// Custom Swipe Wrapper Component
function SwipeableApprovalItem({
  item,
  onApprove,
  onReject,
}: {
  item: ApprovalItem;
  onApprove: (id: string) => void;
  onReject: (id: string) => void;
}) {
  const pan = useRef(new Animated.ValueXY()).current;

  const panResponder = useRef(
    PanResponder.create({
      onStartShouldSetPanResponder: () => false,
      onMoveShouldSetPanResponder: (evt, gestureState) => {
        // Only set responder if horizontal movement is significant
        return Math.abs(gestureState.dx) > 15 && Math.abs(gestureState.dy) < 10;
      },
      onPanResponderMove: Animated.event([null, { dx: pan.x }], {
        useNativeDriver: false,
      }),
      onPanResponderRelease: (e, gestureState) => {
        if (gestureState.dx > 140) {
          // Swipe Right -> Approve
          Animated.timing(pan, {
            toValue: { x: SCREEN_WIDTH + 100, y: 0 },
            duration: 200,
            useNativeDriver: false,
          }).start(() => onApprove(item.id));
        } else if (gestureState.dx < -140) {
          // Swipe Left -> Reject
          Animated.timing(pan, {
            toValue: { x: -SCREEN_WIDTH - 100, y: 0 },
            duration: 200,
            useNativeDriver: false,
          }).start(() => onReject(item.id));
        } else {
          // Snap back
          Animated.spring(pan, {
            toValue: { x: 0, y: 0 },
            friction: 5,
            useNativeDriver: false,
          }).start();
        }
      },
    })
  ).current;

  // Interpolate badge opacities
  const approveOpacity = pan.x.interpolate({
    inputRange: [0, 80],
    outputRange: [0, 1],
    extrapolate: 'clamp',
  });

  const rejectOpacity = pan.x.interpolate({
    inputRange: [-80, 0],
    outputRange: [1, 0],
    extrapolate: 'clamp',
  });

  return (
    <View className="relative mb-2.5 overflow-hidden rounded-2xl">
      {/* Background Swipe Actions Indicators */}
      <View className="absolute inset-0 flex-row justify-between items-center px-6 rounded-2xl">
        {/* Left Indicator (Swipe Right -> Approve) */}
        <Animated.View 
          className="flex-row items-center gap-2 px-4 py-2.5 rounded-xl"
          style={{ 
            opacity: approveOpacity,
            backgroundColor: Colors.successLight,
          }}
        >
          <Ionicons name="checkmark-circle" size={18} color={Colors.success} />
          <Text className="text-xs font-bold uppercase tracking-wider" style={{ color: Colors.success }}>
            Approve
          </Text>
        </Animated.View>

        {/* Right Indicator (Swipe Left -> Reject) */}
        <Animated.View 
          className="flex-row items-center gap-2 px-4 py-2.5 rounded-xl"
          style={{ 
            opacity: rejectOpacity,
            backgroundColor: Colors.dangerLight,
          }}
        >
          <Text className="text-xs font-bold uppercase tracking-wider" style={{ color: Colors.danger }}>
            Reject
          </Text>
          <Ionicons name="close-circle" size={18} color={Colors.danger} />
        </Animated.View>
      </View>

      {/* Foreground Card */}
      <Animated.View 
        style={{ transform: pan.getTranslateTransform() }}
        {...panResponder.panHandlers}
      >
        <ApprovalCard
          item={item}
          onApprove={onApprove}
          onReject={onReject}
        />
      </Animated.View>
    </View>
  );
}

export default function ApprovalsScreen() {
  const approvals = useStore((state) => state.approvals);
  const approvalsTab = useStore((state) => state.approvalsTab);
  const setApprovalsTab = useStore((state) => state.setApprovalsTab);
  const approveItem = useStore((state) => state.approveItem);
  const rejectItem = useStore((state) => state.rejectItem);

  const pendingApprovals = approvals.filter((item) => item.status === 'pending');
  const historyApprovals = approvals.filter((item) => item.status !== 'pending');

  const pendingTotal = pendingApprovals.reduce((acc, curr) => acc + curr.amount, 0);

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
            Corporate Audit
          </Text>
          <Text className="text-xl font-extrabold tracking-tight" style={{ color: Colors.textPrimary }}>
            Pending Tasks
          </Text>
        </View>

        <View className="flex-row items-center gap-1.5 px-3 py-1.5 rounded-full" style={{ backgroundColor: Colors.border }}>
          <Ionicons name="shield-checkmark" size={14} color={Colors.primary} />
          <Text className="text-xs font-bold" style={{ color: Colors.primary }}>
            Direct Flow
          </Text>
        </View>
      </View>

      {/* Segmented Tab Bar */}
      <View className="px-6 pt-5 pb-3">
        <View 
          className="flex-row p-1 rounded-xl border"
          style={{ backgroundColor: Colors.surface, borderColor: Colors.border }}
        >
          <TouchableOpacity
            onPress={() => setApprovalsTab('pending')}
            activeOpacity={0.8}
            className="flex-1 py-2.5 rounded-lg items-center justify-center flex-row gap-1.5"
            style={{
              backgroundColor: approvalsTab === 'pending' ? Colors.primary : 'transparent',
            }}
          >
            <Text 
              className="text-xs font-bold"
              style={{
                color: approvalsTab === 'pending' ? Colors.textOnPrimary : Colors.textMuted,
              }}
            >
              Queue ({pendingApprovals.length})
            </Text>
          </TouchableOpacity>

          <TouchableOpacity
            onPress={() => setApprovalsTab('history')}
            activeOpacity={0.8}
            className="flex-1 py-2.5 rounded-lg items-center justify-center flex-row gap-1.5"
            style={{
              backgroundColor: approvalsTab === 'history' ? Colors.primary : 'transparent',
            }}
          >
            <Text 
              className="text-xs font-bold"
              style={{
                color: approvalsTab === 'history' ? Colors.textOnPrimary : Colors.textMuted,
              }}
            >
              History ({historyApprovals.length})
            </Text>
          </TouchableOpacity>
        </View>
      </View>

      {/* Aggregate Banner for Pending Queue */}
      {approvalsTab === 'pending' && pendingApprovals.length > 0 && (
        <View className="px-6 mb-2">
          <View 
            className="p-4 rounded-2xl flex-row justify-between items-center border"
            style={{ backgroundColor: Colors.surface, borderColor: Colors.border }}
          >
            <View>
              <Text className="text-xs font-semibold" style={{ color: Colors.textMuted }}>
                Total Pending Value
              </Text>
              <Text className="text-lg font-black tracking-tight" style={{ color: Colors.textPrimary }}>
                KES {pendingTotal.toLocaleString()}
              </Text>
            </View>
            <View className="flex-row items-center gap-1">
              <Ionicons name="information-circle-outline" size={14} color={Colors.textLight} />
              <Text className="text-[10px] font-bold" style={{ color: Colors.textLight }}>
                Swipe to approve
              </Text>
            </View>
          </View>
        </View>
      )}

      {/* Main List */}
      {approvalsTab === 'pending' ? (
        pendingApprovals.length === 0 ? (
          <View className="flex-1 items-center justify-center px-8 gap-3">
            <View 
              className="w-16 h-16 rounded-full items-center justify-center"
              style={{ backgroundColor: Colors.successLight }}
            >
              <Ionicons name="checkmark-done" size={32} color={Colors.success} />
            </View>
            <Text className="text-base font-bold text-center" style={{ color: Colors.textPrimary }}>
              Queue Completed
            </Text>
            <Text className="text-xs text-center leading-relaxed" style={{ color: Colors.textMuted }}>
              No transactions require authorization. Senti AI has pre-verified all recurring operating drafts.
            </Text>
          </View>
        ) : (
          <ScrollView 
            className="flex-1 px-6"
            showsVerticalScrollIndicator={false}
            contentContainerStyle={{ paddingBottom: 30, paddingTop: 10 }}
          >
            {pendingApprovals.map((item) => (
              <SwipeableApprovalItem
                key={item.id}
                item={item}
                onApprove={approveItem}
                onReject={rejectItem}
              />
            ))}
          </ScrollView>
        )
      ) : historyApprovals.length === 0 ? (
        <View className="flex-1 items-center justify-center px-8 gap-2">
          <Ionicons name="folder-open-outline" size={40} color={Colors.textLight} />
          <Text className="text-sm font-semibold" style={{ color: Colors.textMuted }}>
            No Historical Records
          </Text>
          <Text className="text-xs text-center" style={{ color: Colors.textLight }}>
            Your authorized actions will appear here.
          </Text>
        </View>
      ) : (
        <ScrollView 
          className="flex-1 px-6"
          showsVerticalScrollIndicator={false}
          contentContainerStyle={{ paddingBottom: 30, paddingTop: 10 }}
        >
          {historyApprovals.map((item) => (
            <ApprovalCard
              key={item.id}
              item={item}
              onApprove={approveItem}
              onReject={rejectItem}
            />
          ))}
        </ScrollView>
      )}
    </SafeAreaView>
  );
}
