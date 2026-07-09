// frontend/apps/superadmin/src/types/index.ts

// ── AUTH ─────────────────────────────────────────────────────
export interface AuthUser {
  user_id:     string;
  employee_id: string;
  work_email:  string;
  display_name:string;
  role:        string;
  roles:       string[];
  mfa_enabled: boolean;
  last_login_at:string | null;
}

export interface AuthState {
  user:    AuthUser | null;
  token:   string | null;
  loading: boolean;
}

// ── NODES ────────────────────────────────────────────────────
export interface ServiceStatus {
  name:       string;
  port:       number;
  healthy:    boolean;
  latency_ms: number;
}

export interface Node {
  node_id:      string;
  role:         string;
  provider_type:string;
  online:       boolean;
  last_seen_s:  number;
  cpu_percent:  number;
  mem_percent:  number;
  disk_percent: number;
  mem_used:     number;
  mem_total:    number;
  services:     ServiceStatus[];
  timestamp:    string;
}

// ── TENANTS ──────────────────────────────────────────────────
export interface Tenant {
  tenant_id:      string;
  name:           string;
  tier:           'personal' | 'business' | 'institutional';
  status:         'active' | 'suspended' | 'churned' | 'trial';
  mrr_kes:        number;
  user_count:     number;
  api_calls_today:number;
  storage_mb:     number;
  created_at:     string;
  suspended_at:   string | null;
  domain:         string | null;
  country:        string;
  industry:       string | null;
}

export interface TenantDetail extends Tenant {
  users:           User[];
  subscriptions:   Subscription[];
  portal_config:   Record<string, any>;
  branding:        Record<string, any>;
  marketplace_items:string[];
  compliance_status:string;
  last_activity_at: string;
  billing_history:  BillingRecord[];
  resource_usage:   Record<string, number>;
}

// ── USERS ────────────────────────────────────────────────────
export interface User {
  user_id:      string;
  hashed_profile:string;
  display_name: string;
  email:        string | null;
  tier:         string;
  tenant_id:    string;
  tenant_name:  string;
  status:       'active' | 'suspended' | 'banned';
  mfa_enabled:  boolean;
  created_at:   string;
  last_login_at:string | null;
  api_calls_today:number;
  consent_given:boolean;
}

// ── TEAM MEMBERS ─────────────────────────────────────────────
export interface TeamMember {
  user_id:      string;
  employee_id:  string;
  work_email:   string;
  display_name: string;
  department:   string;
  job_title:    string;
  status:       'active' | 'suspended' | 'offboarded';
  mfa_enabled:  boolean;
  last_login_at:string | null;
  roles:        { role_key: string; display_name: string; category: string }[];
}

// ── ROLES ────────────────────────────────────────────────────
export interface PlatformRole {
  role_id:          string;
  role_key:         string;
  display_name:     string;
  description:      string;
  category:         string;
  risk_level:       'low' | 'medium' | 'high' | 'critical';
  requires_mfa:     boolean;
  requires_approval:boolean;
  nav_sections:     string[];
  allowed_actions:  string[];
}

// ── SUBSCRIPTIONS & BILLING ──────────────────────────────────
export interface Subscription {
  subscription_id:string;
  tenant_id:      string;
  tenant_name:    string;
  tier:           string;
  status:         'active' | 'cancelled' | 'past_due' | 'trialing' | 'paused';
  amount_kes:     number;
  billing_cycle:  'monthly' | 'annual';
  current_period_end:string;
  payment_method: 'mpesa' | 'card' | 'bank';
  created_at:     string;
  cancelled_at:   string | null;
}

export interface BillingRecord {
  invoice_id: string;
  amount_kes: number;
  status:     'paid' | 'pending' | 'failed' | 'refunded';
  paid_at:    string | null;
  period:     string;
}

export interface RevenueMetrics {
  mrr_kes:          number;
  arr_kes:          number;
  mrr_growth_pct:   number;
  active_subs:      number;
  churned_subs:     number;
  churn_rate_pct:   number;
  avg_revenue_per_tenant:number;
  total_tenants:    number;
}

// ── SERVICE HEALTH ───────────────────────────────────────────
export interface ServiceHealth {
  name:         string;
  port:         number;
  status:       'healthy' | 'degraded' | 'down' | 'unknown';
  latency_p50:  number;
  latency_p95:  number;
  latency_p99:  number;
  error_rate:   number;
  uptime_pct:   number;
  requests_min: number;
  last_checked: string;
  node:         string;
}

export interface SystemHealth {
  overall_score:    number;
  services:         ServiceHealth[];
  db_connections:   number;
  db_query_p95_ms:  number;
  redis_memory_pct: number;
  redis_hit_rate:   number;
  kafka_lag:        Record<string, number>;
  cert_expiring:    number;
  active_incidents: number;
  last_deploy_at:   string;
}

// ── INCIDENTS ────────────────────────────────────────────────
export type IncidentSeverity = 'P0' | 'P1' | 'P2' | 'P3';
export type IncidentStatus = 'open' | 'acknowledged' | 'investigating' | 'mitigated' | 'resolved';

export interface Incident {
  incident_id:  string;
  title:        string;
  description:  string;
  severity:     IncidentSeverity;
  status:       IncidentStatus;
  affected_services:string[];
  created_at:   string;
  acknowledged_at:string | null;
  resolved_at:  string | null;
  created_by:   string;
  assigned_to:  string | null;
  timeline:     { ts: string; actor: string; action: string; note: string }[];
}

// ── SECURITY ─────────────────────────────────────────────────
export interface SecurityEvent {
  event_id:   string;
  tenant_id:  string | null;
  user_id:    string | null;
  event_type: string;
  severity:   'low' | 'medium' | 'high' | 'critical';
  source_ip:  string | null;
  endpoint:   string | null;
  method:     string | null;
  details:    Record<string, any>;
  trace_id:   string | null;
  created_at: string;
}

export interface ActiveSession {
  session_id:  string;
  user_id:     string;
  display_name:string;
  tenant_id:   string;
  ip_address:  string;
  user_agent:  string;
  created_at:  string;
  expires_at:  string;
  is_mfa:      boolean;
}

export interface Certificate {
  cert_id:      string;
  service_name: string;
  common_name:  string;
  fingerprint:  string;
  issued_at:    string;
  expires_at:   string;
  days_left:    number;
  revoked:      boolean;
}

// ── COMPLIANCE ───────────────────────────────────────────────
export interface ComplianceStatus {
  cbk_status:       'compliant' | 'review_needed' | 'non_compliant';
  dpa_status:       'compliant' | 'review_needed' | 'non_compliant';
  aml_hits_pending: number;
  consent_rate_pct: number;
  legal_holds_active:number;
  retention_due:    number;
  last_audit_date:  string | null;
  evidence_items:   number;
}

// ── CONSENT RECORDS ──────────────────────────────────────────
export interface ConsentRecord {
  consent_id:  string;
  tenant_id:   string;
  user_id:     string;
  consent_type:string;
  version:     string;
  granted:     boolean;
  granted_at:  string;
  revoked_at:  string | null;
  ip_address:  string | null;
}

// ── LEGAL HOLDS ──────────────────────────────────────────────
export interface LegalHold {
  hold_id:       string;
  tenant_id:     string;
  name:          string;
  description:   string;
  status:        'active' | 'released';
  placed_by:     string;
  placed_at:     string;
  released_at:   string | null;
  legal_reference:string | null;
  scope:         Record<string, any>;
}

// ── RETENTION POLICY ─────────────────────────────────────────
export interface RetentionPolicy {
  policy_id:     string;
  tenant_id:     string;
  entity_type:   string;
  retention_days:number;
  action:        'delete' | 'anonymize' | 'archive';
  is_active:     boolean;
}

// ── APPROVALS ────────────────────────────────────────────────
export interface ApprovalRequest {
  request_id:    string;
  tenant_id:     string;
  operation_type:string;
  source_id:     string | null;
  requested_by:  string;
  requested_at:  string;
  status:        'pending' | 'approved' | 'rejected' | 'expired' | 'consumed';
  expires_at:    string;
  operation_data:Record<string, any>;
  approved_by:   string | null;
  approved_at:   string | null;
}

// ── FEATURE FLAGS ────────────────────────────────────────────
export interface FeatureFlag {
  flag_id:        string;
  key:            string;
  name:           string;
  description:    string;
  enabled_global: boolean;
  rollout_percent:number;
  tenant_overrides:Record<string, boolean>;
  tier_overrides: Record<string, boolean>;
  updated_by:     string | null;
  updated_at:     string;
}

// ── PROVIDERS ────────────────────────────────────────────────
export interface CloudProvider {
  provider_id:  string;
  name:         string;
  provider_type:string;
  region:       string;
  status:       'active' | 'pending' | 'error' | 'disconnected';
  node_count:   number;
  cost_today_usd:number;
  cost_mtd_usd: number;
  last_synced_at:string | null;
}

// ── ERP ──────────────────────────────────────────────────────
export interface ERPConnection {
  connection_id:  string;
  tenant_id:      string;
  tenant_name:    string;
  erp_type:       string;
  display_name:   string;
  status:         string;
  erp_org_name:   string | null;
  last_sync_at:   string | null;
  last_sync_status:string | null;
  total_records_synced:number;
  conflicts_pending:number;
  last_error:     string | null;
}

// ── PAYMENTS ─────────────────────────────────────────────────
export interface PaymentTransaction {
  transaction_id:string;
  tenant_id:      string;
  tenant_name:    string;
  amount_kes:     number;
  method:         'mpesa' | 'card' | 'bank';
  status:         'completed' | 'pending' | 'failed' | 'refunded';
  reference:      string | null;
  mpesa_receipt:  string | null;
  created_at:     string;
}

// ── MARKETS ──────────────────────────────────────────────────
export interface MarketsStatus {
  service_status:   'running' | 'degraded' | 'down';
  instruments_count:number;
  data_sources:     { name: string; healthy: boolean; last_success: string | null }[];
  last_price_update:string | null;
  active_backtests: number;
  watchlists_count: number;
  signals_today:    number;
}

// ── DOCGEN ───────────────────────────────────────────────────
export interface DocGenJob {
  job_id:      string;
  tenant_id:   string;
  doc_type:    string;
  status:      'pending' | 'processing' | 'completed' | 'failed';
  created_at:  string;
  completed_at:string | null;
  file_size_kb:number | null;
  error:       string | null;
}

// ── KAFKA ────────────────────────────────────────────────────
export interface KafkaTopic {
  name:             string;
  partitions:       number;
  replication:      number;
  messages_total:   number;
  bytes_total:      number;
  retention_hours:  number;
}

export interface KafkaConsumerGroup {
  group_id:     string;
  topic:        string;
  total_lag:    number;
  members:      number;
  state:        string;
}

// ── NOTIFICATIONS ────────────────────────────────────────────
export interface NotificationLog {
  notification_id:string;
  tenant_id:      string;
  user_id:        string | null;
  channel:        'email' | 'sms' | 'push' | 'telegram' | 'slack';
  title:          string;
  status:         'sent' | 'failed' | 'pending' | 'bounced';
  sent_at:        string | null;
  error:          string | null;
}

// ── SCHEDULED JOBS ───────────────────────────────────────────
export interface ScheduledJob {
  job_id:    string;
  name:      string;
  schedule:  string;
  status:    'active' | 'disabled' | 'running' | 'error';
  last_run_at:string | null;
  last_run_status:'ok' | 'error' | 'running' | null;
  last_duration_ms:number | null;
  next_run_at:  string | null;
  error_message:string | null;
}

// ── SYSTEM CONFIG ────────────────────────────────────────────
export interface SystemConfig {
  key:         string;
  value:       string;
  description: string;
  is_secret:   boolean;
  category:    string;
  updated_at:  string;
}

// ── AUDIT ────────────────────────────────────────────────────
export interface AuditEntry {
  entry_id:   string;
  tenant_id:  string;
  user_id:    string | null;
  action:     string;
  resource:   string;
  resource_id:string;
  ip_address: string | null;
  created_at: string;
  prev_hash:  string;
  entry_hash: string;
}

// ── WORKFLOWS ────────────────────────────────────────────────
export interface WorkflowRule {
  rule_id:    string;
  tenant_id:  string;
  name:       string;
  trigger:    string;
  conditions: Record<string, any>;
  actions:    Record<string, any>[];
  is_active:  boolean;
  created_at: string;
}

// ── API RESPONSE WRAPPER ─────────────────────────────────────
export interface ApiResponse<T> {
  data?:    T;
  error?:   string;
  message?: string;
  total?:   number;
  page?:    number;
  limit?:   number;
}

// ── TABLE COLUMN DEFINITION ──────────────────────────────────
export type ColumnType = 'text' | 'badge' | 'date' | 'number' | 'currency' |
                         'boolean' | 'actions' | 'tags' | 'progress' | 'link';

export interface TableColumn<T = any> {
  key:       keyof T | string;
  header:    string;
  type?:     ColumnType;
  sortable?: boolean;
  width?:    string;
  render?:   (value: any, row: T) => React.ReactNode;
  badgeMap?: Record<string, { label: string; variant?: string }>;
}

export interface TableAction<T = any> {
  label:    string;
  icon?:    string;
  variant?: 'primary' | 'danger' | 'ghost';
  onClick:  (row: T) => void;
  hidden?:  (row: T) => boolean;
}

export interface PaginationState {
  page:  number;
  limit: number;
  total: number;
}
