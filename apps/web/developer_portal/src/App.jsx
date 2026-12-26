import { useState, useEffect, useRef } from "react";

const STYLE = `
  @import url('https://fonts.googleapis.com/css2?family=Plus+Jakarta+Sans:wght@400;500;600;700;800&family=Inter:wght@400;500;600&family=JetBrains+Mono:wght@400;500&display=swap');

  *, *::before, *::after { box-sizing: border-box; margin: 0; padding: 0; }

  /* Restrained light palette (matches apps/web/personal's design system -
     Senti's real customer/developer-facing register, not the internal
     Control Centre navy terminal look this page was wearing by inertia).
     Teal is the same identity accent as Personal, just kept slightly
     brighter here since developer tooling reads well with a more
     saturated signal color for status/method badges. */
  :root {
    --bg:         #FAFCFC;
    --surface:    #FFFFFF;
    --surface-2:  #F5F7F7;
    --border:     #E5E9E8;
    --teal:       #0F766E;
    --teal-dim:   rgba(15,118,110,0.10);
    --teal-glow:  rgba(15,118,110,0.18);
    --blue:       #2563EB;
    --amber:      #9A6700;
    --red:        #BE123C;
    --text:       #191E1D;
    --muted:      #5A6462;
    --subtle:     #D2D9D7;
    --code-bg:    #EEF2F1;
    --radius:     10px;
  }

  html, body { background: var(--bg); color: var(--text); font-family: "Inter", sans-serif; font-size: 15px; line-height: 1.6; min-height: 100vh; }

  /* ── NAV ── */
  .nav {
    position: sticky; top: 0; z-index: 100;
    display: flex; align-items: center; justify-content: space-between;
    padding: 0 40px; height: 60px;
    background: rgba(255,255,255,0.92); backdrop-filter: blur(12px);
    border-bottom: 1px solid var(--border);
  }
  .nav-logo { display: flex; align-items: center; gap: 10px; text-decoration: none; }
  .nav-logo-mark { width: 28px; height: 28px; background: var(--teal); border-radius: 6px; display: flex; align-items: center; justify-content: center; }
  .nav-logo-mark span { font-family: "Plus Jakarta Sans", sans-serif; font-size: 14px; font-weight: 800; color: var(--bg); }
  .nav-logo-text { font-family: "Plus Jakarta Sans", sans-serif; font-size: 16px; font-weight: 700; color: var(--text); }
  .nav-logo-badge { font-size: 10px; font-weight: 600; padding: 2px 6px; background: var(--teal-dim); border: 1px solid var(--teal); color: var(--teal); border-radius: 4px; letter-spacing: 0.05em; }
  .nav-links { display: flex; align-items: center; gap: 6px; }
  .nav-link { padding: 6px 14px; font-size: 13px; font-weight: 500; color: var(--muted); text-decoration: none; border-radius: 6px; transition: all 0.15s; }
  .nav-link:hover { color: var(--text); background: var(--surface); }
  .nav-link.active { color: var(--teal); }
  .nav-actions { display: flex; gap: 10px; align-items: center; }
  .btn { display: inline-flex; align-items: center; gap: 6px; padding: 7px 16px; border-radius: 7px; font-size: 13px; font-weight: 600; cursor: pointer; transition: all 0.15s; border: none; font-family: inherit; }
  .btn-ghost { background: transparent; color: var(--muted); border: 1px solid var(--border); }
  .btn-ghost:hover { color: var(--text); border-color: var(--subtle); }
  .btn-primary { background: var(--teal); color: var(--bg); }
  .btn-primary:hover { background: #115E59; }
  .btn:disabled { opacity: 0.5; cursor: not-allowed; }

  /* ── HERO ── */
  .hero {
    display: grid; grid-template-columns: 1fr 1fr; gap: 60px;
    padding: 80px 80px 60px; max-width: 1280px; margin: 0 auto; align-items: center;
  }
  .hero-tag { font-size: 11px; font-weight: 600; letter-spacing: 0.12em; text-transform: uppercase; color: var(--teal); margin-bottom: 18px; }
  .hero-title { font-family: "Plus Jakarta Sans", sans-serif; font-size: 48px; font-weight: 800; line-height: 1.1; color: var(--text); margin-bottom: 20px; }
  .hero-title span { color: var(--teal); }
  .hero-sub { font-size: 16px; color: var(--muted); line-height: 1.7; margin-bottom: 32px; max-width: 440px; }
  .hero-cta { display: flex; gap: 12px; align-items: center; }
  .hero-cta .btn { padding: 11px 22px; font-size: 14px; }
  .hero-meta { font-size: 12px; color: var(--muted); }
  .hero-meta span { color: var(--text); font-weight: 500; }

  /* ── TERMINAL ── */
  .terminal {
    background: var(--code-bg); border: 1px solid var(--border); border-radius: 12px;
    overflow: hidden; box-shadow: 0 0 60px rgba(0,200,150,0.08);
  }
  .terminal-bar {
    display: flex; align-items: center; gap: 8px; padding: 12px 16px;
    background: var(--surface); border-bottom: 1px solid var(--border);
  }
  .terminal-dot { width: 10px; height: 10px; border-radius: 50%; }
  .terminal-dot.r { background: #FF5F57; }
  .terminal-dot.y { background: #FFBD2E; }
  .terminal-dot.g { background: #28C840; }
  .terminal-bar-title { font-family: "JetBrains Mono", monospace; font-size: 11px; color: var(--muted); margin: 0 auto; }
  .terminal-body { padding: 20px 24px; min-height: 280px; }
  .terminal-line { font-family: "JetBrains Mono", monospace; font-size: 12.5px; line-height: 1.8; }
  .t-prompt { color: var(--teal); }
  .t-cmd    { color: var(--text); }
  .t-key    { color: #B48EFF; }
  .t-str    { color: #FFB547; }
  .t-num    { color: var(--blue); }
  .t-bool   { color: var(--red); }
  .t-green  { color: var(--teal); }
  .t-muted  { color: var(--muted); }
  .t-cursor { display: inline-block; width: 8px; height: 14px; background: var(--teal); animation: blink 1s step-end infinite; vertical-align: text-bottom; }
  @keyframes blink { 0%,100%{opacity:1} 50%{opacity:0} }

  /* ── STATS BAR ── */
  .stats-bar { background: var(--surface); border-top: 1px solid var(--border); border-bottom: 1px solid var(--border); }
  .stats-bar-inner { max-width: 1280px; margin: 0 auto; padding: 28px 80px; display: grid; grid-template-columns: repeat(4, 1fr); gap: 40px; }
  .stat { text-align: center; }
  .stat-value { font-family: "Plus Jakarta Sans", sans-serif; font-size: 28px; font-weight: 800; color: var(--teal); }
  .stat-label { font-size: 12px; color: var(--muted); font-weight: 500; margin-top: 2px; }

  /* ── MAIN LAYOUT ── */
  .main { max-width: 1280px; margin: 0 auto; padding: 60px 80px; display: grid; grid-template-columns: 220px 1fr; gap: 50px; align-items: start; }
  .sidebar { position: sticky; top: 80px; }
  .sidebar-section { margin-bottom: 28px; }
  .sidebar-title { font-size: 10px; font-weight: 700; letter-spacing: 0.1em; text-transform: uppercase; color: var(--muted); margin-bottom: 8px; padding-left: 10px; }
  .sidebar-link { display: block; padding: 7px 10px; font-size: 13px; color: var(--muted); text-decoration: none; border-radius: 6px; cursor: pointer; transition: all 0.12s; }
  .sidebar-link:hover { color: var(--text); background: var(--surface); }
  .sidebar-link.active { color: var(--teal); background: var(--teal-dim); }

  /* ── CONTENT ── */
  .content section { margin-bottom: 56px; }
  .section-tag { font-size: 10px; font-weight: 700; letter-spacing: 0.12em; text-transform: uppercase; color: var(--teal); margin-bottom: 8px; }
  .section-title { font-family: "Plus Jakarta Sans", sans-serif; font-size: 26px; font-weight: 700; margin-bottom: 10px; }
  .section-sub { font-size: 14px; color: var(--muted); line-height: 1.7; margin-bottom: 24px; }

  /* ── SDK TABS ── */
  .sdk-tabs { display: flex; gap: 4px; margin-bottom: 16px; flex-wrap: wrap; }
  .sdk-tab { padding: 6px 14px; border-radius: 6px; font-family: "JetBrains Mono", monospace; font-size: 12px; font-weight: 500; cursor: pointer; border: 1px solid var(--border); background: transparent; color: var(--muted); transition: all 0.12s; }
  .sdk-tab:hover { color: var(--text); }
  .sdk-tab.active { background: var(--teal-dim); border-color: var(--teal); color: var(--teal); }

  /* ── CODE BLOCK ── */
  .code-block { position: relative; background: var(--code-bg); border: 1px solid var(--border); border-radius: 10px; overflow: hidden; }
  .code-block-header { display: flex; align-items: center; justify-content: space-between; padding: 10px 16px; background: var(--surface); border-bottom: 1px solid var(--border); }
  .code-block-lang { font-family: "JetBrains Mono", monospace; font-size: 11px; color: var(--muted); }
  .code-block-copy { font-size: 11px; font-weight: 500; color: var(--muted); cursor: pointer; padding: 4px 10px; border-radius: 5px; border: 1px solid var(--border); background: transparent; font-family: inherit; transition: all 0.12s; }
  .code-block-copy:hover { color: var(--teal); border-color: var(--teal); }
  .code-block pre { padding: 20px 24px; overflow-x: auto; }
  .code-block code { font-family: "JetBrains Mono", monospace; font-size: 12.5px; line-height: 1.8; color: var(--text); white-space: pre; }

  /* ── API ENDPOINT CARD ── */
  .endpoint { border: 1px solid var(--border); border-radius: 10px; overflow: hidden; margin-bottom: 12px; }
  .endpoint-header { display: flex; align-items: center; gap: 12px; padding: 14px 20px; cursor: pointer; transition: background 0.12s; }
  .endpoint-header:hover { background: var(--surface); }
  .method { font-family: "JetBrains Mono", monospace; font-size: 11px; font-weight: 700; padding: 3px 8px; border-radius: 4px; min-width: 54px; text-align: center; }
  .method.post { background: rgba(78,159,255,0.15); color: var(--blue); border: 1px solid rgba(78,159,255,0.3); }
  .method.get  { background: rgba(0,200,150,0.12); color: var(--teal); border: 1px solid rgba(0,200,150,0.3); }
  .method.del  { background: rgba(255,75,110,0.12); color: var(--red);  border: 1px solid rgba(255,75,110,0.3); }
  .endpoint-path { font-family: "JetBrains Mono", monospace; font-size: 13px; font-weight: 500; }
  .endpoint-desc { font-size: 13px; color: var(--muted); margin-left: auto; }
  .endpoint-body { padding: 20px; background: var(--surface); border-top: 1px solid var(--border); }

  /* ── KEYS TABLE ── */
  .keys-table { width: 100%; border-collapse: collapse; }
  .keys-table th { padding: 8px 16px; text-align: left; font-size: 11px; font-weight: 600; letter-spacing: 0.06em; text-transform: uppercase; color: var(--muted); border-bottom: 1px solid var(--border); }
  .keys-table td { padding: 14px 16px; font-size: 13px; border-bottom: 1px solid rgba(28,45,69,0.5); vertical-align: middle; }
  .key-prefix { font-family: "JetBrains Mono", monospace; font-size: 12px; color: var(--teal); }
  .key-env { font-size: 11px; padding: 2px 7px; border-radius: 4px; font-weight: 600; }
  .key-env.production { background: rgba(0,200,150,0.12); color: var(--teal); }
  .key-env.sandbox    { background: rgba(255,181,71,0.12); color: var(--amber); }
  .key-status.active  { color: var(--teal); font-size: 12px; }
  .key-status.revoked { color: var(--red);  font-size: 12px; }

  /* ── STATUS PAGE ── */
  .status-header { display: flex; align-items: center; gap: 12px; padding: 18px 24px; background: rgba(0,200,150,0.08); border: 1px solid rgba(0,200,150,0.2); border-radius: 10px; margin-bottom: 20px; }
  .status-dot { width: 10px; height: 10px; border-radius: 50%; background: var(--teal); box-shadow: 0 0 12px var(--teal); animation: pulse 2s ease-in-out infinite; }
  @keyframes pulse { 0%,100%{transform:scale(1)} 50%{transform:scale(1.2)} }
  .status-label { font-weight: 600; }
  .service-row { display: flex; align-items: center; justify-content: space-between; padding: 14px 0; border-bottom: 1px solid var(--border); }
  .service-name { font-size: 14px; font-weight: 500; }
  .service-latency { font-family: "JetBrains Mono", monospace; font-size: 12px; color: var(--muted); }
  .uptime-bar { width: 120px; height: 24px; display: flex; gap: 2px; }
  .uptime-seg { flex: 1; border-radius: 2px; height: 100%; }
  .uptime-seg.up   { background: var(--teal); }
  .uptime-seg.down { background: var(--red); }

  /* ── CONSOLE ── */
  .console-layout { display: grid; grid-template-columns: 1fr 1fr; gap: 20px; }
  .console-form { background: var(--surface); border: 1px solid var(--border); border-radius: 10px; padding: 24px; }
  .console-form label { display: block; font-size: 12px; font-weight: 600; color: var(--muted); text-transform: uppercase; letter-spacing: 0.08em; margin-bottom: 6px; }
  .console-form select, .console-form input, .console-form textarea {
    width: 100%; background: var(--code-bg); border: 1px solid var(--border);
    border-radius: 7px; color: var(--text); font-family: "JetBrains Mono", monospace;
    font-size: 13px; padding: 10px 14px; outline: none; transition: border-color 0.15s;
    margin-bottom: 16px;
  }
  .console-form select:focus, .console-form input:focus, .console-form textarea:focus {
    border-color: var(--teal);
  }
  .console-form textarea { resize: vertical; min-height: 120px; }
  .console-response { background: var(--code-bg); border: 1px solid var(--border); border-radius: 10px; overflow: hidden; }
  .console-response-header { padding: 12px 16px; background: var(--surface); border-bottom: 1px solid var(--border); display: flex; justify-content: space-between; align-items: center; }
  .response-status { font-family: "JetBrains Mono", monospace; font-size: 12px; }
  .response-status.ok  { color: var(--teal); }
  .response-status.err { color: var(--red);  }
  .console-response pre { padding: 20px; font-family: "JetBrains Mono", monospace; font-size: 12px; line-height: 1.7; overflow: auto; max-height: 400px; white-space: pre-wrap; }

  /* ── CREATE KEY MODAL ── */
  .modal-overlay { position: fixed; inset: 0; background: rgba(0,0,0,0.7); z-index: 200; display: flex; align-items: center; justify-content: center; }
  .modal { background: var(--surface); border: 1px solid var(--border); border-radius: 14px; padding: 32px; width: 480px; max-width: 90vw; }
  .modal-title { font-family: "Plus Jakarta Sans", sans-serif; font-size: 20px; font-weight: 700; margin-bottom: 6px; }
  .modal-sub { font-size: 13px; color: var(--muted); margin-bottom: 24px; }
  .form-field { margin-bottom: 18px; }
  .form-label { font-size: 12px; font-weight: 600; color: var(--muted); text-transform: uppercase; letter-spacing: 0.08em; display: block; margin-bottom: 6px; }
  .form-input { width: 100%; background: var(--code-bg); border: 1px solid var(--border); border-radius: 7px; color: var(--text); font-family: "Inter", sans-serif; font-size: 14px; padding: 10px 14px; outline: none; transition: border-color 0.15s; }
  .form-input:focus { border-color: var(--teal); }
  .form-input select { appearance: none; }
  .form-actions { display: flex; justify-content: flex-end; gap: 10px; margin-top: 24px; }

  /* ── KEY REVEAL ── */
  .key-reveal { background: var(--code-bg); border: 1px solid var(--teal); border-radius: 10px; padding: 20px; text-align: center; }
  .key-reveal-warning { font-size: 12px; color: var(--amber); margin-bottom: 12px; }
  .key-reveal-value { font-family: "JetBrains Mono", monospace; font-size: 13px; color: var(--teal); word-break: break-all; background: var(--surface); padding: 12px; border-radius: 7px; margin-bottom: 14px; }

  .divider { height: 1px; background: var(--border); margin: 40px 0; }
  .tag-row { display: flex; gap: 8px; flex-wrap: wrap; margin-top: 12px; }
  .tag { font-size: 11px; font-weight: 600; padding: 3px 8px; border-radius: 4px; background: var(--surface); border: 1px solid var(--border); color: var(--muted); }
  .tag.teal { background: var(--teal-dim); border-color: rgba(0,200,150,0.3); color: var(--teal); }

  /* ── LOGIN PAGE ── */
  .login-container { display: flex; align-items: center; justify-content: center; min-height: 100vh; background: var(--bg); padding: 20px; }
  .login-card { background: var(--surface); border: 1px solid var(--border); border-radius: 14px; padding: 40px; width: 420px; max-width: 100%; box-shadow: 0 0 80px rgba(0,200,150,0.05); }
  .login-tabs { display: flex; background: var(--code-bg); padding: 4px; border-radius: 8px; border: 1px solid var(--border); margin-bottom: 24px; }
  .login-tab { flex: 1; padding: 8px; border-radius: 6px; font-size: 13px; font-weight: 600; text-align: center; cursor: pointer; color: var(--muted); transition: all 0.15s; background: transparent; border: none; }
  .login-tab.active { background: var(--surface); color: var(--teal); border: 1px solid var(--border); }
  .login-error { color: var(--red); font-size: 12.5px; margin-top: 8px; text-align: center; }
  .login-success { color: var(--teal); font-size: 12.5px; margin-top: 8px; text-align: center; }

  @media (max-width: 900px) {
    .hero { grid-template-columns: 1fr; padding: 40px 24px; gap: 40px; }
    .main { grid-template-columns: 1fr; padding: 40px 24px; }
    .sidebar { display: none; }
    .console-layout { grid-template-columns: 1fr; }
    .stats-bar-inner { grid-template-columns: repeat(2,1fr); padding: 24px; gap: 24px; }
  }
`;

const LANGUAGES = ["TypeScript", "Python", "Rust", "Go", "Java", "PHP", "Ruby", "C#"];

const SDK_EXAMPLES = {
  TypeScript: `import { createClient } from "@senti-ai/sdk";

const senti = createClient({ apiKey: "sk_live_xxxxxxxxxxxxxxxx" });

// PAYE calculation
const paye = await senti.finance.paye(75000);
console.log(\`Net salary: KES \${paye.net_salary.toLocaleString()}\`);

// Currency conversion
const fx = await senti.currency.convert(1000, "USD", "KES");
console.log(\`1,000 USD = KES \${fx.converted.toLocaleString()}\`);

// AI query
const result = await senti.ai.query("What is the PAYE for KES 120,000?");
console.log(result.response);`,

  Python: `from senti import create_client

senti = create_client("sk_live_xxxxxxxxxxxxxxxx")

# PAYE calculation
paye = senti.paye(75000)
print(f"Net salary: KES {paye.net_salary:,.0f}")

# EMI calculation
emi = senti.emi(500_000, annual_rate=14, months=36)
print(f"Monthly EMI: KES {emi.emi:,.2f}")

# Currency conversion
fx = senti.convert(1000, "USD", "KES")
print(f"1,000 USD = KES {fx.converted:,.2f}")`,

  Rust: `use senti_ai::SentiClient;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = SentiClient::new("sk_live_xxxxxxxxxxxxxxxx")?;

    let paye = client.paye(75000.0).await?;
    println!("Net salary: KES {:.0}", paye.net_salary);

    let emi = client.emi(500_000.0, 14.0, 36).await?;
    println!("Monthly EMI: KES {:.2}", emi.emi);

    let fx = client.convert(1000.0, "USD", "KES").await?;
    println!("1,000 USD = KES {:.2}", fx.converted);
    Ok(())
}`,

  Go: `import "github.com/senti-ai/sdk-go/senti"

client := senti.NewClient(senti.Config{APIKey: "sk_live_xxxxxxxxxxxxxxxx"})

paye, err := client.PAYE(75000)
if err != nil { log.Fatal(err) }
fmt.Printf("Net salary: KES %.0f\\n", paye.NetSalary)

emi, _ := client.EMI(500000, 14, 36)
fmt.Printf("Monthly EMI: KES %.2f\\n", emi.EMI)

fx, _ := client.Convert(1000, "USD", "KES")
fmt.Printf("1,000 USD = KES %.2f\\n", fx.Converted)`,

  Java: `import ai.senti.SentiClient;

SentiClient client = new SentiClient("sk_live_xxxxxxxxxxxxxxxx");

var paye = client.paye(75000);
System.out.printf("Net salary: KES %.0f%n", paye.netSalary());

var emi = client.emi(500_000, 14, 36);
System.out.printf("Monthly EMI: KES %.2f%n", emi.emi());

var fx = client.convert(1000, "USD", "KES");
System.out.printf("1,000 USD = KES %.2f%n", fx.converted());`,

  PHP: `<?php
$client = new Senti\\SentiClient("sk_live_xxxxxxxxxxxxxxxx");

$paye = $client->paye(75000);
printf("Net salary: KES %s\\n", number_format($paye['net_salary']));

$emi = $client->emi(500000, 14, 36);
printf("Monthly EMI: KES %s\\n", number_format($emi['emi'], 2));

$fx = $client->convert(1000, 'USD', 'KES');
printf("1,000 USD = KES %s\\n", number_format($fx['converted'], 2));`,

  Ruby: `require "senti"

client = Senti::Client.new(api_key: "sk_live_xxxxxxxxxxxxxxxx")

paye = client.paye(75000)
puts "Net salary: KES #{paye['net_salary'].to_i.to_s.reverse.scan(/\\d{1,3}/).join(',').reverse}"

emi = client.emi(500_000, annual_rate: 14, months: 36)
puts "Monthly EMI: KES #{emi['emi'].round(2)}"

fx = client.convert(1000, from: "USD", to: "KES")
puts "1,000 USD = KES #{fx['converted'].round(2)}"`,

  "C#": `using Senti;

var client = new SentiClient("sk_live_xxxxxxxxxxxxxxxx");

var paye = await client.PAYE(75000);
Console.WriteLine($"Net salary: KES {paye.NetSalary:N0}");

var emi = await client.EMI(500_000, 14, 36);
Console.WriteLine($"Monthly EMI: KES {emi.EMI:N2}");

var fx = await client.Convert(1000, "USD", "KES");
Console.WriteLine($"1,000 USD = KES {fx.Converted:N2}");`,
};

const ENDPOINTS = [
  { method: "POST", path: "/api/v2/personal/process",  desc: "AI financial query",          category: "ai" },
  { method: "POST", path: "/api/v2/developer/keys",    desc: "Create API key",              category: "developer" },
  { method: "GET",  path: "/api/v2/developer/keys",    desc: "List API keys",               category: "developer" },
  { method: "DELETE",path: "/api/v2/developer/keys/{id}", desc: "Revoke API key",           category: "developer" },
  { method: "POST", path: "/api/v2/developer/webhooks", desc: "Register webhook endpoint",  category: "developer" },
  { method: "GET",  path: "/api/v2/developer/webhooks", desc: "List webhooks endpoints",     category: "developer" },
  { method: "GET",  path: "/api/v2/developer/usage",    desc: "Get API usage stats",         category: "developer" },
];

const SERVICES = [
  { name: "API Gateway",         latency: "18ms",  uptime: 99.98 },
  { name: "Financial Engine",    latency: "24ms",  uptime: 99.99 },
  { name: "AI Pipeline",         latency: "340ms", uptime: 99.95 },
  { name: "Currency Service",    latency: "42ms",  uptime: 99.97 },
  { name: "M-Pesa Integration",  latency: "210ms", uptime: 99.91 },
  { name: "Kafka / Events",      latency: "8ms",   uptime: 100.0 },
];

const TERMINAL_LINES = [
  { type: "prompt", text: "$ " },
  { type: "cmd",    text: "curl -X POST https://api.senti.ai/v2/personal/process \\" },
  { type: "arg",    text: '  -H "Authorization: Bearer sk_live_xxxxxxxxxxxx" \\' },
  { type: "arg",    text: '  -d \'{"query": "Calculate PAYE for KES 75000", "user_hash": "sandbox_01"}\'' },
  { type: "blank",  text: "" },
  { type: "json",   text: "{" },
  { type: "json",   text: '  "success": true,' },
  { type: "json",   text: '  "data": {' },
  { type: "json",   text: '    "response": "Based on Kenya 2025 tax rates, PAYE on KES 75,000 gross salary is KES 12,850.",' },
  { type: "json",   text: '    "fee_used": true,' },
  { type: "json",   text: '    "confidence": 0.99' },
  { type: "json",   text: "  }" },
  { type: "json",   text: "}" },
];

const API_URL = import.meta.env.VITE_API_URL || "http://localhost:8000";

// Message for a failed response. The API answers with { error } or { message } (the
// handlers never send { detail }, which is all this app used to read, so every real
// server message was replaced by a generic one). Empty-body 403/409/429 get a readable
// sentence instead of a bare "Request failed".
const STATUS_FALLBACKS = {
  403: "You don't have permission to do that.",
  409: "That conflicts with the current state - refresh and try again.",
  429: "Too many requests - please wait a moment and try again.",
};
export const apiErrorMessage = (body, status, fallback = "Request failed") => {
  const raw = body?.error ?? body?.message ?? body?.detail;
  const fromBody = typeof raw === "string" ? raw : raw?.message;
  return fromBody || STATUS_FALLBACKS[status] || fallback;
};

export default function DeveloperPortal() {
  const getCookie = (name) => {
    const value = `; ${document.cookie}`;
    const parts = value.split(`; ${name}=`);
    if (parts.length === 2) return parts.pop().split(';').shift();
    return null;
  };

  const [token, setToken] = useState(() => getCookie("senti_dev_token"));
  const [activeSection, setActiveSection] = useState("quickstart");
  const [activeLang, setActiveLang]       = useState("TypeScript");
  const [activeTab, setActiveTab]         = useState("reference");
  
  // Login / Register state
  const [loginTab, setLoginTab]           = useState("login"); // 'login' | 'register'
  const [phone, setPhone]                 = useState("");
  const [name, setName]                   = useState("");
  const [authLoading, setAuthLoading]     = useState(false);
  const [authError, setAuthError]         = useState("");
  const [authSuccess, setAuthSuccess]     = useState("");

  // API keys state
  const [keys, setKeys]                   = useState([]);
  const [keysLoading, setKeysLoading]     = useState(false);
  const [showCreateKey, setShowCreateKey] = useState(false);
  const [newKeyName, setNewKeyName]       = useState("");
  const [newKeyEnv, setNewKeyEnv]         = useState("production");
  const [revealedKey, setRevealedKey]     = useState(null);
  const [loadError, setLoadError]         = useState("");

  // Webhooks state
  const [webhooks, setWebhooks]           = useState([]);
  const [webhooksLoading, setWebhooksLoading] = useState(false);
  const [showCreateWebhook, setShowCreateWebhook] = useState(false);
  const [newWebhookUrl, setNewWebhookUrl] = useState("");
  const [newWebhookEvents, setNewWebhookEvents] = useState(["payment.success"]);
  const [revealedWebhookSecret, setRevealedWebhookSecret] = useState(null);

  // Usage stats state
  const [usageStats, setUsageStats]       = useState({
    total_requests: 0,
    success_rate: 100.0,
    avg_latency_ms: 0,
    requests_today: 0,
    top_endpoints: []
  });

  const [consoleEndpoint, setConsoleEndpoint] = useState("/api/v2/personal/process");
  const [consoleBody, setConsoleBody]         = useState('{\n  "query": "Calculate PAYE for KES 75000",\n  "user_hash": "sandbox_01"\n}');
  const [consoleResponse, setConsoleResponse] = useState(null);
  const [consoleLoading, setConsoleLoading]   = useState(false);
  const [expandedEndpoints, setExpandedEndpoints] = useState({});
  const [terminalVisible, setTerminalVisible]     = useState(false);
  const [shownLines, setShownLines]               = useState(0);
  const terminalRef = useRef(null);

  // Terminal animation
  useEffect(() => {
    const timer = setTimeout(() => {
      setTerminalVisible(true);
    }, 400);
    return () => clearTimeout(timer);
  }, []);

  useEffect(() => {
    if (!terminalVisible) return;
    if (shownLines >= TERMINAL_LINES.length) return;
    const timer = setTimeout(() => setShownLines(n => n + 1), shownLines < 5 ? 80 : 50);
    return () => clearTimeout(timer);
  }, [terminalVisible, shownLines]);

  // Load Developer Portal data once authenticated
  useEffect(() => {
    if (token) {
      setLoadError("");
      fetchKeys();
      fetchWebhooks();
      fetchUsageStats();
    }
  }, [token]);

  // Real gap closed: this used to intercept every request when
  // token === "mock-dev-token" and return an entirely fabricated catalog
  // (fake API keys, a fake webhook pointed at a made-up domain, fake
  // usage stats like "14,208 requests, 99.4% success rate") - the mock
  // token itself was set by handleLogin/handleRegister's catch blocks
  // below on ANY network failure, so a real user hitting a real outage
  // would see fake data with no indication it wasn't real. Removed
  // entirely; every request now goes to the real backend and surfaces a
  // real error if it fails.
  const authenticatedRequest = async (method, path, body = null) => {
    const headers = {
      "Content-Type": "application/json",
      "Authorization": `Bearer ${token}`
    };
    const options = { method, headers };
    if (body) {
      options.body = JSON.stringify(body);
    }
    const response = await fetch(`${API_URL}${path}`, options);
    if (!response.ok) {
      if (response.status === 401) {
        handleSignOut();
        throw new Error("Session expired. Please log in again.");
      }
      const err = await response.json().catch(() => ({}));
      throw new Error(apiErrorMessage(err, response.status));
    }
    // DELETE (revoke key) answers 204 - there is no body to parse.
    return response.status === 204 ? null : response.json();
  };

  const handleLogin = async (e) => {
    e.preventDefault();
    if (!phone.trim()) return;
    setAuthLoading(true);
    setAuthError("");
    try {
      const response = await fetch(`${API_URL}/api/v2/auth/login`, {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ phone: phone })
      });
      if (!response.ok) {
        const err = await response.json().catch(() => ({}));
        throw new Error(apiErrorMessage(err, response.status, "Phone number not registered. Please register."));
      }
      const data = await response.json();
      document.cookie = `senti_dev_token=${data.token}; path=/; max-age=86400; Secure; SameSite=Strict`;
      setToken(data.token);
      setAuthSuccess("Successfully logged in!");
    } catch (err) {
      // Real error - this used to silently log the user in with a fake
      // "mock-dev-token" and claim success on ANY failure (wrong number,
      // network blip, backend down), which then unlocked an entirely
      // fabricated dashboard. A failed login is now shown as failed.
      setAuthError(err.message || "Couldn't reach Senti - check your connection and try again.");
    } finally {
      setAuthLoading(false);
    }
  };

  const handleRegister = async (e) => {
    e.preventDefault();
    if (!phone.trim()) return;
    setAuthLoading(true);
    setAuthError("");
    try {
      const response = await fetch(`${API_URL}/api/v2/auth/register`, {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ phone: phone, name: name })
      });
      if (!response.ok) {
        const err = await response.json().catch(() => ({}));
        throw new Error(apiErrorMessage(err, response.status, "Registration failed"));
      }
      const data = await response.json();
      document.cookie = `senti_dev_token=${data.token}; path=/; max-age=86400; Secure; SameSite=Strict`;
      setToken(data.token);
      setAuthSuccess("Registration successful!");
    } catch (err) {
      // Real error - see handleLogin's comment above for why this no
      // longer claims a fake success.
      setAuthError(err.message || "Couldn't reach Senti - check your connection and try again.");
    } finally {
      setAuthLoading(false);
    }
  };

  const handleSignOut = () => {
    document.cookie = "senti_dev_token=; path=/; max-age=0; Secure; SameSite=Strict";
    setToken(null);
    setKeys([]);
    setWebhooks([]);
    setUsageStats({
      total_requests: 0,
      success_rate: 100.0,
      avg_latency_ms: 0,
      requests_today: 0,
      top_endpoints: []
    });
  };

  const fetchKeys = async () => {
    setKeysLoading(true);
    try {
      const data = await authenticatedRequest("GET", "/api/v2/developer/keys");
      setKeys(data);
    } catch (err) {
      console.error(err);
      setLoadError(`Couldn't load your API keys: ${err.message}`);
    } finally {
      setKeysLoading(false);
    }
  };

  const createKey = async () => {
    if (!newKeyName.trim()) return;
    try {
      const data = await authenticatedRequest("POST", "/api/v2/developer/keys", {
        name: newKeyName,
        environment: newKeyEnv
      });
      // Show full key reveal
      setRevealedKey(data.key);
      setShowCreateKey(false);
      setNewKeyName("");
      fetchKeys();
    } catch (err) {
      alert("Failed to create key: " + err.message);
    }
  };

  const revokeKey = async (key_id) => {
    if (!confirm("Are you sure you want to revoke this API key? This action is immediate and cannot be undone.")) return;
    try {
      await authenticatedRequest("DELETE", `/api/v2/developer/keys/${key_id}`);
      fetchKeys();
    } catch (err) {
      alert("Failed to revoke key: " + err.message);
    }
  };

  const fetchWebhooks = async () => {
    setWebhooksLoading(true);
    try {
      const data = await authenticatedRequest("GET", "/api/v2/developer/webhooks");
      setWebhooks(data);
    } catch (err) {
      console.error(err);
      setLoadError(`Couldn't load your webhooks: ${err.message}`);
    } finally {
      setWebhooksLoading(false);
    }
  };

  const createWebhook = async () => {
    if (!newWebhookUrl.trim()) return;
    try {
      const data = await authenticatedRequest("POST", "/api/v2/developer/webhooks", {
        url: newWebhookUrl,
        events: newWebhookEvents
      });
      setRevealedWebhookSecret(data.secret);
      setShowCreateWebhook(false);
      setNewWebhookUrl("");
      fetchWebhooks();
    } catch (err) {
      alert("Failed to register webhook: " + err.message);
    }
  };

  const fetchUsageStats = async () => {
    try {
      const data = await authenticatedRequest("GET", "/api/v2/developer/usage");
      setUsageStats(data);
    } catch (err) {
      console.error(err);
      setLoadError(`Couldn't load your usage stats: ${err.message}`);
    }
  };

  const runConsole = async () => {
    setConsoleLoading(true);
    setConsoleResponse(null);
    try {
      let bodyData = null;
      if (consoleBody.trim()) {
        bodyData = JSON.parse(consoleBody);
      }
      const data = await authenticatedRequest("POST", consoleEndpoint, bodyData);
      setConsoleResponse({ status: 200, body: JSON.stringify(data, null, 2) });
      fetchUsageStats(); // Refresh stats on success
    } catch (err) {
      setConsoleResponse({ status: 400, body: JSON.stringify({ error: err.message }, null, 2) });
    } finally {
      setConsoleLoading(false);
    }
  };

  const copyCode = (text) => {
    navigator.clipboard.writeText(text).catch(() => {});
  };

  const toggleEndpoint = (path) => {
    setExpandedEndpoints(e => ({ ...e, [path]: !e[path] }));
  };

  const toggleEventSelection = (event) => {
    setNewWebhookEvents(prev => 
      prev.includes(event) ? prev.filter(e => e !== event) : [...prev, event]
    );
  };

  // If not logged in, show Auth Card
  if (!token) {
    return (
      <>
        <style>{STYLE}</style>
        <div className="login-container">
          <div className="login-card">
            <div style={{ textAlign: "center", marginBottom: "28px" }}>
              <div style={{ display: "inline-flex", alignItems: "center", justifyContent: "center", width: "40px", height: "40px", background: "var(--teal)", borderRadius: "8px", marginBottom: "12px" }}>
                <span style={{ fontFamily: '"Plus Jakarta Sans", sans-serif', fontSize: "20px", fontWeight: "800", color: "var(--bg)" }}>S</span>
              </div>
              <h2 style={{ fontFamily: '"Plus Jakarta Sans", sans-serif', fontSize: "24px", fontWeight: "800", color: "var(--text)" }}>Senti AI</h2>
              <p style={{ fontSize: "13px", color: "var(--muted)", marginTop: "4px" }}>Developer Portal authentication</p>
            </div>

            <div className="login-tabs">
              <button className={`login-tab ${loginTab === "login" ? "active" : ""}`} onClick={() => { setLoginTab("login"); setAuthError(""); }}>
                Sign In
              </button>
              <button className={`login-tab ${loginTab === "register" ? "active" : ""}`} onClick={() => { setLoginTab("register"); setAuthError(""); }}>
                Register
              </button>
            </div>

            <form onSubmit={loginTab === "login" ? handleLogin : handleRegister}>
              {loginTab === "register" && (
                <div className="form-field">
                  <label className="form-label" htmlFor="dev-name">Full Name</label>
                  <input id="dev-name" className="form-input" placeholder="Developers backend" value={name} onChange={e => setName(e.target.value)} required />
                </div>
              )}
              <div className="form-field">
                <label className="form-label" htmlFor="dev-phone">Phone Number</label>
                <input id="dev-phone" className="form-input" style={{ fontFamily: "JetBrains Mono" }} placeholder="07xxxxxxxx" value={phone} onChange={e => setPhone(e.target.value)} required />
              </div>

              <button className="btn btn-primary" style={{ width: "100%", height: "42px", justifyContent: "center", marginTop: "12px" }} type="submit" disabled={authLoading}>
                {authLoading ? "Verifying..." : loginTab === "login" ? "Sign In" : "Register Account"}
              </button>

              {authError && <div className="login-error">{authError}</div>}
              {authSuccess && <div className="login-success">{authSuccess}</div>}
            </form>
          </div>
        </div>
      </>
    );
  }

  return (
    <>
      <style>{STYLE}</style>

      {/* NAV */}
      <nav className="nav">
        <a className="nav-logo" href="#" onClick={e => { e.preventDefault(); setActiveSection("quickstart"); }}>
          <div className="nav-logo-mark"><span>S</span></div>
          <span className="nav-logo-text">Senti AI</span>
          <span className="nav-logo-badge">DEVELOPERS</span>
        </a>
        <div className="nav-links">
          {["Docs", "Reference", "SDKs", "Status"].map(l => (
            <a key={l} className={`nav-link ${activeTab === l.toLowerCase() ? "active" : ""}`}
               href="#" onClick={e => { e.preventDefault(); setActiveTab(l.toLowerCase()); setActiveSection(l.toLowerCase() === "docs" ? "quickstart" : l.toLowerCase()); }}>
              {l}
            </a>
          ))}
        </div>
        <div className="nav-actions">
          <button className="btn btn-ghost" onClick={() => setActiveSection("keys")}>API Keys</button>
          <button className="btn btn-primary" onClick={handleSignOut}>Sign out</button>
        </div>
      </nav>

      {loadError && <div role="alert" className="login-error" style={{ margin: "12px 24px" }}>{loadError}</div>}

      {/* HERO */}
      <div className="hero">
        <div>
          <div className="hero-tag">Senti Developer Platform</div>
          <h1 className="hero-title">
            Kenya's financial API,<br />
            <span>built for builders</span>
          </h1>
          <p className="hero-sub">
            659 financial formulas. Live CBK rates. PAYE, EMI, PAR, VAT, TOT.
            M-Pesa integration. AI-powered queries. SDKs in 8 languages.
          </p>
          <div className="hero-cta">
            <button className="btn btn-primary" onClick={() => setActiveSection("quickstart")}>
              Read the docs
            </button>
            <button className="btn btn-ghost" onClick={() => setActiveSection("console")}>
              Try the console
            </button>
          </div>
          <div style={{marginTop:"20px"}}>
            <div className="hero-meta">Base URL: <span>{API_URL}/api/v2</span></div>
            <div className="tag-row" style={{marginTop:"10px"}}>
              {["REST", "JSON", "HTTPS", "Webhooks", "SDKs"].map(t => <span key={t} className="tag">{t}</span>)}
              <span className="tag teal">KES-native</span>
            </div>
          </div>
        </div>

        {/* Terminal */}
        <div className="terminal">
          <div className="terminal-bar">
            <div className="terminal-dot r" /><div className="terminal-dot y" /><div className="terminal-dot g" />
            <span className="terminal-bar-title">senti-api — bash</span>
          </div>
          <div className="terminal-body" ref={terminalRef}>
            <div className="terminal-line">
              <span className="t-prompt">$ </span>
              <span className="t-cmd">curl -X POST {API_URL}/api/v2/personal/process \</span>
            </div>
            {shownLines >= 2 && <div className="terminal-line t-muted" style={{paddingLeft:"4px"}}>{'  -H "Authorization: Bearer sk_live_xxxxxxxxxxxxxxxx" \\'}</div>}
            {shownLines >= 3 && <div className="terminal-line t-muted" style={{paddingLeft:"4px"}}>{'  -d \'{"query": "Calculate PAYE for KES 75000", "user_hash": "sandbox_01"}\''}</div>}
            {shownLines >= 4 && <div style={{height:"10px"}} />}
            {shownLines >= 5 && TERMINAL_LINES.slice(5).slice(0, shownLines - 5).map((line, i) => (
              <div key={i} className="terminal-line"
                dangerouslySetInnerHTML={{__html: line.text
                  .replace(/"([^"]+)":/g, '<span class="t-key">"$1"</span>:')
                  .replace(/: "([^"]+)"/g, ': <span class="t-str">"$1"</span>')
                  .replace(/: (\d+\.?\d*)/g, ': <span class="t-num">$1</span>')
                }} />
            ))}
            {shownLines < TERMINAL_LINES.length && <div className="terminal-line"><span className="t-cursor" /></div>}
          </div>
        </div>
      </div>

      {/* STATS BAR */}
      <div className="stats-bar">
        <div className="stats-bar-inner">
          {[
            { value: "659",    label: "Financial formulas" },
            { value: usageStats.total_requests.toString(), label: "Total requests" },
            { value: usageStats.avg_latency_ms > 0 ? `${usageStats.avg_latency_ms}ms` : "<25ms",  label: "Avg latency" },
            { value: `${usageStats.success_rate}%`, label: "Success rate" },
          ].map(s => (
            <div key={s.label} className="stat">
              <div className="stat-value">{s.value}</div>
              <div className="stat-label">{s.label}</div>
            </div>
          ))}
        </div>
      </div>

      {/* MAIN CONTENT */}
      <div className="main">
        {/* SIDEBAR */}
        <div className="sidebar">
          {[
            { title: "Getting started", links: [
              { key: "quickstart", label: "Quick start" },
              { key: "auth",       label: "Authentication" },
            ]},
            { title: "SDKs", links: LANGUAGES.map(l => ({ key: `sdk-${l}`, label: l })) },
            { title: "API reference", links: [
              { key: "ai",        label: "AI queries" },
              { key: "developer", label: "Developer Keys" },
            ]},
            { title: "Tools", links: [
              { key: "console",   label: "API console" },
              { key: "webhooks",  label: "Webhooks" },
              { key: "keys",      label: "API keys" },
              { key: "status",    label: "System status" },
            ]},
          ].map(s => (
            <div key={s.title} className="sidebar-section">
              <div className="sidebar-title">{s.title}</div>
              {s.links.map(l => (
                <div key={l.key}
                  className={`sidebar-link ${activeSection === l.key ? "active" : ""}`}
                  onClick={() => setActiveSection(l.key)}>
                  {l.label}
                </div>
              ))}
            </div>
          ))}
        </div>

        {/* CONTENT */}
        <div className="content">

          {/* QUICK START */}
          {(activeSection === "quickstart" || activeSection === "auth") && (
            <section>
              <div className="section-tag">Getting started</div>
              <h2 className="section-title">Quick start</h2>
              <p className="section-sub">Make your first API call in under 2 minutes.</p>

              <div style={{marginBottom:"24px"}}>
                <div style={{fontWeight:600, marginBottom:"10px", fontSize:"14px"}}>1. Get an API key</div>
                <p style={{color:"var(--muted)", fontSize:"13px", marginBottom:"12px"}}>
                  Navigate to the <a href="#" onClick={e => { e.preventDefault(); setActiveSection("keys"); }} style={{color:"var(--teal)"}}>API Keys</a> section to generate your sandbox or live tokens.
                </p>
              </div>

              <div style={{marginBottom:"24px"}}>
                <div style={{fontWeight:600, marginBottom:"10px", fontSize:"14px"}}>2. Install the SDK</div>
                <div className="sdk-tabs">
                  {LANGUAGES.map(l => (
                    <button key={l} className={`sdk-tab ${activeLang === l ? "active" : ""}`}
                            onClick={() => setActiveLang(l)}>{l}</button>
                  ))}
                </div>
                <div className="code-block">
                  <div className="code-block-header">
                    <span className="code-block-lang">{activeLang.toLowerCase()}</span>
                    <button className="code-block-copy" onClick={() => copyCode(SDK_EXAMPLES[activeLang])}>Copy</button>
                  </div>
                  <pre><code>{SDK_EXAMPLES[activeLang]}</code></pre>
                </div>
              </div>

              <div style={{marginBottom:"24px"}}>
                <div style={{fontWeight:600, marginBottom:"10px", fontSize:"14px"}}>3. Authentication</div>
                <p style={{color:"var(--muted)", fontSize:"13px", marginBottom:"12px"}}>Pass your API key as a Bearer token in the Authorization header or X-Senti-Key header.</p>
                <div className="code-block">
                  <div className="code-block-header">
                    <span className="code-block-lang">http</span>
                    <button className="code-block-copy" onClick={() => copyCode('Authorization: Bearer sk_live_xxxxxxxxxxxxxxxx')}>Copy</button>
                  </div>
                  <pre><code>{`Authorization: Bearer sk_live_xxxxxxxxxxxxxxxx`}</code></pre>
                </div>
                <p style={{color:"var(--muted)", fontSize:"12px", marginTop:"10px"}}>
                  Use <code style={{color:"var(--teal)"}}>sk_test_</code> keys for sandbox — no real money moves, no regulatory impact.
                </p>
              </div>
            </section>
          )}

          {/* SDK DETAIL */}
          {activeSection.startsWith("sdk-") && (
            <section>
              <div className="section-tag">SDK</div>
              <h2 className="section-title">{activeSection.replace("sdk-", "")} SDK</h2>
              <div className="code-block">
                <div className="code-block-header">
                  <span className="code-block-lang">{activeSection.replace("sdk-", "").toLowerCase()}</span>
                  <button className="code-block-copy" onClick={() => copyCode(SDK_EXAMPLES[activeSection.replace("sdk-", "")])}>Copy</button>
                </div>
                <pre><code>{SDK_EXAMPLES[activeSection.replace("sdk-", "")] || "// Coming soon"}</code></pre>
              </div>
            </section>
          )}

          {/* API REFERENCE */}
          {["ai","developer"].includes(activeSection) && (
            <section>
              <div className="section-tag">API Reference</div>
              <h2 className="section-title" style={{textTransform:"capitalize"}}>{activeSection}</h2>
              <p className="section-sub">Base URL: <code style={{color:"var(--teal)", fontFamily:"JetBrains Mono,monospace", fontSize:"13px"}}>{API_URL}/api/v2</code></p>

              {ENDPOINTS.filter(e => e.category === activeSection).map(ep => (
                <div key={ep.path} className="endpoint">
                  <div className="endpoint-header" onClick={() => toggleEndpoint(ep.path)}>
                    <span className={`method ${ep.method.toLowerCase() === "delete" ? "del" : ep.method.toLowerCase()}`}>
                      {ep.method}
                    </span>
                    <span className="endpoint-path" style={{fontFamily:"JetBrains Mono,monospace", fontSize:"13px"}}>{ep.path}</span>
                    <span className="endpoint-desc">{ep.desc}</span>
                    <span style={{color:"var(--muted)", fontSize:"12px", marginLeft:"8px"}}>{expandedEndpoints[ep.path] ? "−" : "+"}</span>
                  </div>
                  {expandedEndpoints[ep.path] && (
                    <div className="endpoint-body">
                      <button className="btn btn-ghost" style={{fontSize:"12px", marginBottom:"12px"}}
                              onClick={() => { setConsoleEndpoint(ep.path.replace("{id}", "some-id")); setActiveSection("console"); }}>
                        Try in console
                      </button>
                      <p style={{color:"var(--muted)", fontSize:"13px"}}>{ep.desc}. Requires active Authorization Header.</p>
                    </div>
                  )}
                </div>
              ))}
            </section>
          )}

          {/* CONSOLE */}
          {activeSection === "console" && (
            <section>
              <div className="section-tag">Tools</div>
              <h2 className="section-title">API Console</h2>
              <p className="section-sub">Test API calls against the sandbox using your active session.</p>
              <div className="console-layout">
                <div className="console-form">
                  <label htmlFor="console-endpoint">Endpoint</label>
                  <select id="console-endpoint" value={consoleEndpoint} onChange={e => setConsoleEndpoint(e.target.value)}>
                    {ENDPOINTS.map(ep => (
                      <option key={ep.path} value={ep.path}>{ep.method} {ep.path}</option>
                    ))}
                  </select>
                  <label htmlFor="console-body">Request body (JSON)</label>
                  <textarea id="console-body" value={consoleBody} onChange={e => setConsoleBody(e.target.value)} />
                  <button className="btn btn-primary" onClick={runConsole} disabled={consoleLoading} style={{width:"100%"}}>
                    {consoleLoading ? "Sending..." : "Send request"}
                  </button>
                </div>
                <div className="console-response">
                  <div className="console-response-header">
                    <span style={{fontSize:"12px", color:"var(--muted)", fontFamily:"JetBrains Mono,monospace"}}>Response</span>
                    {consoleResponse && (
                      <span className={`response-status ${consoleResponse.status < 400 ? "ok" : "err"}`}>
                        {consoleResponse.status} {consoleResponse.status === 200 ? "OK" : "Error"}
                      </span>
                    )}
                  </div>
                  <pre style={{color: consoleLoading ? "var(--muted)" : "var(--text)", padding:"20px", fontFamily:"JetBrains Mono,monospace", fontSize:"12px", lineHeight:1.7, whiteSpace:"pre-wrap"}}>
                    {consoleLoading ? "Sending request..." : consoleResponse ? consoleResponse.body : "// Response will appear here"}
                  </pre>
                </div>
              </div>
            </section>
          )}

          {/* WEBHOOKS */}
          {activeSection === "webhooks" && (
            <section>
              <div className="section-tag">Webhooks</div>
              <div style={{display:"flex", justifyContent:"space-between", alignItems:"center", marginBottom:"20px"}}>
                <h2 className="section-title" style={{marginBottom:0}}>Webhook endpoints</h2>
                <button className="btn btn-primary" onClick={() => setShowCreateWebhook(true)}>Register webhook</button>
              </div>
              <p className="section-sub">Senti sends signed HTTPS POST requests to your endpoint when events occur.</p>

              {revealedWebhookSecret && (
                <div className="key-reveal" style={{marginBottom:"24px"}}>
                  <div className="key-reveal-warning">This signing secret will not be shown again. Copy it now.</div>
                  <div className="key-reveal-value">{revealedWebhookSecret}</div>
                  <button className="btn btn-ghost" style={{fontSize:"12px"}} onClick={() => copyCode(revealedWebhookSecret)}>Copy secret</button>
                  <button className="btn btn-ghost" style={{fontSize:"12px", marginLeft:"8px"}} onClick={() => setRevealedWebhookSecret(null)}>Dismiss</button>
                </div>
              )}

              {webhooksLoading ? (
                <p style={{color:"var(--muted)"}}>Loading webhook endpoints...</p>
              ) : webhooks.length === 0 ? (
                <div style={{border:"1px dashed var(--border)", borderRadius:"8px", padding:"30px", textAlign:"center", color:"var(--muted)"}}>
                  No webhook endpoints registered yet. Click "Register webhook" to add one.
                </div>
              ) : (
                <table className="keys-table" style={{marginBottom:"30px"}}>
                  <thead>
                    <tr>
                      <th>URL</th>
                      <th>Subscribed Events</th>
                      <th>Uptime Status</th>
                      <th>Failed Deliveries</th>
                      <th>Created</th>
                    </tr>
                  </thead>
                  <tbody>
                    {webhooks.map(w => (
                      <tr key={w.endpoint_id}>
                        <td style={{fontWeight:500, fontFamily:"JetBrains Mono", fontSize:"13px"}}>{w.url}</td>
                        <td>
                          <div style={{display:"flex", gap:"4px", flexWrap:"wrap"}}>
                            {w.events.map(ev => (
                              <span key={ev} className="tag teal">{ev}</span>
                            ))}
                          </div>
                        </td>
                        <td><span className={`key-status ${w.is_active ? "active" : "revoked"}`}>{w.is_active ? "Active" : "Disabled"}</span></td>
                        <td style={{fontFamily:"JetBrains Mono", fontSize:"13px"}}>{w.failure_count}</td>
                        <td style={{color:"var(--muted)", fontSize:"12px"}}>{new Date(w.created_at).toLocaleDateString()}</td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              )}

              <div style={{marginBottom:"24px"}}>
                <div style={{fontWeight:600, marginBottom:"10px", fontSize:"14px"}}>Signature verification</div>
                <p style={{color:"var(--muted)", fontSize:"13px", marginBottom:"12px"}}>
                  Every webhook includes a <code style={{color:"var(--teal)"}}>Senti-Signature</code> header containing a timestamp and hex payload signature. Verify it to guarantee authenticity.
                </p>
                <div className="code-block">
                  <div className="code-block-header">
                    <span className="code-block-lang">Senti-Signature header</span>
                  </div>
                  <pre><code>{`t=1749680000,v1=abc123...hexsig`}</code></pre>
                </div>
              </div>

              <div style={{marginBottom:"24px"}}>
                <div style={{fontWeight:600, marginBottom:"10px", fontSize:"14px"}}>Available events</div>
                {[
                  { event: "payment.success",    desc: "M-Pesa STK Push completed successfully" },
                  { event: "payment.failed",     desc: "M-Pesa payment declined or timed out" },
                  { event: "par.breach",         desc: "Portfolio at Risk (PAR) limit exceeded" },
                  { event: "rate.change",        desc: "CBK rate or regulatory threshold updated" },
                  { event: "approval.required",  desc: "Task awaiting multi-party signature" },
                ].map(e => (
                  <div key={e.event} className="service-row">
                    <code style={{fontFamily:"JetBrains Mono,monospace", fontSize:"13px", color:"var(--teal)"}}>{e.event}</code>
                    <span style={{color:"var(--muted)", fontSize:"13px"}}>{e.desc}</span>
                  </div>
                ))}
              </div>
            </section>
          )}

          {/* API KEYS */}
          {activeSection === "keys" && (
            <section>
              <div className="section-tag">Developer</div>
              <div style={{display:"flex", justifyContent:"space-between", alignItems:"center", marginBottom:"20px"}}>
                <h2 className="section-title" style={{marginBottom:0}}>API keys</h2>
                <button className="btn btn-primary" onClick={() => setShowCreateKey(true)}>Create key</button>
              </div>
              <p className="section-sub">Your secret keys carry full access. Never expose them client-side or in version control.</p>

              {revealedKey && (
                <div className="key-reveal" style={{marginBottom:"24px"}}>
                  <div className="key-reveal-warning">This key will not be shown again. Copy it now.</div>
                  <div className="key-reveal-value">{revealedKey}</div>
                  <button className="btn btn-ghost" style={{fontSize:"12px"}} onClick={() => copyCode(revealedKey)}>Copy key</button>
                  <button className="btn btn-ghost" style={{fontSize:"12px", marginLeft:"8px"}} onClick={() => setRevealedKey(null)}>Dismiss</button>
                </div>
              )}

              {keysLoading ? (
                <p style={{color:"var(--muted)"}}>Loading API keys...</p>
              ) : keys.length === 0 ? (
                <div style={{border:"1px dashed var(--border)", borderRadius:"8px", padding:"30px", textAlign:"center", color:"var(--muted)"}}>
                  No active keys found. Click "Create key" to generate one.
                </div>
              ) : (
                <table className="keys-table">
                  <thead>
                    <tr>
                      <th>Name</th>
                      <th>Key Prefix</th>
                      <th>Environment</th>
                      <th>Status</th>
                      <th>Created</th>
                      <th></th>
                    </tr>
                  </thead>
                  <tbody>
                    {keys.map(k => (
                      <tr key={k.key_id}>
                        <td style={{fontWeight:500}}>{k.name}</td>
                        <td><span className="key-prefix">{k.key_prefix}...</span></td>
                        <td><span className={`key-env ${k.environment}`}>{k.environment}</span></td>
                        <td><span className={`key-status ${k.is_active ? "active" : "revoked"}`}>{k.is_active ? "Active" : "Revoked"}</span></td>
                        <td style={{color:"var(--muted)", fontSize:"12px"}}>{new Date(k.created_at).toLocaleDateString()}</td>
                        <td>
                          {k.is_active && (
                            <button className="btn btn-ghost" style={{fontSize:"12px", color:"var(--red)", borderColor:"rgba(255,75,110,0.3)"}}
                                    onClick={() => revokeKey(k.key_id)}>Revoke</button>
                          )}
                        </td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              )}
            </section>
          )}

          {/* STATUS PAGE */}
          {activeSection === "status" && (
            <section>
              <div className="section-tag">System status</div>
              <h2 className="section-title">All systems operational</h2>

              <div className="status-header">
                <div className="status-dot" />
                <span className="status-label">All Senti services are running normally</span>
                <span style={{marginLeft:"auto", color:"var(--muted)", fontSize:"12px"}}>Updated just now</span>
              </div>

              {SERVICES.map(s => (
                <div key={s.name} className="service-row">
                  <div>
                    <div className="service-name">{s.name}</div>
                    <div className="service-latency">{s.latency} avg</div>
                  </div>
                  <div style={{display:"flex", alignItems:"center", gap:"16px"}}>
                    <div className="uptime-bar">
                      {Array.from({length: 30}, (_, i) => (
                        <div key={i} className="uptime-seg up" title={`Day ${i+1}`} />
                      ))}
                    </div>
                    <span style={{fontFamily:"JetBrains Mono,monospace", fontSize:"12px", color:"var(--teal)", minWidth:"48px"}}>{s.uptime}%</span>
                    <span style={{color:"var(--teal)", fontSize:"12px", fontWeight:600}}>Operational</span>
                  </div>
                </div>
              ))}
            </section>
          )}

        </div>
      </div>

      {/* CREATE KEY MODAL */}
      {showCreateKey && (
        <div className="modal-overlay" onClick={e => e.target === e.currentTarget && setShowCreateKey(false)}>
          <div className="modal">
            <h3 className="modal-title">Create API key</h3>
            <p className="modal-sub">The secret will be shown once. Store it securely.</p>
            <div className="form-field">
              <label className="form-label" htmlFor="dev-key-name">Key name</label>
              <input id="dev-key-name" className="form-input" placeholder="Production backend" value={newKeyName}
                     onChange={e => setNewKeyName(e.target.value)} />
            </div>
            <div className="form-field">
              <label className="form-label" htmlFor="dev-key-env">Environment</label>
              <select id="dev-key-env" className="form-input" value={newKeyEnv} onChange={e => setNewKeyEnv(e.target.value)}>
                <option value="production">Production</option>
                <option value="sandbox">Sandbox</option>
              </select>
            </div>
            <div className="form-actions">
              <button className="btn btn-ghost" onClick={() => setShowCreateKey(false)}>Cancel</button>
              <button className="btn btn-primary" onClick={createKey}>Create key</button>
            </div>
          </div>
        </div>
      )}

      {/* REGISTER WEBHOOK MODAL */}
      {showCreateWebhook && (
        <div className="modal-overlay" onClick={e => e.target === e.currentTarget && setShowCreateWebhook(false)}>
          <div className="modal">
            <h3 className="modal-title">Register Webhook</h3>
            <p className="modal-sub">Specify endpoint URL and subscribe to Senti events.</p>
            <div className="form-field">
              <label className="form-label" htmlFor="dev-webhook-url">Webhook URL</label>
              <input id="dev-webhook-url" className="form-input" placeholder="https://api.yourdomain.com/webhooks/senti" value={newWebhookUrl}
                     onChange={e => setNewWebhookUrl(e.target.value)} required />
            </div>
            <div className="form-field">
              <label className="form-label">Events to subscribe</label>
              <div style={{display:"flex", flexDirection:"column", gap:"8px", marginTop:"6px"}}>
                {["payment.success", "payment.failed", "par.breach", "rate.change", "approval.required"].map(ev => (
                  <label key={ev} style={{display:"flex", alignItems:"center", gap:"8px", fontSize:"13px", cursor:"pointer"}}>
                    <input type="checkbox" checked={newWebhookEvents.includes(ev)} onChange={() => toggleEventSelection(ev)} />
                    <span style={{fontFamily:"JetBrains Mono"}}>{ev}</span>
                  </label>
                ))}
              </div>
            </div>
            <div className="form-actions">
              <button className="btn btn-ghost" onClick={() => setShowCreateWebhook(false)}>Cancel</button>
              <button className="btn btn-primary" onClick={createWebhook}>Register</button>
            </div>
          </div>
        </div>
      )}
    </>
  );
}
