import { useState } from "react";

const STYLE = `
  @import url('https://fonts.googleapis.com/css2?family=Syne:wght@700;800&family=Inter:wght@400;500;600;700&family=JetBrains+Mono:wght@400;500&display=swap');

  *, *::before, *::after { box-sizing: border-box; margin: 0; padding: 0; }

  :root {
    --bg:        #050810;
    --surface:   #09101E;
    --surface-2: #0E1830;
    --border:    #162238;
    --border-2:  #1E3050;
    --accent:    #4F6FFF;
    --accent-dim:rgba(79,111,255,0.1);
    --accent-glow:rgba(79,111,255,0.2);
    --green:     #00C896;
    --red:       #FF3858;
    --amber:     #F5A000;
    --text:      #A8C0D8;
    --text-b:    #D0E8FF;
    --muted:     #2E4860;
    --radius:    8px;
  }

  html, body { background: var(--bg); color: var(--text); font-family: "Inter", sans-serif; font-size: 13px; min-height: 100vh; }

  /* ── TOPBAR ── */
  .topbar { display:flex; align-items:center; justify-content:space-between; height:52px; padding:0 24px; background:var(--surface); border-bottom:1px solid var(--border); position:sticky; top:0; z-index:100; }
  .topbar-brand { display:flex; align-items:center; gap:10px; }
  .brand-mark { width:28px; height:28px; border-radius:6px; background:var(--accent); display:flex; align-items:center; justify-content:center; }
  .brand-mark span { font-family:"Syne",sans-serif; font-size:13px; font-weight:800; color:white; }
  .brand-name { font-family:"Syne",sans-serif; font-size:15px; font-weight:700; color:var(--text-b); }
  .brand-badge { font-size:10px; font-weight:700; padding:2px 6px; border-radius:4px; background:var(--accent-dim); border:1px solid var(--accent-glow); color:var(--accent); letter-spacing:0.08em; }
  .topbar-right { display:flex; align-items:center; gap:10px; }
  .tenant-name { font-size:12px; font-weight:600; color:var(--text-b); background:var(--surface-2); border:1px solid var(--border); padding:5px 12px; border-radius:6px; }
  .step-up-badge { font-size:10px; font-weight:700; padding:4px 10px; border-radius:5px; background:rgba(0,200,150,0.1); color:var(--green); border:1px solid rgba(0,200,150,0.2); }

  /* ── LAYOUT ── */
  .layout { display:grid; grid-template-columns:220px 1fr; min-height:calc(100vh - 52px); }

  /* ── SIDEBAR ── */
  .sidebar { background:var(--surface); border-right:1px solid var(--border); padding:16px 0; position:sticky; top:52px; height:calc(100vh - 52px); overflow-y:auto; }
  .sb-section { margin-bottom:20px; }
  .sb-head { font-size:9px; font-weight:700; letter-spacing:0.12em; text-transform:uppercase; color:var(--muted); padding:0 16px 6px; }
  .sb-item { display:flex; align-items:center; gap:8px; padding:7px 16px; font-size:12px; font-weight:500; color:var(--muted); cursor:pointer; border-left:2px solid transparent; transition:all 0.12s; }
  .sb-item:hover { color:var(--text-b); background:var(--surface-2); }
  .sb-item.active { color:var(--accent); background:var(--accent-dim); border-left-color:var(--accent); }
  .sb-badge { margin-left:auto; font-size:9px; font-weight:700; padding:1px 5px; border-radius:8px; }
  .badge-red   { background:rgba(255,56,88,0.1);  color:var(--red);   border:1px solid rgba(255,56,88,0.2); }
  .badge-amber { background:rgba(245,160,0,0.1);  color:var(--amber); border:1px solid rgba(245,160,0,0.2); }

  /* ── MAIN ── */
  .main { padding:24px; overflow-y:auto; }
  .page-hdr { margin-bottom:20px; }
  .page-tag   { font-size:9px; font-weight:700; letter-spacing:0.12em; text-transform:uppercase; color:var(--accent); margin-bottom:5px; }
  .page-title { font-family:"Syne",sans-serif; font-size:20px; font-weight:700; color:var(--text-b); margin-bottom:3px; }
  .page-sub   { font-size:12px; color:var(--muted); }

  /* ── METRIC STRIP ── */
  .metrics { display:grid; grid-template-columns:repeat(4,1fr); gap:14px; margin-bottom:20px; }
  .metric-card { background:var(--surface); border:1px solid var(--border); border-radius:var(--radius); padding:16px; border-left:2px solid var(--accent); }
  .m-lbl { font-size:9px; font-weight:700; text-transform:uppercase; letter-spacing:0.08em; color:var(--muted); margin-bottom:7px; }
  .m-val { font-family:"JetBrains Mono",monospace; font-size:20px; font-weight:600; color:var(--text-b); margin-bottom:2px; }
  .m-sub { font-size:10px; color:var(--muted); }

  /* ── CARD ── */
  .card { background:var(--surface); border:1px solid var(--border); border-radius:var(--radius); overflow:hidden; margin-bottom:16px; }
  .card-hdr { display:flex; align-items:center; justify-content:space-between; padding:14px 18px; border-bottom:1px solid var(--border); }
  .card-title { font-size:13px; font-weight:700; color:var(--text-b); }
  .card-body  { padding:18px; }
  .card-actions { display:flex; gap:6px; }

  /* ── BUTTONS ── */
  .btn { display:inline-flex; align-items:center; gap:5px; padding:6px 14px; border-radius:6px; font-size:12px; font-weight:700; cursor:pointer; transition:all 0.12s; border:none; font-family:inherit; }
  .btn-accent { background:var(--accent); color:white; }
  .btn-accent:hover { opacity:0.9; }
  .btn-ghost  { background:transparent; color:var(--muted); border:1px solid var(--border); }
  .btn-ghost:hover { color:var(--text-b); border-color:var(--border-2); }
  .btn-danger { background:transparent; color:var(--red); border:1px solid rgba(255,56,88,0.3); }
  .btn-sm { padding:4px 10px; font-size:11px; }
  .btn-success { background:transparent; color:var(--green); border:1px solid rgba(0,200,150,0.3); }

  /* ── TABLE ── */
  .tbl { width:100%; border-collapse:collapse; }
  .tbl th { padding:9px 14px; text-align:left; font-size:9px; font-weight:700; letter-spacing:0.08em; text-transform:uppercase; color:var(--muted); border-bottom:1px solid var(--border); background:var(--surface-2); }
  .tbl td { padding:12px 14px; font-size:12px; border-bottom:1px solid rgba(22,34,56,0.6); vertical-align:middle; }
  .tbl tr:last-child td { border-bottom:none; }
  .tbl tr:hover td { background:var(--surface-2); }

  /* ── CHIP ── */
  .chip { font-size:9px; font-weight:700; padding:2px 7px; border-radius:8px; text-transform:uppercase; letter-spacing:0.04em; }
  .chip-green { background:rgba(0,200,150,0.1); color:var(--green); border:1px solid rgba(0,200,150,0.2); }
  .chip-amber { background:rgba(245,160,0,0.1); color:var(--amber); border:1px solid rgba(245,160,0,0.2); }
  .chip-red   { background:rgba(255,56,88,0.1); color:var(--red);   border:1px solid rgba(255,56,88,0.2); }
  .chip-blue  { background:var(--accent-dim);   color:var(--accent); border:1px solid var(--accent-glow); }

  /* ── PORTAL BUILDER ── */
  .builder-layout { display:grid; grid-template-columns:1fr 340px; gap:16px; }
  .builder-form { display:flex; flex-direction:column; gap:14px; }
  .form-section { background:var(--surface); border:1px solid var(--border); border-radius:var(--radius); padding:16px; }
  .form-section-title { font-size:11px; font-weight:700; color:var(--text-b); margin-bottom:12px; text-transform:uppercase; letter-spacing:0.06em; }
  .form-row { display:grid; grid-template-columns:1fr 1fr; gap:10px; margin-bottom:10px; }
  .form-field { display:flex; flex-direction:column; gap:4px; }
  .form-label { font-size:10px; font-weight:600; color:var(--muted); text-transform:uppercase; letter-spacing:0.08em; }
  .form-input, .form-select { background:var(--surface-2); border:1px solid var(--border); border-radius:6px; color:var(--text-b); font-family:"Inter",sans-serif; font-size:12px; padding:8px 10px; outline:none; transition:border-color 0.15s; }
  .form-input:focus, .form-select:focus { border-color:var(--accent); }
  .full-width { grid-column:1/-1; }

  /* Portal preview (signature element) */
  .portal-preview { background:var(--surface); border:1px solid var(--border); border-radius:var(--radius); overflow:hidden; position:sticky; top:76px; }
  .preview-head { padding:10px 14px; border-bottom:1px solid var(--border); display:flex; align-items:center; justify-content:space-between; }
  .preview-label { font-size:9px; font-weight:700; letter-spacing:0.1em; text-transform:uppercase; color:var(--accent); }
  .preview-note  { font-size:9px; color:var(--muted); }
  .preview-frame { padding:0; }
  .pv-topbar { height:36px; background:rgba(2,4,10,0.9); border-bottom:1px solid rgba(22,34,56,0.8); display:flex; align-items:center; padding:0 10px; gap:8px; }
  .pv-brand-dot { width:18px; height:18px; border-radius:4px; display:flex; align-items:center; justify-content:center; font-size:8px; font-weight:800; color:white; }
  .pv-brand-text { font-family:"Syne",sans-serif; font-size:10px; font-weight:700; color:rgba(220,240,255,0.9); }
  .pv-body { display:grid; grid-template-columns:28px 100px 1fr 160px; height:220px; }
  .pv-rail { background:rgba(6,12,24,0.9); border-right:1px solid rgba(22,34,56,0.6); padding:6px 4px; display:flex; flex-direction:column; gap:4px; align-items:center; }
  .pv-rail-dot { width:18px; height:18px; border-radius:4px; background:rgba(22,34,56,0.8); }
  .pv-nav  { background:rgba(9,16,30,0.9); border-right:1px solid rgba(22,34,56,0.6); padding:6px; }
  .pv-nav-item { height:14px; background:rgba(22,34,56,0.6); border-radius:2px; margin-bottom:4px; }
  .pv-mid  { background:rgba(5,8,16,0.9); padding:8px; }
  .pv-mid-line { height:8px; background:rgba(22,34,56,0.5); border-radius:2px; margin-bottom:5px; }
  .pv-mid-line.accent-line { width:40%; }
  .pv-right { background:rgba(9,16,30,0.9); border-left:1px solid rgba(22,34,56,0.6); padding:6px; }
  .pv-right-tab { display:flex; gap:2px; margin-bottom:6px; }
  .pv-right-tab-item { flex:1; height:10px; background:rgba(22,34,56,0.6); border-radius:1px; }
  .pv-right-card { height:22px; background:rgba(22,34,56,0.4); border-radius:3px; margin-bottom:4px; }

  /* Tool assignment checklist */
  .tool-check-row { display:flex; align-items:center; gap:10px; padding:8px 0; border-bottom:1px solid rgba(22,34,56,0.6); }
  .tool-check-row:last-child { border-bottom:none; }
  .tool-check-name { font-size:12px; color:var(--text); flex:1; }
  .tool-check-type { font-size:9px; color:var(--muted); }
  .checkbox { width:16px; height:16px; border-radius:4px; border:1px solid var(--border-2); background:var(--surface-2); cursor:pointer; display:flex; align-items:center; justify-content:center; transition:all 0.12s; flex-shrink:0; }
  .checkbox.checked { background:var(--accent); border-color:var(--accent); }
  .checkbox.checked::after { content:""; width:4px; height:7px; border:1.5px solid white; border-top:none; border-left:none; transform:rotate(45deg) translateY(-1px); }

  /* Branding editor */
  .color-row { display:flex; align-items:center; gap:10px; padding:8px 0; border-bottom:1px solid rgba(22,34,56,0.6); }
  .color-swatch { width:28px; height:28px; border-radius:6px; border:1px solid var(--border-2); cursor:pointer; flex-shrink:0; }
  .color-label { font-size:12px; color:var(--text); flex:1; }
  .color-val   { font-family:"JetBrains Mono",monospace; font-size:11px; color:var(--muted); }

  /* Audit log */
  .audit-row { display:flex; align-items:flex-start; gap:12px; padding:10px 0; border-bottom:1px solid rgba(22,34,56,0.5); }
  .audit-row:last-child { border-bottom:none; }
  .audit-time { font-family:"JetBrains Mono",monospace; font-size:10px; color:var(--muted); white-space:nowrap; min-width:60px; padding-top:1px; }
  .audit-actor { font-size:11px; font-weight:600; color:var(--text-b); margin-bottom:2px; }
  .audit-action { font-size:11px; color:var(--muted); }
  .audit-entity { font-size:10px; color:var(--accent); }

  @media (max-width:900px) {
    .layout { grid-template-columns:1fr; }
    .sidebar { display:none; }
    .metrics { grid-template-columns:repeat(2,1fr); }
    .builder-layout { grid-template-columns:1fr; }
  }
`;

const USERS = [
  { name:"James Mwangi",   email:"j.mwangi@equity.co.ke",   portal:"CFO Portal",              status:"active",  last:"2 min ago"  },
  { name:"Grace Achieng",  email:"g.achieng@equity.co.ke",  portal:"Institutional Admin",     status:"active",  last:"Online now" },
  { name:"Peter Kimani",   email:"p.kimani@equity.co.ke",   portal:"Risk and Compliance",     status:"active",  last:"14 min ago" },
  { name:"Amina Hassan",   email:"a.hassan@equity.co.ke",   portal:"Compliance Officer",      status:"active",  last:"1 hr ago"   },
  { name:"David Ochieng",  email:"d.ochieng@equity.co.ke",  portal:"Loan Officer - Branches", status:"active",  last:"3 hr ago"   },
  { name:"Sarah Wanjiru",  email:"s.wanjiru@equity.co.ke",  portal:"(not assigned)",          status:"invited", last:"Never"      },
];

const PORTALS = [
  { name:"CFO Portal",               role:"Chief Financial Officer",    mode:"Dashboard", users:3, tools:6 },
  { name:"Risk and Compliance",      role:"Risk Officer",               mode:"Dashboard", users:4, tools:4 },
  { name:"Loan Officer - Branches",  role:"Credit Analyst",             mode:"Workflow",  users:18,tools:3 },
  { name:"Audit Officer",            role:"Internal Audit",             mode:"Chat",      users:2, tools:5 },
  { name:"Institutional Admin",      role:"System Administrator",       mode:"Chat",      users:1, tools:12},
];

const ALL_TOOLS = [
  { slug:"board-pack",     name:"Board Pack Generator",    type:"tool",      category:"Documents" },
  { slug:"bi-builder",     name:"BI Dashboard Builder",    type:"tool",      category:"Analytics" },
  { slug:"pptx-builder",   name:"Presentation Builder",    type:"tool",      category:"Documents" },
  { slug:"par-monitor",    name:"PAR Monitoring Dashboard",type:"tool",      category:"Credit"    },
  { slug:"sasra-suite",    name:"SASRA Compliance Suite",  type:"tool",      category:"Compliance"},
  { slug:"kra-package",    name:"KRA Filing Package",      type:"tool",      category:"Compliance"},
  { slug:"risk-cockpit",   name:"Risk Cockpit",            type:"tool",      category:"Risk"      },
  { slug:"treasury-suite", name:"Treasury Management Suite",type:"tool",     category:"Finance"   },
  { slug:"mcp-gmail",      name:"Gmail",                   type:"mcp",       category:"MCP"       },
  { slug:"mcp-google-drive",name:"Google Drive",           type:"mcp",       category:"MCP"       },
  { slug:"mcp-slack",      name:"Slack",                   type:"mcp",       category:"MCP"       },
];

const WATCHLIST = [
  { user:"a8f2c1d4...", list:"adverse_media", score:0.87, status:"pending_review" },
  { user:"b3e7f9a2...", list:"pep",           score:0.72, status:"pending_review" },
];

const AUDIT_LOG = [
  { time:"09:42", actor:"Grace Achieng (Inst Admin)", action:"Updated portal config", entity:"CFO Portal" },
  { time:"09:38", actor:"Grace Achieng (Inst Admin)", action:"Activated tool",        entity:"Board Pack Generator" },
  { time:"09:31", actor:"Grace Achieng (Inst Admin)", action:"Assigned user to portal",entity:"James Mwangi → CFO Portal" },
  { time:"08:55", actor:"System (scheduled)",        action:"ClickHouse audit sink",  entity:"842 events flushed" },
  { time:"08:30", actor:"Amina Hassan (Compliance)", action:"Resolved watchlist hit", entity:"Case #WL-2025-044" },
];

export default function InstitutionalAdminPortal() {
  const [page, setPage] = useState("overview");
  const [builderPortal, setBuilderPortal] = useState(PORTALS[0].name);
  const [assignedTools, setAssignedTools] = useState(new Set(["board-pack","bi-builder","pptx-builder","par-monitor","kra-package","mcp-gmail","mcp-google-drive"]));
  const [previewColor, setPreviewColor] = useState("#4F6FFF");
  const [previewName, setPreviewName]   = useState("Equity Bank Kenya");
  const [watchlist, setWatchlist]       = useState(WATCHLIST);

  const toggleTool = (slug) => {
    setAssignedTools(prev => {
      const next = new Set(prev);
      if (next.has(slug)) next.delete(slug); else next.add(slug);
      return next;
    });
  };

  const navSections = [
    { title:"Platform", items:[
      { key:"overview",     label:"Overview",        badge:null },
      { key:"users",        label:"User Management", badge:null },
      { key:"portal-builder",label:"Portal Builder", badge:null },
      { key:"branding",     label:"Branding",        badge:null },
      { key:"marketplace",  label:"Marketplace",     badge:null },
      { key:"mcp",          label:"MCP Connections", badge:null },
    ]},
    { title:"Compliance (existing)", items:[
      { key:"watchlist",    label:"Watchlist",       badge:{val:watchlist.filter(w=>w.status==="pending_review").length, type:"badge-amber"} },
      { key:"evidence",     label:"Evidence Vault",  badge:null },
      { key:"regulator",    label:"Regulator Exports",badge:null },
    ]},
    { title:"Governance", items:[
      { key:"workflows",    label:"Policy Packs",    badge:null },
      { key:"security",     label:"Security Config", badge:null },
      { key:"audit",        label:"Audit Log",       badge:null },
    ]},
  ];

  const renderOverview = () => (
    <>
      <div className="metrics">
        {[
          {lbl:"Total users",   val:"28",      sub:"3 pending invites"     },
          {lbl:"Portal configs",val:"5",       sub:"All active"             },
          {lbl:"Active tools",  val:"11",      sub:"4 MCP connections"      },
          {lbl:"Watchlist hits",val:watchlist.filter(w=>w.status==="pending_review").length.toString(), sub:"Require review" },
        ].map(m => (
          <div key={m.lbl} className="metric-card">
            <div className="m-lbl">{m.lbl}</div>
            <div className="m-val">{m.val}</div>
            <div className="m-sub">{m.sub}</div>
          </div>
        ))}
      </div>
      <div style={{display:"grid",gridTemplateColumns:"1fr 1fr",gap:"16px"}}>
        <div className="card">
          <div className="card-hdr"><span className="card-title">Recent admin actions</span></div>
          <div className="card-body" style={{padding:"0 18px"}}>
            {AUDIT_LOG.slice(0,4).map((a,i)=>(
              <div key={i} className="audit-row">
                <span className="audit-time">{a.time}</span>
                <div>
                  <div className="audit-actor">{a.actor}</div>
                  <div className="audit-action">{a.action} — <span className="audit-entity">{a.entity}</span></div>
                </div>
              </div>
            ))}
          </div>
        </div>
        <div className="card">
          <div className="card-hdr"><span className="card-title">Portal summary</span></div>
          <table className="tbl">
            <thead><tr><th>Portal name</th><th>Users</th><th>Default mode</th></tr></thead>
            <tbody>
              {PORTALS.map((p,i) => (
                <tr key={i} style={{cursor:"pointer"}} onClick={()=>{setBuilderPortal(p.name);setPage("portal-builder");}}>
                  <td style={{fontWeight:600,color:"var(--text-b)"}}>{p.name}</td>
                  <td style={{fontFamily:"JetBrains Mono,monospace",fontSize:"11px"}}>{p.users}</td>
                  <td><span className="chip chip-blue">{p.mode}</span></td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </div>
    </>
  );

  const renderUsers = () => (
    <div className="card">
      <div className="card-hdr">
        <span className="card-title">All users — Equity Bank Kenya</span>
        <div className="card-actions">
          <button className="btn btn-ghost btn-sm">Import CSV</button>
          <button className="btn btn-accent btn-sm">Invite user</button>
        </div>
      </div>
      <table className="tbl">
        <thead><tr><th>Name</th><th>Email</th><th>Portal assigned</th><th>Status</th><th>Last active</th><th>Actions</th></tr></thead>
        <tbody>
          {USERS.map((u,i) => (
            <tr key={i}>
              <td style={{fontWeight:600,color:"var(--text-b)"}}>{u.name}</td>
              <td style={{fontFamily:"JetBrains Mono,monospace",fontSize:"11px",color:"var(--muted)"}}>{u.email}</td>
              <td>
                {u.portal === "(not assigned)"
                  ? <span style={{color:"var(--muted)",fontSize:"11px"}}>Not assigned</span>
                  : <span className="chip chip-blue">{u.portal}</span>
                }
              </td>
              <td><span className={`chip ${u.status==="active"?"chip-green":"chip-amber"}`}>{u.status}</span></td>
              <td style={{fontSize:"11px",color:"var(--muted)"}}>{u.last}</td>
              <td>
                <div style={{display:"flex",gap:"5px"}}>
                  <button className="btn btn-ghost btn-sm">Edit portal</button>
                  <button className="btn btn-danger btn-sm">Suspend</button>
                </div>
              </td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );

  const renderPortalBuilder = () => (
    <div className="builder-layout">
      <div className="builder-form">
        <div className="card-hdr" style={{background:"var(--surface)",border:"1px solid var(--border)",borderRadius:"var(--radius)",marginBottom:0}}>
          <span className="card-title">Editing: {builderPortal}</span>
          <div className="card-actions">
            <select className="form-select" style={{fontSize:"11px",padding:"4px 8px"}} value={builderPortal} onChange={e=>setBuilderPortal(e.target.value)}>
              {PORTALS.map(p=><option key={p.name}>{p.name}</option>)}
            </select>
            <button className="btn btn-accent btn-sm">Save changes</button>
            <button className="btn btn-ghost btn-sm">New portal</button>
          </div>
        </div>

        <div className="form-section">
          <div className="form-section-title">Identity</div>
          <div className="form-row">
            <div className="form-field">
              <label className="form-label">Portal name</label>
              <input className="form-input" defaultValue={builderPortal} />
            </div>
            <div className="form-field">
              <label className="form-label">Role label (shown to user)</label>
              <input className="form-input" defaultValue={PORTALS.find(p=>p.name===builderPortal)?.role || ""} />
            </div>
          </div>
          <div className="form-row">
            <div className="form-field">
              <label className="form-label">Default workspace mode</label>
              <select className="form-select">
                {["Chat","Dashboard","Document","Presentation","Workflow"].map(m=><option key={m}>{m}</option>)}
              </select>
            </div>
            <div className="form-field">
              <label className="form-label">Session type</label>
              <select className="form-select"><option>Standard (8hr)</option><option>Secure (4hr, step-up required)</option></select>
            </div>
          </div>
        </div>

        <div className="form-section">
          <div className="form-section-title">Assigned tools and MCP connectors</div>
          <div style={{marginBottom:"8px",fontSize:"11px",color:"var(--muted)"}}>Only tools activated for your tenant appear here. Users on this portal see exactly these tools in their right panel.</div>
          {ALL_TOOLS.map(t => (
            <div key={t.slug} className="tool-check-row">
              <div className={`checkbox ${assignedTools.has(t.slug)?"checked":""}`} onClick={()=>toggleTool(t.slug)} />
              <div style={{flex:1}}>
                <span className="tool-check-name">{t.name}</span>
                <span className="tool-check-type" style={{marginLeft:"8px"}}>{t.category}</span>
              </div>
              <span className={`chip ${t.type==="mcp"?"chip-amber":"chip-blue"}`}>{t.type}</span>
            </div>
          ))}
        </div>

        <div className="form-section">
          <div className="form-section-title">Data source permissions</div>
          {["Internal financials","Loan book","Market data","Web search (DuckDuckGo)","External MCP sources"].map((s,i) => (
            <div key={i} className="tool-check-row">
              <div className={`checkbox ${i<3?"checked":""}`} />
              <span className="tool-check-name">{s}</span>
            </div>
          ))}
        </div>

        <div className="form-section">
          <div className="form-section-title">Right panel configuration</div>
          <div className="form-row">
            <div className="form-field">
              <label className="form-label">Visible tabs</label>
              <select className="form-select"><option>All 6 tabs</option><option>Context + Tools only</option><option>Custom</option></select>
            </div>
            <div className="form-field">
              <label className="form-label">Default tab</label>
              <select className="form-select"><option>Context</option><option>Tools</option><option>Team</option></select>
            </div>
          </div>
        </div>

        <div className="form-section">
          <div className="form-section-title">User assignment</div>
          <div style={{display:"flex",gap:"8px",flexWrap:"wrap"}}>
            {USERS.filter(u=>u.portal===builderPortal).map((u,i)=>(
              <div key={i} style={{background:"var(--surface-2)",border:"1px solid var(--border)",borderRadius:"6px",padding:"5px 10px",fontSize:"11px",color:"var(--text-b)"}}>{u.name}</div>
            ))}
            <button className="btn btn-ghost btn-sm">Assign more users</button>
          </div>
        </div>
      </div>

      {/* LIVE PREVIEW */}
      <div className="portal-preview">
        <div className="preview-head">
          <span className="preview-label">Live preview</span>
          <span className="preview-note">Updates as you configure</span>
        </div>
        <div className="preview-frame">
          <div className="pv-topbar">
            <div className="pv-brand-dot" style={{background:previewColor}}>{previewName.charAt(0)}</div>
            <span className="pv-brand-text">{previewName}</span>
            <span style={{marginLeft:"auto",fontSize:"8px",color:"rgba(160,200,240,0.5)"}}>{builderPortal}</span>
          </div>
          <div className="pv-body">
            <div className="pv-rail">
              {[0,1,2,3].map(i=><div key={i} className="pv-rail-dot" />)}
            </div>
            <div className="pv-nav">
              {[80,60,90,70,55].map((w,i)=>(
                <div key={i} className="pv-nav-item" style={{width:`${w}%`,marginBottom:"5px",background:i===0?`${previewColor}30`:"rgba(22,34,56,0.6)"}} />
              ))}
            </div>
            <div className="pv-mid">
              <div className="pv-mid-line accent-line" style={{background:`${previewColor}40`,width:"45%"}} />
              {[100,85,70,90,60,75,80].map((w,i)=>(
                <div key={i} className="pv-mid-line" style={{width:`${w}%`,opacity:0.4+i*0.05}} />
              ))}
            </div>
            <div className="pv-right">
              <div className="pv-right-tab">
                {["C","T","S","O","T","M"].slice(0,6).map((t,i)=>(
                  <div key={i} className="pv-right-tab-item" style={{background:i===0?`${previewColor}40`:"rgba(22,34,56,0.6)"}} />
                ))}
              </div>
              {[1,2,3,4].map(i=><div key={i} className="pv-right-card" />)}
            </div>
          </div>
        </div>
        <div style={{padding:"12px 14px",borderTop:"1px solid var(--border)"}}>
          <div style={{fontSize:"9px",color:"var(--muted)",textTransform:"uppercase",letterSpacing:"0.1em",marginBottom:"6px"}}>Applied accent color</div>
          <div style={{display:"flex",gap:"6px"}}>
            {["#C8A000","#00C896","#4F6FFF","#FF6B35","#7C5FFF"].map(c=>(
              <div key={c} style={{width:"20px",height:"20px",borderRadius:"4px",background:c,cursor:"pointer",border:previewColor===c?"2px solid white":"2px solid transparent",transition:"all 0.12s"}}
                onClick={()=>setPreviewColor(c)} />
            ))}
          </div>
        </div>
      </div>
    </div>
  );

  const renderBranding = () => (
    <div style={{display:"grid",gridTemplateColumns:"1fr 1fr",gap:"16px"}}>
      <div>
        <div className="form-section">
          <div className="form-section-title">Institution identity</div>
          <div className="form-field" style={{marginBottom:"10px"}}>
            <label className="form-label">Institution name (appears everywhere)</label>
            <input className="form-input" value={previewName} onChange={e=>setPreviewName(e.target.value)} />
          </div>
          <div className="form-row">
            <div className="form-field">
              <label className="form-label">Short name</label>
              <input className="form-input" defaultValue="Equity AI" />
            </div>
            <div className="form-field">
              <label className="form-label">Subdomain</label>
              <input className="form-input" defaultValue="equity" placeholder="equity.senti.ai" />
            </div>
          </div>
          <div className="form-field">
            <label className="form-label">Custom domain (optional)</label>
            <input className="form-input" placeholder="ai.equitybank.co.ke" />
          </div>
        </div>
        <div className="form-section">
          <div className="form-section-title">Brand colors</div>
          {[
            {label:"Primary accent",     val:previewColor},
            {label:"Secondary",          val:"#1A3050"},
            {label:"Background",         val:"#02040A"},
          ].map((c,i)=>(
            <div key={i} className="color-row">
              <div className="color-swatch" style={{background:c.val}} onClick={()=>setPreviewColor(c.val)} />
              <span className="color-label">{c.label}</span>
              <span className="color-val">{c.val}</span>
            </div>
          ))}
        </div>
        <div className="form-section">
          <div className="form-section-title">Logo</div>
          <div style={{border:"1px dashed var(--border-2)",borderRadius:"6px",padding:"24px",textAlign:"center",cursor:"pointer"}}>
            <div style={{fontSize:"11px",color:"var(--muted)"}}>Upload logo (SVG or PNG, max 200px height)</div>
          </div>
        </div>
      </div>
      <div className="portal-preview">
        <div className="preview-head">
          <span className="preview-label">Branding preview</span>
        </div>
        <div className="preview-frame">
          <div className="pv-topbar">
            <div className="pv-brand-dot" style={{background:previewColor}}>{previewName.charAt(0)}</div>
            <span className="pv-brand-text">{previewName}</span>
          </div>
          <div className="pv-body">
            <div className="pv-rail"><div className="pv-rail-dot" style={{background:previewColor}} /></div>
            <div className="pv-nav">
              {[100,80,60].map((w,i)=><div key={i} className="pv-nav-item" style={{width:`${w}%`,marginBottom:"5px",background:i===0?`${previewColor}30`:"rgba(22,34,56,0.6)"}} />)}
            </div>
            <div className="pv-mid" style={{gridColumn:"2/-1"}}>
              <div style={{height:"6px",width:"50%",borderRadius:"2px",background:previewColor,opacity:0.5,marginBottom:"6px"}} />
              <div className="pv-mid-line" /><div className="pv-mid-line short" />
            </div>
          </div>
        </div>
        <div style={{padding:"14px",borderTop:"1px solid var(--border)"}}>
          <div style={{fontSize:"11px",color:"var(--muted)",textAlign:"center"}}>Your users will see {previewName} — not "Senti AI" — in their portal.</div>
        </div>
      </div>
    </div>
  );

  const renderWatchlist = () => (
    <div className="card">
      <div className="card-hdr">
        <span className="card-title">AML/KYC watchlist hits</span>
        <div className="card-actions">
          <button className="btn btn-ghost btn-sm">Export for CBK</button>
          <button className="btn btn-accent btn-sm">Run full screen</button>
        </div>
      </div>
      <table className="tbl">
        <thead><tr><th>User hash</th><th>List type</th><th>Score</th><th>Status</th><th>Actions</th></tr></thead>
        <tbody>
          {watchlist.map((w,i)=>(
            <tr key={i}>
              <td style={{fontFamily:"JetBrains Mono,monospace",fontSize:"11px",color:"var(--muted)"}}>{w.user}</td>
              <td><span className={`chip ${w.list==="sanctions"?"chip-red":"chip-amber"}`}>{w.list.replace("_"," ")}</span></td>
              <td style={{fontFamily:"JetBrains Mono,monospace",fontSize:"11px",fontWeight:600,color:w.score>0.85?"var(--red)":"var(--amber)"}}>{(w.score*100).toFixed(0)}%</td>
              <td><span className="chip chip-amber">{w.status.replace("_"," ")}</span></td>
              <td>
                <div style={{display:"flex",gap:"5px"}}>
                  <button className="btn btn-success btn-sm" onClick={()=>setWatchlist(prev=>prev.filter((_,j)=>j!==i))}>Clear</button>
                  <button className="btn btn-danger btn-sm">Block</button>
                </div>
              </td>
            </tr>
          ))}
          {watchlist.length===0&&<tr><td colSpan={5} style={{textAlign:"center",color:"var(--muted)",padding:"24px"}}>No pending watchlist hits</td></tr>}
        </tbody>
      </table>
    </div>
  );

  const renderSecurity = () => (
    <div className="card">
      <div className="card-hdr"><span className="card-title">Security configuration — Equity Bank Kenya</span></div>
      <div className="card-body">
        {[
          {label:"Step-up authentication",  val:"Enabled — biometric passkey required for monetary actions"},
          {label:"Session token expiry",     val:"4 hours (institutional maximum)"},
          {label:"Rate limit",               val:"200 requests per minute"},
          {label:"Policy pack",              val:"Commercial Bank Kenya — CBK/Basel II"},
          {label:"Audit sink",               val:"ClickHouse OLAP — all queries logged"},
          {label:"Cross-tenant isolation",   val:"Enforced — tenant_id on all queries"},
          {label:"Watchlist screening",      val:"Active — auto-screens on user registration"},
        ].map((s,i)=>(
          <div key={i} style={{display:"flex",gap:"16px",padding:"10px 0",borderBottom:"1px solid rgba(22,34,56,0.6)"}}>
            <span style={{fontSize:"11px",fontWeight:600,color:"var(--text-b)",minWidth:"220px"}}>{s.label}</span>
            <span style={{fontSize:"11px",color:"var(--muted)"}}>{s.val}</span>
          </div>
        ))}
      </div>
    </div>
  );

  const renderAudit = () => (
    <div className="card">
      <div className="card-hdr">
        <span className="card-title">Audit log</span>
        <div className="card-actions">
          <button className="btn btn-ghost btn-sm">Export for regulator</button>
        </div>
      </div>
      <div className="card-body" style={{padding:"0 18px"}}>
        {AUDIT_LOG.map((a,i)=>(
          <div key={i} className="audit-row">
            <span className="audit-time">{a.time}</span>
            <div>
              <div className="audit-actor">{a.actor}</div>
              <div className="audit-action">{a.action} — <span className="audit-entity">{a.entity}</span></div>
            </div>
          </div>
        ))}
      </div>
    </div>
  );

  const pages = {
    overview: renderOverview,
    users: renderUsers,
    "portal-builder": renderPortalBuilder,
    branding: renderBranding,
    watchlist: renderWatchlist,
    security: renderSecurity,
    audit: renderAudit,
  };

  const pageMeta = {
    overview:"Platform overview", users:"User management", "portal-builder":"Portal builder",
    branding:"Branding and white-label", marketplace:"Marketplace activation",
    mcp:"MCP connections", watchlist:"Watchlist and AML/KYC", evidence:"Evidence vault",
    regulator:"Regulator exports", workflows:"Policy packs and workflows",
    security:"Security configuration", audit:"Audit log",
  };

  return (
    <>
      <style>{STYLE}</style>
      <div className="topbar">
        <div className="topbar-brand">
          <div className="brand-mark"><span>S</span></div>
          <span className="brand-name">Senti AI</span>
          <span className="brand-badge">INSTITUTIONAL ADMIN</span>
        </div>
        <div className="topbar-right">
          <span className="tenant-name">Equity Bank Kenya</span>
          <span className="step-up-badge">Session verified</span>
        </div>
      </div>
      <div className="layout">
        <div className="sidebar">
          {navSections.map(s => (
            <div key={s.title} className="sb-section">
              <div className="sb-head">{s.title}</div>
              {s.items.map(item => (
                <div key={item.key} className={`sb-item ${page===item.key?"active":""}`} onClick={()=>setPage(item.key)}>
                  {item.label}
                  {item.badge && <span className={`sb-badge ${item.badge.type}`}>{item.badge.val}</span>}
                </div>
              ))}
            </div>
          ))}
        </div>
        <div className="main">
          <div className="page-hdr">
            <div className="page-tag">Institutional Admin Portal</div>
            <div className="page-title">{pageMeta[page] || page}</div>
          </div>
          {pages[page]?.() ?? (
            <div className="card"><div className="card-body" style={{color:"var(--muted)",textAlign:"center",padding:"40px"}}>Coming in next build iteration.</div></div>
          )}
        </div>
      </div>
    </>
  );
}
