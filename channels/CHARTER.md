# CHARTER: channels/

**Scope:** Omnichannel expansion — USSD, Voice, and other delivery surfaces beyond what's already built (WhatsApp, Telegram, SMS, Slack, Teams, email all exist and work today).

**Existing sub-structure** (pre-scaffolded, no implementation yet): `api/`, `email/`, `portal/`, `push/`, `slack/`, `sms/`, `teams/`, `telegram/`, `ussd/`, `voice/`, `whatsapp/`. Several of these (`email/`, `slack/`, `sms/`, `teams/`, `telegram/`, `whatsapp/`) already have working implementations elsewhere (`core/api/src/integrations/`, `models/senti_ml/bots/`, `models/senti_ml/notifications/dispatcher.py`) — this folder should reference/consolidate those, not duplicate them. `ussd/` and `voice/` (with `voice/`'s own stt/tts/nlp/agents breakdown per the Part 3 notes) are the genuinely new channels.

**Canonical decision (Track 0):** low priority, demand-driven — USSD and Voice are the real new work here; the rest is consolidation of already-working channel code, not new capability.

**Backlog reference:** `SENTI_TODO.md`, Track 2 [Backend] #2 (Voice interface). Priority LOW-MEDIUM.

**Do not build here:** WhatsApp/Telegram/SMS/Slack/Teams/email sending logic (→ already built in `core/api/src/integrations/`, `models/senti_ml/bots/`, `models/senti_ml/notifications/`).
