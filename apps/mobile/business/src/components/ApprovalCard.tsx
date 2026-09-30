import React from 'react';
import { View, Text, TouchableOpacity, StyleSheet } from 'react-native';
import Ionicons from 'react-native-vector-icons/Ionicons';
import { Colors } from '../theme/colors';
import { ApprovalItem } from '../data/staticContent';

interface ApprovalCardProps {
  item: ApprovalItem;
  onApprove: (id: string) => void;
  onReject: (id: string) => void;
}

const typeIconMap: Record<string, keyof typeof Ionicons.glyphMap> = {
  expense: 'receipt-outline',
  invoice: 'document-text-outline',
  payroll: 'people-outline',
  purchase: 'cart-outline',
  travel: 'airplane-outline',
};

const typeColorMap: Record<string, string> = {
  expense: Colors.warning,
  invoice: Colors.primary,
  payroll: Colors.violet,
  purchase: Colors.success,
  travel: Colors.info,
};

const priorityBadge: Record<string, { bg: string; text: string; label: string }> = {
  high: { bg: Colors.dangerLight, text: Colors.danger, label: 'High' },
  medium: { bg: Colors.warningLight, text: Colors.warning, label: 'Med' },
  low: { bg: Colors.borderLight, text: Colors.textMuted, label: 'Low' },
};

function formatCurrency(amount: number): string {
  if (amount >= 1000000) {
    return `KES ${(amount / 1000000).toFixed(1)}M`;
  }
  return `KES ${amount.toLocaleString()}`;
}

function formatDate(dateStr: string): string {
  const date = new Date(dateStr);
  const day = date.getDate();
  const months = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'];
  return `${day} ${months[date.getMonth()]}`;
}

export default function ApprovalCard({ item, onApprove, onReject }: ApprovalCardProps) {
  const typeColor = typeColorMap[item.type] || Colors.primary;
  const priority = priorityBadge[item.priority];
  const isPending = item.status === 'pending';

  return (
    <View style={styles.outerShell}>
      <View style={styles.innerCore}>
        {/* Header row */}
        <View style={styles.headerRow}>
          <View style={[styles.typeIcon, { backgroundColor: typeColor + '14' }]}>
            <Ionicons
              name={typeIconMap[item.type] || 'document-outline'}
              size={18}
              color={typeColor}
            />
          </View>

          <View style={styles.headerText}>
            <Text style={styles.requester} numberOfLines={1}>
              {item.requester}
            </Text>
            <Text style={styles.role}>{item.requesterRole}</Text>
          </View>

          <View style={[styles.priorityBadge, { backgroundColor: priority.bg }]}>
            <Text style={[styles.priorityText, { color: priority.text }]}>
              {priority.label}
            </Text>
          </View>
        </View>

        {/* Description */}
        <Text style={styles.description} numberOfLines={2}>
          {item.description}
        </Text>

        {/* Amount + date row */}
        <View style={styles.metaRow}>
          <Text style={styles.amount}>{formatCurrency(item.amount)}</Text>
          <View style={styles.metaRight}>
            <Text style={styles.department}>{item.department}</Text>
            <Text style={styles.dateSep}>·</Text>
            <Text style={styles.date}>{formatDate(item.date)}</Text>
          </View>
        </View>

        {/* Action buttons — only for pending */}
        {isPending && (
          <View style={styles.actions}>
            <TouchableOpacity
              style={styles.rejectBtn}
              onPress={() => onReject(item.id)}
              activeOpacity={0.7}
              accessibilityLabel={`Reject ${item.requester}'s request`}
            >
              <Ionicons name="close" size={16} color={Colors.danger} />
              <Text style={styles.rejectText}>Reject</Text>
            </TouchableOpacity>

            <TouchableOpacity
              style={styles.approveBtn}
              onPress={() => onApprove(item.id)}
              activeOpacity={0.7}
              accessibilityLabel={`Approve ${item.requester}'s request`}
            >
              <Ionicons name="checkmark" size={16} color={Colors.textOnPrimary} />
              <Text style={styles.approveText}>Approve</Text>
            </TouchableOpacity>
          </View>
        )}

        {/* Status badge for non-pending */}
        {!isPending && (
          <View style={styles.statusRow}>
            <View
              style={[
                styles.statusBadge,
                {
                  backgroundColor:
                    item.status === 'approved' ? Colors.successLight : Colors.dangerLight,
                },
              ]}
            >
              <Ionicons
                name={item.status === 'approved' ? 'checkmark-circle' : 'close-circle'}
                size={14}
                color={item.status === 'approved' ? Colors.success : Colors.danger}
              />
              <Text
                style={[
                  styles.statusText,
                  {
                    color: item.status === 'approved' ? Colors.success : Colors.danger,
                  },
                ]}
              >
                {item.status === 'approved' ? 'Approved' : 'Rejected'}
              </Text>
            </View>
          </View>
        )}
      </View>
    </View>
  );
}

const styles = StyleSheet.create({
  outerShell: {
    backgroundColor: Colors.border,
    borderRadius: 14,
    padding: 1,
    marginBottom: 10,
  },
  innerCore: {
    backgroundColor: Colors.surface,
    borderRadius: 13,
    padding: 14,
    gap: 10,
  },
  headerRow: {
    flexDirection: 'row',
    alignItems: 'center',
    gap: 10,
  },
  typeIcon: {
    width: 38,
    height: 38,
    borderRadius: 10,
    alignItems: 'center',
    justifyContent: 'center',
  },
  headerText: {
    flex: 1,
  },
  requester: {
    fontSize: 14,
    fontWeight: '600',
    color: Colors.textPrimary,
  },
  role: {
    fontSize: 11,
    color: Colors.textMuted,
    marginTop: 1,
  },
  priorityBadge: {
    paddingHorizontal: 8,
    paddingVertical: 3,
    borderRadius: 6,
  },
  priorityText: {
    fontSize: 10,
    fontWeight: '700',
    letterSpacing: 0.3,
  },
  description: {
    fontSize: 13,
    color: Colors.textPrimary,
    lineHeight: 18,
    fontWeight: '400',
  },
  metaRow: {
    flexDirection: 'row',
    alignItems: 'center',
    justifyContent: 'space-between',
  },
  amount: {
    fontSize: 16,
    fontWeight: '700',
    color: Colors.textPrimary,
    letterSpacing: -0.3,
  },
  metaRight: {
    flexDirection: 'row',
    alignItems: 'center',
    gap: 4,
  },
  department: {
    fontSize: 11,
    color: Colors.textMuted,
    fontWeight: '500',
  },
  dateSep: {
    fontSize: 11,
    color: Colors.textLight,
  },
  date: {
    fontSize: 11,
    color: Colors.textLight,
  },
  actions: {
    flexDirection: 'row',
    gap: 8,
    marginTop: 2,
  },
  rejectBtn: {
    flex: 1,
    flexDirection: 'row',
    alignItems: 'center',
    justifyContent: 'center',
    gap: 5,
    paddingVertical: 10,
    borderRadius: 10,
    backgroundColor: Colors.dangerLight,
  },
  rejectText: {
    fontSize: 13,
    fontWeight: '600',
    color: Colors.danger,
  },
  approveBtn: {
    flex: 1,
    flexDirection: 'row',
    alignItems: 'center',
    justifyContent: 'center',
    gap: 5,
    paddingVertical: 10,
    borderRadius: 10,
    backgroundColor: Colors.primary,
  },
  approveText: {
    fontSize: 13,
    fontWeight: '600',
    color: Colors.textOnPrimary,
  },
  statusRow: {
    alignItems: 'flex-start',
    marginTop: 2,
  },
  statusBadge: {
    flexDirection: 'row',
    alignItems: 'center',
    gap: 4,
    paddingHorizontal: 10,
    paddingVertical: 5,
    borderRadius: 8,
  },
  statusText: {
    fontSize: 12,
    fontWeight: '600',
  },
});
