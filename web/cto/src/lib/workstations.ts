export interface SidebarItem {
  label: string;
  icon: string;
  path: string;
}

export interface SidebarSection {
  label: string;
  items: SidebarItem[];
}

export interface WorkstationConfig {
  key: string;
  name: string;
  subtitle: string;
  sections: SidebarSection[];
}

export const WORKSTATION_CONFIGS: Record<string, WorkstationConfig> = {
  superadmin: {
    key: 'superadmin',
    name: 'Superadmin',
    subtitle: 'Global Control Room',
    sections: [
      {
        label: 'OVERVIEW',
        items: [{ to: '/', icon: '◉', label: 'Dashboard' }]
      },
      {
        label: 'INFRASTRUCTURE',
        items: [
          { to: '/infrastructure/nodes', icon: '◎', label: 'Node Registry' },
          { to: '/infrastructure/health', icon: '♡', label: 'Service Health' },
          { to: '/infrastructure/deployments', icon: '⬆', label: 'Deployments' },
          { to: '/infrastructure/providers', icon: '☁', label: 'Providers' },
          { to: '/infrastructure/alerts', icon: '⚠', label: 'Alerts' },
          { to: '/infrastructure/kafka', icon: '⇄', label: 'Kafka' },
          { to: '/infrastructure/database', icon: '◫', label: 'Database' }
        ]
      },
      {
        label: 'ML & MODELS',
        items: [
          { to: '/ml/models', icon: '◈', label: 'Model Registry' },
          { to: '/ml/ab-testing', icon: '⇄', label: 'A/B Testing' },
          { to: '/ml/training', icon: '▶', label: 'Training Jobs' },
          { to: '/ml/evaluation', icon: '◎', label: 'Evaluation' }
        ]
      },
      {
        label: 'PLATFORM',
        items: [
          { to: '/platform/tenants', icon: '◇', label: 'Tenants' },
          { to: '/platform/users', icon: '◐', label: 'All Users' },
          { to: '/platform/subscriptions', icon: '◈', label: 'Subscriptions' },
          { to: '/platform/approvals', icon: '✓', label: 'Approvals' },
          { to: '/platform/marketplace', icon: '⊞', label: 'Marketplace' },
          { to: '/platform/flags', icon: '⚑', label: 'Feature Flags' }
        ]
      },
      {
        label: 'SECURITY',
        items: [
          { to: '/security/rbac', icon: '◯', label: 'RBAC / Access' },
          { to: '/security/events', icon: '⊛', label: 'Security Events' },
          { to: '/security/sessions', icon: '⊟', label: 'Sessions' },
          { to: '/security/key-rotation', icon: '↻', label: 'Key Rotation' },
          { to: '/security/audit-chain', icon: '⛓', label: 'Audit Chain' },
          { to: '/security/watchlist', icon: '⊛', label: 'Watchlist' },
          { to: '/security/review-queue', icon: '☍', label: 'Review Queue' }
        ]
      },
      {
        label: 'COMPLIANCE',
        items: [
          { to: '/compliance/dashboard', icon: '◈', label: 'Dashboard' },
          { to: '/compliance/consent', icon: '✓', label: 'Consent' },
          { to: '/compliance/legal-holds', icon: '◉', label: 'Legal Holds' },
          { to: '/compliance/retention', icon: '◎', label: 'Data Retention' },
          { to: '/compliance/evidence', icon: '◫', label: 'Evidence Vault' },
          { to: '/compliance/exports', icon: '⬆', label: 'Regulator Export' }
        ]
      },
      {
        label: 'TEAM & OPS',
        items: [
          { to: '/operations/team', icon: '◐', label: 'Team Members' },
          { to: '/operations/access', icon: '⤴', label: 'Access Requests' },
          { to: '/operations/jobs', icon: '⏱', label: 'Scheduled Jobs' },
          { to: '/operations/incidents', icon: '⚡', label: 'Incidents' },
          { to: '/operations/workflows', icon: '⇄', label: 'Workflows' },
          { to: '/operations/notifications', icon: '◈', label: 'Notifications' },
          { to: '/operations/announcements', icon: '◈', label: 'Announcements' },
          { to: '/operations/changelog', icon: '⊟', label: 'Changelog' }
        ]
      },
      {
        label: 'ANALYTICS',
        items: [
          { to: '/analytics/usage', icon: '∿', label: 'Usage' },
          { to: '/analytics/revenue', icon: '$', label: 'Revenue' },
          { to: '/analytics/cost', icon: '◉', label: 'Cost Dashboard' },
          { to: '/analytics/tenants', icon: '◈', label: 'Tenant Analytics' }
        ]
      },
      {
        label: 'FINANCE',
        items: [
          { to: '/finance/payments', icon: '◈', label: 'Payments' },
          { to: '/finance/erp', icon: '⇄', label: 'ERP Connections' },
          { to: '/finance/docgen', icon: '◫', label: 'Document Gen' },
          { to: '/finance/markets', icon: '∿', label: 'Senti Markets' }
        ]
      },
      {
        label: 'SETTINGS',
        items: [
          { to: '/settings/config', icon: '◈', label: 'System Config' },
          { to: '/settings/kill-switches', icon: '⊛', label: 'Kill Switches' }
        ]
      }
    ].map(sec => ({
      label: sec.label,
      items: sec.items.map(item => ({ label: item.label, icon: item.icon, path: item.to }))
    }))
  },

  org_admin: {
    key: 'org_admin',
    name: 'Org Admin',
    subtitle: 'Organization Management',
    sections: [
      {
        label: 'OVERVIEW',
        items: [{ label: 'Dashboard', icon: '◉', path: '/' }]
      },
      {
        label: 'ORGANIZATION',
        items: [
          { label: 'Team Members', icon: '◐', path: '/operations/team' },
          { label: 'All Users', icon: '◐', path: '/platform/users' },
          { label: 'RBAC / Access', icon: '◯', path: '/security/rbac' }
        ]
      },
      {
        label: 'COMMUNICATION',
        items: [
          { label: 'Announcements', icon: '◈', path: '/operations/announcements' },
          { label: 'Changelog', icon: '⊟', path: '/operations/changelog' }
        ]
      },
      {
        label: 'CONFIGURATION',
        items: [
          { label: 'Feature Flags', icon: '⚑', path: '/platform/flags' },
          { label: 'System Config', icon: '◈', path: '/settings/config' }
        ]
      }
    ]
  },

  ceo: {
    key: 'ceo',
    name: 'CEO Workstation',
    subtitle: 'Executive Strategy Control',
    sections: [
      {
        label: 'OVERVIEW',
        items: [{ label: 'Dashboard', icon: '◉', path: '/' }]
      },
      {
        label: 'BUSINESS INTELLIGENCE',
        items: [
          { label: 'Tenant Analytics', icon: '◈', path: '/analytics/tenants' },
          { label: 'Usage Metrics', icon: '∿', path: '/analytics/usage' }
        ]
      },
      {
        label: 'FINANCIAL HIGHLIGHTS',
        items: [
          { label: 'Revenue Dashboard', icon: '$', path: '/analytics/revenue' },
          { label: 'Cost Analysis', icon: '◉', path: '/analytics/cost' }
        ]
      },
      {
        label: 'OPERATIONAL OVERSIGHT',
        items: [
          { label: 'Approvals Queue', icon: '✓', path: '/platform/approvals' },
          { label: 'Active Incidents', icon: '⚡', path: '/operations/incidents' }
        ]
      }
    ]
  },

  cto: {
    key: 'cto',
    name: 'CTO Workstation',
    subtitle: 'Technology & System Oversight',
    sections: [
      {
        label: 'OVERVIEW',
        items: [{ label: 'Dashboard', icon: '◉', path: '/' }]
      },
      {
        label: 'INFRASTRUCTURE CONTROL',
        items: [
          { label: 'Node Registry', icon: '◎', path: '/infrastructure/nodes' },
          { label: 'Service Health', icon: '♡', path: '/infrastructure/health' },
          { label: 'Deployments', icon: '⬆', path: '/infrastructure/deployments' },
          { label: 'Database Console', icon: '◫', path: '/infrastructure/database' },
          { label: 'Kafka Console', icon: '⇄', path: '/infrastructure/kafka' }
        ]
      },
      {
        label: 'AI & MODEL GOVERNANCE',
        items: [
          { label: 'Model Registry', icon: '◈', path: '/ml/models' },
          { label: 'A/B Testing Experiments', icon: '⇄', path: '/ml/ab-testing' }
        ]
      },
      {
        label: 'INCIDENT & CONFIG',
        items: [
          { label: 'Active Incidents', icon: '⚡', path: '/operations/incidents' },
          { label: 'Feature Flags', icon: '⚑', path: '/platform/flags' }
        ]
      }
    ]
  },

  cfo: {
    key: 'cfo',
    name: 'CFO Workstation',
    subtitle: 'Financial Operations Dashboard',
    sections: [
      {
        label: 'OVERVIEW',
        items: [{ label: 'Dashboard', icon: '◉', path: '/' }]
      },
      {
        label: 'REVENUE & COSTS',
        items: [
          { label: 'Revenue Analytics', icon: '$', path: '/analytics/revenue' },
          { label: 'Cost Management', icon: '◉', path: '/analytics/cost' },
          { label: 'Transaction Logs', icon: '◈', path: '/finance/payments' }
        ]
      },
      {
        label: 'CONTRACTS & INTEGRATIONS',
        items: [
          { label: 'Tenant Subscriptions', icon: '◈', path: '/platform/subscriptions' },
          { label: 'ERP Connectors', icon: '⇄', path: '/finance/erp' },
          { label: 'Invoices / Document Gen', icon: '◫', path: '/finance/docgen' }
        ]
      }
    ]
  },

  hr: {
    key: 'hr',
    name: 'HR Workstation',
    subtitle: 'People & Access Directory',
    sections: [
      {
        label: 'OVERVIEW',
        items: [{ label: 'Dashboard', icon: '◉', path: '/' }]
      },
      {
        label: 'TEAM DIRECTORY',
        items: [
          { label: 'Team Members', icon: '◐', path: '/operations/team' },
          { label: 'Platform Users', icon: '◐', path: '/platform/users' }
        ]
      },
      {
        label: 'GOVERNANCE & WORKFLOWS',
        items: [
          { label: 'Access Requests', icon: '⤴', path: '/operations/access' },
          { label: 'System Announcements', icon: '◈', path: '/operations/announcements' },
          { label: 'Changelog View', icon: '⊟', path: '/operations/changelog' }
        ]
      }
    ]
  },

  security: {
    key: 'security',
    name: 'Security Workstation',
    subtitle: 'Security Command & Audits',
    sections: [
      {
        label: 'OVERVIEW',
        items: [{ label: 'Dashboard', icon: '◉', path: '/' }]
      },
      {
        label: 'THREAT MONITORING',
        items: [
          { label: 'Security Events', icon: '⊛', path: '/security/events' },
          { label: 'Active Sessions', icon: '⊟', path: '/security/sessions' },
          { label: 'Watchlist Members', icon: '⊛', path: '/security/watchlist' }
        ]
      },
      {
        label: 'ACCESS CONTROL & AUDIT',
        items: [
          { label: 'RBAC Policy Editor', icon: '◯', path: '/security/rbac' },
          { label: 'Cryptographic Keys', icon: '↻', path: '/security/key-rotation' },
          { label: 'Review Queue', icon: '☍', path: '/security/review-queue' },
          { label: 'Immutable Audit Chain', icon: '⛓', path: '/security/audit-chain' }
        ]
      },
      {
        label: 'GOVERNANCE',
        items: [
          { label: 'Compliance Index', icon: '◈', path: '/compliance/dashboard' }
        ]
      }
    ]
  },

  compliance: {
    key: 'compliance',
    name: 'Compliance Workstation',
    subtitle: 'Data Privacy & Legal Auditing',
    sections: [
      {
        label: 'OVERVIEW',
        items: [{ label: 'Dashboard', icon: '◉', path: '/' }]
      },
      {
        label: 'DATA GOVERNANCE',
        items: [
          { label: 'Compliance Dashboard', icon: '◈', path: '/compliance/dashboard' },
          { label: 'User Consent Logs', icon: '✓', path: '/compliance/consent' },
          { label: 'Data Retention Policies', icon: '◎', path: '/compliance/retention' }
        ]
      },
      {
        label: 'LEGAL VAULTS',
        items: [
          { label: 'Active Legal Holds', icon: '◉', path: '/compliance/legal-holds' },
          { label: 'Evidence Vault', icon: '◫', path: '/compliance/evidence' },
          { label: 'Regulatory Exports', icon: '⬆', path: '/compliance/exports' }
        ]
      },
      {
        label: 'VERIFICATION',
        items: [
          { label: 'Audit Chain', icon: '⛓', path: '/security/audit-chain' },
          { label: 'Security Audits', icon: '⊛', path: '/security/events' }
        ]
      }
    ]
  },

  engineering: {
    key: 'engineering',
    name: 'Engineer Workstation',
    subtitle: 'Service Operations & Deployments',
    sections: [
      {
        label: 'OVERVIEW',
        items: [{ label: 'Dashboard', icon: '◉', path: '/' }]
      },
      {
        label: 'SERVICE TELEMETRY',
        items: [
          { label: 'Service Health', icon: '♡', path: '/infrastructure/health' },
          { label: 'Kafka Console', icon: '⇄', path: '/infrastructure/kafka' }
        ]
      },
      {
        label: 'DEPLOYMENT PIPELINE',
        items: [
          { label: 'Deployments', icon: '⬆', path: '/infrastructure/deployments' },
          { label: 'Feature Flags', icon: '⚑', path: '/platform/flags' }
        ]
      },
      {
        label: 'TRIAGE',
        items: [
          { label: 'Incidents Queue', icon: '⚡', path: '/operations/incidents' }
        ]
      }
    ]
  },

  data_ml: {
    key: 'data_ml',
    name: 'Data & ML Workstation',
    subtitle: 'Model Registry & Training Control',
    sections: [
      {
        label: 'OVERVIEW',
        items: [{ label: 'Dashboard', icon: '◉', path: '/' }]
      },
      {
        label: 'MACHINE LEARNING',
        items: [
          { label: 'Model Registry', icon: '◈', path: '/ml/models' },
          { label: 'Training Jobs', icon: '▶', path: '/ml/training' },
          { label: 'Evaluation Metrics', icon: '◎', path: '/ml/evaluation' },
          { label: 'A/B Test Runs', icon: '⇄', path: '/ml/ab-testing' }
        ]
      },
      {
        label: 'DATA INFRASTRUCTURE',
        items: [
          { label: 'Database Console', icon: '◫', path: '/infrastructure/database' },
          { label: 'Kafka Streams', icon: '⇄', path: '/infrastructure/kafka' }
        ]
      }
    ]
  },

  support: {
    key: 'support',
    name: 'Support Workstation',
    subtitle: 'Customer Triage & Account Diagnostics',
    sections: [
      {
        label: 'OVERVIEW',
        items: [{ label: 'Dashboard', icon: '◉', path: '/' }]
      },
      {
        label: 'DIAGNOSTICS',
        items: [
          { label: 'Tenants Directory', icon: '◇', path: '/platform/tenants' },
          { label: 'User Directory', icon: '◐', path: '/platform/users' },
          { label: 'Service Health', icon: '♡', path: '/infrastructure/health' }
        ]
      },
      {
        label: 'ALERTS & OPS',
        items: [
          { label: 'Incidents List', icon: '⚡', path: '/operations/incidents' },
          { label: 'Announcements', icon: '◈', path: '/operations/announcements' }
        ]
      }
    ]
  },

  finance: {
    key: 'finance',
    name: 'Finance Desk',
    subtitle: 'Payments & Revenue Reconciliation',
    sections: [
      {
        label: 'OVERVIEW',
        items: [{ label: 'Dashboard', icon: '◉', path: '/' }]
      },
      {
        label: 'PAYMENTS & ERP',
        items: [
          { label: 'Payments Directory', icon: '◈', path: '/finance/payments' },
          { label: 'ERP Connectors', icon: '⇄', path: '/finance/erp' },
          { label: 'Invoices / Document Gen', icon: '◫', path: '/finance/docgen' },
          { label: 'Senti Markets', icon: '∿', path: '/finance/markets' }
        ]
      },
      {
        label: 'ANALYTICS',
        items: [
          { label: 'Revenue Trends', icon: '$', path: '/analytics/revenue' },
          { label: 'Infrastructure Cost', icon: '◉', path: '/analytics/cost' }
        ]
      }
    ]
  },

  auditor: {
    key: 'auditor',
    name: 'External Auditor Desk',
    subtitle: 'Read-Only Compliance Auditing',
    sections: [
      {
        label: 'OVERVIEW',
        items: [{ label: 'Dashboard', icon: '◉', path: '/' }]
      },
      {
        label: 'AUDITING TRAILS',
        items: [
          { label: 'Audit Chain (Read-Only)', icon: '⛓', path: '/security/audit-chain' },
          { label: 'Security Log (Read-Only)', icon: '⊛', path: '/security/events' }
        ]
      },
      {
        label: 'COMPLIANCE AUDITING',
        items: [
          { label: 'Compliance Index', icon: '◈', path: '/compliance/dashboard' },
          { label: 'Evidence Vault', icon: '◫', path: '/compliance/evidence' }
        ]
      }
    ]
  },

  operations: {
    key: 'operations',
    name: 'Operations Workstation',
    subtitle: 'Incident Command & System Orchestration',
    sections: [
      {
        label: 'OVERVIEW',
        items: [{ label: 'Dashboard', icon: '◉', path: '/' }]
      },
      {
        label: 'ORCHESTRATION',
        items: [
          { label: 'Active Incidents', icon: '⚡', path: '/operations/incidents' },
          { label: 'Scheduled Jobs', icon: '⏱', path: '/operations/jobs' },
          { label: 'Workflows', icon: '⇄', path: '/operations/workflows' }
        ]
      },
      {
        label: 'SYSTEM STATE',
        items: [
          { label: 'Service Health', icon: '♡', path: '/infrastructure/health' },
          { label: 'Notifications Log', icon: '◈', path: '/operations/notifications' }
        ]
      }
    ]
  }
};

export const getWorkstationConfig = (key: string): WorkstationConfig => {
  return WORKSTATION_CONFIGS[key] || WORKSTATION_CONFIGS.superadmin;
};
