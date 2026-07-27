# On-Call and Postmortem Process

Grounded in the real `incidents` table (`migrations/20250100000018_incidents.sql`)
and Control Centre's incident-management surface (`admin.rs`'s incident
handlers, `Incidents.tsx`) — not a generic template. This doc defines the
*process* around that existing schema; it does not require new tables to be
useful today, though one real gap is called out at the end.

## Severity definitions

The `incidents.severity` column already models P0–P3 (`incidents.sql:7`). This
section gives those codes real, actionable meaning tied to the SLOs in
[`docs/slo/slo_definitions.md`](../slo/slo_definitions.md):

| Severity | Meaning | Example | Response |
|---|---|---|---|
| **P0** | Full outage or data-integrity risk. Error-budget-burning at "fast burn" rate (§ Alerting, slo_definitions.md). | API down, Postgres unreachable, a payment double-fired. | Page immediately, all hands, live incident channel. |
| **P1** | Major degradation, not full outage. | Redis down (platform degrades per health.rs, doesn't crash), one ML worker down. | Page on-call, work it now, no live-incident ceremony required unless it escalates. |
| **P2** | Limited-scope issue, workaround exists. | One Control Centre page broken, a non-critical background job failing. | Ticket, on-call triages within business hours. |
| **P3** | Cosmetic/low-impact. | UI polish bug, a stale label. | Ticket, no on-call involvement. |

## On-call rotation

This repo has no scheduling tool wired in (no PagerDuty/Opsgenie integration
found) — the rotation itself is an org process, not code. What this doc fixes
is the **handoff contract**, so rotation can run on any scheduling tool without
losing consistency:

1. **Primary on-call** owns triage and initial response for P0/P1 within their
   shift. **Secondary** is the escalation path if primary doesn't ack within 15
   minutes (P0) / 30 minutes (P1).
2. **Handoff checklist** (start of each shift): review open `incidents` rows
   (`status IN ('open','acknowledged','investigating')` — the same filter
   `workspace.rs`'s incident-count query already uses), confirm no P0/P1 is
   unowned, skim the last 24h of `audit_log` for anomalies if anything looks
   off.
3. **Escalation path**: primary → secondary → engineering lead. Defined by
   whoever owns the paging tool, not this repo — this doc's job is to state
   *when* to escalate (ack timeouts above), not *how* the page is routed.

## Incident lifecycle (maps directly onto `incidents.status`)

```
open → acknowledged → investigating → resolved
```

1. **open**: created (manually, or in future by an alert-to-incident
   integration — not built yet, see Gaps). `created_by` and `severity` set
   immediately; `affected_services` filled in as known.
2. **acknowledged**: on-call has seen it and is engaged.
   `acknowledged_at` timestamped.
3. **investigating**: active work. Append findings to `timeline` (JSONB array
   — already structured for exactly this) as they're discovered, not just at
   the end — a real-time timeline is what makes the postmortem accurate later
   instead of reconstructed from memory.
4. **resolved**: `resolved_at` timestamped. For P0/P1, resolution triggers the
   postmortem process below within 2 business days while details are fresh.

## Postmortem process (P0/P1 only — P2/P3 don't need this ceremony)

**Blameless by default.** The point is to find the systemic gap (missing
timeout, missing idempotency key, unmonitored dependency — the exact kind of
gap this session's resilience-hardening pass has been closing one by one), not
to find who to blame. A postmortem that reads as blame-assignment produces
defensive answers, not honest ones.

**Structure** (write it as a document, store the finished write-up wherever
this org keeps engineering docs — this repo doesn't currently have a dedicated
postmortems table, see Gaps):

1. **Summary** — one paragraph: what broke, for how long, who/what was
   affected. Written for someone who wasn't in the incident channel.
2. **Timeline** — pull directly from `incidents.timeline` (already
   structured JSONB, already timestamped) rather than reconstructing from
   memory. This is the concrete reason to keep the timeline column populated
   live during investigating, not backfilled after.
3. **Root cause** — the actual mechanism, not just "X was down." E.g. not
   "M-Pesa was slow," but "no timeout on the STK-push call meant a slow
   upstream held a connection open indefinitely, exhausting the pool" (the
   exact class of bug `core/src/resilience.rs` was built to close this
   session).
4. **Impact** — quantified against the SLOs: how much error budget did this
   burn (see slo_definitions.md's burn-rate math), how many requests/users
   affected, any real financial impact (e.g. a double-charge from a missing
   idempotency key — the exact class of bug `idempotency.rs` was built to
   close this session).
5. **What went well / what didn't** — honest, specific. "Circuit breaker
   opened and stopped cascading failure" is a real thing to credit if it
   happened; "no one noticed for 20 minutes because there's no alert on this
   metric" is a real thing to flag.
6. **Action items** — concrete, owned, dated. Not "improve monitoring" —
   "add `senti_payment_calls_total` counter (see slo_definitions.md's Gaps
   section) and wire an alert on it, owner: X, by: Y." Track these as real
   tracked follow-up work (this session's own `TaskCreate`/`TaskUpdate`
   pattern for tracked backlog items is one concrete way to do that within
   this project).

## Gaps (honest, not hidden)

- **No dedicated postmortems table** — `incidents.timeline` (JSONB) can hold a
  postmortem inline, but there's no first-class "postmortem document" entity
  separate from the incident row itself (no `postmortems` table, no doc-link
  field). Workable today by writing the postmortem into `timeline` or an
  external doc linked from `incidents.description`; a dedicated table/field is
  the natural next step if postmortem volume grows enough to want to query
  across them (e.g. "how many postmortems this quarter cited a missing
  timeout").
- **No alert-to-incident automation** — incidents are created manually today
  (or via whatever internal process already exists); there's no code path that
  turns a Prometheus alert (per `docs/slo/slo_definitions.md`'s burn-rate
  alerting) into an `incidents` row automatically. Worth building once
  Alertmanager rules exist for the SLOs.
- **No paging-tool integration** — the rotation/escalation contract above is
  written to be tool-agnostic on purpose, since no PagerDuty/Opsgenie/similar
  integration exists in this codebase to wire against.
