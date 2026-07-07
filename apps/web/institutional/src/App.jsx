import { useState, useEffect, useRef } from "react";

// ── STYLE ─────────────────────────────────────────────────────
const buildStyle = (accent = "#C8A000") => `
  @import url('https://fonts.googleapis.com/css2?family=Syne:wght@700;800&family=Inter:wght@400;500;600;700&family=JetBrains+Mono:wght@400;500;600&display=swap');

  *, *::before, *::after { box-sizing: border-box; margin: 0; padding: 0; }

  :root {
    --bg:        #02040A;
    --surface:   #060C18;
    --surface-2: #0A1224;
    --surface-3: #0E1830;
    --border:    #122032;
    --border-2:  #1A304A;
    --accent:    ${accent};
    --accent-dim:${accent}18;
    --accent-glow:${accent}30;
    --up:        #00C896;
    --down:      #FF3858;
    --blue:      #3B7FFF;
    --purple:    #7C5FFF;
    --text:      #A8C8E0;
    --text-b:    #D8EEFF;
    --muted:     #304860;
    --radius:    8px;
    --left-icon: 44px;
    --left-nav:  188px;
    --right:     268px;
  }

  html, body { background: var(--bg); color: var(--text); font-family: "Inter", sans-serif; font-size: 13px; line-height: 1.5; height: 100vh; overflow: hidden; }

  /* ── TOPBAR ── */
  .topbar {
    height: 48px; display: flex; align-items: center; justify-content: space-between;
    padding: 0 16px 0 0; background: var(--surface);
    border-bottom: 1px solid var(--border);
    position: relative; z-index: 50; flex-shrink: 0;
  }
  .topbar-brand { display: flex; align-items: center; height: 100%; width: calc(var(--left-icon) + var(--left-nav)); padding: 0 14px; border-right: 1px solid var(--border); gap: 10px; flex-shrink: 0; }
  .brand-logo { width: 26px; height: 26px; border-radius: 6px; background: var(--accent); display: flex; align-items: center; justify-content: center; flex-shrink: 0; }
  .brand-logo img { width: 100%; height: 100%; object-fit: contain; border-radius: 6px; }
  .brand-logo-placeholder { font-family: "Syne", sans-serif; font-size: 12px; font-weight: 800; color: var(--bg); }
  .brand-name { font-family: "Syne", sans-serif; font-size: 13px; font-weight: 700; color: var(--text-b); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .brand-role { font-size: 10px; color: var(--accent); font-weight: 600; letter-spacing: 0.06em; }

  /* Mode switcher in topbar center */
  .mode-switcher { display: flex; align-items: center; gap: 2px; background: var(--bg); border: 1px solid var(--border); border-radius: 8px; padding: 3px; }
  .mode-btn { padding: 4px 14px; border-radius: 5px; font-size: 11px; font-weight: 700; cursor: pointer; border: none; background: transparent; font-family: "Syne", sans-serif; color: var(--muted); transition: all 0.15s; letter-spacing: 0.04em; white-space: nowrap; }
  .mode-btn.active { background: var(--accent); color: var(--bg); }
  .mode-btn:hover:not(.active) { color: var(--text-b); }

  .topbar-actions { display: flex; align-items: center; gap: 8px; }
  .icon-btn-sm { width: 30px; height: 30px; border-radius: 6px; border: 1px solid var(--border); background: transparent; cursor: pointer; display: flex; align-items: center; justify-content: center; color: var(--muted); transition: all 0.12s; }
  .icon-btn-sm:hover { color: var(--text-b); background: var(--surface-2); border-color: var(--border-2); }
  .icon-btn-sm svg { width: 14px; height: 14px; fill: none; stroke: currentColor; stroke-width: 1.75; stroke-linecap: round; stroke-linejoin: round; }

  /* ── SHELL ── */
  .shell { display: flex; flex-direction: column; height: 100vh; overflow: hidden; }
  .body  { display: grid; grid-template-columns: var(--left-icon) var(--left-nav) 1fr var(--right); flex: 1; overflow: hidden; }

  /* ── LEFT ICON RAIL ── */
  .icon-rail { background: var(--surface); border-right: 1px solid var(--border); display: flex; flex-direction: column; align-items: center; padding: 12px 0; gap: 4px; overflow: hidden; }
  .rail-btn { width: 32px; height: 32px; border-radius: 7px; border: none; background: transparent; cursor: pointer; display: flex; align-items: center; justify-content: center; color: var(--muted); transition: all 0.12s; position: relative; }
  .rail-btn:hover  { color: var(--text-b); background: var(--surface-2); }
  .rail-btn.active { color: var(--accent); background: var(--accent-dim); }
  .rail-btn svg    { width: 15px; height: 15px; fill: none; stroke: currentColor; stroke-width: 1.75; stroke-linecap: round; stroke-linejoin: round; }
  .rail-divider    { width: 24px; height: 1px; background: var(--border); margin: 4px 0; }
  .rail-badge { position: absolute; top: 2px; right: 2px; min-width: 14px; height: 14px; border-radius: 7px; background: var(--down); color: white; font-size: 8px; font-weight: 700; display: flex; align-items: center; justify-content: center; padding: 0 3px; }

  /* ── LEFT NAV PANEL ── */
  .left-nav { background: var(--surface); border-right: 1px solid var(--border); display: flex; flex-direction: column; overflow: hidden; }
  .ln-section { padding: 10px 0; border-bottom: 1px solid var(--border); }
  .ln-head { font-size: 9px; font-weight: 700; letter-spacing: 0.12em; text-transform: uppercase; color: var(--muted); padding: 0 14px 5px; }
  .ln-item { display: flex; align-items: center; gap: 8px; padding: 6px 14px; font-size: 11px; font-weight: 500; color: var(--muted); cursor: pointer; transition: all 0.1s; border-left: 2px solid transparent; }
  .ln-item:hover  { color: var(--text-b); background: var(--surface-2); }
  .ln-item.active { color: var(--accent); background: var(--accent-dim); border-left-color: var(--accent); }
  .ln-item-icon { width: 14px; height: 14px; flex-shrink: 0; fill: none; stroke: currentColor; stroke-width: 1.75; stroke-linecap: round; stroke-linejoin: round; }
  .ln-badge { margin-left: auto; font-size: 9px; font-weight: 700; padding: 1px 5px; border-radius: 8px; }
  .ln-badge.warn { background: rgba(255,56,88,0.12); color: var(--down); border: 1px solid rgba(255,56,88,0.2); }
  .ln-badge.info { background: var(--accent-dim); color: var(--accent); border: 1px solid var(--accent-glow); }

  .compliance-cal { padding: 10px 14px; }
  .cal-item { display: flex; gap: 8px; align-items: flex-start; padding: 6px 0; border-bottom: 1px solid rgba(18,32,50,0.8); }
  .cal-item:last-child { border-bottom: none; }
  .cal-date { font-family: "JetBrains Mono", monospace; font-size: 9px; color: var(--accent); font-weight: 600; min-width: 36px; padding-top: 1px; }
  .cal-label { font-size: 10px; color: var(--muted); line-height: 1.4; }
  .cal-item.urgent .cal-label { color: var(--down); }

  /* ── MIDDLE PANEL ── */
  .middle { display: flex; flex-direction: column; overflow: hidden; background: var(--bg); }
  .middle-content { flex: 1; overflow: hidden; display: flex; flex-direction: column; }

  /* Chat mode */
  .chat-wrap { flex: 1; overflow-y: auto; padding: 20px; display: flex; flex-direction: column; gap: 16px; }
  .chat-wrap::-webkit-scrollbar { width: 3px; }
  .chat-wrap::-webkit-scrollbar-thumb { background: var(--border-2); border-radius: 2px; }
  .msg { max-width: 72%; }
  .msg.user { align-self: flex-end; }
  .msg.ai   { align-self: flex-start; max-width: 80%; }
  .msg-bubble { padding: 12px 16px; border-radius: 10px; font-size: 13px; line-height: 1.6; }
  .msg.user .msg-bubble { background: var(--accent); color: var(--bg); border-radius: 10px 10px 2px 10px; }
  .msg.ai   .msg-bubble { background: var(--surface-2); border: 1px solid var(--border); border-radius: 2px 10px 10px 10px; }
  .msg-meta { font-size: 10px; color: var(--muted); margin-top: 4px; display: flex; align-items: center; gap: 8px; }
  .msg-fee-badge { font-size: 9px; font-weight: 700; padding: 1px 5px; border-radius: 4px; background: var(--accent-dim); color: var(--accent); border: 1px solid var(--accent-glow); }
  .msg-actions { display: flex; gap: 5px; margin-top: 6px; flex-wrap: wrap; }
  .msg-action-btn { font-size: 10px; font-weight: 600; padding: 3px 9px; border-radius: 5px; border: 1px solid var(--border); background: var(--surface); color: var(--muted); cursor: pointer; font-family: inherit; transition: all 0.12s; }
  .msg-action-btn:hover { color: var(--accent); border-color: var(--accent-glow); }
  .citation { font-size: 10px; color: var(--blue); cursor: pointer; }

  /* Chat input */
  .chat-input-wrap { padding: 14px 16px; background: var(--surface); border-top: 1px solid var(--border); }
  .chat-input-box { display: flex; align-items: flex-end; gap: 10px; background: var(--surface-2); border: 1px solid var(--border); border-radius: 10px; padding: 10px 14px; transition: border-color 0.15s; }
  .chat-input-box:focus-within { border-color: var(--accent); }
  .chat-input-box textarea { flex: 1; background: transparent; border: none; outline: none; color: var(--text-b); font-family: "Inter", sans-serif; font-size: 13px; resize: none; max-height: 120px; line-height: 1.5; }
  .chat-input-box textarea::placeholder { color: var(--muted); }
  .send-btn { width: 32px; height: 32px; border-radius: 7px; background: var(--accent); border: none; cursor: pointer; display: flex; align-items: center; justify-content: center; flex-shrink: 0; transition: all 0.12s; }
  .send-btn:hover { opacity: 0.9; }
  .send-btn svg { width: 14px; height: 14px; fill: none; stroke: var(--bg); stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; }
  .chat-input-meta { display: flex; gap: 8px; align-items: center; margin-top: 6px; }
  .attach-btn { font-size: 10px; color: var(--muted); cursor: pointer; padding: 3px 7px; border-radius: 5px; border: 1px solid var(--border); background: transparent; font-family: inherit; transition: all 0.12s; }
  .attach-btn:hover { color: var(--text-b); border-color: var(--border-2); }

  /* Dashboard mode */
  .dashboard-canvas { flex: 1; padding: 16px; overflow-y: auto; display: grid; grid-template-columns: repeat(12, 1fr); gap: 12px; align-content: start; }
  .widget { background: var(--surface); border: 1px solid var(--border); border-radius: var(--radius); overflow: hidden; }
  .widget.w3  { grid-column: span 3; }
  .widget.w4  { grid-column: span 4; }
  .widget.w6  { grid-column: span 6; }
  .widget.w8  { grid-column: span 8; }
  .widget.w12 { grid-column: span 12; }
  .widget-head { padding: 10px 14px; border-bottom: 1px solid var(--border); display: flex; align-items: center; justify-content: space-between; }
  .widget-title { font-size: 10px; font-weight: 700; letter-spacing: 0.08em; text-transform: uppercase; color: var(--muted); }
  .widget-body { padding: 14px; }
  .kpi-val { font-family: "JetBrains Mono", monospace; font-size: 24px; font-weight: 600; color: var(--text-b); margin-bottom: 3px; }
  .kpi-chg { font-family: "JetBrains Mono", monospace; font-size: 11px; }
  .kpi-chg.up   { color: var(--up); }
  .kpi-chg.down { color: var(--down); }
  .mini-bars { display: flex; align-items: flex-end; gap: 2px; height: 40px; }
  .mini-bar  { flex: 1; border-radius: 2px 2px 0 0; background: var(--accent); opacity: 0.6; }
  .par-gauge-wrap { display: flex; flex-direction: column; align-items: center; padding: 8px 0; }
  .par-num { font-family: "JetBrains Mono", monospace; font-size: 28px; font-weight: 700; }
  .par-num.safe { color: var(--up); }
  .par-num.warn { color: #F5A000; }
  .par-num.breach { color: var(--down); }
  .par-label { font-size: 10px; color: var(--muted); margin-top: 2px; }
  .par-bar-wrap { width: 100%; background: var(--border); border-radius: 3px; height: 6px; margin-top: 8px; overflow: hidden; }
  .par-bar-fill { height: 100%; border-radius: 3px; transition: width 0.4s; }

  /* Document mode */
  .doc-mode { display: grid; grid-template-columns: 1fr 300px; flex: 1; overflow: hidden; }
  .doc-editor { padding: 24px 32px; overflow-y: auto; }
  .doc-editor::-webkit-scrollbar { width: 3px; }
  .doc-editor::-webkit-scrollbar-thumb { background: var(--border-2); }
  .doc-title { font-family: "Syne", sans-serif; font-size: 24px; font-weight: 700; color: var(--text-b); border: none; background: transparent; outline: none; width: 100%; margin-bottom: 8px; }
  .doc-meta { font-size: 11px; color: var(--muted); margin-bottom: 24px; display: flex; gap: 12px; }
  .doc-body { font-size: 13px; line-height: 1.8; color: var(--text); white-space: pre-wrap; outline: none; min-height: 400px; }
  .doc-ai-panel { background: var(--surface); border-left: 1px solid var(--border); padding: 14px; display: flex; flex-direction: column; gap: 10px; overflow-y: auto; }
  .ai-suggestion { background: var(--surface-2); border: 1px solid var(--border); border-radius: 7px; padding: 10px; font-size: 11px; color: var(--text); line-height: 1.5; }
  .ai-suggestion-label { font-size: 9px; font-weight: 700; color: var(--accent); text-transform: uppercase; letter-spacing: 0.08em; margin-bottom: 5px; }

  /* Workflow mode */
  .workflow-mode { flex: 1; padding: 16px; overflow: auto; }
  .workflow-cols { display: grid; grid-template-columns: repeat(4, 1fr); gap: 12px; min-height: 400px; }
  .workflow-col { background: var(--surface); border: 1px solid var(--border); border-radius: var(--radius); }
  .wf-col-head { padding: 10px 12px; border-bottom: 1px solid var(--border); font-size: 11px; font-weight: 700; color: var(--text-b); display: flex; align-items: center; justify-content: space-between; }
  .wf-col-count { font-size: 10px; font-family: "JetBrains Mono", monospace; color: var(--muted); }
  .wf-card { margin: 8px; padding: 10px; background: var(--surface-2); border: 1px solid var(--border); border-radius: 6px; cursor: pointer; transition: border-color 0.12s; }
  .wf-card:hover { border-color: var(--border-2); }
  .wf-card.mine { border-left: 2px solid var(--accent); }
  .wf-card-title { font-size: 11px; font-weight: 600; color: var(--text-b); margin-bottom: 4px; }
  .wf-card-meta  { font-size: 10px; color: var(--muted); }
  .wf-card-amount { font-family: "JetBrains Mono", monospace; font-size: 11px; color: var(--accent); margin-top: 6px; }

  /* Presentation mode */
  .pres-mode { display: grid; grid-template-columns: 160px 1fr; flex: 1; overflow: hidden; }
  .pres-thumbnails { background: var(--surface); border-right: 1px solid var(--border); overflow-y: auto; padding: 10px; display: flex; flex-direction: column; gap: 8px; }
  .pres-thumb { aspect-ratio: 16/9; background: var(--surface-2); border: 1px solid var(--border); border-radius: 5px; cursor: pointer; padding: 6px; transition: border-color 0.12s; display: flex; flex-direction: column; gap: 3px; }
  .pres-thumb.active { border-color: var(--accent); }
  .pres-thumb-num { font-size: 8px; color: var(--muted); }
  .pres-thumb-line { height: 4px; background: var(--border-2); border-radius: 2px; }
  .pres-thumb-line.accent { background: var(--accent); width: 60%; }
  .pres-canvas { padding: 24px; overflow: auto; display: flex; align-items: center; justify-content: center; }
  .pres-slide { width: 100%; max-width: 800px; aspect-ratio: 16/9; background: var(--surface); border: 1px solid var(--border); border-radius: 10px; padding: 40px; display: flex; flex-direction: column; justify-content: center; }
  .pres-slide-title { font-family: "Syne", sans-serif; font-size: 32px; font-weight: 800; color: var(--text-b); margin-bottom: 16px; }
  .pres-slide-body  { font-size: 14px; color: var(--text); line-height: 1.7; }

  /* ── RIGHT CONTROL PANEL ── */
  .right-panel { background: var(--surface); border-left: 1px solid var(--border); display: flex; flex-direction: column; overflow: hidden; position: relative; }

  /* Intelligence active indicator (signature element) */
  .intel-line { position: absolute; top: 0; left: 0; right: 0; height: 2px; background: transparent; transition: background 0.3s; z-index: 10; }
  .intel-line.active { background: linear-gradient(90deg, transparent, var(--accent), transparent); animation: intel-sweep 1.5s ease-in-out infinite; }
  @keyframes intel-sweep { 0%{background-position:-100% 0} 100%{background-position:200% 0} }

  .rp-tabs { display: flex; border-bottom: 1px solid var(--border); background: var(--surface); }
  .rp-tab { flex: 1; padding: 9px 4px; text-align: center; font-size: 9px; font-weight: 700; letter-spacing: 0.06em; text-transform: uppercase; color: var(--muted); cursor: pointer; border-bottom: 2px solid transparent; transition: all 0.12s; }
  .rp-tab:hover  { color: var(--text-b); }
  .rp-tab.active { color: var(--accent); border-bottom-color: var(--accent); }
  .rp-content { flex: 1; overflow-y: auto; padding: 14px; }
  .rp-content::-webkit-scrollbar { width: 3px; }
  .rp-content::-webkit-scrollbar-thumb { background: var(--border-2); border-radius: 2px; }

  /* Context tab */
  .ctx-section { margin-bottom: 16px; }
  .ctx-head { font-size: 9px; font-weight: 700; letter-spacing: 0.1em; text-transform: uppercase; color: var(--muted); margin-bottom: 8px; }
  .ctx-card { background: var(--surface-2); border: 1px solid var(--border); border-radius: 6px; padding: 9px 10px; margin-bottom: 6px; display: flex; align-items: center; gap: 8px; }
  .ctx-card-icon { width: 22px; height: 22px; border-radius: 4px; background: var(--accent-dim); display: flex; align-items: center; justify-content: center; flex-shrink: 0; font-size: 9px; font-weight: 700; color: var(--accent); }
  .ctx-card-name { font-size: 11px; color: var(--text-b); flex: 1; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .ctx-card-remove { font-size: 9px; color: var(--muted); cursor: pointer; }
  .ctx-card-remove:hover { color: var(--down); }
  .ctx-privacy { display: flex; align-items: center; justify-content: space-between; background: var(--surface-3); border: 1px solid var(--border); border-radius: 6px; padding: 9px 10px; }
  .ctx-privacy-label { font-size: 11px; color: var(--text-b); }
  .ctx-privacy-val   { font-size: 10px; font-weight: 700; color: var(--up); }
  .ctx-model { background: var(--surface-2); border: 1px solid var(--border); border-radius: 6px; padding: 9px 10px; }
  .ctx-model-name { font-size: 11px; color: var(--text-b); margin-bottom: 2px; }
  .ctx-model-ver  { font-family: "JetBrains Mono", monospace; font-size: 9px; color: var(--accent); }
  .ctx-mcp-row { display: flex; align-items: center; gap: 7px; padding: 5px 0; border-bottom: 1px solid rgba(18,32,50,0.6); }
  .ctx-mcp-row:last-child { border-bottom: none; }
  .ctx-mcp-dot { width: 6px; height: 6px; border-radius: 50%; background: var(--up); flex-shrink: 0; }
  .ctx-mcp-name  { font-size: 11px; color: var(--text); flex: 1; }
  .ctx-mcp-count { font-family: "JetBrains Mono", monospace; font-size: 9px; color: var(--muted); }

  /* Tools tab */
  .tool-card { display: flex; align-items: center; gap: 9px; padding: 9px 10px; background: var(--surface-2); border: 1px solid var(--border); border-radius: 6px; margin-bottom: 6px; cursor: pointer; transition: all 0.12s; }
  .tool-card:hover { border-color: var(--border-2); background: var(--surface-3); }
  .tool-icon { width: 28px; height: 28px; border-radius: 6px; background: var(--accent-dim); border: 1px solid var(--accent-glow); display: flex; align-items: center; justify-content: center; font-size: 12px; font-weight: 700; color: var(--accent); font-family: "Syne", sans-serif; flex-shrink: 0; }
  .tool-name { font-size: 11px; font-weight: 600; color: var(--text-b); flex: 1; }
  .tool-open { font-size: 9px; color: var(--muted); }
  .tool-category-head { font-size: 9px; font-weight: 700; letter-spacing: 0.1em; text-transform: uppercase; color: var(--muted); margin: 12px 0 6px; padding-left: 2px; }

  /* Sources tab */
  .source-row { display: flex; align-items: center; justify-content: space-between; padding: 10px 0; border-bottom: 1px solid rgba(18,32,50,0.6); }
  .source-row:last-child { border-bottom: none; }
  .source-name { font-size: 11px; color: var(--text-b); }
  .source-desc { font-size: 10px; color: var(--muted); }
  .toggle { width: 34px; height: 18px; border-radius: 9px; cursor: pointer; position: relative; transition: background 0.2s; border: none; flex-shrink: 0; }
  .toggle.on  { background: var(--accent); }
  .toggle.off { background: var(--border-2); }
  .toggle.locked { cursor: not-allowed; opacity: 0.5; }
  .toggle-knob { position: absolute; top: 2px; left: 2px; width: 14px; height: 14px; border-radius: 50%; background: white; transition: left 0.2s; }
  .toggle.on .toggle-knob { left: 18px; }

  /* Output tab */
  .output-group { margin-bottom: 16px; }
  .output-label { font-size: 10px; font-weight: 600; color: var(--muted); text-transform: uppercase; letter-spacing: 0.08em; margin-bottom: 6px; display: block; }
  .output-select { width: 100%; background: var(--surface-2); border: 1px solid var(--border); border-radius: 6px; color: var(--text-b); font-family: "Inter", sans-serif; font-size: 11px; padding: 7px 10px; outline: none; transition: border-color 0.15s; }
  .output-select:focus { border-color: var(--accent); }

  /* Templates tab */
  .tpl-card { padding: 10px 11px; background: var(--surface-2); border: 1px solid var(--border); border-radius: 6px; margin-bottom: 6px; cursor: pointer; transition: all 0.12s; }
  .tpl-card:hover { border-color: var(--border-2); }
  .tpl-name { font-size: 11px; font-weight: 600; color: var(--text-b); margin-bottom: 2px; }
  .tpl-desc { font-size: 10px; color: var(--muted); }
  .tpl-tag  { display: inline-block; font-size: 9px; font-weight: 700; padding: 1px 5px; border-radius: 3px; margin-top: 5px; }
  .tpl-tag.inst { background: var(--accent-dim); color: var(--accent); border: 1px solid var(--accent-glow); }
  .tpl-tag.personal { background: rgba(0,200,150,0.1); color: var(--up); border: 1px solid rgba(0,200,150,0.2); }

  /* Team tab */
  .team-approval { padding: 9px 10px; background: var(--surface-2); border: 1px solid var(--border); border-left: 2px solid var(--accent); border-radius: 6px; margin-bottom: 6px; }
  .team-approval-title { font-size: 11px; font-weight: 600; color: var(--text-b); margin-bottom: 2px; }
  .team-approval-meta  { font-size: 10px; color: var(--muted); margin-bottom: 6px; }
  .team-approval-btns  { display: flex; gap: 5px; }
  .team-btn { font-size: 10px; font-weight: 600; padding: 3px 9px; border-radius: 5px; border: none; cursor: pointer; font-family: inherit; }
  .team-btn.approve { background: rgba(0,200,150,0.15); color: var(--up); border: 1px solid rgba(0,200,150,0.25); }
  .team-btn.reject  { background: rgba(255,56,88,0.1);  color: var(--down); border: 1px solid rgba(255,56,88,0.2); }
  .presence-row { display: flex; align-items: center; gap: 8px; padding: 6px 0; }
  .presence-dot { width: 7px; height: 7px; border-radius: 50%; flex-shrink: 0; }
  .presence-dot.online { background: var(--up); }
  .presence-dot.away   { background: #F5A000; }
  .presence-name { font-size: 11px; color: var(--text); flex: 1; }
  .presence-role { font-size: 9px; color: var(--muted); }

  @media (max-width: 1100px) {
    :root { --left-nav: 0px; --right: 0px; }
    .left-nav, .right-panel { display: none; }
    .body { grid-template-columns: var(--left-icon) 1fr; }
  }
`;

// ── DEMO DATA ─────────────────────────────────────────────────
const DEMO_PORTAL = {
  role_label: "Chief Financial Officer",
  default_mode: "dashboard",
  branding: { display_name: "Equity Bank Kenya", primary_color: "#C8A000", logo_url: null },
  allowed_tool_slugs: ["board-pack", "bi-builder", "pptx-builder", "par-monitor", "treasury-suite", "kra-package"],
  allowed_data_sources: ["internal-financials", "market-data", "loan-book"],
  mcp_connections: [
    { server_name: "Google Drive", tools_count: 8, is_active: true },
    { server_name: "Gmail", tools_count: 6, is_active: true },
  ],
  widget_layout: [
    { type: "kpi", title: "Total Assets", value: "KES 284.2B", change: "+8.4%", dir: "up", width: "w3" },
    { type: "kpi", title: "Net Loans",    value: "KES 192.8B", change: "+6.1%", dir: "up", width: "w3" },
    { type: "kpi", title: "PAR 30",       value: "3.42%",      change: "COMPLIANT", dir: "up", width: "w3", isGauge: true },
    { type: "kpi", title: "KES/USD",      value: "129.80",     change: "-0.12%", dir: "down", width: "w3" },
    { type: "chart", title: "Monthly Revenue (KES B)", width: "w8", bars: [18.2,19.1,17.8,20.4,21.2,19.8,22.6,23.1,21.4,24.8,23.6,26.2] },
    { type: "feed", title: "Compliance Calendar", width: "w4" },
  ],
};

const DEMO_NAV = [
  { key: "workspaces", label: "Team Workspaces", badge: null },
  { key: "history",    label: "My Conversations", badge: null },
  { key: "documents",  label: "Document Library", badge: null },
  { key: "market",     label: "Markets", badge: null },
  { key: "marketplace",label: "Marketplace", badge: null },
];

const DEMO_PINNED = [
  { key: "board-pack",    label: "Monthly Board Pack" },
  { key: "par-check",     label: "Weekly PAR Check" },
  { key: "cbk-return",    label: "CBK Quarterly Return" },
];

const CAL_ITEMS = [
  { date: "25 Jun", label: "PAYE return deadline — KRA", urgent: false },
  { date: "30 Jun", label: "Q2 CBK supervisory return", urgent: false },
  { date: "15 Jul", label: "NSSF contribution deadline", urgent: false },
  { date: "31 Jul", label: "VAT return — Q2 period", urgent: false },
];

const DEMO_MESSAGES = [
  { role: "user", content: "What is our PAR 30 this month compared to SASRA limits?", ts: "09:14" },
  { role: "ai",   content: "Your PAR 30 stands at 3.42% for June 2025, which is below the SASRA regulatory limit of 5.00%. This represents a 0.31 percentage point improvement from last month (3.73%). Your loan book of KES 192.8B has KES 6.6B in loans overdue by 30+ days. Provisioning requirements are within policy.", ts: "09:14", feeUsed: true, citations: ["Loan book data", "SASRA Guideline §14(c)"], actions: ["Export PDF", "Add to Board Pack", "Drill down"] },
  { role: "user", content: "Show me which branches are driving the improvement", ts: "09:16" },
  { role: "ai",   content: "Branch-level PAR analysis: Nairobi CBD improved most significantly — PAR 30 dropped from 4.8% to 3.1% after the collections drive in May. Mombasa Road remains the highest risk at 6.2% (above SASRA threshold). I recommend escalating Mombasa Road to the credit committee. Kisumu and Nakuru are both within limits.", ts: "09:16", feeUsed: false, citations: ["Branch ledger data"], actions: ["Open Risk Cockpit", "Draft committee memo", "Export branch report"] },
];

const DEMO_TOOLS = [
  { slug: "board-pack",     name: "Board Pack Generator",    icon: "B", category: "Documents" },
  { slug: "bi-builder",     name: "BI Dashboard Builder",    icon: "D", category: "Analytics" },
  { slug: "pptx-builder",   name: "Presentation Builder",    icon: "P", category: "Documents" },
  { slug: "par-monitor",    name: "PAR Monitoring Dashboard",icon: "R", category: "Credit" },
  { slug: "treasury-suite", name: "Treasury Suite",          icon: "T", category: "Finance" },
  { slug: "kra-package",    name: "KRA Filing Package",      icon: "K", category: "Compliance" },
];

const DEMO_APPROVALS = [
  { id: "a1", title: "Loan disbursement — Mwangi Enterprises", meta: "KES 4,500,000 — 36 months @ 14%", from: "John Kariuki, Credit Officer" },
  { id: "a2", title: "Expense claim — IT Department",          meta: "KES 280,000 — Server upgrade Q3", from: "Grace Achieng, ICT Manager" },
];

const DEMO_TEAM = [
  { name: "Peter Kimani",  role: "Risk Officer",      status: "online" },
  { name: "Amina Hassan",  role: "Compliance Officer",status: "online" },
  { name: "David Ochieng", role: "Loan Officer",      status: "away"   },
];

const DEMO_TEMPLATES = [
  { name: "Monthly Board Pack (Standard)",     desc: "12-slide deck with P&L, risk, compliance, KPIs", type: "inst" },
  { name: "Loan Committee Report",             desc: "Full credit appraisal report template",           type: "inst" },
  { name: "CBK Quarterly Return",              desc: "Pre-filled supervisory return structure",          type: "inst" },
  { name: "My Q2 Executive Summary",          desc: "Custom template — personal",                     type: "personal" },
];

const SOURCES = [
  { key: "internal-financials", label: "Internal Financials", desc: "P&L, balance sheet, ledger",    locked: false },
  { key: "loan-book",           label: "Loan Book",           desc: "Loan portfolio and members",     locked: false },
  { key: "market-data",         label: "Market Data",         desc: "NSE, forex, macro data",         locked: false },
  { key: "web-search",          label: "Web Search",          desc: "DuckDuckGo public web",          locked: true },
];

const MODES = ["Chat", "Document", "Dashboard", "Presentation", "Workflow"];

// ── WIDGETS ───────────────────────────────────────────────────
const Widget = ({ w, accent }) => {
  if (w.type === "kpi") {
    if (w.isGauge) {
      const val = parseFloat(w.value);
      const pct = Math.min(val / 10 * 100, 100);
      const color = val < 5 ? "var(--up)" : val < 7 ? "#F5A000" : "var(--down)";
      const cls   = val < 5 ? "safe" : val < 7 ? "warn" : "breach";
      return (
        <div className={`widget ${w.width}`}>
          <div className="widget-head"><span className="widget-title">{w.title}</span></div>
          <div className="widget-body">
            <div className="par-gauge-wrap">
              <div className={`par-num ${cls}`}>{w.value}</div>
              <div className="par-label">{w.change}</div>
              <div className="par-bar-wrap"><div className="par-bar-fill" style={{width:`${pct}%`, background:color}} /></div>
              <div style={{display:"flex",justifyContent:"space-between",width:"100%",fontSize:"8px",color:"var(--muted)",marginTop:"3px"}}><span>0%</span><span style={{color:"#F5A000"}}>5% limit</span><span>10%</span></div>
            </div>
          </div>
        </div>
      );
    }
    return (
      <div className={`widget ${w.width}`}>
        <div className="widget-head"><span className="widget-title">{w.title}</span></div>
        <div className="widget-body">
          <div className="kpi-val">{w.value}</div>
          <div className={`kpi-chg ${w.dir}`}>{w.change}</div>
        </div>
      </div>
    );
  }
  if (w.type === "chart") {
    const max = Math.max(...(w.bars || []));
    return (
      <div className={`widget ${w.width}`}>
        <div className="widget-head"><span className="widget-title">{w.title}</span></div>
        <div className="widget-body">
          <div className="mini-bars" style={{height:"60px"}}>
            {(w.bars || []).map((v,i) => (
              <div key={i} className="mini-bar" style={{height:`${(v/max)*100}%`, background:accent, opacity: 0.4+i/(w.bars.length)*0.6}} />
            ))}
          </div>
        </div>
      </div>
    );
  }
  if (w.type === "feed") {
    return (
      <div className={`widget ${w.width}`}>
        <div className="widget-head"><span className="widget-title">{w.title}</span></div>
        <div className="widget-body" style={{padding:"0 14px"}}>
          {CAL_ITEMS.map((c,i) => (
            <div key={i} className={`cal-item ${c.urgent?"urgent":""}`}>
              <span className="cal-date">{c.date}</span>
              <span className="cal-label">{c.label}</span>
            </div>
          ))}
        </div>
      </div>
    );
  }
  return null;
};

// ── MAIN COMPONENT ────────────────────────────────────────────
export default function InstitutionalApp() {
  const [mode, setMode]         = useState("Dashboard");
  const [rpTab, setRpTab]       = useState("context");
  const [aiActive, setAiActive] = useState(false);
  const [messages, setMessages] = useState(DEMO_MESSAGES);
  const [input, setInput]       = useState("");
  const [sources, setSources]   = useState({ "internal-financials":true, "loan-book":true, "market-data":true, "web-search":false });
  const [approvals, setApprovals] = useState(DEMO_APPROVALS);
  const [docContent, setDocContent] = useState("This board pack covers the financial performance of Equity Bank Kenya for Q2 2025. The period was characterised by continued loan book growth, improved asset quality, and stable funding.\n\n## Financial Highlights\n\nNet interest income grew 12.4% year-on-year to KES 18.2 billion. Operating costs remained well-controlled at a cost-to-income ratio of 42.3%, down from 44.1% in Q1.\n\n## Risk and Compliance\n\nPAR 30 improved to 3.42%, comfortably below the SASRA regulatory threshold of 5.00%. The Mombasa Road branch requires credit committee attention following a PAR 30 reading of 6.2%.");
  const [activeSlide, setActiveSlide] = useState(0);
  const portal = DEMO_PORTAL;
  const accent = portal.branding.primary_color;
  const chatRef = useRef(null);

  useEffect(() => {
    if (mode === "Dashboard") setRpTab("context");
  }, [mode]);

  useEffect(() => {
    if (chatRef.current) chatRef.current.scrollTop = chatRef.current.scrollHeight;
  }, [messages]);

  const sendMessage = () => {
    if (!input.trim()) return;
    const userMsg = { role: "user", content: input, ts: new Date().toLocaleTimeString("en-KE",{hour:"2-digit",minute:"2-digit"}) };
    setMessages(m => [...m, userMsg]);
    setInput("");
    setAiActive(true);
    setTimeout(() => {
      setMessages(m => [...m, {
        role: "ai",
        content: "Based on your current financial data and the active context, I can see the following patterns relevant to your query. The FEE engine confirms all statutory calculations are current to 2025 Kenya tax rates.",
        ts: new Date().toLocaleTimeString("en-KE",{hour:"2-digit",minute:"2-digit"}),
        feeUsed: true,
        citations: ["Internal financials", "FEE engine v2025.1"],
        actions: ["Export PDF", "Add to Board Pack"],
      }]);
      setAiActive(false);
    }, 2000);
  };

  const dismissApproval = (id) => setApprovals(a => a.filter(x => x.id !== id));

  const slides = [
    { num: 1, title: "Q2 2025 Board Report", subtitle: "Equity Bank Kenya" },
    { num: 2, title: "Financial Highlights", subtitle: "Revenue and Profitability" },
    { num: 3, title: "Risk and Compliance", subtitle: "PAR, NPL, Capital Adequacy" },
    { num: 4, title: "Outlook", subtitle: "H2 2025 Strategic Priorities" },
  ];

  return (
    <>
      <style>{buildStyle(accent)}</style>
      <div className="shell">
        {/* TOPBAR */}
        <div className="topbar">
          <div className="topbar-brand">
            <div className="brand-logo">
              {portal.branding.logo_url
                ? <img src={portal.branding.logo_url} alt="logo" />
                : <span className="brand-logo-placeholder">{portal.branding.display_name.charAt(0)}</span>
              }
            </div>
            <div>
              <div className="brand-name">{portal.branding.display_name}</div>
              <div className="brand-role">{portal.role_label}</div>
            </div>
          </div>
          <div className="mode-switcher">
            {MODES.map(m => (
              <button key={m} className={`mode-btn ${mode === m ? "active" : ""}`} onClick={() => setMode(m)}>{m}</button>
            ))}
          </div>
          <div className="topbar-actions">
            <button className="icon-btn-sm" title="Notifications">
              <svg viewBox="0 0 24 24"><path d="M18 8A6 6 0 0 0 6 8c0 7-3 9-3 9h18s-3-2-3-9"/><path d="M13.73 21a2 2 0 0 1-3.46 0"/></svg>
            </button>
            <button className="icon-btn-sm" title="Settings">
              <svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 0 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 0 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 0 1-2.83-2.83l.06-.06A1.65 1.65 0 0 0 4.68 15a1.65 1.65 0 0 0-1.51-1H3a2 2 0 0 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 0 1 2.83-2.83l.06.06A1.65 1.65 0 0 0 9 4.68a1.65 1.65 0 0 0 1-1.51V3a2 2 0 0 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 0 1 2.83 2.83l-.06.06A1.65 1.65 0 0 0 19.4 9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 0 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z"/></svg>
            </button>
          </div>
        </div>

        {/* BODY */}
        <div className="body">
          {/* LEFT ICON RAIL */}
          <div className="icon-rail">
            {[
              { key:"chat",      svg:<><path d="M21 15a2 2 0 0 1-2 2H7l-4 4V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2z"/></> },
              { key:"docs",      svg:<><path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z"/><polyline points="14 2 14 8 20 8"/></> },
              { key:"analytics", svg:<><line x1="18" y1="20" x2="18" y2="10"/><line x1="12" y1="20" x2="12" y2="4"/><line x1="6" y1="20" x2="6" y2="14"/></> },
              { key:"markets",   svg:<><polyline points="22 12 18 12 15 21 9 3 6 12 2 12"/></> },
            ].map(n => (
              <button key={n.key} className={`rail-btn ${mode.toLowerCase() === n.key ? "active" : ""}`}
                onClick={() => setMode(n.key === "chat" ? "Chat" : n.key === "docs" ? "Document" : n.key === "analytics" ? "Dashboard" : "Dashboard")}>
                <svg viewBox="0 0 24 24">{n.svg}</svg>
              </button>
            ))}
            <div className="rail-divider" />
            <button className="rail-btn" title="Approvals pending">
              <svg viewBox="0 0 24 24"><path d="M9 11l3 3L22 4"/><path d="M21 12v7a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h11"/></svg>
              {approvals.length > 0 && <span className="rail-badge">{approvals.length}</span>}
            </button>
            <button className="rail-btn" title="Marketplace" onClick={() => window.location.href = "/marketplace"}>
              <svg viewBox="0 0 24 24"><path d="M3 9l9-7 9 7v11a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/><polyline points="9 22 9 12 15 12 15 22"/></svg>
            </button>
          </div>

          {/* LEFT NAV */}
          <div className="left-nav">
            <div className="ln-section">
              <div className="ln-head">Navigation</div>
              {DEMO_NAV.map(n => (
                <div key={n.key} className="ln-item">
                  <span>{n.label}</span>
                  {n.badge && <span className={`ln-badge ${n.badge.type}`}>{n.badge.val}</span>}
                </div>
              ))}
            </div>
            <div className="ln-section">
              <div className="ln-head">Pinned workflows</div>
              {DEMO_PINNED.map(p => (
                <div key={p.key} className="ln-item">{p.label}</div>
              ))}
            </div>
            <div className="ln-section" style={{flex:1}}>
              <div className="ln-head">Compliance calendar</div>
              <div className="compliance-cal">
                {CAL_ITEMS.map((c,i) => (
                  <div key={i} className={`cal-item ${c.urgent?"urgent":""}`}>
                    <span className="cal-date">{c.date}</span>
                    <span className="cal-label">{c.label}</span>
                  </div>
                ))}
              </div>
            </div>
          </div>

          {/* MIDDLE PANEL */}
          <div className="middle">
            <div className="middle-content">
              {/* CHAT MODE */}
              {mode === "Chat" && (
                <>
                  <div className="chat-wrap" ref={chatRef}>
                    {messages.map((m, i) => (
                      <div key={i} className={`msg ${m.role}`}>
                        <div className="msg-bubble">
                          {m.content}
                          {m.citations && (
                            <div style={{marginTop:"8px", display:"flex", gap:"6px", flexWrap:"wrap"}}>
                              {m.citations.map((c,ci) => (
                                <span key={ci} className="citation">[{ci+1}] {c}</span>
                              ))}
                            </div>
                          )}
                        </div>
                        <div className="msg-meta">
                          <span>{m.ts}</span>
                          {m.feeUsed && <span className="msg-fee-badge">FEE verified</span>}
                        </div>
                        {m.actions && (
                          <div className="msg-actions">
                            {m.actions.map((a,ai) => <button key={ai} className="msg-action-btn">{a}</button>)}
                          </div>
                        )}
                      </div>
                    ))}
                    {aiActive && (
                      <div className="msg ai">
                        <div className="msg-bubble" style={{display:"flex",alignItems:"center",gap:"8px"}}>
                          <span style={{color:"var(--muted)", fontSize:"12px"}}>Senti is working</span>
                          <span style={{display:"flex",gap:"3px"}}>
                            {[0,1,2].map(i => (
                              <span key={i} style={{width:"5px",height:"5px",borderRadius:"50%",background:"var(--accent)",animation:`pulse 1.2s ease-in-out ${i*0.2}s infinite`}} />
                            ))}
                          </span>
                        </div>
                      </div>
                    )}
                  </div>
                  <div className="chat-input-wrap">
                    <div className="chat-input-box">
                      <textarea
                        rows={1}
                        placeholder="Ask anything — English, Swahili, or Sheng..."
                        value={input}
                        onChange={e => setInput(e.target.value)}
                        onKeyDown={e => { if (e.key === "Enter" && !e.shiftKey) { e.preventDefault(); sendMessage(); } }}
                      />
                      <button className="send-btn" onClick={sendMessage}>
                        <svg viewBox="0 0 24 24"><line x1="22" y1="2" x2="11" y2="13"/><polygon points="22 2 15 22 11 13 2 9 22 2"/></svg>
                      </button>
                    </div>
                    <div className="chat-input-meta">
                      <button className="attach-btn">Attach document</button>
                      <button className="attach-btn">Use template</button>
                      <span style={{marginLeft:"auto", fontSize:"10px", color:"var(--muted)"}}>Enter to send</span>
                    </div>
                  </div>
                </>
              )}

              {/* DASHBOARD MODE */}
              {mode === "Dashboard" && (
                <div className="dashboard-canvas">
                  {portal.widget_layout.map((w, i) => <Widget key={i} w={w} accent={accent} />)}
                </div>
              )}

              {/* DOCUMENT MODE */}
              {mode === "Document" && (
                <div className="doc-mode">
                  <div className="doc-editor">
                    <input className="doc-title" defaultValue="Q2 2025 Board Report — Equity Bank Kenya" />
                    <div className="doc-meta">
                      <span>CFO Office</span>
                      <span>June 2025</span>
                      <span style={{color:"var(--accent)"}}>FEE-verified data</span>
                    </div>
                    <div className="doc-body" contentEditable suppressContentEditableWarning>{docContent}</div>
                  </div>
                  <div className="doc-ai-panel">
                    <div className="ctx-head">AI suggestions</div>
                    {["Add a section comparing PAR 30 to industry average",
                      "Include capital adequacy ratio (CAR) analysis",
                      "Summarize Mombasa Road branch risk and recommendation"].map((s, i) => (
                      <div key={i} className="ai-suggestion">
                        <div className="ai-suggestion-label">Suggestion {i+1}</div>
                        {s}
                      </div>
                    ))}
                    <div style={{marginTop:"auto", display:"flex", gap:"6px", flexWrap:"wrap"}}>
                      {["Export DOCX","Export PDF","Build PPTX"].map(a => (
                        <button key={a} style={{fontSize:"10px",fontWeight:600,padding:"4px 10px",borderRadius:"5px",border:"1px solid var(--border)",background:"var(--surface-2)",color:"var(--muted)",cursor:"pointer",fontFamily:"inherit"}}>{a}</button>
                      ))}
                    </div>
                  </div>
                </div>
              )}

              {/* PRESENTATION MODE */}
              {mode === "Presentation" && (
                <div className="pres-mode">
                  <div className="pres-thumbnails">
                    {slides.map((s, i) => (
                      <div key={i} className={`pres-thumb ${activeSlide === i ? "active" : ""}`} onClick={() => setActiveSlide(i)}>
                        <div className="pres-thumb-num">Slide {s.num}</div>
                        <div className="pres-thumb-line accent" />
                        <div className="pres-thumb-line" />
                        <div className="pres-thumb-line short" />
                      </div>
                    ))}
                    <button style={{margin:"4px 6px",fontSize:"10px",fontWeight:600,padding:"6px",border:"1px dashed var(--border)",borderRadius:"5px",background:"transparent",color:"var(--muted)",cursor:"pointer",textAlign:"center"}}>Add slide</button>
                  </div>
                  <div className="pres-canvas">
                    <div className="pres-slide">
                      <div style={{color:"var(--accent)", fontSize:"11px", fontWeight:700, letterSpacing:"0.1em", textTransform:"uppercase", marginBottom:"12px"}}>{portal.branding.display_name}</div>
                      <div className="pres-slide-title">{slides[activeSlide]?.title}</div>
                      <div style={{color:"var(--muted)", fontSize:"14px", marginBottom:"24px"}}>{slides[activeSlide]?.subtitle}</div>
                      <div className="pres-slide-body">
                        {activeSlide === 0 && "Q2 2025 Financial Performance Review\nFor the period ending June 30, 2025"}
                        {activeSlide === 1 && "Net interest income: KES 18.2B (+12.4% YoY)\nCost-to-income ratio: 42.3% (improved from 44.1%)\nNet loans: KES 192.8B (+6.1% YoY)"}
                        {activeSlide === 2 && "PAR 30: 3.42% — COMPLIANT (limit: 5.00%)\nNPL ratio: 2.18% (within policy)\nMombasa Road branch: 6.2% PAR — requires committee attention"}
                        {activeSlide === 3 && "Target PAR 30 below 3.0% by Q4\nExpand SME lending in Nairobi North corridor\nLaunch digital SACCO products in Q3"}
                      </div>
                    </div>
                  </div>
                </div>
              )}

              {/* WORKFLOW MODE */}
              {mode === "Workflow" && (
                <div className="workflow-mode">
                  <div className="workflow-cols">
                    {[
                      { label: "Pending",      items: DEMO_APPROVALS.slice(0,1), mine: true  },
                      { label: "In Review",    items: [],                          mine: false },
                      { label: "Approved",     items: [{id:"x1",title:"Staff payroll — June 2025",meta:"KES 42.8M — 380 staff",from:"HR Director"},{id:"x2",title:"CBK return filing",meta:"Q1 2025 supervisory return",from:"Compliance Officer"}], mine: false },
                      { label: "Completed",    items: [{id:"x3",title:"IT infrastructure upgrade",meta:"KES 8.2M capital expenditure",from:"ICT Manager"}], mine: false },
                    ].map((col, ci) => (
                      <div key={ci} className="workflow-col">
                        <div className="wf-col-head">
                          {col.label}
                          <span className="wf-col-count">{col.items.length}</span>
                        </div>
                        {col.items.map(item => (
                          <div key={item.id} className={`wf-card ${col.mine ? "mine" : ""}`}>
                            <div className="wf-card-title">{item.title}</div>
                            <div className="wf-card-meta">From: {item.from}</div>
                            <div className="wf-card-amount">{item.meta}</div>
                          </div>
                        ))}
                      </div>
                    ))}
                  </div>
                </div>
              )}
            </div>
          </div>

          {/* RIGHT CONTROL PANEL */}
          <div className="right-panel">
            {/* Intelligence active indicator */}
            <div className={`intel-line ${aiActive ? "active" : ""}`} />

            {/* Tabs */}
            <div className="rp-tabs">
              {[
                { key: "context",   label: "Context" },
                { key: "tools",     label: "Tools" },
                { key: "sources",   label: "Sources" },
                { key: "output",    label: "Output" },
                { key: "templates", label: "Templates" },
                { key: "team",      label: "Team" },
              ].map(t => (
                <div
                  key={t.key}
                  className={`rp-tab ${rpTab === t.key ? "active" : ""}`}
                  onClick={() => setRpTab(t.key)}
                >
                  {t.label}
                </div>
              ))}
            </div>

            {/* Tab Content */}
            <div className="rp-content">
              {rpTab === "context" && (
                <>
                  <div className="ctx-section">
                    <div className="ctx-head">Active Model</div>
                    <div className="ctx-model">
                      <div className="ctx-model-name">Senti-Shujaa V2</div>
                      <div className="ctx-model-ver">Qwen2.5-1.5B + LoRA (Rank 32)</div>
                    </div>
                  </div>

                  <div className="ctx-section">
                    <div className="ctx-head">Privacy Shield</div>
                    <div className="ctx-privacy">
                      <span className="ctx-privacy-label">PII-Free Redaction</span>
                      <span className="ctx-privacy-val">ACTIVE (SHA-256)</span>
                    </div>
                  </div>

                  <div className="ctx-section">
                    <div className="ctx-head">Active MCP Connections</div>
                    {portal.mcp_connections.map((conn, idx) => (
                      <div key={idx} className="ctx-mcp-row">
                        <span className="ctx-mcp-dot" />
                        <span className="ctx-mcp-name">{conn.server_name}</span>
                        <span className="ctx-mcp-count">{conn.tools_count} tools</span>
                      </div>
                    ))}
                  </div>
                </>
              )}

              {rpTab === "tools" && (
                <>
                  <div className="tool-category-head">Allowed Tools</div>
                  {DEMO_TOOLS.map(tool => (
                    <div key={tool.slug} className="tool-card">
                      <div className="tool-icon">{tool.icon}</div>
                      <span className="tool-name">{tool.name}</span>
                      <span className="tool-open">Active</span>
                    </div>
                  ))}
                </>
              )}

              {rpTab === "sources" && (
                <>
                  {SOURCES.map(src => (
                    <div key={src.key} className="source-row">
                      <div>
                        <div className="source-name">{src.label}</div>
                        <div className="source-desc">{src.desc}</div>
                      </div>
                      <button
                        className={`toggle ${sources[src.key] ? "on" : "off"} ${src.locked ? "locked" : ""}`}
                        disabled={src.locked}
                        onClick={() => {
                          if (!src.locked) {
                            setSources(s => ({ ...s, [src.key]: !s[src.key] }));
                          }
                        }}
                      >
                        <span className="toggle-knob" />
                      </button>
                    </div>
                  ))}
                </>
              )}

              {rpTab === "output" && (
                <>
                  <div className="output-group">
                    <label className="output-label">Format</label>
                    <select className="output-select" defaultValue="paragraph">
                      <option value="paragraph">Standard Paragraphs</option>
                      <option value="bullet">Bullet Points</option>
                      <option value="table">Tabular Data</option>
                      <option value="json">Structured JSON</option>
                    </select>
                  </div>

                  <div className="output-group">
                    <label className="output-label">Tone</label>
                    <select className="output-select" defaultValue="professional">
                      <option value="professional">Professional Advisory</option>
                      <option value="analytical">Quantitative/Analytical</option>
                      <option value="concise">Concise Executive</option>
                    </select>
                  </div>

                  <div className="output-group">
                    <label className="output-label">Language</label>
                    <select className="output-select" defaultValue="code-switching">
                      <option value="en">English Only</option>
                      <option value="sw">Swahili Only</option>
                      <option value="code-switching">Code-switching (Sheng/Mix)</option>
                    </select>
                  </div>
                </>
              )}

              {rpTab === "templates" && (
                <>
                  {DEMO_TEMPLATES.map((tpl, idx) => (
                    <div key={idx} className="tpl-card">
                      <div className="tpl-name">{tpl.name}</div>
                      <div className="tpl-desc">{tpl.desc}</div>
                      <span className={`tpl-tag ${tpl.type}`}>{tpl.type === "inst" ? "Institution" : "Personal"}</span>
                    </div>
                  ))}
                </>
              )}

              {rpTab === "team" && (
                <>
                  <div className="ctx-head" style={{ marginBottom: "8px" }}>Pending Approvals</div>
                  {approvals.map(app => (
                    <div key={app.id} className="team-approval">
                      <div className="team-approval-title">{app.title}</div>
                      <div className="team-approval-meta">{app.meta}</div>
                      <div className="team-approval-meta">From: {app.from}</div>
                      <div className="team-approval-btns">
                        <button className="team-btn approve" onClick={() => dismissApproval(app.id)}>Approve</button>
                        <button className="team-btn reject" onClick={() => dismissApproval(app.id)}>Reject</button>
                      </div>
                    </div>
                  ))}
                  {approvals.length === 0 && (
                    <div style={{ fontSize: "11px", color: "var(--muted)", padding: "10px 0" }}>No pending approvals.</div>
                  )}

                  <div className="ctx-head" style={{ marginTop: "16px", marginBottom: "8px" }}>Team Presence</div>
                  {DEMO_TEAM.map((tm, idx) => (
                    <div key={idx} className="presence-row">
                      <span className={`presence-dot ${tm.status}`} />
                      <span className="presence-name">{tm.name}</span>
                      <span className="presence-role">{tm.role}</span>
                    </div>
                  ))}
                </>
              )}
            </div>
          </div>
        </div>
      </div>
    </>
  );
}
