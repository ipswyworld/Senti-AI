// Shapes returned by core/api for the personal tier. Each one mirrors a Rust response struct; the module is named
// beside it. Optional fields are Rust Options, which arrive as null or are left out.
import type { UIBlock } from '../../../../ui/web/types';

export type { UIBlock };

// api/handlers/auth.rs
export interface AuthResponse {
  token: string;
  user_hash: string;
  tier: string;
  expires_in: number;
}

export interface Me {
  user_hash_prefix: string;
  tier: string;
  mode: string;
  tenant_id?: string | null;
  expires_in_secs: number;
  name_display?: string | null;
  member_since?: string | null;
}

export interface SignupProofFields {
  website?: string;
  turnstile_token?: string;
}

// api/handlers/chat.rs
export interface Thread {
  thread_id: string;
  title?: string | null;
  thread_type?: string;
  status?: string;
  message_count?: number;
  last_active_at: string;
  created_at?: string;
}

export interface ChatMessage {
  message_id: string;
  role: string;
  content: string;
  intent?: string | null;
  fee_used?: boolean;
  latency_ms?: number | null;
  response_type?: string;
  created_at?: string;
  blocks?: UIBlock[] | null;
}

export interface ThreadDetail extends Thread {
  context_summary?: string | null;
  messages: ChatMessage[];
}

// The reply to a send, edit or regenerate. Its text is in `response`, unlike a stored message; api.ts replyToMessage
// turns it into a ChatMessage.
export interface SendMessageResponse {
  message_id: string;
  thread_id: string;
  response: string;
  fee_used: boolean;
  response_type: string;
  latency_ms: number;
  trust_assessment: {
    hallucination_risk: string;
    grounded_by_fee: boolean;
    source_count: number;
    summary: string;
  };
  blocks?: UIBlock[] | null;
}

// api/handlers/query.rs
export interface QueryResponse {
  request_id: string;
  response: string;
  response_type: string;
  fee_used: boolean;
  language: string;
  latency_ms: number;
}

// me.rs
export interface ChatSearchHit {
  thread_id: string;
  title?: string | null;
  snippet: string;
  matched_in: string;
}

export interface MemoryFields {
  monthly_income_kes?: number | null;
  employment_type?: string | null;
  language_preference?: string | null;
  risk_tolerance?: string | null;
  primary_goal?: string | null;
}

export interface Memory extends MemoryFields {
  domain_facts?: Record<string, unknown> | null;
  updated_at?: string | null;
}

export interface Session {
  session_id: string;
  login_method?: string | null;
  login_ip?: string | null;
  login_user_agent?: string | null;
  created_at: string;
  last_active_at?: string | null;
  is_current: boolean;
}

export interface Passkey {
  credential_id: string;
  device_name?: string | null;
  created_at: string;
  last_used_at?: string | null;
}

export interface NotificationPref {
  channel_type: string;
  event_type: string;
  enabled: boolean;
}

export type Direction = 'expense' | 'income';

export interface NewTransaction {
  amount_kes: number;
  direction?: Direction;
  category?: string;
  description?: string;
  occurred_at?: string;
}

export interface Transaction {
  transaction_id: string;
  amount_kes: number;
  direction: Direction;
  category: string;
  description?: string | null;
  source: string;
  occurred_at: string;
}

export interface TransactionSummary {
  month_total_expense_kes: number;
  month_total_income_kes: number;
  by_category: { category: string; total_kes: number }[];
}

// notification_center.rs
export interface NotificationGroup {
  group_key: string;
  notification_type: string;
  title: string;
  latest_body: string;
  count: number;
  max_priority: string | number;
  latest_at: string;
  all_read: boolean;
  member_ids: string[];
}

// brain/shujaa/ml_workers/currency_worker.py sends to_amount; models/senti_ml/currency/main.py sends converted.
export interface CurrencyConversion {
  to_amount?: number;
  converted?: number;
  rate?: number;
  error?: string;
}

// models/senti_ml/business/ocr_engine.py
export interface OcrResult {
  ocr_id: string;
  status: string;
  confidence: number;
  extracted?: { vendor?: string | null; total_amount?: number | null } & Record<string, unknown>;
  auto_booked: boolean;
}
