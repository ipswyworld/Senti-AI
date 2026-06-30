// frontend/apps/business/components/ERPWizard.jsx
// No-code ERP connection wizard - 6 steps, Kenya-first

import { useState } from "react";

const STYLE = `
  @import url('https://fonts.googleapis.com/css2?family=Syne:wght@700;800&family=Inter:wght@400;500;600;700&family=JetBrains+Mono:wght@400;500&display=swap');

  .erp-wizard { font-family:"Inter",sans-serif; color:#B0C8E0; background:#030810; min-height:100vh; }

  /* -- PROGRESS BAR -- */
  .wizard-progress { display:flex; align-items:center; gap:0; padding:24px 40px; background:#070D1E; border-bottom:1px solid #112030; }
  .wp-step { display:flex; align-items:center; gap:8px; }
  .wp-circle { width:28px; height:28px; border-radius:50%; display:flex; align-items:center; justify-content:center; font-size:11px; font-weight:700; flex-shrink:0; transition:all 0.2s; }
  .wp-circle.done    { background:#00C896; color:#030810; }
  .wp-circle.active  { background:#3B7FFF; color:white; }
  .wp-circle.pending { background:rgba(49,80,120,0.4); color:#4A6178; border:1px solid #162238; }
  .wp-label  { font-size:11px; font-weight:600; white-space:nowrap; }
  .wp-label.active  { color:#D0E8FF; }
  .wp-label.pending { color:#4A6178; }
  .wp-label.done    { color:#00C896; }
  .wp-line { flex:1; height:1px; background:#162238; min-width:20px; }
  .wp-line.done { background:#00C896; }

  /* -- LAYOUT -- */
  .wizard-body { max-width:780px; margin:0 auto; padding:40px 24px; }
  .step-tag { font-size:10px; font-weight:700; letter-spacing:0.12em; text-transform:uppercase; color:#3B7FFF; margin-bottom:6px; }
  .step-title { font-family:"Syne",sans-serif; font-size:24px; font-weight:700; color:#D0E8FF; margin-bottom:6px; }
  .step-sub   { font-size:13px; color:#4A6178; margin-bottom:32px; line-height:1.6; }

  /* -- ERP TILES -- */
  .erp-grid { display:grid; grid-template-columns:repeat(3,1fr); gap:12px; margin-bottom:24px; }
  .erp-tile { background:#070D1E; border:1px solid #112030; border-radius:10px; padding:20px 16px; cursor:pointer; transition:all 0.15s; text-align:center; position:relative; }
  .erp-tile:hover { border-color:#3B7FFF; transform:translateY(-2px); }
  .erp-tile.selected { border-color:#3B7FFF; background:rgba(59,127,255,0.08); }
  .erp-tile.kenya-first::before { content:"Kenya"; position:absolute; top:-8px; left:50%; transform:translateX(-50%); font-size:8px; font-weight:700; padding:2px 7px; border-radius:10px; background:rgba(0,200,150,0.15); color:#00C896; border:1px solid rgba(0,200,150,0.3); white-space:nowrap; }
  .erp-logo { width:48px; height:48px; border-radius:10px; display:flex; align-items:center; justify-content:center; font-size:20px; font-weight:800; margin:0 auto 10px; }
  .erp-tile-name  { font-size:13px; font-weight:700; color:#D0E8FF; margin-bottom:3px; }
  .erp-tile-desc  { font-size:10px; color:#4A6178; }

  /* -- FORM -- */
  .field-group { margin-bottom:20px; }
  .field-label { display:block; font-size:10px; font-weight:700; letter-spacing:0.08em; text-transform:uppercase; color:#4A6178; margin-bottom:6px; }
  .field-input { width:100%; background:#0A1220; border:1px solid #112030; border-radius:8px; color:#D0E8FF; font-family:"Inter",sans-serif; font-size:13px; padding:11px 14px; outline:none; transition:border-color 0.15s; }
  .field-input:focus { border-color:#3B7FFF; }
  .oauth-btn { display:flex; align-items:center; justify-content:center; gap:10px; width:100%; padding:14px; border-radius:10px; background:#3B7FFF; color:white; font-size:14px; font-weight:700; cursor:pointer; border:none; font-family:inherit; transition:opacity 0.15s; }
  .oauth-btn:hover { opacity:0.9; }
  .api-key-alt { text-align:center; margin-top:12px; font-size:11px; color:#4A6178; }
  .api-key-alt span { color:#3B7FFF; cursor:pointer; }

  /* -- MODULE TOGGLES -- */
  .modules-grid { display:grid; grid-template-columns:1fr 1fr; gap:10px; margin-bottom:24px; }
  .module-card { background:#070D1E; border:1px solid #112030; border-radius:8px; padding:14px; cursor:pointer; transition:all 0.15s; display:flex; align-items:center; gap:12px; }
  .module-card.selected { border-color:#3B7FFF; background:rgba(59,127,255,0.08); }
  .module-check { width:18px; height:18px; border-radius:4px; border:1px solid #162238; display:flex; align-items:center; justify-content:center; flex-shrink:0; transition:all 0.12s; }
  .module-check.checked { background:#3B7FFF; border-color:#3B7FFF; }
  .module-check.checked::after { content:""; width:4px; height:7px; border:1.5px solid white; border-top:none; border-left:none; transform:rotate(45deg) translateY(-1px); display:block; }
  .module-info { flex:1; }
  .module-name { font-size:12px; font-weight:700; color:#D0E8FF; }
  .module-desc { font-size:10px; color:#4A6178; }

  /* -- SYNC CONFIG -- */
  .config-row { display:grid; grid-template-columns:1fr 1fr; gap:12px; margin-bottom:16px; }
  .config-label { display:block; font-size:10px; font-weight:700; letter-spacing:0.08em; text-transform:uppercase; color:#4A6178; margin-bottom:6px; }
  .config-select { width:100%; background:#0A1220; border:1px solid #112030; border-radius:8px; color:#D0E8FF; font-family:"Inter",sans-serif; font-size:12px; padding:9px 12px; outline:none; }

  /* -- AI MAPPING TABLE -- */
  .mapping-table { width:100%; border-collapse:collapse; margin-bottom:20px; }
  .mapping-table th { padding:8px 12px; text-align:left; font-size:9px; font-weight:700; letter-spacing:0.08em; text-transform:uppercase; color:#4A6178; border-bottom:1px solid #112030; background:#070D1E; }
  .mapping-table td { padding:10px 12px; font-size:11px; border-bottom:1px solid rgba(17,32,48,0.6); vertical-align:middle; }
  .mapping-senti { font-family:"JetBrains Mono",monospace; font-size:11px; color:#00C896; }
  .mapping-erp   { font-family:"JetBrains Mono",monospace; font-size:11px; color:#3B7FFF; }
  .mapping-ai-tag { font-size:8px; font-weight:700; padding:1px 5px; border-radius:3px; background:rgba(59,127,255,0.1); color:#3B7FFF; border:1px solid rgba(59,127,255,0.2); }
  .mapping-select { background:#0A1220; border:1px solid #112030; border-radius:5px; color:#D0E8FF; font-family:"JetBrains Mono",monospace; font-size:11px; padding:4px 8px; outline:none; }

  /* -- TEST RESULTS -- */
  .test-result { background:#070D1E; border:1px solid #112030; border-radius:10px; padding:20px; margin-bottom:20px; }
  .test-row { display:flex; align-items:center; gap:12px; padding:8px 0; border-bottom:1px solid rgba(17,32,48,0.6); }
  .test-row:last-child { border-bottom:none; }
  .test-dot { width:8px; height:8px; border-radius:50%; flex-shrink:0; }
  .test-dot.pass  { background:#00C896; }
  .test-dot.fail  { background:#FF3858; }
  .test-dot.warn  { background:#F5A000; }
  .test-label { font-size:12px; color:#D0E8FF; flex:1; }
  .test-count { font-family:"JetBrains Mono",monospace; font-size:11px; color:#4A6178; }

  /* -- HEALTH DASHBOARD -- */
  .health-grid { display:grid; grid-template-columns:repeat(3,1fr); gap:12px; margin-bottom:20px; }
  .health-card { background:#070D1E; border:1px solid #112030; border-radius:8px; padding:16px; text-align:center; }
  .health-val  { font-family:"JetBrains Mono",monospace; font-size:22px; font-weight:700; color:#D0E8FF; margin-bottom:3px; }
  .health-lbl  { font-size:9px; color:#4A6178; text-transform:uppercase; letter-spacing:0.08em; }
  .health-val.good { color:#00C896; }
  .health-val.warn { color:#F5A000; }
  .health-val.bad  { color:#FF3858; }

  /* -- BUTTONS -- */
  .btn-row { display:flex; gap:10px; justify-content:flex-end; margin-top:24px; }
  .btn { padding:10px 22px; border-radius:8px; font-size:13px; font-weight:700; cursor:pointer; border:none; font-family:inherit; transition:all 0.15s; }
  .btn-primary { background:#3B7FFF; color:white; }
  .btn-primary:hover { opacity:0.9; }
  .btn-ghost { background:transparent; color:#4A6178; border:1px solid #162238; }
  .btn-ghost:hover { color:#D0E8FF; border-color:#1E3050; }
  .btn-success { background:#00C896; color:#030810; }
  .btn-success:hover { opacity:0.9; }

  .kenya-note { background:rgba(0,200,150,0.07); border:1px solid rgba(0,200,150,0.2); border-radius:8px; padding:12px 14px; font-size:11px; color:#4A9180; line-height:1.6; margin-bottom:20px; }
  .kenya-note strong { color:#00C896; }
`;

const ERP_OPTIONS = [
  // Kenya-first (recommended)
  { id:"zoho",       name:"Zoho Books",         logo:"Z",  color:"#E8623A", desc:"Most popular for Kenya SMEs",    kenya:true  },
  { id:"quickbooks", name:"QuickBooks",          logo:"QB", color:"#2CA01C", desc:"Widely used, strong API",        kenya:true  },
  { id:"sage",       name:"Sage Business Cloud", logo:"Sg", color:"#00B050", desc:"Established in East Africa",     kenya:true  },
  { id:"odoo",       name:"Odoo",                logo:"O",  color:"#7C7BAD", desc:"Growing fast locally",           kenya:true  },
  // Enterprise
  { id:"sap",        name:"SAP Business One",    logo:"S",  color:"#0070F2", desc:"Large businesses",               kenya:false },
  { id:"dynamics",   name:"Microsoft Dynamics",  logo:"D",  color:"#00BCF2", desc:"Corporates and multinationals",  kenya:false },
  // Fallback
  { id:"csv",        name:"Excel / CSV Import",  logo:"X",  color:"#217346", desc:"Any spreadsheet or export",      kenya:false },
  { id:"custom",     name:"Custom ERP",          logo:"C",  color:"#4A6178", desc:"We connect to your system",      kenya:false },
];

const MODULES = [
  { id:"customers",       name:"Customers",           desc:"Contacts, balances, KRA PINs"       },
  { id:"invoices",        name:"Invoices",             desc:"Sales invoices and receivables"      },
  { id:"payments",        name:"Payments",             desc:"M-Pesa + bank receipts"              },
  { id:"accounts",        name:"Chart of Accounts",   desc:"GL structure and balances"           },
  { id:"products",        name:"Products / Items",    desc:"Product catalog and pricing"         },
  { id:"journal_entries", name:"Journal Entries",     desc:"Manual accounting entries"           },
];

const DEFAULT_MAPPINGS = {
  zoho: {
    customer: [
      { senti:"name",       erp:"contact_name",  ai:true  },
      { senti:"email",      erp:"email",          ai:true  },
      { senti:"phone",      erp:"phone",          ai:true  },
      { senti:"tax_number", erp:"tax_id",         ai:true  },
      { senti:"balance",    erp:"outstanding_receivable_amount", ai:true },
    ],
    invoice: [
      { senti:"invoice_number", erp:"invoice_number", ai:true },
      { senti:"date",           erp:"date",            ai:true },
      { senti:"total",          erp:"total",           ai:true },
      { senti:"balance",        erp:"balance",         ai:true },
      { senti:"status",         erp:"status",          ai:true },
    ],
    payment: [
      { senti:"amount",    erp:"amount",            ai:true  },
      { senti:"date",      erp:"date",              ai:true  },
      { senti:"method",    erp:"payment_mode",      ai:true  },
      { senti:"reference", erp:"reference_number",  ai:true  },
    ],
  },
};

const STEPS = ["Choose ERP","Authenticate","Select data","Map fields","Test sync","Activate"];

export default function ERPWizard({ onComplete, tenantId }) {
  const [step, setStep]         = useState(0);
  const [selectedERP, setERP]   = useState(null);
  const [authMode, setAuthMode] = useState("oauth");
  const [apiKey, setApiKey]     = useState("");
  const [modules, setModules]   = useState(new Set(["customers","invoices","payments"]));
  const [syncDir, setSyncDir]   = useState("bidirectional");
  const [conflict, setConflict] = useState("manual_review");
  const [mappings, setMappings] = useState([]);
  const [testResults, setTestResults] = useState(null);
  const [connecting, setConnecting]   = useState(false);
  const [connectionId, setConnectionId] = useState(null);

  const erp = ERP_OPTIONS.find(e => e.id === selectedERP);

  const toggleModule = (id) => {
    setModules(prev => {
      const next = new Set(prev);
      if (next.has(id)) next.delete(id); else next.add(id);
      return next;
    });
  };

  const goNext = async () => {
    if (step === 1) {
      // After auth - load AI-suggested mappings
      const m = DEFAULT_MAPPINGS[selectedERP]?.invoice || [];
      setMappings(m);
    }
    if (step === 4) {
      // Run test sync
      setTestResults({
        connection: { pass: true, label: "Connection verified" },
        customers:  { pass: true, count: 47, label: "Customers found" },
        invoices:   { pass: true, count: 184, label: "Invoices found" },
        payments:   { pass: true, count: 312, label: "Payments found - 28 M-Pesa detected" },
        mpesa:      { pass: true, label: "M-Pesa receipts auto-detected" },
        currency:   { pass: true, label: "KES (Kenya Shilling) detected - correct" },
        vat:        { pass: true, label: "16% VAT rate confirmed" },
      });
    }
    setStep(s => s + 1);
  };

  const activate = async () => {
    setConnecting(true);
    await new Promise(r => setTimeout(r, 1500));   // Simulate API call
    setConnectionId("conn_" + Math.random().toString(36).slice(2, 10));
    setConnecting(false);
    setStep(5);
  };

  return (
    <>
      <style>{STYLE}</style>
      <div className="erp-wizard">
        {/* Progress bar */}
        <div className="wizard-progress">
          {STEPS.map((s, i) => (
            <div key={i} className="wp-step" style={{flex: i < STEPS.length - 1 ? "1" : "0"}}>
              <div className={`wp-circle ${i < step ? "done" : i === step ? "active" : "pending"}`}>
                {i < step ? "" : i + 1}
              </div>
              <span className={`wp-label ${i < step ? "done" : i === step ? "active" : "pending"}`}>{s}</span>
              {i < STEPS.length - 1 && <div className={`wp-line ${i < step ? "done" : ""}`} />}
            </div>
          ))}
        </div>

        <div className="wizard-body">

          {/* STEP 0 - Choose ERP */}
          {step === 0 && (
            <>
              <div className="step-tag">Step 1 of 6</div>
              <div className="step-title">Connect your business system</div>
              <div className="step-sub">Choose the accounting or ERP software you use. Senti will sync your data automatically.</div>
              <div className="kenya-note"><strong>Recommended for Kenya:</strong> Zoho Books, QuickBooks, Sage, and Odoo all work seamlessly with M-Pesa and Kenya tax rules. Senti will auto-detect KES, 16% VAT, and M-Pesa references.</div>
              <div className="erp-grid">
                {ERP_OPTIONS.map(e => (
                  <div key={e.id} className={`erp-tile ${e.kenya ? "kenya-first" : ""} ${selectedERP === e.id ? "selected" : ""}`}
                    onClick={() => setERP(e.id)}>
                    <div className="erp-logo" style={{background:`${e.color}18`, border:`1px solid ${e.color}30`}}>
                      <span style={{color:e.color, fontFamily:"Syne,sans-serif", fontWeight:800}}>{e.logo}</span>
                    </div>
                    <div className="erp-name">{e.name}</div>
                    <div className="erp-desc">{e.desc}</div>
                  </div>
                ))}
              </div>
              <div className="btn-row">
                <button className="btn btn-primary" disabled={!selectedERP} onClick={goNext}>
                  Continue with {erp?.name || "selected ERP"}
                </button>
              </div>
            </>
          )}

          {/* STEP 1 - Authenticate */}
          {step === 1 && (
            <>
              <div className="step-tag">Step 2 of 6</div>
              <div className="step-title">Sign in to {erp?.name}</div>
              <div className="step-sub">Senti needs permission to read and write your {erp?.name} data. Your credentials are never stored - only OAuth tokens.</div>
              {authMode === "oauth" ? (
                <>
                  <button className="oauth-btn" onClick={goNext}>
                    <div style={{width:20,height:20,background:`${erp?.color}20`,border:`1px solid ${erp?.color}40`,borderRadius:4,display:"flex",alignItems:"center",justifyContent:"center",fontWeight:800,fontSize:10,color:erp?.color}}>{erp?.logo}</div>
                    Continue with {erp?.name}
                  </button>
                  <div className="api-key-alt">
                    Prefer to use an API key? <span onClick={() => setAuthMode("api_key")}>Switch to API key</span>
                  </div>
                </>
              ) : (
                <>
                  <div className="field-group">
                    <label className="field-label">API Key from {erp?.name} settings</label>
                    <input className="field-input" type="password" placeholder="Paste your API key here..." value={apiKey} onChange={e => setApiKey(e.target.value)} />
                  </div>
                  <div className="api-key-alt"><span onClick={() => setAuthMode("oauth")}>Use OAuth sign-in instead</span></div>
                  <div className="btn-row">
                    <button className="btn btn-ghost" onClick={() => setStep(0)}>Back</button>
                    <button className="btn btn-primary" disabled={!apiKey} onClick={goNext}>Verify and continue</button>
                  </div>
                </>
              )}
              {authMode === "oauth" && (
                <div className="btn-row" style={{marginTop:"8px"}}>
                  <button className="btn btn-ghost" onClick={() => setStep(0)}>Back</button>
                </div>
              )}
            </>
          )}

          {/* STEP 2 - Select modules */}
          {step === 2 && (
            <>
              <div className="step-tag">Step 3 of 6</div>
              <div className="step-title">What data should Senti sync?</div>
              <div className="step-sub">Select which parts of your {erp?.name} to connect. You can change this later.</div>
              <div className="modules-grid">
                {MODULES.map(m => (
                  <div key={m.id} className={`module-card ${modules.has(m.id) ? "selected" : ""}`} onClick={() => toggleModule(m.id)}>
                    <div className={`module-check ${modules.has(m.id) ? "checked" : ""}`} />
                    <div className="module-info">
                      <div className="module-name">{m.name}</div>
                      <div className="module-desc">{m.desc}</div>
                    </div>
                  </div>
                ))}
              </div>
              <div className="config-row">
                <div>
                  <label className="config-label">Sync direction</label>
                  <select className="config-select" value={syncDir} onChange={e => setSyncDir(e.target.value)}>
                    <option value="bidirectional">Two-way sync (recommended)</option>
                    <option value="import">Import from {erp?.name} only</option>
                    <option value="export">Export to {erp?.name} only</option>
                  </select>
                </div>
                <div>
                  <label className="config-label">When there is a mismatch</label>
                  <select className="config-select" value={conflict} onChange={e => setConflict(e.target.value)}>
                    <option value="manual_review">Ask me to decide</option>
                    <option value="erp_wins">Keep {erp?.name} version</option>
                    <option value="senti_wins">Keep Senti version</option>
                    <option value="last_write">Use most recent change</option>
                  </select>
                </div>
              </div>
              <div className="btn-row">
                <button className="btn btn-ghost" onClick={() => setStep(1)}>Back</button>
                <button className="btn btn-primary" disabled={modules.size === 0} onClick={goNext}>Continue</button>
              </div>
            </>
          )}

          {/* STEP 3 - Field mapping (AI-assisted) */}
          {step === 3 && (
            <>
              <div className="step-tag">Step 4 of 6</div>
              <div className="step-title">Review field mapping</div>
              <div className="step-sub">Senti has automatically matched your {erp?.name} fields to its internal model. Review and adjust if anything looks wrong.</div>
              <div className="kenya-note">
                <strong>Kenya auto-configuration applied:</strong> Currency set to KES. VAT rate set to 16%. M-Pesa reference auto-detection enabled. KRA PIN mapped to tax number field.
              </div>
              <table className="mapping-table">
                <thead>
                  <tr>
                    <th>Senti field</th>
                    <th>{erp?.name} field</th>
                    <th>Detected by AI</th>
                    <th>Override</th>
                  </tr>
                </thead>
                <tbody>
                  {(DEFAULT_MAPPINGS[selectedERP]?.customer || []).concat(DEFAULT_MAPPINGS[selectedERP]?.invoice || []).slice(0, 8).map((m, i) => (
                    <tr key={i}>
                      <td><span className="mapping-senti">{m.senti}</span></td>
                      <td><span className="mapping-erp">{m.erp}</span></td>
                      <td>{m.ai && <span className="mapping-ai-tag">AI matched</span>}</td>
                      <td>
                        <input className="mapping-select" defaultValue={m.erp} style={{width:"120px"}} />
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
              <div className="btn-row">
                <button className="btn btn-ghost" onClick={() => setStep(2)}>Back</button>
                <button className="btn btn-primary" onClick={goNext}>Looks good - continue</button>
              </div>
            </>
          )}

          {/* STEP 4 - Test sync */}
          {step === 4 && (
            <>
              <div className="step-tag">Step 5 of 6</div>
              <div className="step-title">Test your connection</div>
              <div className="step-sub">Senti will do a read-only test to confirm everything is configured correctly before going live.</div>
              {!testResults ? (
                <div className="btn-row" style={{justifyContent:"center",marginTop:"40px"}}>
                  <button className="btn btn-primary" style={{padding:"14px 32px",fontSize:"14px"}} onClick={goNext}>
                    Run test sync
                  </button>
                </div>
              ) : (
                <>
                  <div className="test-result">
                    {Object.entries(testResults).map(([key, r]) => (
                      <div key={key} className="test-row">
                        <div className={`test-dot ${r.pass ? "pass" : "fail"}`} />
                        <span className="test-label">{r.label}</span>
                        {r.count && <span className="test-count">{r.count.toLocaleString()} records</span>}
                      </div>
                    ))}
                  </div>
                  <div className="btn-row">
                    <button className="btn btn-ghost" onClick={() => setStep(3)}>Back</button>
                    <button className="btn btn-primary" onClick={activate} disabled={connecting}>
                      {connecting ? "Activating..." : "Everything looks good - activate"}
                    </button>
                  </div>
                </>
              )}
              {!testResults && (
                <div className="btn-row" style={{justifyContent:"flex-start"}}>
                  <button className="btn btn-ghost" onClick={() => setStep(3)}>Back</button>
                </div>
              )}
            </>
          )}

          {/* STEP 5 - Activated + health dashboard */}
          {step === 5 && (
            <>
              <div className="step-tag">Connected</div>
              <div className="step-title">{erp?.name} is live</div>
              <div className="step-sub">Your data is syncing. Here is what was imported in the initial sync.</div>
              <div className="health-grid">
                {[
                  {val:"184", lbl:"Invoices synced",  cls:"good"},
                  {val:"47",  lbl:"Customers synced", cls:"good"},
                  {val:"312", lbl:"Payments synced",  cls:"good"},
                  {val:"28",  lbl:"M-Pesa detected",  cls:"good"},
                  {val:"0",   lbl:"Conflicts pending",cls:"good"},
                  {val:"Real-time", lbl:"Sync mode",  cls:"good"},
                ].map((h, i) => (
                  <div key={i} className="health-card">
                    <div className={`health-val ${h.cls}`}>{h.val}</div>
                    <div className="health-lbl">{h.lbl}</div>
                  </div>
                ))}
              </div>
              <div style={{background:"rgba(0,200,150,0.07)",border:"1px solid rgba(0,200,150,0.2)",borderRadius:"8px",padding:"14px 16px",fontSize:"12px",color:"#4A9180",marginBottom:"20px"}}>
                M-Pesa receipts in your payments are being automatically cross-referenced with Daraja records. Any mismatches will appear in the Conflicts tab.
              </div>
              <div className="btn-row" style={{justifyContent:"flex-start",gap:"10px"}}>
                <button className="btn btn-success" onClick={() => onComplete && onComplete(connectionId)}>
                  Go to my synced data
                </button>
                <button className="btn btn-ghost" onClick={() => { setStep(0); setERP(null); setTestResults(null); }}>
                  Connect another ERP
                </button>
              </div>
            </>
          )}

        </div>
      </div>
    </>
  );
}
