import { create } from 'zustand';
import { ChatMessage, mockChatMessages } from '../data/mockData';

interface AuthState {
  isAuthenticated: boolean;
  hasCompletedOnboarding: boolean;
  isLoading: boolean;
}

interface AppState extends AuthState {
  chatMessages: ChatMessage[];
  signIn: () => void;
  signOut: () => void;
  completeOnboarding: () => void;
  addChatMessage: (message: Omit<ChatMessage, 'id' | 'timestamp'>) => void;
}

export const useStore = create<AppState>((set, get) => ({
  isAuthenticated: false,
  hasCompletedOnboarding: false,
  isLoading: false,
  chatMessages: mockChatMessages,

  signIn: () => {
    set({ isLoading: true });
    setTimeout(() => {
      set({ isAuthenticated: true, isLoading: false });
    }, 800);
  },

  signOut: () => {
    set({ isAuthenticated: false });
  },

  completeOnboarding: () => {
    set({ hasCompletedOnboarding: true });
  },

  addChatMessage: (message) => {
    const newMessage: ChatMessage = {
      ...message,
      id: `c${Date.now()}`,
      timestamp: new Date().toISOString(),
    };
    set((state) => ({
      chatMessages: [...state.chatMessages, newMessage],
    }));

    if (message.role === 'user') {
      setTimeout(() => {
        const reply: ChatMessage = {
          id: `c${Date.now() + 1}`,
          role: 'assistant',
          content: generateAutoReply(message.content),
          timestamp: new Date().toISOString(),
        };
        set((state) => ({
          chatMessages: [...state.chatMessages, reply],
        }));
      }, 1200);
    }
  },
}));

function generateAutoReply(userMessage: string): string {
  const lower = userMessage.toLowerCase();

  if (lower.includes('save') || lower.includes('saving')) {
    return 'Based on your income of KES 185,000 and current expenses, you could save an additional KES 8,000/month by reducing dining out and optimizing your transport routes. Want me to create a savings plan?';
  }
  if (lower.includes('budget') || lower.includes('spend')) {
    return "Your total spending this month is KES 127,340 — that's 69% of your income. Housing takes the biggest share at 35%. You're on track with most categories except Food & Groceries.";
  }
  if (lower.includes('loan') || lower.includes('borrow')) {
    return 'I can calculate loan options for you. Currently, KCB offers personal loans at 13.5% p.a., Equity at 14.2%, and M-Shwari at 7.35% per month for short-term. What amount are you considering?';
  }
  if (lower.includes('invest') || lower.includes('stock')) {
    return 'For your risk profile, I\'d suggest: 40% in MMFs (currently yielding 10-12% p.a.), 30% in T-Bills (91-day at 16.2%), and 30% in NSE blue chips like Safaricom and Equity. Shall I detail each option?';
  }
  return "I've noted that. Let me analyze your financial data and get back to you with specific recommendations. Is there a particular financial area you'd like me to focus on?";
}
