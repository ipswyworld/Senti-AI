export interface Role {
  key: string;
  name: string;
  category: 'leadership' | 'product_business' | 'engineering' | 'data_ml' | 'security_governance' | 'customer_support' | 'finance' | 'hr' | 'system';
  description: string;
  riskLevel: 'critical' | 'high' | 'medium' | 'low';
  canOnboard: boolean;
  workstation: string;
  requiresApproval: boolean;
}

export const ROLE_CATEGORIES = [
  { key: 'leadership', label: 'Leadership' },
  { key: 'product_business', label: 'Product & Business' },
  { key: 'engineering', label: 'Engineering & DevOps' },
  { key: 'data_ml', label: 'Data & ML Engineering' },
  { key: 'security_governance', label: 'Security & Governance' },
  { key: 'customer_support', label: 'Customer Support' },
  { key: 'finance', label: 'Finance & Billing' },
  { key: 'hr', label: 'Human Resources' },
  { key: 'system', label: 'System Integration' }
] as const;

export const ROLES: Role[] = [
  {
    key: 'superadmin',
    name: 'Super Administrator',
    category: 'leadership',
    description: 'Full global system governance, policy creation, and system break-glass control.',
    riskLevel: 'critical',
    canOnboard: true,
    workstation: 'superadmin',
    requiresApproval: true
  },
  {
    key: 'org_admin',
    name: 'Organization Administrator',
    category: 'leadership',
    description: 'Manages company-wide organization units, standard policies, and standard users.',
    riskLevel: 'high',
    canOnboard: true,
    workstation: 'org_admin',
    requiresApproval: true
  },
  {
    key: 'ceo',
    name: 'Chief Executive Officer',
    category: 'leadership',
    description: 'Executive dashboard access, business metrics, and high-level approval authority.',
    riskLevel: 'high',
    canOnboard: false,
    workstation: 'ceo',
    requiresApproval: true
  },
  {
    key: 'cto',
    name: 'Chief Technology Officer',
    category: 'leadership',
    description: 'System health, infrastructure architecture, deployments, and model registry management.',
    riskLevel: 'high',
    canOnboard: false,
    workstation: 'cto',
    requiresApproval: true
  },
  {
    key: 'cfo',
    name: 'Chief Financial Officer',
    category: 'leadership',
    description: 'Revenue tracking, cost dashboards, invoicing, and high-risk payment approval.',
    riskLevel: 'high',
    canOnboard: false,
    workstation: 'cfo',
    requiresApproval: true
  },
  {
    key: 'coo',
    name: 'Operations Director',
    category: 'leadership',
    description: 'Day-to-day operations dashboard, system incident review, and scheduled jobs monitoring.',
    riskLevel: 'medium',
    canOnboard: true,
    workstation: 'operations',
    requiresApproval: false
  },
  {
    key: 'security_director',
    name: 'Security Director / CISO',
    category: 'security_governance',
    description: 'Manages security event monitoring, user sessions, key rotation, and audit logs.',
    riskLevel: 'critical',
    canOnboard: false,
    workstation: 'security',
    requiresApproval: true
  },
  {
    key: 'compliance_officer',
    name: 'Compliance Officer',
    category: 'security_governance',
    description: 'Oversees legal holds, data retention, consent logs, and regulatory export vaults.',
    riskLevel: 'high',
    canOnboard: false,
    workstation: 'compliance',
    requiresApproval: true
  },
  {
    key: 'legal',
    name: 'Legal / DPO',
    category: 'security_governance',
    description: 'Assesses regulatory risks, views audit chains, and handles data protection queries.',
    riskLevel: 'medium',
    canOnboard: false,
    workstation: 'compliance',
    requiresApproval: false
  },
  {
    key: 'hr_manager',
    name: 'HR Manager',
    category: 'hr',
    description: 'Onboards standard users, manages the company directory, and processes standard access requests.',
    riskLevel: 'medium',
    canOnboard: true,
    workstation: 'hr',
    requiresApproval: false
  },
  {
    key: 'product_manager',
    name: 'Product Manager',
    category: 'product_business',
    description: 'Monages tenant analytics, feature flags, and marketplace integrations.',
    riskLevel: 'low',
    canOnboard: false,
    workstation: 'org_admin',
    requiresApproval: false
  },
  {
    key: 'engineer',
    name: 'Software Engineer',
    category: 'engineering',
    description: 'Monitors service health, triggers deployments, and resolves system incident queues.',
    riskLevel: 'medium',
    canOnboard: false,
    workstation: 'engineering',
    requiresApproval: false
  },
  {
    key: 'sre',
    name: 'Site Reliability Engineer',
    category: 'engineering',
    description: 'Direct access to system configuration, cluster node registries, Kafka, and databases.',
    riskLevel: 'high',
    canOnboard: false,
    workstation: 'cto',
    requiresApproval: true
  },
  {
    key: 'data_engineer',
    name: 'Data Engineer',
    category: 'data_ml',
    description: 'Manages data pipelines, dataset versioning, and Kafka streaming architecture.',
    riskLevel: 'medium',
    canOnboard: false,
    workstation: 'data_ml',
    requiresApproval: false
  },
  {
    key: 'data_scientist',
    name: 'Data Scientist',
    category: 'data_ml',
    description: 'Creates data pipelines, analyzes tenant statistics, and runs evaluation jobs.',
    riskLevel: 'low',
    canOnboard: false,
    workstation: 'data_ml',
    requiresApproval: false
  },
  {
    key: 'ml_engineer',
    name: 'ML Engineer',
    category: 'data_ml',
    description: 'Schedules training jobs, evaluates validation sets, and registers models.',
    riskLevel: 'medium',
    canOnboard: false,
    workstation: 'data_ml',
    requiresApproval: false
  },
  {
    key: 'support_agent',
    name: 'Customer Support Agent',
    category: 'customer_support',
    description: 'Resolves standard customer requests, views tenant details, and checks service health.',
    riskLevel: 'low',
    canOnboard: false,
    workstation: 'support',
    requiresApproval: false
  },
  {
    key: 'support_lead',
    name: 'Customer Support Lead',
    category: 'customer_support',
    description: 'Handles support escalations, reviews SLA metrics, and manages customer announcements.',
    riskLevel: 'medium',
    canOnboard: false,
    workstation: 'support',
    requiresApproval: false
  },
  {
    key: 'billing_specialist',
    name: 'Billing Specialist',
    category: 'finance',
    description: 'Manages payments, invoices, subscription tiers, and financial integrations.',
    riskLevel: 'medium',
    canOnboard: false,
    workstation: 'finance',
    requiresApproval: false
  },
  {
    key: 'auditor',
    name: 'External Auditor',
    category: 'security_governance',
    description: 'Read-only access to audit logs, compliance evidence, and security events.',
    riskLevel: 'low',
    canOnboard: false,
    workstation: 'auditor',
    requiresApproval: false
  }
];

export const getRolesByCategory = (category: string) => {
  return ROLES.filter(r => r.category === category);
};

export const getRoleByKey = (key: string): Role | undefined => {
  return ROLES.find(r => r.key === key);
};

export const ONBOARDING_ROLES = ROLES.filter(r => r.canOnboard).map(r => r.key);
