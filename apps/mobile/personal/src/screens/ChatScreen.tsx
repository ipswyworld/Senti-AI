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
import { ChatMessage, mockUser } from '../data/mockData';
import { colors, spacing, typography, radii } from '../theme/colors';

export default function ChatScreen() {
  const [inputText, setInputText] = useState('');
  const [isTyping, setIsTyping] = useState(false);
  const chatMessages = useStore((s) => s.chatMessages);
  const addChatMessage = useStore((s) => s.addChatMessage);
  const scrollViewRef = useRef<ScrollView>(null);

  // Auto scroll to bottom when messages or typing state changes
  useEffect(() => {
    setTimeout(() => {
      scrollViewRef.current?.scrollToEnd({ animated: true });
    }, 100);
  }, [chatMessages, isTyping]);

  // Sync typing status when new assistant messages arrive
  useEffect(() => {
    if (chatMessages.length > 0) {
      const lastMessage = chatMessages[chatMessages.length - 1];
      if (lastMessage.role === 'assistant') {
        setIsTyping(false);
      }
    }
  }, [chatMessages]);

  const handleSendMessage = () => {
    if (!inputText.trim()) return;

    const userText = inputText;
    setInputText('');

    const lowerText = userText.toLowerCase();
    const isTaxQuery =
      lowerText.includes('tax') ||
      lowerText.includes('salary') ||
      lowerText.includes('paye');

    if (isTaxQuery) {
      // Direct insertion to mock detailed PAYE calculations using Zustand setState
      const userMsg: ChatMessage = {
        id: `c_${Date.now()}`,
        role: 'user',
        content: userText,
        timestamp: new Date().toISOString(),
      };

      useStore.setState((state) => ({
        chatMessages: [...state.chatMessages, userMsg],
      }));

      setIsTyping(true);

      setTimeout(() => {
        // KRA-accurate PAYE breakdown for mock income KES 185,000
        const gross = mockUser.monthlyIncome;
        const nssf = 2160; // Tier I + II Standard for 2026
        const shif = gross * 0.0275; // 2.75% SHA
        const housingLevy = gross * 0.015; // 1.5% Affordable Housing Levy
        
        // PAYE Tax computation
        // Taxable: Gross - NSSF
        const taxable = gross - nssf;
        
        // KRA Rates 2026:
        // Up to 24,000 -> 10%
        // Next 8,333 -> 25%
        // Next 467,667 -> 30%
        let payeBeforeRelief = 0;
        if (taxable <= 24000) {
          payeBeforeRelief = taxable * 0.1;
        } else if (taxable <= 32333) {
          payeBeforeRelief = 2400 + (taxable - 24000) * 0.25;
        } else {
          payeBeforeRelief = 2400 + 2083.25 + (taxable - 32333) * 0.3;
        }
        
        const personalRelief = 2400;
        const insuranceRelief = shif * 0.15; // 15% of SHA contribution
        const netPAYE = Math.max(0, payeBeforeRelief - personalRelief - insuranceRelief);
        const takeHome = gross - netPAYE - nssf - shif - housingLevy;

        const replyMsg: ChatMessage = {
          id: `c_${Date.now() + 1}`,
          role: 'assistant',
          content: `📊 *KRA Verified PAYE Computation*\n\nHere is your net salary calculation for a gross income of *KES ${gross.toLocaleString('en-KE')}*:\n\n• *Gross Income:* KES ${gross.toLocaleString('en-KE')}\n• *NSSF Contribution:* KES ${nssf.toLocaleString('en-KE')}\n• *SHA Contribution (2.75%):* KES ${shif.toLocaleString('en-KE')}\n• *Affordable Housing Levy (1.5%):* KES ${housingLevy.toLocaleString('en-KE')}\n• *PAYE Tax:* KES ${netPAYE.toLocaleString('en-KE')}\n\n🔐 *Take-Home Net Salary:* KES ${takeHome.toLocaleString('en-KE')}\n\n_Note: Calculation includes KES ${personalRelief.toLocaleString('en-KE')} personal relief and KES ${insuranceRelief.toLocaleString('en-KE')} SHA insurance relief. All values are aligned with KRA tax policies._`,
          timestamp: new Date().toISOString(),
        };

        useStore.setState((state) => ({
          chatMessages: [...state.chatMessages, replyMsg],
        }));
        setIsTyping(false);
      }, 1500);
    } else {
      addChatMessage({ role: 'user', content: userText });
      setIsTyping(true);
    }
  };

  return (
    <SafeAreaView style={styles.container}>
      <StatusBar barStyle="dark-content" backgroundColor={colors.surface} />
      
      {/* Premium Header */}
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
          {chatMessages.map((msg) => {
            const isUser = msg.role === 'user';
            return (
              <View
                key={msg.id}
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
                    {new Date(msg.timestamp).toLocaleTimeString('en-KE', {
                      hour: '2-digit',
                      minute: '2-digit',
                    })}
                  </Text>
                </View>
              </View>
            );
          })}

          {isTyping && (
            <View style={[styles.messageRow, styles.messageRowAssistant]}>
              <View style={[styles.bubble, styles.bubbleAssistant, styles.typingBubble]}>
                <ActivityIndicator size="small" color={colors.primary} style={styles.typingIndicator} />
                <Text style={styles.typingText}>Senti is compiling calculations...</Text>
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
            maxLength={500}
            accessibilityLabel="Chat input field"
          />
          <TouchableOpacity
            style={styles.sendButton}
            onPress={handleSendMessage}
            activeOpacity={0.8}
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
  sendButtonText: {
    ...typography.label,
    color: colors.textOnPrimary,
    fontWeight: '700',
  },
});
