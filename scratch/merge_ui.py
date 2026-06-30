# c:\Users\LENOVO\Desktop\senti_v2\scratch\merge_ui.py

import os

prompt_path = r"C:\Users\LENOVO\.gemini\antigravity\brain\7b756bce-9bf7-4cdf-9325-c7a55747c121\scratch\extracted_prompt.txt"
dest_path = r"c:\Users\LENOVO\Desktop\senti_v2\frontend\apps\superadmin\src\UnifiedControlPanel.tsx"

with open(prompt_path, 'r', encoding='utf-8') as f:
    content = f.read()

# Remove <USER_REQUEST> if present at start
if content.startswith("<USER_REQUEST>\n"):
    content = content[len("<USER_REQUEST>\n"):]
elif content.startswith("<USER_REQUEST>"):
    content = content[len("<USER_REQUEST>"):]

# Find where the truncation starts or where we want to splice.
# We will splice at `{view === "ab_testing" && (`
splice_key = 'view === "ab_testing" && ('
idx = content.find(splice_key)
if idx == -1:
    print("Error: Could not find splice key in extracted prompt!")
    exit(1)

# Keep everything up to the line before {view === "ab_testing" && (
# Let's find the start of that line (look backwards for newline)
line_start = content.rfind('\n', 0, idx)
if line_start == -1:
    line_start = 0

first_half = content[:line_start]

# Now, we define the complete second half of UnifiedControlPanel.tsx.
# This contains the rest of the component.
second_half = """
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
                          <td style={{fontWeight:600,color:"#D0E8FF"}}>{e.name}</td>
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
                      <p style={{fontSize:"11px",color:"#3A5570",marginBottom:"12px"}}>{m.desc}</p>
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
                          <span style={{fontWeight:600,color:"#D0E8FF",fontSize:"12px"}}>{f.name}</span>
                          <span className="flag-key">{f.key}</span>
                        </div>
                        <div className="flag-desc">{f.desc}</div>
                      </div>
                      <div style={{fontSize:"11px",color:"#3A5570",marginRight:"12px"}}>Rollout: {f.rollout}%</div>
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
                        <div style={{fontWeight:700,color:"#D0E8FF",fontSize:"13px",marginBottom:"4px"}}>{k.label}</div>
                        <div style={{fontSize:"11px",color:"#3A5570"}}>{k.desc}</div>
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
                      <div style={{fontSize:"14px",fontWeight:700,color:"#D0E8FF"}}>Integrity Check Status: <span style={{color:"#00C896"}}>INTACT</span></div>
                      <div style={{fontSize:"11px",color:"#3A5570",marginTop:"2px"}}>Verified 1,492 audit records for tenant: acme-corp. Zero hash mismatches found.</div>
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
                        <td style={{fontWeight:600,color:"#D0E8FF"}}>Vladimir Volkov</td>
                        <td>Individual</td>
                        <td>OFAC Sanctions</td>
                        <td><span className="badge badge-critical">98.2%</span></td>
                        <td><span className="badge badge-critical">blocked</span></td>
                        <td><button className="mini-btn ghost">Clear Match</button></td>
                      </tr>
                      <tr>
                        <td style={{fontWeight:600,color:"#D0E8FF"}}>Amina Ibrahim</td>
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
                  <p style={{fontSize:"11px",color:"#3A5570",marginBottom:"12px"}}>Generate signed data packages for regulatory audits (CBK/SASRA compliance).</p>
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
                        <td style={{color:"#8AAED4"}}>How can I bypass the fee check?</td>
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
                          <td style={{fontWeight:600,color:"#D0E8FF"}}>{m.display_name}</td>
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
                        <td style={{fontWeight:600,color:"#D0E8FF"}}>Brian Odhiambo</td>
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
                          <td style={{fontWeight:600,color:"#D0E8FF"}}>{j.name}</td>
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
                          <span style={{fontSize:"9px",color:"#3A5570",marginLeft:"auto"}}>{c.date}</span>
                        </div>
                        <div className="change-desc">{c.desc}</div>
                        <div style={{marginTop:"6px"}}>
                          {c.areas.map(a=>(
                            <span key={a} className="role-chip" style={{background:"rgba(59,127,255,.05)",borderColor:"rgba(59,127,255,.1)",color:"#3A5570"}}>{a}</span>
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
                          <td style={{fontFamily:"monospace",color:"#D0E8FF"}}>{u.route}</td>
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
"""

full_content = first_half + second_half

with open(dest_path, 'w', encoding='utf-8') as f:
    f.write(full_content)

print("UnifiedControlPanel.tsx written successfully!")
