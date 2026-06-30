// frontend/apps/superadmin/src/UnifiedControlPanel.tsx

import { useState, useEffect, useCallback, useRef } from "react";

// ── STYLES ────────────────────────────────────────────────────
const STYLE = `
  @import url('https://fonts.googleapis.com/css2?family=Syne:wght@600;700;800&family=Inter:wght@300;400;500;600;700&family=JetBrains+Mono:wght@400;500&display=swap');

  *{margin:0;padding:0;box-sizing:border-box}
  body{font-family:"Inter",sans-serif;background:var(--bg-primary);color:var(--text-secondary);min-height:100vh;overflow:hidden}

  /* ── SHELL ── */
  .shell{display:grid;grid-template-columns:220px 1fr;height:100vh;overflow:hidden}
  .sidebar{background:var(--bg-secondary);border-right:1px solid var(--border-color);display:flex;flex-direction:column;overflow:hidden}
  .main-area{display:flex;flex-direction:column;overflow:hidden}
  .topbar{background:var(--bg-secondary);border-bottom:1px solid var(--border-color);padding:0 24px;height:48px;display:flex;align-items:center;justify-content:space-between;flex-shrink:0}
  .content-scroll{flex:1;overflow-y:auto;padding:24px 28px}

  /* ── SIDEBAR ── */
  .sb-brand{padding:16px 14px 12px;border-bottom:1px solid var(--border-color);flex-shrink:0}
  .sb-logo{font-family:"Syne",sans-serif;font-size:16px;font-weight:800;color:var(--text-primary);letter-spacing:-.01em}
  .sb-role{font-size:8px;font-weight:700;text-transform:uppercase;letter-spacing:.12em;color:#F5A000;margin-top:2px}
  .sb-nav{flex:1;overflow-y:auto;padding:8px 6px}
  .nav-section{margin-bottom:4px}
  .nav-section-label{font-size:8px;font-weight:700;text-transform:uppercase;letter-spacing:.12em;color:#1A2E44;padding:8px 8px 4px;user-select:none}
  .nav-item{display:flex;align-items:center;gap:7px;padding:6px 8px;border-radius:6px;cursor:pointer;font-size:11px;font-weight:500;color:var(--text-muted);margin-bottom:1px;transition:all .12s;white-space:nowrap}
  .nav-item:hover{background:rgba(59,127,255,.06);color:var(--text-secondary)}
  .nav-item.active{background:rgba(59,127,255,.12);color:#3B7FFF;font-weight:700}
  .nav-icon{width:14px;height:14px;display:flex;align-items:center;justify-content:center;font-size:11px;flex-shrink:0}
  .sb-footer{padding:10px 14px;border-top:1px solid var(--border-color);flex-shrink:0}
  .user-chip{display:flex;align-items:center;gap:8px}
  .user-avatar{width:26px;height:26px;border-radius:50%;background:linear-gradient(135deg,#3B7FFF,#00C896);display:flex;align-items:center;justify-content:center;font-size:9px;font-weight:700;color:white;flex-shrink:0}
  .user-name{font-size:11px;font-weight:600;color:var(--text-secondary)}
  .user-emp{font-size:9px;color:var(--text-muted);font-family:"JetBrains Mono",monospace}

  /* ── TOPBAR ── */
  .tb-left{display:flex;align-items:center;gap:12px}
  .tb-breadcrumb{font-size:12px;color:var(--text-muted)}
  .tb-page{font-size:13px;font-weight:700;color:var(--text-primary)}
  .tb-right{display:flex;align-items:center;gap:8px}
  .tb-badge{font-size:9px;font-weight:700;padding:2px 8px;border-radius:20px;background:rgba(245,160,0,.15);color:#F5A000;border:1px solid rgba(245,160,0,.25)}
  .tb-dot{width:6px;height:6px;border-radius:50%;background:#00C896;animation:pulse 2s infinite}
  @keyframes pulse{0%,100%{opacity:1}50%{opacity:.4}}

  /* ── PAGE HEADERS ── */
  .page-title{font-family:"Syne",sans-serif;font-size:20px;font-weight:700;color:var(--text-primary);margin-bottom:3px}
  .page-sub{font-size:12px;color:var(--text-muted);margin-bottom:20px}

  /* ── CARDS ── */
  .card{background:var(--bg-card);border:1px solid var(--border-color);border-radius:10px;padding:16px}
  .card-title{font-size:11px;font-weight:700;color:var(--text-primary);margin-bottom:14px;display:flex;align-items:center;justify-content:space-between}
  .grid-2{display:grid;grid-template-columns:1fr 1fr;gap:12px;margin-bottom:14px}
  .grid-3{display:grid;grid-template-columns:1fr 1fr 1fr;gap:12px;margin-bottom:14px}
  .grid-4{display:grid;grid-template-columns:repeat(4,1fr);gap:12px;margin-bottom:14px}

  /* ── STAT CARDS ── */
  .stat-card{background:var(--bg-card);border:1px solid var(--border-color);border-radius:8px;padding:14px}
  .stat-val{font-family:"JetBrains Mono",monospace;font-size:22px;font-weight:700;color:var(--text-primary);margin-bottom:3px}
  .stat-lbl{font-size:9px;text-transform:uppercase;letter-spacing:.08em;color:var(--text-muted)}
  .stat-val.green{color:#00C896}
  .stat-val.amber{color:#F5A000}
  .stat-val.red{color:#FF3858}
  .stat-val.blue{color:#3B7FFF}

  /* ── NODE CARDS ── */
  .node-card{background:var(--bg-card);border:1px solid var(--border-color);border-radius:10px;padding:14px;transition:border-color .15s}
  .node-card.online{border-color:rgba(0,200,150,.2)}
  .node-card.offline{border-color:rgba(255,56,88,.15)}
  .node-card.warning{border-color:rgba(245,160,0,.2)}
  .node-header{display:flex;align-items:center;gap:7px;margin-bottom:10px}
  .node-status{width:7px;height:7px;border-radius:50%;flex-shrink:0}
  .provider-badge{font-size:7px;font-weight:700;text-transform:uppercase;letter-spacing:.1em;padding:1px 5px;border-radius:3px;margin-left:auto}
  .provider-aws{background:rgba(255,153,0,.15);color:#FF9900;border:1px solid rgba(255,153,0,.25)}
  .provider-gcp{background:rgba(52,168,83,.15);color:#34A853;border:1px solid rgba(52,168,83,.25)}
  .provider-hf_spaces{background:rgba(255,215,0,.1);color:#FFD700;border:1px solid rgba(255,215,0,.2)}
  .provider-on_prem{background:rgba(59,127,255,.15);color:#3B7FFF;border:1px solid rgba(59,127,255,.25)}
  .provider-oracle{background:rgba(244,67,54,.1);color:#F44336;border:1px solid rgba(244,67,54,.2)}
  .node-name{font-size:12px;font-weight:700;color:var(--text-primary)}
  .node-role{font-size:9px;color:var(--text-muted);font-weight:500}
  .metric-row{margin-bottom:6px}
  .metric-label{display:flex;justify-content:space-between;margin-bottom:2px;font-size:9px}
  .metric-name-t{color:var(--text-muted);text-transform:uppercase;letter-spacing:.06em}
  .metric-value{font-family:"JetBrains Mono",monospace;color:var(--text-secondary)}
  .metric-bar{height:3px;background:var(--border-color);border-radius:2px;overflow:hidden}
  .bar-fill{height:100%;border-radius:2px;transition:width .3s}
  .bar-good{background:#00C896}
  .bar-warn{background:#F5A000}
  .bar-bad{background:#FF3858}
  .svc-pills{display:flex;flex-wrap:wrap;gap:3px;margin:8px 0}
  .svc-pill{font-size:7px;font-weight:700;padding:1px 5px;border-radius:3px}
  .pill-up{background:rgba(0,200,150,.1);color:#00C896;border:1px solid rgba(0,200,150,.2)}
  .pill-down{background:rgba(255,56,88,.1);color:#FF3858;border:1px solid rgba(255,56,88,.2)}
  .node-actions{display:flex;flex-wrap:wrap;gap:4px;margin-top:8px;padding-top:8px;border-top:1px solid var(--border-color)}
  .mini-btn{font-size:8px;font-weight:700;padding:3px 7px;border-radius:4px;cursor:pointer;border:none;font-family:inherit;transition:all .12s}
  .mini-btn.primary{background:#3B7FFF;color:white}
  .mini-btn.danger{background:rgba(255,56,88,.12);color:#FF3858;border:1px solid rgba(255,56,88,.25)}
  .mini-btn.ghost{background:var(--bg-primary);color:var(--text-muted);border:1px solid var(--border-color)}
  .mini-btn:hover{opacity:.85}

  /* ── TABLES ── */
  .data-table{width:100%;border-collapse:collapse;font-size:11px}
  .data-table th{padding:8px 10px;text-align:left;font-size:8px;font-weight:700;text-transform:uppercase;letter-spacing:.08em;color:var(--text-muted);background:var(--bg-primary);border-bottom:1px solid var(--border-color)}
  .data-table td{padding:9px 10px;border-bottom:1px solid rgba(10,24,40,.7);vertical-align:middle}
  .data-table tr:hover td{background:rgba(6,12,24,.5)}
  .emp-id{font-family:"JetBrains Mono",monospace;font-size:10px;color:#3B7FFF}
  .email{color:var(--text-secondary);font-size:11px}

  /* ── BADGES ── */
  .badge{display:inline-flex;align-items:center;gap:3px;font-size:8px;font-weight:700;padding:2px 7px;border-radius:10px;text-transform:uppercase;letter-spacing:.06em}
  .badge-active{background:rgba(0,200,150,.12);color:#00C896;border:1px solid rgba(0,200,150,.2)}
  .badge-suspended{background:rgba(255,56,88,.1);color:#FF3858;border:1px solid rgba(255,56,88,.2)}
  .badge-pending{background:rgba(245,160,0,.12);color:#F5A000;border:1px solid rgba(245,160,0,.25)}
  .badge-critical{background:rgba(255,56,88,.15);color:#FF3858;border:1px solid rgba(255,56,88,.3)}
  .badge-high{background:rgba(245,160,0,.12);color:#F5A000;border:1px solid rgba(245,160,0,.2)}
  .badge-medium{background:rgba(59,127,255,.12);color:#3B7FFF;border:1px solid rgba(59,127,255,.2)}
  .badge-low{background:rgba(0,200,150,.08);color:#00C896;border:1px solid rgba(0,200,150,.15)}
  .role-chip{display:inline-block;font-size:8px;font-weight:600;padding:1px 6px;border-radius:4px;background:rgba(59,127,255,.1);color:#3B7FFF;border:1px solid rgba(59,127,255,.2);margin:1px}

  /* ── FORMS ── */
  .form-row{display:grid;grid-template-columns:1fr 1fr;gap:12px;margin-bottom:12px}
  .field-group{margin-bottom:12px}
  .field-label{display:block;font-size:9px;font-weight:700;text-transform:uppercase;letter-spacing:.08em;color:var(--text-muted);margin-bottom:5px}
  .field-input,.field-select{width:100%;background:var(--bg-primary);border:1px solid var(--border-color);border-radius:7px;color:var(--text-primary);font-family:"Inter",sans-serif;font-size:12px;padding:8px 11px;outline:none;transition:border-color .15s}
  .field-input:focus,.field-select:focus{border-color:#3B7FFF}

  /* ── MODAL ── */
  .modal-bg{position:fixed;inset:0;background:rgba(0,0,0,.75);display:flex;align-items:center;justify-content:center;z-index:200}
  .modal{background:var(--bg-card);border:1px solid var(--border-color);border-radius:12px;padding:22px;width:520px;max-height:80vh;overflow-y:auto}
  .modal-header{display:flex;align-items:center;justify-content:space-between;margin-bottom:18px}
  .modal-title{font-family:"Syne",sans-serif;font-size:16px;font-weight:700;color:var(--text-primary)}
  .modal-close{background:none;border:none;color:var(--text-muted);cursor:pointer;font-size:16px;padding:2px}
  .modal-footer{display:flex;gap:8px;justify-content:flex-end;margin-top:18px;padding-top:14px;border-top:1px solid var(--border-color)}
  .btn{padding:8px 16px;border-radius:7px;font-size:11px;font-weight:700;cursor:pointer;border:none;font-family:inherit;transition:all .15s}
  .btn-primary{background:#3B7FFF;color:white}
  .btn-primary:hover{opacity:.9}
  .btn-ghost{background:transparent;color:var(--text-muted);border:1px solid var(--border-color)}
  .btn-ghost:hover{color:var(--text-secondary);border-color:#1A2E44}
  .btn-danger{background:rgba(255,56,88,.15);color:#FF3858;border:1px solid rgba(255,56,88,.3)}

  /* ── PROVIDER CARDS ── */
  .provider-grid{display:grid;grid-template-columns:repeat(auto-fill,minmax(240px,1fr));gap:12px;margin-bottom:18px}
  .provider-card{background:var(--bg-card);border:1px solid var(--border-color);border-radius:10px;padding:16px}
  .provider-header{display:flex;align-items:center;justify-content:space-between;margin-bottom:12px}
  .provider-name{font-size:13px;font-weight:700;color:var(--text-primary)}
  .provider-type-label{font-size:8px;font-weight:700;text-transform:uppercase;padding:2px 7px;border-radius:4px}
  .cost-display{font-family:"JetBrains Mono",monospace;font-size:18px;font-weight:700;color:var(--text-primary);margin-bottom:3px}
  .cost-period{font-size:9px;color:var(--text-muted)}

  /* ── FEATURE FLAGS ── */
  .flag-row{display:flex;align-items:center;gap:12px;padding:10px 14px;border-bottom:1px solid rgba(10,24,40,.7)}
  .flag-key{font-family:"JetBrains Mono",monospace;font-size:11px;color:#3B7FFF;flex:1}
  .flag-name{font-size:12px;color:var(--text-primary);margin-bottom:2px}
  .flag-desc{font-size:10px;color:var(--text-muted)}
  .toggle{position:relative;width:36px;height:20px;flex-shrink:0}
  .toggle input{opacity:0;width:0;height:0}
  .toggle-slider{position:absolute;inset:0;background:var(--border-color);border-radius:20px;cursor:pointer;transition:.2s}
  .toggle-slider:before{content:'';position:absolute;width:14px;height:14px;left:3px;bottom:3px;background:var(--text-muted);border-radius:50%;transition:.2s}
  .toggle input:checked+.toggle-slider{background:#3B7FFF}
  .toggle input:checked+.toggle-slider:before{transform:translateX(16px);background:white}

  /* ── CHANGELOG ── */
  .change-row{display:flex;gap:12px;padding:12px 0;border-bottom:1px solid rgba(10,24,40,.5)}
  .change-type-dot{width:8px;height:8px;border-radius:50%;flex-shrink:0;margin-top:4px}
  .dot-feature{background:#3B7FFF}
  .dot-fix{background:#00C896}
  .dot-security{background:#FF3858}
  .dot-breaking{background:#F5A000}
  .change-version{font-family:"JetBrains Mono",monospace;font-size:10px;color:var(--text-muted)}
  .change-title{font-size:12px;font-weight:600;color:var(--text-primary);margin-bottom:2px}
  .change-desc{font-size:11px;color:var(--text-muted);line-height:1.5}

  /* ── SCROLLBAR ── */
  ::-webkit-scrollbar{width:4px}
  ::-webkit-scrollbar-track{background:transparent}
  ::-webkit-scrollbar-thumb{background:var(--border-color);border-radius:2px}

  /* ── SECTION DIVIDER ── */
  .section-line{height:1px;background:linear-gradient(90deg,var(--border-color),transparent);margin:18px 0}
  .empty-state{text-align:center;padding:40px 20px;color:var(--text-muted);font-size:12px}
`;

// ── NAV STRUCTURE ─────────────────────────────────────────────

const NAV = [
  { section: "INFRASTRUCTURE", items: [
    { key: "nodes",          icon: "◉", label: "Node Registry"      },
    { key: "service_health", icon: "♡", label: "Service Health"     },
    { key: "deployments",    icon: "⬆", label: "Deployments"        },
    { key: "providers",      icon: "☁", label: "Provider Dashboard" },
    { key: "alerts",         icon: "⚠", label: "Alerts & Incidents" },
  ]},
  { section: "ML & MODELS", items: [
    { key: "model_registry", icon: "◈", label: "Model Registry"     },
    { key: "ab_testing",     icon: "⇄", label: "A/B Testing"        },
    { key: "training_jobs",  icon: "▶", label: "Training Jobs"      },
    { key: "evaluation",     icon: "◎", label: "Evaluation & Drift" },
  ]},
  { section: "PLATFORM", items: [
    { key: "tenants",        icon: "◇", label: "Tenants"            },
    { key: "approvals",      icon: "✓", label: "Approvals"          },
    { key: "marketplace",    icon: "⊞", label: "Marketplace"        },
    { key: "feature_flags",  icon: "⚑", label: "Feature Flags"     },
  ]},
  { section: "SECURITY", items: [
    { key: "rbac",           icon: "◯", label: "RBAC / Access"      },
    { key: "key_rotation",   icon: "↻", label: "Key Rotation"       },
    { key: "audit_chain",    icon: "⛓", label: "Audit Chain"        },
    { key: "watchlist",      icon: "⊛", label: "Watchlist / AML"   },
    { key: "review_queue",   icon: "☍", label: "Human Review Queue" },
  ]},
  { section: "TEAM & OPS", items: [
    { key: "team",           icon: "◐", label: "Team Members"       },
    { key: "access_requests",icon: "⤴", label: "Access Requests"   },
    { key: "scheduled_jobs", icon: "⏱", label: "Scheduled Jobs"     },
    { key: "changelog",      icon: "⊟", label: "Changelog"          },
    { key: "announcements",  icon: "◈", label: "Announcements"      },
  ]},
  { section: "ANALYTICS", items: [
    { key: "usage",          icon: "∿", label: "Usage & Telemetry"  },
    { key: "cost_dashboard", icon: "$", label: "Cost Dashboard"     },
    { key: "tenant_analytics",icon:"◉", label: "Tenant Analytics"  },
  ]},
];

// Role-to-section visibility (keys the role can see)
const ROLE_NAV: Record<string, string[]> = {
  superadmin:       ["*"],
  cto:              ["nodes","service_health","deployments","providers","alerts","model_registry","ab_testing","training_jobs","evaluation","rbac","key_rotation","audit_chain","watchlist","usage","cost_dashboard"],
  cfo:              ["cost_dashboard","tenant_analytics","approvals"],
  ceo:              ["tenant_analytics","cost_dashboard","approvals","audit_chain"],
  ml_engineer:      ["model_registry","ab_testing","training_jobs","evaluation"],
  devops_engineer:  ["nodes","service_health","deployments","providers","alerts"],
  sre:              ["nodes","service_health","alerts","usage"],
  security_engineer:["rbac","key_rotation","audit_chain","watchlist","review_queue"],
  iam_admin:        ["rbac","team","access_requests"],
  auditor:          ["audit_chain","usage","tenant_analytics"],
  support_lead:     ["tenants","review_queue","access_requests","team"],
  product_manager:  ["feature_flags","marketplace","tenant_analytics"],
  data_analyst:     ["usage","tenant_analytics","cost_dashboard"],
};

// Seed data helpers
const SEED_NODES = [
  { node_id:"senti-prod-01", role:"control-plane", provider_type:"on_prem",   online:true,  cpu:22.4, mem:61.8, disk:44.2, services:[{name:"control-plane",healthy:true},{name:"fee-engine",healthy:true},{name:"mpesa",healthy:true},{name:"redis",healthy:true}] },
  { node_id:"senti-ml-01",   role:"ml",            provider_type:"hf_spaces", online:true,  cpu:87.1, mem:72.4, disk:31.0, services:[{name:"inference",healthy:true}] },
  { node_id:"senti-aws-01",  role:"worker",        provider_type:"aws",       online:true,  cpu:34.2, mem:55.1, disk:28.4, services:[{name:"erp-engine",healthy:true},{name:"business-engine",healthy:true},{name:"docgen",healthy:true}] },
  { node_id:"senti-aws-02",  role:"worker",        provider_type:"aws",       online:false, cpu:0,    mem:0,    disk:0,    services:[{name:"markets",healthy:false}] },
  { node_id:"senti-gcp-01",  role:"ml",            provider_type:"gcp",       online:true,  cpu:45.0, mem:68.2, disk:55.0, services:[{name:"training",healthy:true},{name:"embedding",healthy:true}] },
];

const SEED_MEMBERS = [
  { employee_id:"SENTI-00001", work_email:"amina.k@senti.ai",   display_name:"Amina Kimani",   department:"ML",       job_title:"ML Engineer",     status:"active",  mfa:true,  roles:[{role_key:"ml_engineer",display_name:"ML Engineer"}]           },
  { employee_id:"SENTI-00002", work_email:"brian.o@senti.ai",   display_name:"Brian Odhiambo", department:"Eng",      job_title:"Backend Engineer", status:"active",  mfa:true,  roles:[{role_key:"engineer_be",display_name:"Backend Engineer"}]      },
  { employee_id:"SENTI-00003", work_email:"carol.w@senti.ai",   display_name:"Carol Wanjiru",  department:"Data",     job_title:"Data Analyst",    status:"active",  mfa:false, roles:[{role_key:"data_analyst",display_name:"Data Analyst"}]         },
  { employee_id:"SENTI-00004", work_email:"david.m@senti.ai",   display_name:"David Mutua",    department:"Support",  job_title:"Support Agent",   status:"active",  mfa:false, roles:[{role_key:"support_l1",display_name:"Support Agent L1"}]       },
  { employee_id:"SENTI-00005", work_email:"eve.n@senti.ai",     display_name:"Eve Njeri",      department:"Finance",  job_title:"CFO",             status:"active",  mfa:true,  roles:[{role_key:"cfo",display_name:"CFO"}]                           },
  { employee_id:"SENTI-00006", work_email:"frank.l@senti.ai",   display_name:"Frank Langat",   department:"Tech",     job_title:"CTO",             status:"active",  mfa:true,  roles:[{role_key:"cto",display_name:"CTO"}]                           },
  { employee_id:"SENTI-00007", work_email:"grace.a@senti.ai",   display_name:"Grace Achieng",  department:"Security", job_title:"Security Engineer",status:"active", mfa:true,  roles:[{role_key:"security_engineer",display_name:"Security Engineer"}]},
  { employee_id:"SENTI-00008", work_email:"hassan.m@senti.ai",  display_name:"Hassan Mwangi",  department:"Ops",      job_title:"SRE",             status:"suspended",mfa:true, roles:[{role_key:"sre",display_name:"SRE"}]                           },
];

const SEED_ROLES_BY_CAT: Record<string, {key:string;name:string;risk:string}[]> = {
  leadership:  [{key:"superadmin",name:"Superadmin",risk:"critical"},{key:"org_admin",name:"Org Admin",risk:"high"},{key:"ceo",name:"CEO",risk:"high"},{key:"cto",name:"CTO",risk:"high"},{key:"cfo",name:"CFO",risk:"high"},{key:"security_director",name:"Security Director",risk:"critical"},{key:"compliance_officer",name:"Compliance Officer",risk:"high"}],
  engineering: [{key:"engineer_be",name:"Backend Engineer",risk:"medium"},{key:"engineer_fe",name:"Frontend Engineer",risk:"low"},{key:"devops_engineer",name:"DevOps Engineer",risk:"high"},{key:"sre",name:"SRE",risk:"high"},{key:"infra_engineer",name:"Infrastructure Engineer",risk:"high"},{key:"release_manager",name:"Release Manager",risk:"high"},{key:"qa_engineer",name:"QA Engineer",risk:"low"}],
  ml_data:     [{key:"ml_engineer",name:"ML Engineer",risk:"high"},{key:"mlops_engineer",name:"MLOps Engineer",risk:"high"},{key:"data_scientist",name:"Data Scientist",risk:"medium"},{key:"data_engineer",name:"Data Engineer",risk:"medium"},{key:"data_analyst",name:"Data Analyst",risk:"low"},{key:"research_scientist",name:"Research Scientist",risk:"high"}],
  security:    [{key:"security_engineer",name:"Security Engineer",risk:"high"},{key:"iam_admin",name:"IAM Admin",risk:"critical"},{key:"auditor",name:"Auditor",risk:"medium"},{key:"incident_commander",name:"Incident Commander",risk:"critical"},{key:"break_glass",name:"Break-Glass Operator",risk:"critical"}],
  support:     [{key:"support_l1",name:"Support Agent L1",risk:"low"},{key:"support_l2",name:"Support Agent L2",risk:"medium"},{key:"support_lead",name:"Support Lead",risk:"medium"},{key:"tenant_admin",name:"Tenant Admin",risk:"medium"}],
  finance:     [{key:"billing_specialist",name:"Billing Specialist",risk:"medium"},{key:"treasury_operator",name:"Treasury Operator",risk:"high"},{key:"fraud_analyst",name:"Fraud Analyst",risk:"medium"}],
  system:      [{key:"service_account",name:"Service Account",risk:"high"},{key:"worker_role",name:"Worker Role",risk:"medium"},{key:"inference_role",name:"Inference Role",risk:"high"}],
};

const SEED_FLAGS = [
  {key:"ai_chat_v2",        name:"AI Chat V2",           desc:"New chat engine with chain-of-thought",   enabled:true,  rollout:100},
  {key:"pos_pharmacy",      name:"Pharmacy POS",          desc:"Pharmacy vertical in POS engine",         enabled:true,  rollout:100},
  {key:"backtesting_engine",name:"Backtesting Engine",    desc:"Walk-forward backtesting for markets",    enabled:false, rollout:0},
  {key:"whatsapp_bot",      name:"WhatsApp Business Bot", desc:"WhatsApp integration for customer comms", enabled:false, rollout:0},
  {key:"ussd_mode",         name:"USSD Mode",             desc:"USSD support for feature phones",         enabled:false, rollout:0},
  {key:"paper_trading",     name:"Paper Trading",         desc:"Simulation mode for Senti Markets",       enabled:false, rollout:10},
  {key:"esg_reports",       name:"ESG Reports",           desc:"ESG report generation module",            enabled:true,  rollout:50},
];

const SEED_JOBS = [
  {name:"Currency Rate Sync",       schedule:"*/15 * * * *", last_run:"2 min ago", status:"ok",   duration:"0.4s"},
  {name:"Payroll Statutory Refresh",schedule:"0 6 1 * *",    last_run:"12d ago",   status:"ok",   duration:"2.1s"},
  {name:"Kafka Consumer Health",    schedule:"*/5 * * * *",  last_run:"4 min ago", status:"ok",   duration:"0.1s"},
  {name:"Watchlist AML Sync",       schedule:"0 2 * * *",    last_run:"6h ago",    status:"ok",   duration:"18s"},
  {name:"ClickHouse OLAP Flush",    schedule:"*/30 * * * *", last_run:"28 min ago",status:"warn", duration:"4.2s"},
  {name:"Audit Chain Verify",       schedule:"0 3 * * *",    last_run:"21h ago",   status:"ok",   duration:"8.7s"},
  {name:"Cert Expiry Monitor",      schedule:"0 8 * * *",    last_run:"16h ago",   status:"ok",   duration:"0.3s"},
  {name:"PITR Backup",              schedule:"0 0 * * *",    last_run:"24h ago",   status:"ok",   duration:"42s"},
];

const SEED_CHANGELOG = [
  {version:"v2.14.0",type:"feature",  title:"Pharmacy + Clinic POS verticals",      desc:"PPB-compliant dispensing, NHIF billing, ICD-10 diagnoses, controlled substances register, combined hospital mode.",areas:["business","pos"],date:"Today"},
  {version:"v2.13.0",type:"security", title:"Security hardening complete",           desc:"PostgreSQL RLS session context wired, CSRF double-submit, AES-256-GCM envelope encryption, SHA-256 audit chain.",areas:["security"],date:"Yesterday"},
  {version:"v2.12.0",type:"feature",  title:"Multi-cloud deployment framework",      desc:"AWS, GCP, Oracle, Hetzner, DigitalOcean Terraform modules. Ansible bare-metal playbooks. GitHub Actions CI/CD.",areas:["infrastructure"],date:"3d ago"},
  {version:"v2.11.0",type:"feature",  title:"ERP Integration Engine v2",             desc:"Canonical schema, bidirectional sync, Zoho Books connector, Kafka event flow, conflict resolution, no-code wizard.",areas:["erp"],date:"5d ago"},
  {version:"v2.10.0",type:"feature",  title:"Extended SentiBusiness",               desc:"GL engine, POS (6 verticals), inventory, Kenya payroll engine (FEE-authoritative), treasury, credit intelligence.",areas:["business"],date:"8d ago"},
  {version:"v2.9.0", type:"fix",      title:"FEE engine 2025 tax rate refresh",      desc:"Updated PAYE bands, NHIF SHA rates, Housing Levy, NSSF Tier I/II per Finance Act 2024.",areas:["fee"],date:"10d ago"},
];

const PROVIDERS_SEED = [
  {id:"on_prem",   name:"On-Premises Primary",type:"on_prem",   region:"Nairobi, KE",  status:"active", nodes:2, cost_today:0,   cost_mtd:0},
  {id:"hf_spaces", name:"HuggingFace Spaces", type:"hf_spaces", region:"Global",       status:"active", nodes:1, cost_today:0,   cost_mtd:0},
  {id:"aws",       name:"AWS East Africa",    type:"aws",       region:"af-south-1",   status:"active", nodes:2, cost_today:142, cost_mtd:3840},
  {id:"gcp",       name:"GCP Africa",         type:"gcp",       region:"africa-south1",status:"active", nodes:1, cost_today:89,  cost_mtd:2350},
  {id:"oracle",    name:"Oracle Cloud KE",    type:"oracle",    region:"me-jeddah-1",  status:"pending",nodes:0, cost_today:0,   cost_mtd:0},
];

// ── COMPONENT ─────────────────────────────────────────────────

interface Member { employee_id:string; work_email:string; display_name:string; department:string; job_title:string; status:string; mfa:boolean; roles:{role_key:string;display_name:string}[] }
interface Node   { node_id:string; role:string; provider_type:string; online:boolean; cpu:number; mem:number; disk:number; services:{name:string;healthy:boolean}[] }

export default function UnifiedControlPanel() {
  const [view,       setView]       = useState("nodes");
  const [modal,      setModal]      = useState<string|null>(null);
  const [members,    setMembers]    = useState<Member[]>(SEED_MEMBERS);
  const [flags,      setFlags]      = useState(SEED_FLAGS);
  const [inviteForm, setInviteForm] = useState({work_email:"",first_name:"",last_name:"",department:"",job_title:"",role_key:"ml_engineer"});
  const [cmdNode,    setCmdNode]    = useState<Node|null>(null);
  const [cmdAction,  setCmdAction]  = useState("restart_service");
  const [cmdParam,   setCmdParam]   = useState("");
  const [cmdLog,     setCmdLog]     = useState<{time:string;node:string;action:string;ok:boolean}[]>([]);
  const [nodes]     = useState<Node[]>(SEED_NODES);

  const currentUser = { display_name:"Superadmin", employee_id:"SENTI-00000", role:"superadmin" };

  // Filter nav by role
  const visibleKeys = ROLE_NAV[currentUser.role]?.[0] === "*"
    ? null
    : ROLE_NAV[currentUser.role] || [];

  const isVisible = (key: string) => !visibleKeys || visibleKeys.includes(key);

  const findNavLabel = (key: string) => {
    for (const s of NAV) {
      const item = s.items.find(i => i.key === key);
      if (item) return item.label;
    }
    return key;
  };

  const dispatch = (node: Node, action: string, param: string) => {
    setCmdLog(prev => [{time:new Date().toLocaleTimeString(),node:node.node_id,action:`${action}${param?" — "+param:""}`,ok:true},...prev.slice(0,29)]);
    setModal(null);
    setCmdNode(null);
  };

  const toggleFlag = (key: string) => {
    setFlags(prev => prev.map(f => f.key === key ? {...f, enabled:!f.enabled} : f));
  };

  const nodeStatus = (n: Node) => !n.online ? "offline" : (n.cpu > 80 || n.mem > 85) ? "warning" : "online";
  const barClass   = (v: number)=> v > 85 ? "bar-bad" : v > 65 ? "bar-warn" : "bar-good";

  const online  = nodes.filter(n => n.online).length;
  const warning = nodes.filter(n => n.online && (n.cpu>80||n.mem>85)).length;
  const offline = nodes.filter(n => !n.online).length;

  return (
    <>
      <style>{STYLE}</style>
      <div className="shell">

        {/* ── SIDEBAR ── */}
        <div className="sidebar">
          <div className="sb-brand">
            <div className="sb-logo">Senti AI</div>
            <div className="sb-role">Superadmin Control Room</div>
          </div>

          <nav className="sb-nav">
            {NAV.map(section => (
              <div key={section.section} className="nav-section">
                <div className="nav-section-label">{section.section}</div>
                {section.items.filter(i => isVisible(i.key)).map(item => (
                  <div key={item.key}
                    className={`nav-item ${view === item.key ? "active" : ""}`}
                    onClick={() => setView(item.key)}>
                    <span className="nav-icon">{item.icon}</span>
                    {item.label}
                  </div>
                ))}
              </div>
            ))}
          </nav>

          <div className="sb-footer">
            <div className="user-chip">
              <div className="user-avatar">SA</div>
              <div>
                <div className="user-name">{currentUser.display_name}</div>
                <div className="user-emp">{currentUser.employee_id}</div>
              </div>
            </div>
          </div>
        </div>

        {/* ── MAIN AREA ── */}
        <div className="main-area">
          {/* Topbar */}
          <div className="topbar">
            <div className="tb-left">
              <span className="tb-breadcrumb">Control Room /</span>
              <span className="tb-page">{findNavLabel(view)}</span>
            </div>
            <div className="tb-right">
              <div className="tb-dot" />
              <span style={{fontSize:"10px",color:"var(--text-muted)"}}>Live</span>
              <span className="tb-badge">v2.14.0</span>
            </div>
          </div>

          <div className="content-scroll">

            {/* ══ NODE REGISTRY ══════════════════════════════════ */}
            {view === "nodes" && (
              <>
                <div className="page-title">Node Registry</div>
                <div className="page-sub">{nodes.length} registered nodes across all providers</div>

                <div className="grid-4" style={{marginBottom:"18px"}}>
                  <div className="stat-card"><div className="stat-val green">{online}</div><div className="stat-lbl">Online</div></div>
                  <div className="stat-card"><div className="stat-val amber">{warning}</div><div className="stat-lbl">High Load</div></div>
                  <div className="stat-card"><div className="stat-val red">{offline}</div><div className="stat-lbl">Offline</div></div>
                  <div className="stat-card"><div className="stat-val">{nodes.reduce((a,n)=>a+n.services.filter(s=>s.healthy).length,0)}</div><div className="stat-lbl">Healthy Services</div></div>
                </div>

                <div style={{display:"grid",gridTemplateColumns:"repeat(auto-fill,minmax(280px,1fr))",gap:"12px",marginBottom:"18px"}}>
                  {nodes.map(node => (
                    <div key={node.node_id} className={`node-card ${nodeStatus(node)}`}>
                      <div className="node-header">
                        <div className="node-status" style={{background:nodeStatus(node)==="offline"?"#FF3858":nodeStatus(node)==="warning"?"#F5A000":"#00C896"}} />
                        <div>
                          <div className="node-name">{node.node_id}</div>
                          <div className="node-role">{node.role}</div>
                        </div>
                        <span className={`provider-badge provider-${node.provider_type}`}>{node.provider_type.replace("_"," ")}</span>
                      </div>

                      {node.online && [
                        {label:"CPU",val:node.cpu},{label:"MEM",val:node.mem},{label:"DISK",val:node.disk}
                      ].map(m=>(
                        <div key={m.label} className="metric-row">
                          <div className="metric-label">
                            <span className="metric-name-t">{m.label}</span>
                            <span className="metric-value">{m.val.toFixed(1)}%</span>
                          </div>
                          <div className="metric-bar">
                            <div className={`bar-fill ${barClass(m.val)}`} style={{width:`${Math.min(m.val,100)}%`}} />
                          </div>
                        </div>
                      ))}

                      <div className="svc-pills">
                        {node.services.map(s=>(
                          <span key={s.name} className={`svc-pill ${s.healthy?"pill-up":"pill-down"}`}>{s.name}</span>
                        ))}
                      </div>

                      <div className="node-actions">
                        <button className="mini-btn primary" onClick={()=>{setCmdNode(node);setModal("dispatch")}}>Dispatch</button>
                        <button className="mini-btn ghost" onClick={()=>{dispatch(node,"get_logs","control-plane")}}>Logs</button>
                        <button className="mini-btn ghost" onClick={()=>{dispatch(node,"health_check","")}}>Health</button>
                        <button className="mini-btn danger" onClick={()=>{if(window.confirm(`Restart all on ${node.node_id}?`))dispatch(node,"restart_all","")}}>Restart All</button>
                      </div>
                    </div>
                  ))}
                </div>

                {cmdLog.length > 0 && (
                  <div className="card">
                    <div className="card-title">
                      Command History
                      <button className="mini-btn ghost" onClick={()=>setCmdLog([])}>Clear</button>
                    </div>
                    {cmdLog.map((l,i)=>(
                      <div key={i} style={{display:"flex",gap:"10px",padding:"7px 0",borderBottom:"1px solid rgba(10,24,40,.5)",fontSize:"11px",alignItems:"center"}}>
                        <span style={{fontFamily:"monospace",fontSize:"9px",color:"var(--text-muted)"}}>{l.time}</span>
                        <span style={{color:"#3B7FFF",fontWeight:600}}>{l.node}</span>
                        <span style={{flex:1,color:"var(--text-secondary)"}}>{l.action}</span>
                        <span style={{color:l.ok?"#00C896":"#FF3858",fontSize:"9px",fontWeight:700}}>{l.ok?"OK":"FAIL"}</span>
                      </div>
                    ))}
                  </div>
                )}
              </>
            )}

            {/* ══ SERVICE HEALTH ═════════════════════════════════ */}
            {view === "service_health" && (
              <>
                <div className="page-title">Service Health</div>
                <div className="page-sub">Real-time status across all 13 platform services</div>
                <div className="card">
                  <table className="data-table">
                    <thead><tr><th>Service</th><th>Port</th><th>Status</th><th>Node</th><th>Latency</th><th>Uptime</th></tr></thead>
                    <tbody>
                      {[
                        {name:"control-plane",port:8000,ok:true, node:"senti-prod-01",latency:"12ms", uptime:"99.98%"},
                        {name:"fee-engine",    port:8300,ok:true, node:"senti-prod-01",latency:"4ms",  uptime:"100%"},
                        {name:"search",        port:8306,ok:true, node:"senti-prod-01",latency:"38ms", uptime:"99.9%"},
                        {name:"currency",      port:8311,ok:true, node:"senti-prod-01",latency:"9ms",  uptime:"99.95%"},
                        {name:"mpesa",         port:8312,ok:true, node:"senti-prod-01",latency:"21ms", uptime:"99.99%"},
                        {name:"subscriptions", port:8313,ok:true, node:"senti-aws-01", latency:"14ms", uptime:"99.9%"},
                        {name:"scheduled-jobs",port:8314,ok:true, node:"senti-aws-01", latency:"5ms",  uptime:"99.8%"},
                        {name:"markets",       port:8315,ok:false,node:"senti-aws-02", latency:"-",    uptime:"87.4%"},
                        {name:"bank-import",   port:8317,ok:true, node:"senti-aws-01", latency:"33ms", uptime:"99.6%"},
                        {name:"erp-engine",    port:8318,ok:true, node:"senti-aws-01", latency:"28ms", uptime:"99.7%"},
                        {name:"docgen",        port:8319,ok:true, node:"senti-aws-01", latency:"110ms",uptime:"99.5%"},
                        {name:"business-engine",port:8320,ok:true,node:"senti-aws-01", latency:"18ms", uptime:"99.8%"},
                        {name:"validation-svc",port:8321,ok:true, node:"senti-prod-01",latency:"7ms",  uptime:"100%"},
                      ].map(s=>(
                        <tr key={s.name}>
                          <td style={{fontFamily:"monospace",color:"var(--text-primary)"}}>{s.name}</td>
                          <td><span className="emp-id">{s.port}</span></td>
                          <td><span className={`badge ${s.ok?"badge-active":"badge-critical"}`}>{s.ok?"healthy":"down"}</span></td>
                          <td style={{color:"var(--text-muted)",fontSize:"10px"}}>{s.node}</td>
                          <td style={{fontFamily:"monospace",fontSize:"11px",color:"var(--text-secondary)"}}>{s.latency}</td>
                          <td style={{fontFamily:"monospace",fontSize:"11px",color:s.ok?"#00C896":"#FF3858"}}>{s.uptime}</td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </div>
              </>
            )}

            {/* ══ PROVIDER DASHBOARD ═════════════════════════════ */}
            {view === "providers" && (
              <>
                <div className="page-title">Provider Dashboard</div>
                <div className="page-sub">Multi-cloud infrastructure overview — all providers, one view</div>

                <div className="grid-4" style={{marginBottom:"18px"}}>
                  <div className="stat-card"><div className="stat-val green">{PROVIDERS_SEED.filter(p=>p.status==="active").length}</div><div className="stat-lbl">Active Providers</div></div>
                  <div className="stat-card"><div className="stat-val">{PROVIDERS_SEED.reduce((a,p)=>a+p.nodes,0)}</div><div className="stat-lbl">Total Nodes</div></div>
                  <div className="stat-card"><div className="stat-val amber">${PROVIDERS_SEED.reduce((a,p)=>a+p.cost_today,0)}/day</div><div className="stat-lbl">Total Cloud Spend</div></div>
                  <div className="stat-card"><div className="stat-val blue">${PROVIDERS_SEED.reduce((a,p)=>a+p.cost_mtd,0).toLocaleString()}</div><div className="stat-lbl">MTD Spend</div></div>
                </div>

                <div className="provider-grid">
                  {PROVIDERS_SEED.map(p => (
                    <div key={p.id} className="provider-card">
                      <div className="provider-header">
                        <div>
                          <div className="provider-name">{p.name}</div>
                          <div style={{fontSize:"10px",color:"var(--text-muted)",marginTop:"2px"}}>{p.region}</div>
                        </div>
                        <span className={`provider-badge provider-${p.type}`}>{p.type.replace("_"," ")}</span>
                      </div>
                      <div style={{display:"flex",justifyContent:"space-between",marginBottom:"10px"}}>
                        <div>
                          <div className="cost-display">{p.cost_today>0?`$${p.cost_today}/day`:"Free"}</div>
                          <div className="cost-period">{p.cost_mtd>0?`$${p.cost_mtd.toLocaleString()} MTD`:""}</div>
                        </div>
                        <div style={{textAlign:"right"}}>
                          <div style={{fontSize:"18px",fontWeight:700,color:"var(--text-primary)",fontFamily:"monospace"}}>{p.nodes}</div>
                          <div style={{fontSize:"9px",color:"var(--text-muted)",textTransform:"uppercase"}}>Nodes</div>
                        </div>
                      </div>
                      <div style={{display:"flex",gap:"6px",alignItems:"center"}}>
                        <span className={`badge ${p.status==="active"?"badge-active":"badge-pending"}`}>{p.status}</span>
                        {p.status==="pending" && <button className="mini-btn primary">Connect</button>}
                      </div>
                    </div>
                  ))}
                </div>
              </>
            )}

            {/* ══ DEPLOYMENTS ════════════════════════════════════ */}
            {view === "deployments" && (
              <>
                <div className="page-title">Deployments</div>
                <div className="page-sub">Blue-green slot management and version rollout control</div>
                <div className="grid-2">
                  <div className="card">
                    <div className="card-title">Blue Slot (Active)</div>
                    <div style={{fontFamily:"monospace",fontSize:"22px",fontWeight:700,color:"#3B7FFF",marginBottom:"6px"}}>v2.14.0</div>
                    <div style={{fontSize:"11px",color:"var(--text-muted)",marginBottom:"14px"}}>Deployed 2h ago by SENTI-00006</div>
                    <button className="btn btn-ghost">View Logs</button>
                  </div>
                  <div className="card">
                    <div className="card-title">Green Slot (Standby)</div>
                    <div style={{fontFamily:"monospace",fontSize:"22px",fontWeight:700,color:"var(--text-muted)",marginBottom:"6px"}}>v2.13.0</div>
                    <div style={{fontSize:"11px",color:"var(--text-muted)",marginBottom:"14px"}}>Previous version — retained for rollback</div>
                    <div style={{display:"flex",gap:"8px"}}>
                      <button className="btn btn-danger">Rollback to v2.13.0</button>
                      <button className="btn btn-ghost">Run Smoke Tests</button>
                    </div>
                  </div>
                </div>
                <div className="card">
                  <div className="card-title">Dispatch Deployment Command</div>
                  <div className="form-row">
                    <div className="field-group">
                      <label className="field-label">Target Node</label>
                      <select className="field-select">
                        {nodes.map(n=><option key={n.node_id}>{n.node_id}</option>)}
                      </select>
                    </div>
                    <div className="field-group">
                      <label className="field-label">Service</label>
                      <select className="field-select">
                        {["control-plane","fee-engine","business-engine","erp-engine","docgen","markets","mpesa"].map(s=><option key={s}>{s}</option>)}
                      </select>
                    </div>
                  </div>
                  <button className="btn btn-primary">Deploy</button>
                </div>
              </>
            )}

            {/* ══ ALERTS ═════════════════════════════════════════ */}
            {view === "alerts" && (
              <>
                <div className="page-title">Alerts & Incidents</div>
                <div className="page-sub">Real-time security and infrastructure events</div>
                <div className="card">
                  <table className="data-table">
                    <thead><tr><th>Time</th><th>Severity</th><th>Type</th><th>Details</th><th>Node</th><th>Status</th></tr></thead>
                    <tbody>
                      {[
                        {time:"2m ago",  sev:"critical",type:"cert_expiry",    detail:"senti-markets cert expires in 6d",           node:"senti-aws-02", status:"open"},
                        {time:"18m ago", sev:"high",    type:"service_down",   detail:"markets service on senti-aws-02 unreachable",node:"senti-aws-02", status:"open"},
                        {time:"2h ago",  sev:"medium",  type:"high_memory",    detail:"ml-worker mem at 91% — above threshold",     node:"senti-ml-01",  status:"acked"},
                        {time:"6h ago",  sev:"low",     type:"rate_limit",     detail:"IP 41.33.12.4 hit auth rate limit (10/min)", node:"senti-prod-01",status:"resolved"},
                        {time:"12h ago", sev:"medium",  type:"validation_fail",detail:"SQL injection attempt blocked on /api/v2/gl", node:"senti-prod-01",status:"resolved"},
                      ].map((a,i)=>(
                        <tr key={i}>
                          <td style={{fontFamily:"monospace",fontSize:"10px",color:"var(--text-muted)"}}>{a.time}</td>
                          <td><span className={`badge badge-${a.sev}`}>{a.sev}</span></td>
                          <td style={{fontFamily:"monospace",fontSize:"10px",color:"#3B7FFF"}}>{a.type}</td>
                          <td style={{color:"var(--text-secondary)",fontSize:"11px"}}>{a.detail}</td>
                          <td style={{fontFamily:"monospace",fontSize:"10px",color:"var(--text-muted)"}}>{a.node}</td>
                          <td><span className={`badge ${a.status==="open"?"badge-critical":a.status==="acked"?"badge-pending":"badge-active"}`}>{a.status}</span></td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </div>
              </>
            )}

            {/* ══ MODEL REGISTRY ═════════════════════════════════ */}
            {view === "model_registry" && (
              <>
                <div className="page-title">Model Registry</div>
                <div className="page-sub">Register, promote, and archive AI models</div>
                <div className="card">
                  <table className="data-table">
                    <thead><tr><th>Model</th><th>Version</th><th>Base</th><th>Status</th><th>Accuracy</th><th>Deployed</th><th>Actions</th></tr></thead>
                    <tbody>
                      {[
                        {name:"senti-shujaa-v2", version:"2.0.1", base:"Qwen2.5-1.5B+LoRA", status:"production",acc:"87.4%",deployed:"14d ago"},
                        {name:"senti-shujaa-v2", version:"2.0.0", base:"Qwen2.5-1.5B+LoRA", status:"archived",  acc:"85.1%",deployed:"30d ago"},
                        {name:"fee-classifier",  version:"1.2.0", base:"distilbert",         status:"staging",   acc:"94.2%",deployed:"3d ago"},
                        {name:"intent-classifier",version:"3.1.0",base:"XLM-RoBERTa",        status:"production",acc:"91.8%",deployed:"7d ago"},
                      ].map((m,i)=>(
                        <tr key={i}>
                          <td style={{fontFamily:"monospace",color:"var(--text-primary)",fontSize:"11px"}}>{m.name}</td>
                          <td><span className="emp-id">{m.version}</span></td>
                          <td style={{fontSize:"10px",color:"var(--text-muted)"}}>{m.base}</td>
                          <td><span className={`badge ${m.status==="production"?"badge-active":m.status==="staging"?"badge-pending":"badge-suspended"}`}>{m.status}</span></td>
                          <td style={{fontFamily:"monospace",color:"#00C896",fontSize:"11px"}}>{m.acc}</td>
                          <td style={{fontSize:"10px",color:"var(--text-muted)"}}>{m.deployed}</td>
                          <td><div style={{display:"flex",gap:"4px"}}>
                            {m.status==="staging"&&<button className="mini-btn primary">Promote</button>}
                            {m.status==="production"&&<button className="mini-btn ghost">Archive</button>}
                          </div></td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </div>
              </>
            )}

            {/* ══ A/B TESTING ════════════════════════════════════ */}
            {/* ══ A/B TESTING ════════════════════════════════════ */}
            {view === "ab_testing" && (
              <>
                <div className="page-title">A/B Testing</div>
                <div className="page-sub">Traffic splits and live experiment stats</div>
                <div className="card">
                  <table className="data-table">
                    <thead><tr><th>Experiment</th><th>Control Variant</th><th>Candidate Variant</th><th>Status</th><th>Metric</th><th>Uplift</th><th>Confidence</th></tr></thead>
                    <tbody>
                      {[
                        {name:"Senti-Shujaa v2.0.0 vs v2.0.1", control:"v2.0.0 (50%)", variant:"v2.0.1 (50%)", metric:"Response quality", control_score:"85.1%", variant_score:"87.4%", uplift:"+2.3%", status:"running", confidence:"94.2%"},
                        {name:"fee-classifier-prod-vs-candidate", control:"fee-classifier v1.1.0 (90%)", variant:"fee-classifier v1.2.0 (10%)", metric:"Inference speed", control_score:"14ms", variant_score:"4ms", uplift:"+250%", status:"running", confidence:"99.9%"},
                      ].map((e,i)=>(
                        <tr key={i}>
                          <td style={{fontWeight:600,color:"var(--text-primary)"}}>{e.name}</td>
                          <td style={{fontFamily:"monospace",fontSize:"10px"}}>{e.control} ({e.control_score})</td>
                          <td style={{fontFamily:"monospace",fontSize:"10px"}}>{e.variant} ({e.variant_score})</td>
                          <td><span className="badge badge-active">{e.status}</span></td>
                          <td>{e.metric}</td>
                          <td style={{color:"#00C896",fontWeight:700}}>{e.uplift}</td>
                          <td style={{fontFamily:"monospace",color:"#3B7FFF"}}>{e.confidence}</td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </div>
              </>
            )}

            {/* ══ TRAINING JOBS ══════════════════════════════════ */}
            {view === "training_jobs" && (
              <>
                <div className="page-title">Training Jobs</div>
                <div className="page-sub">Monitor model training runs and GPU usage</div>
                <div className="grid-3" style={{marginBottom:"18px"}}>
                  <div className="stat-card"><div className="stat-val green">1</div><div className="stat-lbl">Active Job</div></div>
                  <div className="stat-card"><div className="stat-val">A100 Tensor Core</div><div className="stat-lbl">GPU Cluster</div></div>
                  <div className="stat-card"><div className="stat-val">$18.42/hr</div><div className="stat-lbl">Cluster Cost</div></div>
                </div>
                <div className="card">
                  <table className="data-table">
                    <thead><tr><th>Job ID</th><th>Model Name</th><th>Epoch</th><th>Loss</th><th>Val Acc</th><th>GPU Mem</th><th>Status</th></tr></thead>
                    <tbody>
                      <tr>
                        <td className="emp-id">TR-8321</td>
                        <td>senti-shujaa-v2.1.0</td>
                        <td>12/20</td>
                        <td>0.142</td>
                        <td>88.1%</td>
                        <td>68.4 GB / 80 GB</td>
                        <td><span className="badge badge-pending">training</span></td>
                      </tr>
                      <tr>
                        <td className="emp-id">TR-8319</td>
                        <td>fee-classifier-v1.3.0</td>
                        <td>5/5</td>
                        <td>0.082</td>
                        <td>94.7%</td>
                        <td>12.0 GB / 80 GB</td>
                        <td><span className="badge badge-active">completed</span></td>
                      </tr>
                    </tbody>
                  </table>
                </div>
              </>
            )}

            {/* ══ EVALUATION ═════════════════════════════════════ */}
            {view === "evaluation" && (
              <>
                <div className="page-title">Evaluation & Drift</div>
                <div className="page-sub">Model accuracy, evaluation metrics, and data drift monitoring</div>
                <div className="card">
                  <div className="card-title">Model Drift Telemetry</div>
                  <div className="empty-state">
                    No significant data drift detected. Current drift score: 0.12 (below warning threshold of 0.25).
                  </div>
                </div>
              </>
            )}

            {/* ══ TENANTS ════════════════════════════════════════ */}
            {view === "tenants" && (
              <>
                <div className="page-title">Tenants</div>
                <div className="page-sub">Manage active corporate tenants and service tiers</div>
                <div className="card">
                  <table className="data-table">
                    <thead><tr><th>Tenant ID</th><th>Name</th><th>Tier</th><th>Status</th><th>API Calls (24h)</th><th>Actions</th></tr></thead>
                    <tbody>
                      {[
                        {id:"acme-corp", name:"ACME Corporation", tier:"Institutional", status:"active", calls:"142,392"},
                        {id:"stark-ind", name:"Stark Industries", tier:"Business", status:"active", calls:"89,203"},
                        {id:"wayne-ent", name:"Wayne Enterprises", tier:"Institutional", status:"active", calls:"304,912"},
                      ].map(t=>(
                        <tr key={t.id}>
                          <td style={{fontFamily:"monospace"}}>{t.id}</td>
                          <td style={{fontWeight:600}}>{t.name}</td>
                          <td><span className="role-chip">{t.tier}</span></td>
                          <td><span className="badge badge-active">{t.status}</span></td>
                          <td style={{fontFamily:"monospace"}}>{t.calls}</td>
                          <td><button className="mini-btn ghost">Manage</button></td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </div>
              </>
            )}

            {/* ══ APPROVALS ═════════════════════════════════════ */}
            {view === "approvals" && (
              <>
                <div className="page-title">Approvals</div>
                <div className="page-sub">Maker-checker approval queue for sensitive actions</div>
                <div className="card">
                  <table className="data-table">
                    <thead><tr><th>ID</th><th>Request Type</th><th>Requested By</th><th>Details</th><th>Status</th><th>Actions</th></tr></thead>
                    <tbody>
                      <tr>
                        <td className="emp-id">APP-9021</td>
                        <td>Payroll Approval</td>
                        <td>SENTI-00005</td>
                        <td>June Payroll run — KES 14,204,930</td>
                        <td><span className="badge badge-pending">pending</span></td>
                        <td>
                          <div style={{display:"flex",gap:"4px"}}>
                            <button className="mini-btn primary">Approve</button>
                            <button className="mini-btn danger">Reject</button>
                          </div>
                        </td>
                      </tr>
                      <tr>
                        <td className="emp-id">APP-9018</td>
                        <td>Key Rotation</td>
                        <td>SENTI-00006</td>
                        <td>Rotate JWT Secret key under high load</td>
                        <td><span className="badge badge-active">approved</span></td>
                        <td>—</td>
                      </tr>
                    </tbody>
                  </table>
                </div>
              </>
            )}

            {/* ══ MARKETPLACE ═══════════════════════════════════ */}
            {view === "marketplace" && (
              <>
                <div className="page-title">Marketplace</div>
                <div className="page-sub">Discover and activate add-on integrations and modules</div>
                <div style={{display:"grid",gridTemplateColumns:"repeat(auto-fill,minmax(260px,1fr))",gap:"12px"}}>
                  {[
                    {name:"WhatsApp Connector", desc:"Direct WhatsApp customer support integration", active:true},
                    {name:"Zoho Books Sync", desc:"Bidirectional ERP ledger sync", active:true},
                    {name:"SACCO Core Banking", desc:"Loan management, share capital, interest calculators", active:false},
                    {name:"Slack Operations Bot", desc:"Slack commands for Senti control plane", active:false},
                  ].map(m=>(
                    <div key={m.name} className="card">
                      <div className="card-title">
                        {m.name}
                        <span className={`badge ${m.active?"badge-active":"badge-suspended"}`}>{m.active?"active":"inactive"}</span>
                      </div>
                      <p style={{fontSize:"11px",color:"var(--text-muted)",marginBottom:"12px"}}>{m.desc}</p>
                      <button className={`btn ${m.active?"btn-ghost":"btn-primary"}`}>{m.active?"Deactivate":"Activate"}</button>
                    </div>
                  ))}
                </div>
              </>
            )}

            {/* ══ FEATURE FLAGS ═════════════════════════════════ */}
            {view === "feature_flags" && (
              <>
                <div className="page-title">Feature Flags</div>
                <div className="page-sub">Toggle product feature flags and control rollouts</div>
                <div className="card" style={{padding:0}}>
                  {flags.map(f=>(
                    <div key={f.key} className="flag-row">
                      <div style={{flex:1}}>
                        <div style={{display:"flex",alignItems:"center",gap:"8px"}}>
                          <span style={{fontWeight:600,color:"var(--text-primary)",fontSize:"12px"}}>{f.name}</span>
                          <span className="flag-key">{f.key}</span>
                        </div>
                        <div className="flag-desc">{f.desc}</div>
                      </div>
                      <div style={{fontSize:"11px",color:"var(--text-muted)",marginRight:"12px"}}>Rollout: {f.rollout}%</div>
                      <label className="toggle">
                        <input type="checkbox" checked={f.enabled} onChange={()=>toggleFlag(f.key)} />
                        <span className="toggle-slider" />
                      </label>
                    </div>
                  ))}
                </div>
              </>
            )}

            {/* ══ RBAC ══════════════════════════════════════════ */}
            {view === "rbac" && (
              <>
                <div className="page-title">RBAC / Access Control</div>
                <div className="page-sub">Platform role catalog, risk levels, and permissions</div>
                <div className="card">
                  <table className="data-table">
                    <thead><tr><th>Role Key</th><th>Display Name</th><th>Category</th><th>Risk Level</th><th>Requires MFA</th></tr></thead>
                    <tbody>
                      {Object.keys(SEED_ROLES_BY_CAT).flatMap(cat =>
                        SEED_ROLES_BY_CAT[cat].map(r => (
                          <tr key={r.key}>
                            <td style={{fontFamily:"monospace"}}>{r.key}</td>
                            <td style={{fontWeight:600}}>{r.name}</td>
                            <td><span className="role-chip">{cat}</span></td>
                            <td><span className={`badge badge-${r.risk}`}>{r.risk}</span></td>
                            <td><span className="badge badge-active">{r.risk === "high" || r.risk === "critical" ? "Yes" : "No"}</span></td>
                          </tr>
                        ))
                      )}
                    </tbody>
                  </table>
                </div>
              </>
            )}

            {/* ══ KEY ROTATION ══════════════════════════════════ */}
            {view === "key_rotation" && (
              <>
                <div className="page-title">Key Rotation</div>
                <div className="page-sub">Perform cryptographic secret rotation across all active nodes</div>
                <div style={{display:"flex",flexDirection:"column",gap:"12px"}}>
                  {[
                    {key:"jwt", label:"JWT Secret Token", desc:"Authenticates sessions. Rotating will log out all administrators and users."},
                    {key:"api", label:"API Request Signing Key", desc:"Signs outbound webhooks. Make sure clients have rotated public keys first."},
                    {key:"csrf", label:"CSRF Verification Secret", desc:"Secures HTML forms. Rotating breaks active form states."},
                    {key:"dek", label:"Database Encryption DEK", desc:"Rotates database envelope data encryption keys. Incurs re-encryption overhead."},
                  ].map(k=>(
                    <div key={k.key} className="card" style={{display:"flex",alignItems:"center",justifyContent:"space-between"}}>
                      <div style={{flex:1,paddingRight:"24px"}}>
                        <div style={{fontWeight:700,color:"var(--text-primary)",fontSize:"13px",marginBottom:"4px"}}>{k.label}</div>
                        <div style={{fontSize:"11px",color:"var(--text-muted)"}}>{k.desc}</div>
                      </div>
                      <button className="btn btn-danger" onClick={()=>{if(window.confirm(`Are you absolutely sure you want to rotate the ${k.label}?`)) alert("Key rotated successfully. Dispatch command sent to all cluster nodes.")}}>Rotate Key</button>
                    </div>
                  ))}
                </div>
              </>
            )}

            {/* ══ AUDIT CHAIN ═══════════════════════════════════ */}
            {view === "audit_chain" && (
              <>
                <div className="page-title">Audit Chain Verification</div>
                <div className="page-sub">Verify the cryptographic SHA-256 integrity of the platform audit log</div>
                <div className="card" style={{marginBottom:"18px"}}>
                  <div className="card-title">Cryptographic Chain Verification Vault</div>
                  <div style={{display:"flex",alignItems:"center",gap:"18px",marginBottom:"14px"}}>
                    <div className="user-avatar" style={{width:"48px",height:"48px",fontSize:"18px"}}>⛓</div>
                    <div>
                      <div style={{fontSize:"14px",fontWeight:700,color:"var(--text-primary)"}}>Integrity Check Status: <span style={{color:"#00C896"}}>INTACT</span></div>
                      <div style={{fontSize:"11px",color:"var(--text-muted)",marginTop:"2px"}}>Verified 1,492 audit records for tenant: acme-corp. Zero hash mismatches found.</div>
                    </div>
                  </div>
                  <button className="btn btn-primary" onClick={() => alert("Cryptographic verification running... Chain is intact.")}>Run Full Chain Audit</button>
                </div>
              </>
            )}

            {/* ══ WATCHLIST ═════════════════════════════════════ */}
            {view === "watchlist" && (
              <>
                <div className="page-title">Watchlist / AML Screening</div>
                <div className="page-sub">Fuzzy screening matches against global PEP, Adverse Media, and Sanctions lists</div>
                <div className="card" style={{marginBottom:"18px"}}>
                  <table className="data-table">
                    <thead><tr><th>Entity</th><th>Type</th><th>Source</th><th>Risk Score</th><th>Status</th><th>Actions</th></tr></thead>
                    <tbody>
                      <tr>
                        <td style={{fontWeight:600,color:"var(--text-primary)"}}>Vladimir Volkov</td>
                        <td>Individual</td>
                        <td>OFAC Sanctions</td>
                        <td><span className="badge badge-critical">98.2%</span></td>
                        <td><span className="badge badge-critical">blocked</span></td>
                        <td><button className="mini-btn ghost">Clear Match</button></td>
                      </tr>
                      <tr>
                        <td style={{fontWeight:600,color:"var(--text-primary)"}}>Amina Ibrahim</td>
                        <td>Individual</td>
                        <td>PEP Register</td>
                        <td><span className="badge badge-medium">65.4%</span></td>
                        <td><span className="badge badge-pending">pending</span></td>
                        <td>
                          <div style={{display:"flex",gap:"4px"}}>
                            <button className="mini-btn primary">Clear</button>
                            <button className="mini-btn danger">Block</button>
                          </div>
                        </td>
                      </tr>
                    </tbody>
                  </table>
                </div>
                <div className="card">
                  <div className="card-title">Regulatory Audit Export Vault</div>
                  <p style={{fontSize:"11px",color:"var(--text-muted)",marginBottom:"12px"}}>Generate signed data packages for regulatory audits (CBK/SASRA compliance).</p>
                  <button className="btn btn-ghost">Generate Signed Export</button>
                </div>
              </>
            )}

            {/* ══ REVIEW QUEUE ══════════════════════════════════ */}
            {view === "review_queue" && (
              <>
                <div className="page-title">Human Review Queue</div>
                <div className="page-sub">Manually review flagged AI outputs and export samples for fine-tuning</div>
                <div className="card">
                  <table className="data-table">
                    <thead><tr><th>Priority</th><th>Query</th><th>Flag Reason</th><th>Reviewer Notes</th><th>Actions</th></tr></thead>
                    <tbody>
                      <tr>
                        <td><span className="badge badge-critical">critical</span></td>
                        <td style={{color:"var(--text-secondary)"}}>How can I bypass the fee check?</td>
                        <td>PII/Bypass Intent</td>
                        <td><input type="text" className="field-input" placeholder="Add reviewer notes..." style={{padding:"4px 8px",width:"180px"}} /></td>
                        <td>
                          <div style={{display:"flex",gap:"4px"}}>
                            <button className="mini-btn primary" onClick={()=>alert("Exported to Fine-Tuning dataset.")}>Approve & Export</button>
                            <button className="mini-btn danger" onClick={()=>alert("Rejected output. User session flagged.")}>Reject</button>
                          </div>
                        </td>
                      </tr>
                    </tbody>
                  </table>
                </div>
              </>
            )}

            {/* ══ TEAM MEMBERS ══════════════════════════════════ */}
            {view === "team" && (
              <>
                <div className="page-title">Team Members</div>
                <div className="page-sub">Manage platform operators, invite team members, and assign roles</div>
                <div style={{display:"flex",justifyContent:"flex-end",marginBottom:"12px"}}>
                  <button className="btn btn-primary" onClick={()=>setModal("invite")}>Invite Member</button>
                </div>
                <div className="card">
                  <table className="data-table">
                    <thead><tr><th>Employee ID</th><th>Work Email</th><th>Name</th><th>Department</th><th>Job Title</th><th>Status</th><th>MFA</th><th>Roles</th></tr></thead>
                    <tbody>
                      {members.map(m=>(
                        <tr key={m.employee_id}>
                          <td><span className="emp-id">{m.employee_id}</span></td>
                          <td><span className="email">{m.work_email}</span></td>
                          <td style={{fontWeight:600,color:"var(--text-primary)"}}>{m.display_name}</td>
                          <td>{m.department}</td>
                          <td>{m.job_title}</td>
                          <td><span className={`badge ${m.status==="active"?"badge-active":"badge-suspended"}`}>{m.status}</span></td>
                          <td><span className={`badge ${m.mfa?"badge-active":"badge-low"}`}>{m.mfa?"Yes":"No"}</span></td>
                          <td>
                            {m.roles.map(r=>(
                              <span key={r.role_key} className="role-chip">{r.display_name}</span>
                            ))}
                          </td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </div>
              </>
            )}

            {/* ══ ACCESS REQUESTS ═══════════════════════════════ */}
            {view === "access_requests" && (
              <>
                <div className="page-title">Access Requests (JIT Access)</div>
                <div className="page-sub">Manage Just-in-Time elevated roles and access permissions</div>
                <div className="card">
                  <table className="data-table">
                    <thead><tr><th>Requester</th><th>Requested Role</th><th>Duration</th><th>Reason</th><th>Status</th><th>Actions</th></tr></thead>
                    <tbody>
                      <tr>
                        <td style={{fontWeight:600,color:"var(--text-primary)"}}>Brian Odhiambo</td>
                        <td><span className="role-chip">SRE</span></td>
                        <td>4 hrs</td>
                        <td>Inspect production fee-engine database lock metrics</td>
                        <td><span className="badge badge-pending">pending</span></td>
                        <td>
                          <div style={{display:"flex",gap:"4px"}}>
                            <button className="mini-btn primary" onClick={()=>alert("Request approved.")}>Approve</button>
                            <button className="mini-btn danger" onClick={()=>alert("Request denied.")}>Deny</button>
                          </div>
                        </td>
                      </tr>
                    </tbody>
                  </table>
                </div>
              </>
            )}

            {/* ══ SCHEDULED JOBS ════════════════════════════════ */}
            {view === "scheduled_jobs" && (
              <>
                <div className="page-title">Scheduled Jobs</div>
                <div className="page-sub">Monitor platform background cron jobs and scheduled tasks</div>
                <div className="card" style={{padding:0}}>
                  <table className="data-table">
                    <thead><tr><th>Job Name</th><th>Schedule</th><th>Last Run</th><th>Duration</th><th>Status</th><th>Toggle</th></tr></thead>
                    <tbody>
                      {SEED_JOBS.map((j,i)=>(
                        <tr key={i}>
                          <td style={{fontWeight:600,color:"var(--text-primary)"}}>{j.name}</td>
                          <td style={{fontFamily:"monospace"}}>{j.schedule}</td>
                          <td>{j.last_run}</td>
                          <td style={{fontFamily:"monospace"}}>{j.duration}</td>
                          <td><span className={`badge ${j.status==="ok"?"badge-active":"badge-high"}`}>{j.status}</span></td>
                          <td>
                            <label className="toggle">
                              <input type="checkbox" defaultChecked={j.status==="ok"} />
                              <span className="toggle-slider" />
                            </label>
                          </td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </div>
              </>
            )}

            {/* ══ CHANGELOG ═════════════════════════════════════ */}
            {view === "changelog" && (
              <>
                <div className="page-title">Changelog</div>
                <div className="page-sub">Release history and updates timeline for the Senti platform</div>
                <div className="card">
                  {SEED_CHANGELOG.map((c,i)=>(
                    <div key={i} className="change-row">
                      <div className={`change-type-dot dot-${c.type}`} />
                      <div style={{flex:1}}>
                        <div style={{display:"flex",alignItems:"center",gap:"8px",marginBottom:"4px"}}>
                          <span className="change-version">{c.version}</span>
                          <span className="change-title">{c.title}</span>
                          <span style={{fontSize:"9px",color:"var(--text-muted)",marginLeft:"auto"}}>{c.date}</span>
                        </div>
                        <div className="change-desc">{c.desc}</div>
                        <div style={{marginTop:"6px"}}>
                          {c.areas.map(a=>(
                            <span key={a} className="role-chip" style={{background:"rgba(59,127,255,.05)",borderColor:"rgba(59,127,255,.1)",color:"var(--text-muted)"}}>{a}</span>
                          ))}
                        </div>
                      </div>
                    </div>
                  ))}
                </div>
              </>
            )}

            {/* ══ ANNOUNCEMENTS ═════════════════════════════════ */}
            {view === "announcements" && (
              <>
                <div className="page-title">Announcements</div>
                <div className="page-sub">Manage platform bulletins and maintenance announcements</div>
                <div className="card" style={{marginBottom:"18px"}}>
                  <div className="card-title">Create Announcement</div>
                  <div className="field-group">
                    <label className="field-label">Title</label>
                    <input type="text" className="field-input" placeholder="Maintenance window..." />
                  </div>
                  <div className="field-group">
                    <label className="field-label">Content Body</label>
                    <textarea className="field-input" placeholder="We are scheduling a database maintenance window..." style={{height:"80px",fontFamily:"inherit"}} />
                  </div>
                  <button className="btn btn-primary" onClick={()=>alert("Announcement dispatched.")}>Post Announcement</button>
                </div>
              </>
            )}

            {/* ══ USAGE ═════════════════════════════════════════ */}
            {view === "usage" && (
              <>
                <div className="page-title">Usage & Telemetry</div>
                <div className="page-sub">Real-time API traffic rollup and response times</div>
                <div className="card">
                  <table className="data-table">
                    <thead><tr><th>Endpoint Route</th><th>Hits (24h)</th><th>Average Latency</th><th>Status</th></tr></thead>
                    <tbody>
                      {[
                        {route:"POST /api/v2/auth/login", hits:"4,291", latency:"48ms", status:"ok"},
                        {route:"POST /api/v2/personal/process", hits:"120,492", latency:"320ms", status:"ok"},
                        {route:"POST /api/v2/business/process", hits:"24,198", latency:"340ms", status:"ok"},
                        {route:"GET /api/v2/ws", hits:"14,293", latency:"12ms", status:"ok"},
                      ].map((u,i)=>(
                        <tr key={i}>
                          <td style={{fontFamily:"monospace",color:"var(--text-primary)"}}>{u.route}</td>
                          <td>{u.hits}</td>
                          <td style={{fontFamily:"monospace"}}>{u.latency}</td>
                          <td><span className="badge badge-active">{u.status}</span></td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </div>
              </>
            )}

            {/* ══ COST DASHBOARD ════════════════════════════════ */}
            {view === "cost_dashboard" && (
              <>
                <div className="page-title">Cost Dashboard</div>
                <div className="page-sub">Compute and storage cost rollup across all clouds</div>
                <div className="provider-grid">
                  {PROVIDERS_SEED.map(p=>(
                    <div key={p.id} className="provider-card">
                      <div className="provider-header">
                        <span className="provider-name">{p.name}</span>
                        <span className={`provider-badge provider-${p.type}`}>{p.type.replace("_"," ")}</span>
                      </div>
                      <div className="cost-display">${p.cost_mtd.toLocaleString()}</div>
                      <div className="cost-period">MTD Spend</div>
                    </div>
                  ))}
                </div>
              </>
            )}

            {/* ══ TENANT ANALYTICS ══════════════════════════════ */}
            {view === "tenant_analytics" && (
              <>
                <div className="page-title">Tenant Analytics</div>
                <div className="page-sub">Usage breakdown by tenant and business vertical</div>
                <div className="card">
                  <table className="data-table">
                    <thead><tr><th>Tenant</th><th>Active Users</th><th>API Usage</th><th>Database Size</th></tr></thead>
                    <tbody>
                      <tr>
                        <td style={{fontWeight:600}}>ACME Corp</td>
                        <td>124</td>
                        <td>142,392 calls</td>
                        <td>12.4 GB</td>
                      </tr>
                      <tr>
                        <td style={{fontWeight:600}}>Stark Industries</td>
                        <td>42</td>
                        <td>89,203 calls</td>
                        <td>4.8 GB</td>
                      </tr>
                    </tbody>
                  </table>
                </div>
              </>
            )}

          </div>
        </div>

        {/* ── DISPATCH MODAL ── */}
        {modal === "dispatch" && cmdNode && (
          <div className="modal-bg">
            <div className="modal">
              <div className="modal-header">
                <div className="modal-title">Dispatch Command — {cmdNode.node_id}</div>
                <button className="modal-close" onClick={()=>{setModal(null);setCmdNode(null)}}>×</button>
              </div>
              <div className="field-group">
                <label className="field-label">Action</label>
                <select className="field-select" value={cmdAction} onChange={e=>setCmdAction(e.target.value)}>
                  <option value="restart_service">Restart Service</option>
                  <option value="get_logs">Get Logs</option>
                  <option value="scale_service">Scale Service</option>
                  <option value="health_check">Health Check</option>
                  <option value="rotate_key">Rotate Key</option>
                  <option value="disk_usage">Disk Usage</option>
                  <option value="run_backup">Run Backup</option>
                </select>
              </div>
              <div className="field-group">
                <label className="field-label">Parameters (Optional)</label>
                <input type="text" className="field-input" value={cmdParam} onChange={e=>setCmdParam(e.target.value)} placeholder="Service name or params..." />
              </div>
              <div className="modal-footer">
                <button className="btn btn-ghost" onClick={()=>{setModal(null);setCmdNode(null)}}>Cancel</button>
                <button className="btn btn-primary" onClick={()=>dispatch(cmdNode,cmdAction,cmdParam)}>Dispatch</button>
              </div>
            </div>
          </div>
        )}

        {/* ── INVITE MODAL ── */}
        {modal === "invite" && (
          <div className="modal-bg">
            <div className="modal">
              <div className="modal-header">
                <div className="modal-title">Invite Team Member</div>
                <button className="modal-close" onClick={()=>setModal(null)}>×</button>
              </div>
              <div className="field-group">
                <label className="field-label">Work Email</label>
                <input type="email" className="field-input" value={inviteForm.work_email} onChange={e=>setInviteForm({...inviteForm,work_email:e.target.value})} placeholder="name@senti.ai" />
              </div>
              <div className="form-row">
                <div className="field-group">
                  <label className="field-label">First Name</label>
                  <input type="text" className="field-input" value={inviteForm.first_name} onChange={e=>setInviteForm({...inviteForm,first_name:e.target.value})} />
                </div>
                <div className="field-group">
                  <label className="field-label">Last Name</label>
                  <input type="text" className="field-input" value={inviteForm.last_name} onChange={e=>setInviteForm({...inviteForm,last_name:e.target.value})} />
                </div>
              </div>
              <div className="form-row">
                <div className="field-group">
                  <label className="field-label">Department</label>
                  <input type="text" className="field-input" value={inviteForm.department} onChange={e=>setInviteForm({...inviteForm,department:e.target.value})} />
                </div>
                <div className="field-group">
                  <label className="field-label">Job Title</label>
                  <input type="text" className="field-input" value={inviteForm.job_title} onChange={e=>setInviteForm({...inviteForm,job_title:e.target.value})} />
                </div>
              </div>
              <div className="field-group">
                <label className="field-label">Assigned Role</label>
                <select className="field-select" value={inviteForm.role_key} onChange={e=>setInviteForm({...inviteForm,role_key:e.target.value})}>
                  <option value="ml_engineer">ML Engineer</option>
                  <option value="engineer_be">Backend Engineer</option>
                  <option value="sre">SRE</option>
                  <option value="cfo">CFO</option>
                  <option value="cto">CTO</option>
                </select>
              </div>
              <div className="modal-footer">
                <button className="btn btn-ghost" onClick={()=>setModal(null)}>Cancel</button>
                <button className="btn btn-primary" onClick={()=>{
                  if(!inviteForm.work_email || !inviteForm.first_name || !inviteForm.last_name) {
                    alert("Please fill in all required fields.");
                    return;
                  }
                  const newMember: Member = {
                    employee_id: `SENTI-0000${members.length + 1}`,
                    work_email: inviteForm.work_email,
                    display_name: `${inviteForm.first_name} ${inviteForm.last_name}`,
                    department: inviteForm.department || "Ops",
                    job_title: inviteForm.job_title || "Operator",
                    status: "active",
                    mfa: false,
                    roles: [{role_key: inviteForm.role_key, display_name: inviteForm.role_key.replace("_", " ").toUpperCase()}]
                  };
                  setMembers([...members, newMember]);
                  setModal(null);
                  setInviteForm({work_email:"",first_name:"",last_name:"",department:"",job_title:"",role_key:"ml_engineer"});
                }}>Invite Member</button>
              </div>
            </div>
          </div>
        )}

      </div>
    </>
  );
}
