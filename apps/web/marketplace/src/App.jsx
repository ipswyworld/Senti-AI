// Standalone marketplace screen — accessible from all 3 web apps
// Tier-aware: shows what is available, what requires upgrade
// Sections: Featured, Tools, Skills, MCP, Integrations, Templates, Packs, Data Feeds

import { useState, useEffect } from "react";

const API_URL = import.meta.env.VITE_API_URL || window.SENTI_API_URL || 'http://localhost:8000';

const sentiFetch = async (path, options = {}) => {
  const token = localStorage.getItem('token') || localStorage.getItem('senti_token') || '';
  const resp = await fetch(`${API_URL}${path}`, {
    ...options,
    headers: {
      'Content-Type': 'application/json',
      ...(token ? { 'Authorization': `Bearer ${token}` } : {}),
      ...(options.headers || {}),
    },
  });

  if (resp.status === 401) {
    localStorage.removeItem('token');
    localStorage.removeItem('senti_token');
    window.location.href = '/login';
    return null;
  }

  if (!resp.ok) {
    const err = await resp.json().catch(() => ({ error: resp.statusText }));
    throw new Error(err.error || 'Request failed');
  }

  return resp.status === 204 ? null : resp.json();
};

export { sentiFetch, API_URL };

const STYLE = `
  @import url('https://fonts.googleapis.com/css2?family=Syne:wght@700;800&family=Plus+Jakarta+Sans:wght@400;500;600;700&family=JetBrains+Mono:wght@400;500&display=swap');

  *, *::before, *::after { box-sizing: border-box; margin: 0; padding: 0; }

  :root {
    --bg:        #04060E;
    --surface:   #08101E;
    --surface-2: #0D1828;
    --border:    #142234;
    --border-2:  #1C3048;
    --text:      #B8D0E8;
    --text-b:    #DCF2FF;
    --muted:     #3A566E;
    --radius:    10px;
    /* Tier colors */
    --personal:  #00C896;
    --business:  #3B7FFF;
    --inst:      #C8A000;
    /* Section accents */
    --tools:     #00C896;
    --skills:    #7C5FFF;
    --mcp:       #FF6B35;
    --integrations: #3B7FFF;
    --templates: #00B8D4;
    --packs:     #C8A000;
    --data:      #FF3B6B;
  }

  html, body { background: var(--bg); color: var(--text); font-family: "Plus Jakarta Sans", sans-serif; font-size: 14px; line-height: 1.5; min-height: 100vh; }

  /* ── TOPBAR ── */
  .topbar {
    position: sticky; top: 0; z-index: 100;
    display: flex; align-items: center; gap: 20px; justify-content: space-between;
    padding: 0 32px; height: 56px;
    background: rgba(4,6,14,0.96); backdrop-filter: blur(16px);
    border-bottom: 1px solid var(--border);
  }
  .topbar-left  { display: flex; align-items: center; gap: 16px; }
  .back-btn     { display: flex; align-items: center; gap: 7px; font-size: 13px; font-weight: 600; color: var(--muted); cursor: pointer; padding: 6px 12px; border-radius: 7px; border: 1px solid var(--border); background: transparent; font-family: inherit; transition: all 0.15s; }
  .back-btn:hover { color: var(--text-b); border-color: var(--border-2); }
  .mp-brand     { display: flex; align-items: center; gap: 8px; }
  .mp-brand-icon{ width: 26px; height: 26px; background: linear-gradient(135deg, #3B7FFF, #7C5FFF); border-radius: 6px; display: flex; align-items: center; justify-content: center; }
  .mp-brand-icon span { font-family: "Syne", sans-serif; font-size: 12px; font-weight: 800; color: white; }
  .mp-brand-name{ font-family: "Syne", sans-serif; font-size: 15px; font-weight: 700; color: var(--text-b); }
  .mp-brand-sub { font-size: 10px; font-weight: 700; padding: 2px 6px; border-radius: 4px; background: rgba(124,95,255,0.15); border: 1px solid rgba(124,95,255,0.3); color: #7C5FFF; letter-spacing: 0.08em; }
  .topbar-right { display: flex; align-items: center; gap: 10px; }

  /* ── SEARCH ── */
  .search-bar { display: flex; align-items: center; gap: 10px; background: var(--surface); border: 1px solid var(--border); border-radius: 10px; padding: 8px 16px; width: 360px; transition: border-color 0.15s; }
  .search-bar:focus-within { border-color: #7C5FFF; box-shadow: 0 0 0 3px rgba(124,95,255,0.1); }
  .search-bar input { background: transparent; border: none; outline: none; color: var(--text-b); font-family: inherit; font-size: 13px; width: 100%; }
  .search-bar input::placeholder { color: var(--muted); }
  .search-icon { color: var(--muted); font-size: 14px; flex-shrink: 0; }

  /* ── TIER FILTER ── */
  .tier-filter { display: flex; gap: 4px; background: var(--surface); border: 1px solid var(--border); border-radius: 8px; padding: 3px; }
  .tier-btn { padding: 4px 12px; border-radius: 6px; font-size: 11px; font-weight: 700; cursor: pointer; border: none; background: transparent; font-family: inherit; color: var(--muted); transition: all 0.12s; letter-spacing: 0.04em; text-transform: uppercase; }
  .tier-btn.personal.active  { background: rgba(0,200,150,0.15);  color: var(--personal);  }
  .tier-btn.business.active  { background: rgba(59,127,255,0.15); color: var(--business);  }
  .tier-btn.inst.active      { background: rgba(200,160,0,0.15);  color: var(--inst);      }
  .tier-btn.all.active       { background: var(--surface-2);      color: var(--text-b);    }

  /* ── LAYOUT ── */
  .layout { display: grid; grid-template-columns: 220px 1fr; min-height: calc(100vh - 56px); }

  /* ── LEFT SIDEBAR ── */
  .sidebar { background: var(--surface); border-right: 1px solid var(--border); padding: 20px 0; position: sticky; top: 56px; height: calc(100vh - 56px); overflow-y: auto; }
  .sidebar::-webkit-scrollbar { width: 3px; }
  .sidebar::-webkit-scrollbar-thumb { background: var(--border-2); border-radius: 2px; }
  .sb-section { margin-bottom: 24px; }
  .sb-head { font-size: 10px; font-weight: 700; letter-spacing: 0.1em; text-transform: uppercase; color: var(--muted); padding: 0 16px 6px; }
  .sb-item { display: flex; align-items: center; gap: 9px; padding: 7px 16px; font-size: 12px; font-weight: 600; color: var(--muted); cursor: pointer; transition: all 0.12s; border-left: 2px solid transparent; }
  .sb-item:hover { color: var(--text-b); background: var(--surface-2); }
  .sb-item.active { color: var(--text-b); background: var(--surface-2); border-left-color: var(--section-color, #7C5FFF); }
  .sb-dot { width: 7px; height: 7px; border-radius: 50%; background: var(--section-color, var(--muted)); flex-shrink: 0; }
  .sb-count { margin-left: auto; font-size: 10px; font-family: "JetBrains Mono", monospace; color: var(--muted); }
  .sb-item.active .sb-count { color: inherit; }
  .sb-divider { height: 1px; background: var(--border); margin: 6px 16px; }

  /* ── MAIN ── */
  .main { padding: 28px 32px; overflow-y: auto; }

  /* ── HERO BANNER ── */
  .hero-banner { background: linear-gradient(135deg, rgba(124,95,255,0.12), rgba(59,127,255,0.08), rgba(0,200,150,0.06)); border: 1px solid rgba(124,95,255,0.2); border-radius: 14px; padding: 28px 32px; margin-bottom: 28px; display: grid; grid-template-columns: 1fr auto; align-items: center; gap: 24px; }
  .hero-tag    { font-size: 10px; font-weight: 700; letter-spacing: 0.12em; text-transform: uppercase; color: #7C5FFF; margin-bottom: 8px; }
  .hero-title  { font-family: "Syne", sans-serif; font-size: 26px; font-weight: 800; color: var(--text-b); margin-bottom: 6px; }
  .hero-sub    { font-size: 13px; color: var(--muted); line-height: 1.6; max-width: 500px; }
  .hero-stats  { display: flex; flex-direction: column; gap: 8px; text-align: right; }
  .hero-stat-val { font-family: "Syne", sans-serif; font-size: 22px; font-weight: 800; color: var(--text-b); }
  .hero-stat-lbl { font-size: 10px; color: var(--muted); text-transform: uppercase; letter-spacing: 0.08em; }

  /* ── SECTION HEADER ── */
  .section-hdr { display: flex; align-items: center; justify-content: space-between; margin-bottom: 16px; }
  .section-title-wrap { display: flex; align-items: center; gap: 10px; }
  .section-dot { width: 10px; height: 10px; border-radius: 50%; }
  .section-title { font-family: "Syne", sans-serif; font-size: 18px; font-weight: 700; color: var(--text-b); }
  .section-sub   { font-size: 12px; color: var(--muted); }
  .view-all-btn  { font-size: 12px; font-weight: 600; color: var(--muted); cursor: pointer; padding: 5px 12px; border-radius: 6px; border: 1px solid var(--border); background: transparent; font-family: inherit; transition: all 0.12s; }
  .view-all-btn:hover { color: var(--text-b); border-color: var(--border-2); }

  /* ── CARDS GRID ── */
  .cards-grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(240px, 1fr)); gap: 14px; margin-bottom: 32px; }
  .cards-grid.large { grid-template-columns: repeat(auto-fill, minmax(300px, 1fr)); }
  .cards-grid.small { grid-template-columns: repeat(auto-fill, minmax(180px, 1fr)); }

  /* ── ITEM CARD ── */
  .item-card {
    background: var(--surface); border: 1px solid var(--border); border-radius: var(--radius);
    overflow: hidden; cursor: pointer; transition: all 0.18s; position: relative;
    display: flex; flex-direction: column;
  }
  .item-card:hover { border-color: var(--border-2); transform: translateY(-2px); box-shadow: 0 8px 32px rgba(0,0,0,0.3); }
  .item-card.activated { border-color: rgba(0,200,150,0.3); }
  .item-card.locked    { opacity: 0.65; }
  .card-accent-line { height: 2px; background: var(--card-accent, var(--border)); }
  .card-body { padding: 16px; flex: 1; }
  .card-header { display: flex; align-items: flex-start; gap: 12px; margin-bottom: 10px; }
  .card-icon { width: 40px; height: 40px; border-radius: 9px; background: var(--surface-2); border: 1px solid var(--border); display: flex; align-items: center; justify-content: center; font-size: 18px; flex-shrink: 0; }
  .card-title { font-size: 13px; font-weight: 700; color: var(--text-b); line-height: 1.3; margin-bottom: 2px; }
  .card-developer { font-size: 10px; color: var(--muted); }
  .card-desc { font-size: 11px; color: var(--muted); line-height: 1.5; margin-bottom: 12px; display: -webkit-box; -webkit-line-clamp: 2; -webkit-box-orient: vertical; overflow: hidden; }
  .card-tags { display: flex; gap: 4px; flex-wrap: wrap; margin-bottom: 12px; }
  .card-tag { font-size: 9px; font-weight: 600; padding: 2px 6px; border-radius: 4px; background: var(--surface-2); border: 1px solid var(--border); color: var(--muted); letter-spacing: 0.04em; }
  .card-footer { padding: 10px 14px; background: var(--surface-2); border-top: 1px solid var(--border); display: flex; align-items: center; justify-content: space-between; }
  .card-pricing { display: flex; flex-direction: column; }
  .card-price { font-family: "JetBrains Mono", monospace; font-size: 11px; font-weight: 600; color: var(--text-b); }
  .card-price.free { color: var(--personal); }
  .card-period { font-size: 9px; color: var(--muted); }
  .card-action { font-size: 11px; font-weight: 700; padding: 5px 12px; border-radius: 6px; border: none; cursor: pointer; font-family: inherit; transition: all 0.12s; }
  .btn-add    { background: var(--card-accent, #7C5FFF); color: white; }
  .btn-add:hover { opacity: 0.9; }
  .btn-added  { background: rgba(0,200,150,0.15); color: var(--personal); border: 1px solid rgba(0,200,150,0.3); }
  .btn-connect { background: rgba(255,107,53,0.15); color: #FF6B35; border: 1px solid rgba(255,107,53,0.3); }
  .btn-upgrade { background: rgba(200,160,0,0.15); color: var(--inst); border: 1px solid rgba(200,160,0,0.3); }
  .btn-coming { background: var(--surface-2); color: var(--muted); border: 1px solid var(--border); cursor: not-allowed; }

  /* ── TIER BADGE ── */
  .tier-badge { position: absolute; top: 12px; right: 12px; font-size: 9px; font-weight: 700; padding: 2px 6px; border-radius: 4px; letter-spacing: 0.06em; text-transform: uppercase; }
  .tier-badge.personal { background: rgba(0,200,150,0.12); color: var(--personal); border: 1px solid rgba(0,200,150,0.2); }
  .tier-badge.business  { background: rgba(59,127,255,0.12); color: var(--business); border: 1px solid rgba(59,127,255,0.2); }
  .tier-badge.institutional { background: rgba(200,160,0,0.12); color: var(--inst); border: 1px solid rgba(200,160,0,0.2); }
  .activated-badge { position: absolute; top: 12px; left: 12px; width: 7px; height: 7px; border-radius: 50%; background: var(--personal); box-shadow: 0 0 8px var(--personal); }

  /* ── MCP CARD (special) ── */
  .mcp-card { border: 1px solid rgba(255,107,53,0.15); }
  .mcp-card:hover { border-color: rgba(255,107,53,0.4); }
  .mcp-logo-area { height: 60px; background: var(--surface-2); display: flex; align-items: center; justify-content: center; border-bottom: 1px solid var(--border); font-size: 28px; }

  /* ── PACK CARD (special — larger) ── */
  .pack-card { border: 1px solid rgba(200,160,0,0.15); }
  .pack-card:hover { border-color: rgba(200,160,0,0.35); }
  .pack-header { background: linear-gradient(135deg, rgba(200,160,0,0.12), transparent); padding: 18px; border-bottom: 1px solid var(--border); }
  .pack-title { font-family: "Syne", sans-serif; font-size: 15px; font-weight: 700; color: var(--text-b); margin-bottom: 3px; }
  .pack-sub { font-size: 11px; color: var(--muted); }
  .pack-includes { padding: 12px 16px; }
  .pack-include-item { font-size: 11px; color: var(--muted); padding: 3px 0; display: flex; align-items: center; gap: 6px; }
  .pack-include-item::before { content: ""; width: 4px; height: 4px; border-radius: 50%; background: var(--inst); flex-shrink: 0; }
  .pack-savings { font-size: 10px; font-weight: 700; padding: 2px 7px; border-radius: 10px; background: rgba(200,160,0,0.12); color: var(--inst); border: 1px solid rgba(200,160,0,0.2); }

  /* ── SKILL CARD (smaller, badge-like) ── */
  .skill-card { border: 1px solid rgba(124,95,255,0.15); }
  .skill-card:hover { border-color: rgba(124,95,255,0.4); }
  .skill-icon-row { display: flex; align-items: center; gap: 10px; margin-bottom: 8px; }
  .skill-icon { width: 32px; height: 32px; border-radius: 7px; background: rgba(124,95,255,0.12); border: 1px solid rgba(124,95,255,0.2); display: flex; align-items: center; justify-content: center; font-size: 14px; }

  /* ── TEMPLATE CARD ── */
  .template-preview { height: 80px; background: var(--surface-2); border-bottom: 1px solid var(--border); display: flex; align-items: center; justify-content: center; overflow: hidden; }
  .template-lines { display: flex; flex-direction: column; gap: 6px; padding: 12px; width: 100%; }
  .t-line { height: 6px; border-radius: 3px; background: var(--border-2); }
  .t-line.accent { background: rgba(0,184,212,0.4); width: 60%; }
  .t-line.short { width: 45%; }
  .t-line.medium { width: 75%; }

  /* ── FEATURED SECTION (carousel-like strip) ── */
  .featured-strip { display: flex; gap: 14px; overflow-x: auto; padding-bottom: 4px; margin-bottom: 32px; scrollbar-width: none; }
  .featured-strip::-webkit-scrollbar { display: none; }
  .featured-card { min-width: 320px; background: var(--surface); border: 1px solid var(--border); border-radius: 12px; overflow: hidden; flex-shrink: 0; }
  .featured-banner { height: 100px; background: linear-gradient(135deg, var(--fc-from, rgba(124,95,255,0.2)), var(--fc-to, rgba(59,127,255,0.1))); display: flex; align-items: center; justify-content: center; font-size: 36px; }
  .featured-content { padding: 14px; }
  .featured-name { font-weight: 700; color: var(--text-b); font-size: 13px; margin-bottom: 4px; }
  .featured-desc { font-size: 11px; color: var(--muted); margin-bottom: 12px; }
  .featured-footer { display: flex; justify-content: space-between; align-items: center; }

  /* ── INSTALL COUNT ── */
  .install-meta { display: flex; align-items: center; gap: 12px; font-size: 10px; color: var(--muted); }
  .rating-stars { color: #F5A000; letter-spacing: -1px; }

  /* ── SEARCH RESULTS ── */
  .search-results-info { font-size: 12px; color: var(--muted); margin-bottom: 16px; padding: 10px 14px; background: var(--surface); border: 1px solid var(--border); border-radius: 8px; }

  /* ── EMPTY STATE ── */
  .empty-state { text-align: center; padding: 60px 20px; color: var(--muted); }
  .empty-icon { font-size: 40px; margin-bottom: 12px; }
  .empty-title { font-size: 16px; font-weight: 600; color: var(--text-b); margin-bottom: 6px; }
  .empty-sub { font-size: 13px; }

  /* ── BTN ── */
  .btn { display: inline-flex; align-items: center; gap: 6px; padding: 7px 16px; border-radius: 7px; font-size: 12px; font-weight: 700; cursor: pointer; transition: all 0.12s; border: none; font-family: inherit; }
  .btn-primary { background: #7C5FFF; color: white; }
  .btn-ghost   { background: transparent; color: var(--muted); border: 1px solid var(--border); }
  .btn-ghost:hover { color: var(--text-b); border-color: var(--border-2); }

  @media (max-width: 900px) {
    .layout { grid-template-columns: 1fr; }
    .sidebar { display: none; }
    .hero-banner { grid-template-columns: 1fr; }
    .hero-stats { text-align: left; flex-direction: row; gap: 20px; }
    .search-bar { width: 100%; }
  }
`;

// ── SECTION CONFIG ─────────────────────────────────────────────
const SECTIONS = [
  { id:"featured",     label:"Featured",        color:"#7C5FFF",  icon:"S" },
  { id:"tools",        label:"Tools",           color:"#00C896",  icon:"T" },
  { id:"skills",       label:"Skills",          color:"#7C5FFF",  icon:"Sk" },
  { id:"mcp",          label:"MCP Connectors",  color:"#FF6B35",  icon:"M" },
  { id:"integrations", label:"Integrations",    color:"#3B7FFF",  icon:"I" },
  { id:"templates",    label:"Templates",       color:"#00B8D4",  icon:"Tp" },
  { id:"packs",        label:"Industry Packs",  color:"#C8A000",  icon:"P" },
  { id:"data_feeds",   label:"Data Feeds",      color:"#FF3B6B",  icon:"D" },
];

const CATEGORIES = {
  tools:  ["Finance","Credit","Compliance","Risk","BI","Documents","Markets","HR","POS","Insurance","Healthcare","Agriculture"],
  skills: ["Knowledge Packs","Language","Domain Expertise","Automation"],
  mcp:    ["Banking","Productivity","CRM","Dev Tools","Communication"],
  packs:  ["SACCO","Banking","MFI","Insurance","Investment","Retail","Healthcare","Agribusiness"],
};

// ── DEMO ITEMS ─────────────────────────────────────────────────
const DEMO_ITEMS = [
  // Featured
  { slug:"board-pack",     section:"tools",  type:"tool",  name:"Board Pack Generator",      tagline:"One-click complete board meeting packages",       icon:"B",  tier:"institutional", price:"Addon", color:"#00C896", rating:4.8, installs:1240, activated:false },
  { slug:"bi-builder",     section:"tools",  type:"tool",  name:"BI Dashboard Builder",      tagline:"Natural language to live interactive dashboards", icon:"D",  tier:"institutional", price:"Addon", color:"#3B7FFF", rating:4.9, installs:2180, activated:false },
  { slug:"pptx-builder",   section:"tools",  type:"tool",  name:"Presentation Builder",      tagline:"AI-generated slide decks from your data",         icon:"P",  tier:"business",      price:"Addon", color:"#FF6B35", rating:4.7, installs:3420, activated:true  },
  { slug:"markets-cockpit",section:"tools",  type:"tool",  name:"Global Markets Cockpit",    tagline:"Live data from 60+ global exchanges",             icon:"M",  tier:"business",      price:"Addon", color:"#00C896", rating:4.9, installs:4800, activated:true  },
  // Tools
  { slug:"par-monitor",    section:"tools",  type:"tool",  name:"PAR Monitoring Dashboard",  tagline:"Real-time PAR 30/60/90 with SASRA thresholds",   icon:"P",  tier:"institutional", price:"Addon", color:"#00C896", rating:4.8, installs:890,  activated:false, category:"Credit"      },
  { slug:"credit-appraisal",section:"tools", type:"tool",  name:"Credit Appraisal Engine",   tagline:"Full loan appraisal reports with scoring",        icon:"C",  tier:"institutional", price:"Addon", color:"#00C896", rating:4.7, installs:720,  activated:false, category:"Credit"      },
  { slug:"cbk-return",     section:"tools",  type:"tool",  name:"CBK Return Generator",      tagline:"Auto-fill supervisory returns from data",         icon:"K",  tier:"institutional", price:"Addon", color:"#C8A000", rating:4.6, installs:540,  activated:false, category:"Compliance"  },
  { slug:"sasra-suite",    section:"tools",  type:"tool",  name:"SASRA Compliance Suite",    tagline:"Full SASRA returns, PAR, capital adequacy",       icon:"S",  tier:"institutional", price:"Addon", color:"#C8A000", rating:4.9, installs:1100, activated:false, category:"Compliance"  },
  { slug:"kra-package",    section:"tools",  type:"tool",  name:"KRA Filing Package",        tagline:"PAYE, VAT, TOT auto-generated filings",           icon:"K",  tier:"business",      price:"Addon", color:"#C8A000", rating:4.5, installs:2800, activated:true,  category:"Compliance"  },
  { slug:"payroll-engine", section:"tools",  type:"tool",  name:"Payroll Engine",            tagline:"Full payroll with PAYE, NSSF, SHA, Housing",     icon:"H",  tier:"business",      price:"Addon", color:"#3B7FFF", rating:4.8, installs:3100, activated:true,  category:"HR"          },
  { slug:"pos-retail",     section:"tools",  type:"tool",  name:"Retail POS",                tagline:"Point of sale for general retail businesses",     icon:"P",  tier:"business",      price:"Addon", color:"#FF6B35", rating:4.6, installs:1800, activated:false, category:"POS"         },
  { slug:"risk-cockpit",   section:"tools",  type:"tool",  name:"Risk Cockpit",              tagline:"NPL, heatmaps, sector concentration",             icon:"R",  tier:"institutional", price:"Addon", color:"#FF3B6B", rating:4.7, installs:670,  activated:false, category:"Risk"        },
  { slug:"claims-workflow",section:"tools",  type:"tool",  name:"Claims Processing Workflow",tagline:"End-to-end insurance claims management",          icon:"C",  tier:"institutional", price:"Addon", color:"#7C5FFF", rating:4.5, installs:320,  activated:false, category:"Insurance"   },
  { slug:"treasury-suite", section:"tools",  type:"tool",  name:"Treasury Management Suite", tagline:"Cash positioning, liquidity, FX exposure",        icon:"T",  tier:"institutional", price:"Addon", color:"#3B7FFF", rating:4.8, installs:580,  activated:false, category:"Finance"     },
  // Skills
  { slug:"skill-sacco",    section:"skills", type:"skill", name:"SACCO Intelligence Pack",   tagline:"Deep SACCO domain knowledge and SASRA rules",    icon:"S",  tier:"business",      price:"Addon", color:"#7C5FFF", rating:4.9, installs:1400, activated:false },
  { slug:"skill-banking",  section:"skills", type:"skill", name:"Banking Knowledge Pack",    tagline:"Commercial banking, CBK regulations, Basel",     icon:"B",  tier:"business",      price:"Addon", color:"#7C5FFF", rating:4.7, installs:980,  activated:false },
  { slug:"skill-swahili",  section:"skills", type:"skill", name:"Swahili Language Pack",     tagline:"Enhanced Swahili and Sheng financial vocabulary", icon:"Sw", tier:"personal",      price:"Free",  color:"#7C5FFF", rating:4.9, installs:8400, activated:true  },
  { slug:"skill-legal",    section:"skills", type:"skill", name:"Kenya Legal Pack",          tagline:"Kenya law references for document drafting",      icon:"L",  tier:"business",      price:"Addon", color:"#7C5FFF", rating:4.4, installs:560,  activated:false },
  { slug:"skill-insurance",section:"skills", type:"skill", name:"Insurance Knowledge Pack",  tagline:"Underwriting, actuarial, IRA regulations",        icon:"I",  tier:"business",      price:"Addon", color:"#7C5FFF", rating:4.6, installs:340,  activated:false },
  { slug:"skill-agri",     section:"skills", type:"skill", name:"Agribusiness Intelligence", tagline:"Agricultural finance, seasons, commodities",      icon:"A",  tier:"business",      price:"Addon", color:"#7C5FFF", rating:4.5, installs:290,  activated:false },
  // MCP Connectors
  { slug:"mcp-google-drive",section:"mcp",  type:"mcp",   name:"Google Drive",              tagline:"Access and search your Google Drive files",       icon:"G",  tier:"personal",      price:"Free",  color:"#FF6B35", rating:4.8, installs:12400, activated:true, mcp_url:"https://drive.google.com/mcp" },
  { slug:"mcp-gmail",       section:"mcp",  type:"mcp",   name:"Gmail",                     tagline:"Read, send, and search emails in Gmail",          icon:"G",  tier:"personal",      price:"Free",  color:"#FF6B35", rating:4.7, installs:11200, activated:true  },
  { slug:"mcp-slack",       section:"mcp",  type:"mcp",   name:"Slack",                     tagline:"Read and send messages in Slack workspaces",      icon:"S",  tier:"business",      price:"Addon", color:"#FF6B35", rating:4.6, installs:5400, activated:false },
  { slug:"mcp-teams",       section:"mcp",  type:"mcp",   name:"Microsoft Teams",           tagline:"Connect to Teams channels and meetings",          icon:"T",  tier:"business",      price:"Addon", color:"#FF6B35", rating:4.5, installs:3200, activated:false },
  { slug:"mcp-notion",      section:"mcp",  type:"mcp",   name:"Notion",                    tagline:"Access Notion databases and pages",               icon:"N",  tier:"business",      price:"Addon", color:"#FF6B35", rating:4.4, installs:2800, activated:false },
  { slug:"mcp-github",      section:"mcp",  type:"mcp",   name:"GitHub",                    tagline:"Access repositories, issues, and PRs",            icon:"G",  tier:"business",      price:"Addon", color:"#FF6B35", rating:4.8, installs:4100, activated:false },
  { slug:"mcp-xero",        section:"mcp",  type:"mcp",   name:"Xero Accounting",           tagline:"Connect to Xero chart of accounts and data",      icon:"X",  tier:"business",      price:"Addon", color:"#FF6B35", rating:4.6, installs:1900, activated:false },
  { slug:"mcp-hubspot",     section:"mcp",  type:"mcp",   name:"HubSpot CRM",               tagline:"Access contacts, deals, and pipeline data",       icon:"H",  tier:"business",      price:"Addon", color:"#FF6B35", rating:4.5, installs:2400, activated:false },
  // Templates
  { slug:"tpl-board-agenda",section:"templates",type:"template",name:"Board Meeting Agenda","tagline":"Standard board meeting agenda template",        icon:"T",  tier:"business",      price:"Free",  color:"#00B8D4", rating:4.5, installs:3200, activated:false },
  { slug:"tpl-loan-report", section:"templates",type:"template",name:"Loan Committee Report","tagline":"Full credit committee reporting template",      icon:"T",  tier:"institutional", price:"Free",  color:"#00B8D4", rating:4.7, installs:1100, activated:false },
  { slug:"tpl-kpi-dash",    section:"templates",type:"template",name:"Executive KPI Dashboard","tagline":"C-suite KPI dashboard with 12 key metrics",  icon:"T",  tier:"business",      price:"Free",  color:"#00B8D4", rating:4.8, installs:4200, activated:true  },
  // Industry Packs
  { slug:"pack-sacco",      section:"packs", type:"pack",  name:"SACCO Complete Pack",       tagline:"Everything a SACCO needs — compliance, credit, members", icon:"S", tier:"institutional", price:"KES 15,000/mo", color:"#C8A000", rating:4.9, installs:680, activated:false, savings:35, includes:["PAR Monitor","Member 360","Arrears Board","SASRA Suite","Credit Appraisal","Credit Scoring"] },
  { slug:"pack-bank",       section:"packs", type:"pack",  name:"Commercial Bank Pack",      tagline:"CBK compliance, treasury, credit risk, multi-entity", icon:"B", tier:"institutional", price:"KES 45,000/mo", color:"#C8A000", rating:4.8, installs:320, activated:false, savings:40, includes:["CBK Return","Treasury Suite","Consolidation","Risk Cockpit","Stress Testing","Credit Appraisal"] },
  { slug:"pack-insurance",  section:"packs", type:"pack",  name:"Insurance Pack",            tagline:"Claims, underwriting, actuarial, IRA compliance",  icon:"I", tier:"institutional", price:"KES 35,000/mo", color:"#C8A000", rating:4.7, installs:180, activated:false, savings:38, includes:["Claims Workflow","Policy Admin","Actuarial Tools","Underwriting","IRA Package","ESG Suite"] },
  { slug:"pack-retail",     section:"packs", type:"pack",  name:"Retail and Commerce Pack",  tagline:"POS, inventory, payroll, invoicing, analytics",     icon:"R", tier:"business",      price:"KES 8,000/mo",  color:"#C8A000", rating:4.8, installs:940, activated:false, savings:30, includes:["Retail POS","Payroll Engine","Expense Mgmt","Budget Tracker","KRA Package","BI Builder"] },
  // Data Feeds
  { slug:"feed-global",     section:"data_feeds",type:"data_feed",name:"Global Markets Feed","tagline":"60+ exchanges via live aggregation",            icon:"G",  tier:"business",      price:"Included",color:"#FF3B6B", rating:4.9, installs:8800, activated:true  },
  { slug:"feed-crypto",     section:"data_feeds",type:"data_feed",name:"Crypto Feed",         tagline:"Live crypto prices from CoinGecko",              icon:"C",  tier:"personal",      price:"Included",color:"#FF3B6B", rating:4.7, installs:9200, activated:true  },
  { slug:"feed-cbk",        section:"data_feeds",type:"data_feed",name:"CBK Data Feed",       tagline:"Central Bank of Kenya rates and bulletins",      icon:"K",  tier:"personal",      price:"Included",color:"#FF3B6B", rating:4.8, installs:7400, activated:true  },
  { slug:"feed-news",       section:"data_feeds",type:"data_feed",name:"Global Financial News","tagline":"NewsAPI financial news from 80+ sources",      icon:"N",  tier:"business",      price:"Addon", color:"#FF3B6B", rating:4.6, installs:3400, activated:false },
  { slug:"feed-macro",      section:"data_feeds",type:"data_feed",name:"Africa Economic Data","tagline":"GDP, inflation, trade data for 54 countries",  icon:"A",  tier:"business",      price:"Addon", color:"#FF3B6B", rating:4.5, installs:1800, activated:false },
];

const SECTION_COLORS = { tools:"#00C896", skills:"#7C5FFF", mcp:"#FF6B35", integrations:"#3B7FFF", templates:"#00B8D4", packs:"#C8A000", data_feeds:"#FF3B6B", featured:"#7C5FFF" };

const ItemCard = ({ item, onActivate, userTier }) => {
  const tierRank  = { personal:1, business:2, institutional:3 };
  const canAccess = tierRank[userTier] >= tierRank[item.tier];
  const isActivated = item.activated;
  const sectionColor = SECTION_COLORS[item.section] || "#7C5FFF";

  const getActionLabel = () => {
    if (item.type === "mcp") return isActivated ? "Connected" : "Connect";
    if (isActivated) return "Installed";
    if (!canAccess) return "Upgrade";
    if (item.price === "Free" || item.price === "Included") return "Add free";
    if (item.isPreview) return "Coming soon";
    return "Add";
  };

  const getActionClass = () => {
    if (isActivated) return "btn-added";
    if (!canAccess) return "btn-upgrade";
    if (item.type === "mcp") return "btn-connect";
    if (item.isPreview) return "btn-coming";
    return "btn-add";
  };

  if (item.type === "pack") {
    return (
      <div className="item-card pack-card" style={{ "--card-accent": sectionColor }}>
        <div className="card-accent-line" style={{background: sectionColor}} />
        {isActivated && <div className="activated-badge" />}
        {!canAccess && <span className={`tier-badge ${item.tier}`}>{item.tier}</span>}
        <div className="pack-header">
          <div style={{display:"flex", alignItems:"center", gap:"10px", marginBottom:"6px"}}>
            <div className="card-icon" style={{background:`rgba(200,160,0,0.1)`, border:`1px solid rgba(200,160,0,0.2)`}}>{item.icon}</div>
            <div>
              <div className="pack-title">{item.name}</div>
              <div className="pack-sub">{item.tagline}</div>
            </div>
          </div>
          {item.savings && <span className="pack-savings">Save {item.savings}%</span>}
        </div>
        {item.includes && (
          <div className="pack-includes">
            {item.includes.map(i => <div key={i} className="pack-include-item">{i}</div>)}
          </div>
        )}
        <div className="card-footer">
          <div className="card-pricing">
            <div className="card-price">{item.price}</div>
            <div className="card-period">bundle pricing</div>
          </div>
          <button className={`card-action ${getActionClass()}`} style={{"--card-accent": sectionColor}}
            onClick={() => !isActivated && canAccess && onActivate(item)}>
            {getActionLabel()}
          </button>
        </div>
      </div>
    );
  }

  if (item.type === "mcp") {
    return (
      <div className="item-card mcp-card" style={{ "--card-accent": sectionColor }}>
        <div className="card-accent-line" style={{background: sectionColor}} />
        {isActivated && <div className="activated-badge" />}
        <div className="mcp-logo-area">{item.icon}</div>
        <div className="card-body">
          <div className="card-title" style={{marginBottom:"4px"}}>{item.name}</div>
          <div className="card-desc">{item.tagline}</div>
          <div className="install-meta">
            <span>{item.installs?.toLocaleString()} connected</span>
            <span className="rating-stars">{"★".repeat(Math.floor(item.rating || 4))}</span>
          </div>
        </div>
        <div className="card-footer">
          <div className="card-pricing">
            <div className={`card-price ${item.price === "Free" || item.price === "Included" ? "free" : ""}`}>{item.price}</div>
            <div className="card-period">{item.type}</div>
          </div>
          <button className={`card-action ${getActionClass()}`} onClick={() => !isActivated && canAccess && onActivate(item)}>
            {getActionLabel()}
          </button>
        </div>
      </div>
    );
  }

  if (item.type === "template") {
    return (
      <div className="item-card template-card" style={{ "--card-accent": sectionColor }}>
        <div className="card-accent-line" style={{background: sectionColor}} />
        {isActivated && <div className="activated-badge" />}
        {!canAccess && <span className={`tier-badge ${item.tier}`}>{item.tier}</span>}
        <div className="template-preview">
          <div className="template-lines">
            <div className="t-line accent" />
            <div className="t-line medium" />
            <div className="t-line short" />
          </div>
        </div>
        <div className="card-body">
          <div className="card-title">{item.name}</div>
          <div className="card-desc">{item.tagline}</div>
          <div className="install-meta">
            <span>{item.installs?.toLocaleString()} installs</span>
            <span className="rating-stars">{"★".repeat(Math.floor(item.rating || 4))}</span>
          </div>
        </div>
        <div className="card-footer">
          <div className="card-pricing">
            <div className={`card-price ${item.price === "Free" || item.price === "Included" ? "free" : ""}`}>{item.price}</div>
            <div className="card-period">Template</div>
          </div>
          <button className={`card-action ${getActionClass()}`} onClick={() => !isActivated && canAccess && onActivate(item)}>
            {getActionLabel()}
          </button>
        </div>
      </div>
    );
  }

  if (item.type === "skill") {
    return (
      <div className="item-card skill-card" style={{ "--card-accent": sectionColor }}>
        <div className="card-accent-line" style={{background: sectionColor}} />
        {isActivated && <div className="activated-badge" />}
        {!canAccess && <span className={`tier-badge ${item.tier}`}>{item.tier}</span>}
        <div className="card-body">
          <div className="skill-icon-row">
            <div className="skill-icon">{item.icon}</div>
            <div className="card-title">{item.name}</div>
          </div>
          <div className="card-desc">{item.tagline}</div>
          <div className="install-meta">
            <span>{item.installs?.toLocaleString()} active</span>
            <span className="rating-stars">{"★".repeat(Math.floor(item.rating || 4))}</span>
          </div>
        </div>
        <div className="card-footer">
          <div className="card-pricing">
            <div className={`card-price ${item.price === "Free" || item.price === "Included" ? "free" : ""}`}>{item.price}</div>
            <div className="card-period">Skill</div>
          </div>
          <button className={`card-action ${getActionClass()}`} onClick={() => !isActivated && canAccess && onActivate(item)}>
            {getActionLabel()}
          </button>
        </div>
      </div>
    );
  }

  // Default fallback for tools, integrations, data_feeds
  return (
    <div className={`item-card ${isActivated ? "activated" : ""} ${!canAccess ? "locked" : ""}`} style={{ "--card-accent": sectionColor }}>
      <div className="card-accent-line" style={{background: sectionColor}} />
      {isActivated && <div className="activated-badge" />}
      {!canAccess && <span className={`tier-badge ${item.tier}`}>{item.tier}</span>}
      <div className="card-body">
        <div className="card-header">
          <div className="card-icon" style={{color: sectionColor}}>{item.icon}</div>
          <div>
            <div className="card-title">{item.name}</div>
            <div className="card-developer">{item.developer || "Senti AI"}</div>
          </div>
        </div>
        <div className="card-desc">{item.tagline}</div>
        {item.tags && (
          <div className="card-tags">
            {item.tags.map(t => <span key={t} className="card-tag">{t}</span>)}
          </div>
        )}
        <div className="install-meta">
          <span>{item.installs?.toLocaleString()} installs</span>
          <span className="rating-stars">{"★".repeat(Math.floor(item.rating || 4))}</span>
        </div>
      </div>
      <div className="card-footer">
        <div className="card-pricing">
          <div className={`card-price ${item.price === "Free" || item.price === "Included" ? "free" : ""}`}>{item.price}</div>
          <div className="card-period">{item.type}</div>
        </div>
        <button className={`card-action ${getActionClass()}`} onClick={() => !isActivated && canAccess && onActivate(item)}>
          {getActionLabel()}
        </button>
      </div>
    </div>
  );
};

export default function App() {
  const [activeSection, setActiveSection] = useState("all");
  const [activeCategory, setActiveCategory] = useState("all");
  const [searchQuery, setSearchQuery] = useState("");
  const [selectedTier, setSelectedTier] = useState("all");
  const [items, setItems] = useState([]);
  const [userTier] = useState("business"); // default mock user tier
  const [loading, setLoading] = useState(false);
  const [mcpConfigItem, setMcpConfigItem] = useState(null); // item being configured for MCP
  const [mcpUrl, setMcpUrl] = useState("");
  const [apiKey, setApiKey] = useState("");

  // Style Injection
  useEffect(() => {
    const styleEl = document.createElement("style");
    styleEl.innerHTML = STYLE;
    document.head.appendChild(styleEl);
    return () => {
      document.head.removeChild(styleEl);
    };
  }, []);

  const fetchMarketplace = async () => {
    setLoading(true);
    try {
      const token = localStorage.getItem("token") || "";
      const params = new URLSearchParams();
      if (activeSection !== "all") params.append("section", activeSection);
      if (activeCategory !== "all") params.append("category", activeCategory);
      if (selectedTier !== "all") params.append("tier", selectedTier);
      if (searchQuery) params.append("search", searchQuery);

      const res = await fetch(`${API_URL}/api/v2/marketplace?${params.toString()}`, {
        headers: {
          "Authorization": `Bearer ${token}`
        }
      });
      if (res.ok) {
        const data = await res.json();
        const mapped = data.items.map(item => {
          const matchingDemo = DEMO_ITEMS.find(d => d.slug === item.slug);
          return {
            slug: item.slug,
            section: item.section_id,
            type: item.item_type,
            name: item.name,
            tagline: item.tagline || "",
            icon: item.icon_url || (matchingDemo ? matchingDemo.icon : "📦"),
            tier: item.min_tier,
            price: item.is_free ? "Free" : "Addon",
            installs: item.install_count,
            rating: item.rating_avg || 4.5,
            activated: item.is_activated,
            savings: matchingDemo ? matchingDemo.savings : null,
            includes: matchingDemo ? matchingDemo.includes : null,
            tags: item.tags,
            developer: item.developer,
            category: item.category_id || undefined
          };
        });
        setItems(mapped);
      } else {
        throw new Error("Failed to fetch");
      }
    } catch (err) {
      console.warn("Using offline demo fallback due to connection error:", err);
      let filtered = [...DEMO_ITEMS];
      if (activeSection !== "all") {
        filtered = filtered.filter(item => item.section === activeSection);
      }
      if (activeCategory !== "all") {
        filtered = filtered.filter(item => item.category === activeCategory);
      }
      if (selectedTier !== "all") {
        filtered = filtered.filter(item => item.tier === selectedTier);
      }
      if (searchQuery) {
        const q = searchQuery.toLowerCase();
        filtered = filtered.filter(item => 
          item.name.toLowerCase().includes(q) || 
          item.tagline.toLowerCase().includes(q)
        );
      }
      setItems(filtered);
    } finally {
      setLoading(false);
    }
  };

  useEffect(() => {
    fetchMarketplace();
  }, [activeSection, activeCategory, selectedTier, searchQuery]);

  const handleActivate = async (item) => {
    if (item.type === "mcp") {
      setMcpConfigItem(item);
      setMcpUrl(item.mcp_url || "");
      setApiKey("");
      return;
    }

    try {
      const token = localStorage.getItem("token") || "";
      const res = await fetch(`${API_URL}/api/v2/marketplace/activate`, {
        method: "POST",
        headers: {
          "Content-Type": "application/json",
          "Authorization": `Bearer ${token}`
        },
        body: JSON.stringify({ item_slug: item.slug })
      });
      if (res.ok) {
        alert(`${item.name} activated successfully!`);
        setItems(prev => prev.map(i => i.slug === item.slug ? { ...i, activated: true } : i));
      } else {
        const err = await res.json();
        alert(`Activation failed: ${err.error?.message || "Unknown error"}`);
      }
    } catch (err) {
      alert(`[Offline Mode] Activated ${item.name} successfully!`);
      setItems(prev => prev.map(i => i.slug === item.slug ? { ...i, activated: true } : i));
    }
  };

  const handleConnectMcp = async (e) => {
    e.preventDefault();
    if (!mcpConfigItem) return;

    if (!mcpUrl.startsWith("https://")) {
      alert("Security Error: Only secure HTTPS URLs are permitted for Model Context Protocol (MCP) server connections.");
      return;
    }

    try {
      const token = localStorage.getItem("token") || "";
      const res = await fetch(`${API_URL}/api/v2/marketplace/connect-mcp`, {
        method: "POST",
        headers: {
          "Content-Type": "application/json",
          "Authorization": `Bearer ${token}`
        },
        body: JSON.stringify({
          item_slug: mcpConfigItem.slug,
          server_url: mcpUrl,
          api_key: apiKey
        })
      });
      if (res.ok) {
        alert(`Successfully connected to MCP Server ${mcpConfigItem.name}!`);
        setItems(prev => prev.map(i => i.slug === mcpConfigItem.slug ? { ...i, activated: true } : i));
        setMcpConfigItem(null);
      } else {
        const err = await res.json();
        alert(`MCP connection failed: ${err.error?.message || "Unknown error"}`);
      }
    } catch (err) {
      alert(`[Offline Mode] Connected to ${mcpConfigItem.name} MCP successfully!`);
      setItems(prev => prev.map(i => i.slug === mcpConfigItem.slug ? { ...i, activated: true } : i));
      setMcpConfigItem(null);
    }
  };

  return (
    <div>
      {/* ── TOPBAR ── */}
      <header className="topbar">
        <div className="topbar-left">
          <button className="back-btn" onClick={() => window.history.back()}>
            <span>←</span> Back
          </button>
          <div className="mp-brand">
            <div className="mp-brand-icon"><span>S</span></div>
            <span className="mp-brand-name">Senti AI Marketplace</span>
            <span className="mp-brand-sub">V2</span>
          </div>
        </div>
        
        <div className="topbar-right">
          <div className="search-bar">
            <span className="search-icon">🔍</span>
            <input 
              type="text" 
              placeholder="Search tools, skills, MCP..." 
              value={searchQuery}
              onChange={(e) => setSearchQuery(e.target.value)}
            />
          </div>
          
          <div className="tier-filter">
            <button className={`tier-btn all ${selectedTier === "all" ? "active" : ""}`} onClick={() => setSelectedTier("all")}>All</button>
            <button className={`tier-btn personal ${selectedTier === "personal" ? "active" : ""}`} onClick={() => setSelectedTier("personal")}>Personal</button>
            <button className={`tier-btn business ${selectedTier === "business" ? "active" : ""}`} onClick={() => setSelectedTier("business")}>Business</button>
            <button className={`tier-btn inst ${selectedTier === "institutional" ? "active" : ""}`} onClick={() => setSelectedTier("institutional")}>Inst</button>
          </div>
        </div>
      </header>

      <div className="layout">
        {/* ── LEFT SIDEBAR ── */}
        <aside className="sidebar">
          <div className="sb-section">
            <h3 className="sb-head">Sections</h3>
            <div className={`sb-item ${activeSection === "all" ? "active" : ""}`} onClick={() => { setActiveSection("all"); setActiveCategory("all"); }} style={{ "--section-color": "#7C5FFF" }}>
              <div className="sb-dot" />
              <span>All Addons</span>
              <span className="sb-count">{DEMO_ITEMS.length}</span>
            </div>
            {SECTIONS.map(sec => {
              const count = DEMO_ITEMS.filter(item => item.section === sec.id).length;
              return (
                <div 
                  key={sec.id} 
                  className={`sb-item ${activeSection === sec.id ? "active" : ""}`} 
                  onClick={() => { setActiveSection(sec.id); setActiveCategory("all"); }}
                  style={{ "--section-color": sec.color }}
                >
                  <div className="sb-dot" />
                  <span>{sec.label}</span>
                  <span className="sb-count">{count}</span>
                </div>
              );
            })}
          </div>

          {CATEGORIES[activeSection] && (
            <div className="sb-section">
              <div className="sb-divider" />
              <h3 className="sb-head">Categories</h3>
              <div className={`sb-item ${activeCategory === "all" ? "active" : ""}`} onClick={() => setActiveCategory("all")}>
                <div className="sb-dot" />
                <span>All Categories</span>
              </div>
              {CATEGORIES[activeSection].map(cat => (
                <div 
                  key={cat} 
                  className={`sb-item ${activeCategory === cat ? "active" : ""}`} 
                  onClick={() => setActiveCategory(cat)}
                >
                  <div className="sb-dot" />
                  <span>{cat}</span>
                </div>
              ))}
            </div>
          )}
        </aside>

        {/* ── MAIN CONTENT ── */}
        <main className="main">
          {/* HERO BANNER */}
          <section className="hero-banner">
            <div>
              <div className="hero-tag">Hub of Capabilities</div>
              <h1 className="hero-title">Expand Senti AI</h1>
              <p className="hero-sub">
                Activate tools, regulatory compliance engines, third-party integrations, and MCP connections. Tailor Senti's brain to your organization's exact needs.
              </p>
            </div>
            <div className="hero-stats">
              <div>
                <div className="hero-stat-val">38</div>
                <div className="hero-stat-lbl">Addons Available</div>
              </div>
            </div>
          </section>

          {/* FEATURED STRIP */}
          {activeSection === "all" && !searchQuery && (
            <section style={{ marginBottom: "28px" }}>
              <div className="section-hdr">
                <div className="section-title-wrap">
                  <div className="section-dot" style={{ backgroundColor: "#7C5FFF" }} />
                  <h2 className="section-title">Featured Addons</h2>
                </div>
              </div>
              <div className="featured-strip">
                {DEMO_ITEMS.filter(item => item.activated).slice(0, 4).map(item => (
                  <div key={item.slug} className="featured-card">
                    <div className="featured-banner" style={{ "--fc-from": `${item.color}33`, "--fc-to": `${item.color}11` }}>
                      {item.icon}
                    </div>
                    <div className="featured-content">
                      <div className="featured-name">{item.name}</div>
                      <div className="featured-desc">{item.tagline}</div>
                      <div className="featured-footer">
                        <span className="card-tag">{item.tier}</span>
                        <button className="view-all-btn" onClick={() => handleActivate(item)}>Configure</button>
                      </div>
                    </div>
                  </div>
                ))}
              </div>
            </section>
          )}

          {/* MAIN GRID */}
          <section>
            <div className="section-hdr">
              <div className="section-title-wrap">
                <div className="section-dot" style={{ backgroundColor: SECTION_COLORS[activeSection] || "#7C5FFF" }} />
                <h2 className="section-title">
                  {activeSection === "all" ? "All Capabilities" : SECTIONS.find(s => s.id === activeSection)?.label}
                </h2>
              </div>
            </div>

            {loading ? (
              <div style={{ textAlign: "center", padding: "40px" }}>Loading Marketplace...</div>
            ) : items.length === 0 ? (
              <div className="empty-state">
                <div className="empty-icon">#</div>
                <div className="empty-title">No Addons Found</div>
                <div className="empty-sub">Try broadening your search query or filters.</div>
              </div>
            ) : (
              <div className="cards-grid">
                {items.map(item => (
                  <ItemCard 
                    key={item.slug} 
                    item={item} 
                    onActivate={handleActivate} 
                    userTier={userTier}
                  />
                ))}
              </div>
            )}
          </section>
        </main>
      </div>

      {/* MCP CONFIGURATION MODAL */}
      {mcpConfigItem && (
        <div style={{
          position: "fixed", top: 0, left: 0, right: 0, bottom: 0,
          background: "rgba(4,6,14,0.8)", backdropFilter: "blur(8px)",
          display: "flex", alignItems: "center", justifyContent: "center", zIndex: 1000
        }}>
          <div style={{
            background: "var(--surface)", border: "1px solid var(--border)",
            borderRadius: "14px", padding: "28px", width: "450px", maxWidth: "90%"
          }}>
            <h3 style={{ fontFamily: "Syne", fontSize: "18px", color: "var(--text-b)", marginBottom: "14px" }}>
              Connect {mcpConfigItem.name} MCP
            </h3>
            <p style={{ fontSize: "12px", color: "var(--muted)", marginBottom: "20px" }}>
              Enter the configuration for this Model Context Protocol server connection.
            </p>
            <form onSubmit={handleConnectMcp} style={{ display: "flex", flexDirection: "column", gap: "14px" }}>
              <div>
                <label style={{ display: "block", fontSize: "10px", fontWeight: "700", textTransform: "uppercase", letterSpacing: "0.08em", color: "var(--muted)", marginBottom: "6px" }}>
                  Server URL
                </label>
                <input 
                  type="url" 
                  required
                  placeholder="https://..."
                  value={mcpUrl}
                  onChange={(e) => setMcpUrl(e.target.value)}
                  style={{
                    width: "100%", background: "var(--surface-2)", border: "1px solid var(--border)",
                    borderRadius: "8px", padding: "10px 14px", color: "var(--text-b)", outline: "none", fontSize: "13px"
                  }}
                />
              </div>
              <div>
                <label style={{ display: "block", fontSize: "10px", fontWeight: "700", textTransform: "uppercase", letterSpacing: "0.08em", color: "var(--muted)", marginBottom: "6px" }}>
                  API Key (Optional)
                </label>
                <input 
                  type="password" 
                  placeholder="sk_live_..."
                  value={apiKey}
                  onChange={(e) => setApiKey(e.target.value)}
                  style={{
                    width: "100%", background: "var(--surface-2)", border: "1px solid var(--border)",
                    borderRadius: "8px", padding: "10px 14px", color: "var(--text-b)", outline: "none", fontSize: "13px"
                  }}
                />
              </div>
              <div style={{ display: "flex", gap: "10px", justifyContent: "flex-end", marginTop: "10px" }}>
                <button type="button" className="btn btn-ghost" onClick={() => setMcpConfigItem(null)}>
                  Cancel
                </button>
                <button type="submit" className="btn btn-primary" style={{ backgroundColor: "#FF6B35" }}>
                  Connect Server
                </button>
              </div>
            </form>
          </div>
        </div>
      )}
    </div>
  );
}
