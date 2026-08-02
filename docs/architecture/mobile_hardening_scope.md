# Mobile App Hardening — Scoped, Not Yet Built

## Why this is a doc, not code

The Phase 3 security checklist includes code obfuscation, runtime
anti-tampering, anti-hooking (anti-Frida), root/jailbreak detection, and
certificate pinning. These are real, standard mobile-security controls —
but they only matter once there's an attacker-controlled binary in the
field to protect. Checked directly against the real state of both mobile
apps (`apps/mobile/personal`, `apps/mobile/business`):

- Neither `package.json` has any hardening dependency installed
  (`react-native-ssl-pinning`, `jail-monkey`, `react-native-obfuscating-transformer`,
  or equivalent) — confirmed by direct grep, not assumed.
- Both are React Native apps still under active feature development (see
  tasks #231-#235, #248-#249 — mobile parity/offline-sync work, not a
  release candidate).
- No App Store / Play Store listing exists yet for either app.

Building certificate pinning or anti-tampering against an app that isn't
shipping yet means tuning it blind — no real MITM-proxy testing against a
production API surface, no real signing/release-build pipeline to attach
anti-tampering checks to, no App Store review cycle to validate obfuscation
doesn't break something reviewers can't see. This is a case where the
project's own established discipline (`docs/architecture/sharding_strategy.md`,
this plan's Phase 3/5 DESIGN-ONLY items) applies: document the trigger
condition, don't build against a hypothetical deployment.

## Trigger condition

Start this work when either mobile app has a real release-candidate build
going through App Store Connect / Google Play Console review — that's the
point a signing pipeline and a stable API contract both exist to harden
against.

## What to build, when triggered

In priority order (highest real-world payoff first for a fintech-adjacent
app handling M-Pesa/bank credentials and personal financial data):

1. **Certificate pinning** — pin `api.senti.ai`'s certificate (or its CA)
   in both apps via `react-native-ssl-pinning` or platform-native
   `NSURLSession`/`OkHttp` pinning. Highest priority: without this, any
   MITM-capable network position (compromised Wi-Fi, malicious VPN,
   rogue CA) can intercept and modify every request, including the
   M-Pesa/bank webhook flows already hardened server-side
   (`core/api/src/api/handlers/momo.rs` signature verification is
   pointless if the client-server channel itself isn't pinned).
2. **Root/jailbreak detection** (`jail-monkey` or equivalent) — soft
   warning, not a hard block, consistent with not locking legitimate users
   out of their own rooted device; used to gate the highest-risk flows
   (loan disbursement, large transfers) behind an extra confirmation step
   rather than refusing service outright.
3. **Code obfuscation** — Hermes bytecode (React Native's default JS
   engine since 0.70+) already provides a meaningful baseline over raw JS
   bundling; verify Hermes is actually enabled in both apps' release
   config before reaching for a dedicated obfuscation tool on top of it.
4. **Anti-tampering / anti-hooking** (Frida detection, signature
   verification at runtime) — lowest priority of the four; real attacker
   payoff here is proportional to how much high-value logic lives
   client-side, and Senti's business logic (ledger, tax, compliance,
   fee calculation) already lives server-side per this codebase's
   established architecture — the client is a thin renderer, which is
   itself the strongest anti-tampering property this class of control
   competes with.

## Explicitly not in scope even at trigger time

- **White-box cryptography** — no client-side secret key material exists
  to protect (auth is bearer-token/session based against the real
  backend, not embedded API keys); see
  `docs/architecture/hardware_security_design_only.md` for the full
  DESIGN-ONLY rationale shared with HSM/TEE/secure-boot.
