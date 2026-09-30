import React from 'react';
import { View, Text, StyleSheet } from 'react-native';
import { Colors } from '../theme/colors';
import { ActivityEvent } from '../data/staticContent';

interface ActivityItemProps {
  event: ActivityEvent;
}

const typeColorMap: Record<string, string> = {
  finance: Colors.success,
  approval: Colors.warning,
  team: Colors.primary,
  system: Colors.violet,
};

export default function ActivityItem({ event }: ActivityItemProps) {
  const accentColor = typeColorMap[event.type] || Colors.primary;

  return (
    <View style={styles.row}>
      {/* Avatar */}
      <View style={[styles.avatar, { backgroundColor: accentColor + '18' }]}>
        <Text style={[styles.initials, { color: accentColor }]}>{event.initials}</Text>
      </View>

      {/* Content */}
      <View style={styles.content}>
        <Text style={styles.headline} numberOfLines={2}>
          <Text style={styles.userName}>{event.user}</Text>
          {' '}
          <Text style={styles.action}>{event.action}</Text>
        </Text>
        <Text style={styles.detail} numberOfLines={1}>
          {event.detail}
        </Text>
      </View>

      {/* Timestamp */}
      <Text style={styles.time}>{event.time}</Text>
    </View>
  );
}

const styles = StyleSheet.create({
  row: {
    flexDirection: 'row',
    alignItems: 'flex-start',
    paddingVertical: 12,
    gap: 10,
    borderBottomWidth: 1,
    borderBottomColor: Colors.borderLight,
  },
  avatar: {
    width: 36,
    height: 36,
    borderRadius: 10,
    alignItems: 'center',
    justifyContent: 'center',
  },
  initials: {
    fontSize: 12,
    fontWeight: '700',
    letterSpacing: 0.3,
  },
  content: {
    flex: 1,
    gap: 2,
  },
  headline: {
    fontSize: 13,
    lineHeight: 18,
    color: Colors.textPrimary,
  },
  userName: {
    fontWeight: '600',
  },
  action: {
    fontWeight: '400',
    color: Colors.textMuted,
  },
  detail: {
    fontSize: 12,
    color: Colors.textMuted,
    fontWeight: '400',
  },
  time: {
    fontSize: 10,
    color: Colors.textLight,
    fontWeight: '500',
    marginTop: 2,
  },
});
