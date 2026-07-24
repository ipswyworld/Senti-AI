// Real chat screen. The previous version's "tax query" branch hardcoded
// a full fake PAYE breakdown (fabricated NSSF/SHIF/housing-levy numbers
// against a fake mockUser.monthlyIncome) directly into Zustand state,
// bypassing even the store's own (already fake) generateAutoReply().
// Both fabrication paths are gone - every message now goes through
// useStore().sendMessage(), a real call to POST /api/v2/chat/message.
import React, { useState, useRef, useEffect } from 'react';
import {
  View,
  Text,
  TextInput,
  TouchableOpacity,
  ScrollView,
  KeyboardAvoidingView,
  Platform,
  SafeAreaView,
  StatusBar,
  StyleSheet,
  ActivityIndicator,
} from 'react-native';
import { useStore } from '../store/useStore';
import { subscribeToThread } from '../lib/threadSocket';
import { colors, spacing, typography, radii } from '../theme/colors';

export default function ChatScreen() {
  const [inputText, setInputText] = useState('');
  const [sending, setSending] = useState(false);
  const chatMessages = useStore((s) => s.chatMessages);
  const chatLoading = useStore((s) => s.chatLoading);
  const sendMessage = useStore((s) => s.sendMessage);
  const activeThreadId = useStore((s) => s.activeThreadId);
  const receiveLiveMessage = useStore((s) => s.receiveLiveMessage);
  const scrollViewRef = useRef<ScrollView>(null);

  useEffect(() => {
    setTimeout(() => {
      scrollViewRef.current?.scrollToEnd({ animated: true });
    }, 100);
  }, [chatMessages, sending]);

  // Real cross-device sync: reopens the thread-scoped socket whenever
  // the active thread changes (same reconnect-per-thread behavior as
  // apps/web/personal/src/pages/Chat.jsx), so a message that lands in
  // this thread from another signed-in device appears live instead of
  // only on the next manual reload.
  useEffect(() => {
    if (!activeThreadId) return undefined;
    const unsubscribe = subscribeToThread(activeThreadId, (payload) => {
      receiveLiveMessage(payload);
    });
    return unsubscribe;
  }, [activeThreadId, receiveLiveMessage]);

  const handleSendMessage = async () => {
    if (!inputText.trim() || sending) return;
    const text = inputText;
    setInputText('');
    setSending(true);
    try {
      await sendMessage(text);
    } finally {
      setSending(false);
    }
  };

  return (
    <SafeAreaView style={styles.container}>
      <StatusBar barStyle="dark-content" backgroundColor={colors.surface} />

      <View style={styles.header}>
        <View style={styles.headerMeta}>
          <View style={styles.logoBadge}>
            <Text style={styles.logoBadgeText}>S</Text>
          </View>
          <View>
            <Text style={styles.headerTitle}>Senti Financial Advisor</Text>
            <View style={styles.statusRow}>
              <View style={styles.onlineIndicator} />
              <Text style={styles.statusText}>AI Financial Assistant</Text>
            </View>
          </View>
        </View>
      </View>

      <KeyboardAvoidingView
        behavior={Platform.OS === 'ios' ? 'padding' : 'height'}
        style={styles.flex}
        keyboardVerticalOffset={Platform.OS === 'ios' ? 0 : 20}
      >
        <ScrollView
          ref={scrollViewRef}
          style={styles.chatArea}
          contentContainerStyle={styles.chatContent}
          showsVerticalScrollIndicator={false}
        >
          {chatLoading && (
            <View style={styles.centerState}>
              <ActivityIndicator color={colors.primary} />
            </View>
          )}

          {!chatLoading && chatMessages.length === 0 && (
            <View style={styles.centerState}>
              <Text style={styles.emptyText}>
                Ask Senti about your budget, a loan, or how much PAYE tax you'd pay on a salary.
              </Text>
            </View>
          )}

          {chatMessages.map((msg) => {
            const isUser = msg.role === 'user';
            return (
              <View
                key={msg.message_id}
                style={[
                  styles.messageRow,
                  isUser ? styles.messageRowUser : styles.messageRowAssistant,
                ]}
              >
                <View
                  style={[
                    styles.bubble,
                    isUser ? styles.bubbleUser : styles.bubbleAssistant,
                  ]}
                >
                  <Text
                    style={[
                      styles.bubbleText,
                      isUser ? styles.bubbleTextUser : styles.bubbleTextAssistant,
                    ]}
                  >
                    {msg.content}
                  </Text>
                  <Text
                    style={[
                      styles.timestamp,
                      isUser ? styles.timestampUser : styles.timestampAssistant,
                    ]}
                  >
                    {new Date(msg.created_at).toLocaleTimeString('en-KE', {
                      hour: '2-digit',
                      minute: '2-digit',
                    })}
                  </Text>
                </View>
              </View>
            );
          })}

          {sending && (
            <View style={[styles.messageRow, styles.messageRowAssistant]}>
              <View style={[styles.bubble, styles.bubbleAssistant, styles.typingBubble]}>
                <ActivityIndicator size="small" color={colors.primary} style={styles.typingIndicator} />
                <Text style={styles.typingText}>Senti is thinking...</Text>
              </View>
            </View>
          )}
        </ScrollView>

        {/* Input Bar */}
        <View style={styles.inputBar}>
          <TextInput
            style={styles.textInput}
            value={inputText}
            onChangeText={setInputText}
            placeholder="Ask about your budget, loans, or PAYE tax..."
            placeholderTextColor={colors.textSecondary + '70'}
            multiline
            maxLength={2000}
            accessibilityLabel="Chat input field"
          />
          <TouchableOpacity
            style={[styles.sendButton, sending && styles.sendButtonDisabled]}
            onPress={handleSendMessage}
            activeOpacity={0.8}
            disabled={sending}
            accessibilityLabel="Send message"
          >
            <Text style={styles.sendButtonText}>Send</Text>
          </TouchableOpacity>
        </View>
      </KeyboardAvoidingView>
    </SafeAreaView>
  );
}

const styles = StyleSheet.create({
  container: {
    flex: 1,
    backgroundColor: colors.background,
  },
  flex: {
    flex: 1,
  },
  header: {
    paddingHorizontal: spacing.lg,
    paddingVertical: spacing.md,
    backgroundColor: colors.surface,
    borderBottomWidth: 1.5,
    borderBottomColor: colors.borderLight,
    shadowColor: colors.shadow,
    shadowOffset: { width: 0, height: 2 },
    shadowOpacity: 0.5,
    shadowRadius: 6,
    elevation: 3,
  },
  headerMeta: {
    flexDirection: 'row',
    alignItems: 'center',
  },
  logoBadge: {
    width: 40,
    height: 40,
    borderRadius: radii.md,
    backgroundColor: colors.primary,
    justifyContent: 'center',
    alignItems: 'center',
    marginRight: spacing.md,
  },
  logoBadgeText: {
    ...typography.headingLg,
    color: colors.textOnPrimary,
  },
  headerTitle: {
    ...typography.headingMd,
    color: colors.text,
  },
  statusRow: {
    flexDirection: 'row',
    alignItems: 'center',
    marginTop: 2,
  },
  onlineIndicator: {
    width: 6,
    height: 6,
    borderRadius: 3,
    backgroundColor: colors.success,
    marginRight: 6,
  },
  statusText: {
    ...typography.caption,
    color: colors.textSecondary,
    opacity: 0.8,
  },
  chatArea: {
    flex: 1,
  },
  chatContent: {
    paddingHorizontal: spacing.lg,
    paddingVertical: spacing.xl,
    paddingBottom: spacing['4xl'],
  },
  centerState: {
    paddingVertical: spacing['4xl'],
    paddingHorizontal: spacing.xl,
    alignItems: 'center',
  },
  emptyText: {
    ...typography.bodyMd,
    color: colors.textSecondary,
    textAlign: 'center',
    opacity: 0.7,
  },
  messageRow: {
    flexDirection: 'row',
    marginVertical: spacing.sm,
    width: '100%',
  },
  messageRowUser: {
    justifyContent: 'flex-end',
  },
  messageRowAssistant: {
    justifyContent: 'flex-start',
  },
  bubble: {
    maxWidth: '82%',
    borderRadius: radii.lg,
    paddingHorizontal: spacing.lg,
    paddingVertical: spacing.md,
    shadowColor: colors.shadow,
    shadowOffset: { width: 0, height: 2 },
    shadowOpacity: 0.5,
    shadowRadius: 6,
    elevation: 2,
  },
  bubbleUser: {
    backgroundColor: colors.primary,
    borderTopRightRadius: spacing.xs,
  },
  bubbleAssistant: {
    backgroundColor: colors.surface,
    borderTopLeftRadius: spacing.xs,
    borderWidth: 1,
    borderColor: colors.borderLight,
  },
  typingBubble: {
    flexDirection: 'row',
    alignItems: 'center',
  },
  typingIndicator: {
    marginRight: spacing.sm,
  },
  typingText: {
    ...typography.bodySm,
    color: colors.textSecondary,
    fontStyle: 'italic',
  },
  bubbleText: {
    ...typography.bodyMd,
    lineHeight: 20,
  },
  bubbleTextUser: {
    color: colors.textOnPrimary,
  },
  bubbleTextAssistant: {
    color: colors.text,
  },
  timestamp: {
    ...typography.caption,
    fontSize: 10,
    marginTop: spacing.xs,
    alignSelf: 'flex-end',
    opacity: 0.6,
  },
  timestampUser: {
    color: colors.textOnPrimary,
  },
  timestampAssistant: {
    color: colors.textSecondary,
  },
  inputBar: {
    flexDirection: 'row',
    alignItems: 'center',
    paddingHorizontal: spacing.md,
    paddingVertical: spacing.md,
    backgroundColor: colors.surface,
    borderTopWidth: 1.5,
    borderTopColor: colors.borderLight,
  },
  textInput: {
    flex: 1,
    backgroundColor: colors.inputBg,
    borderRadius: radii.md,
    borderWidth: 1.2,
    borderColor: colors.border,
    paddingHorizontal: spacing.lg,
    paddingVertical: Platform.OS === 'ios' ? spacing.md : spacing.sm,
    ...typography.bodyMd,
    color: colors.text,
    maxHeight: 100,
    marginRight: spacing.md,
  },
  sendButton: {
    backgroundColor: colors.primary,
    borderRadius: radii.full,
    paddingHorizontal: spacing.xl,
    paddingVertical: spacing.md,
    justifyContent: 'center',
    alignItems: 'center',
  },
  sendButtonDisabled: {
    opacity: 0.5,
  },
  sendButtonText: {
    ...typography.label,
    color: colors.textOnPrimary,
    fontWeight: '700',
  },
});
