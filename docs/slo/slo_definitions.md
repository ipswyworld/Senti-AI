# SLOs, SLIs, and Error Budgets

Every SLI below is a real PromQL query against metrics that already exist in
[`core/api/src/observability/metrics.rs`](../../core/api/src/observability/metrics.rs)
and are exposed at `GET /metrics` (`core/api/src/api/handlers/health.rs`'s
`metrics_handler`, wired via `prometheus::gather()`). Nothing here references a
metric that doesn't exist yet — where the right metric is missing, that's called
out explicitly under "Gaps," not silently assumed.

## How to read this doc

An **SLI** (Service Level Indicator) is a measured ratio (e.g. "% of requests
under 500ms"). An **SLO** (Service Level Objective) is the target for that ratio
over a rolling window (e.g. "99% over 30 days"). The **error budget** is
`1 - SLO` — the amount of "badness" allowed before the objective is breached
(e.g. a 99% SLO has a 1% error budget: roughly 7.2 hours of full downtime
equivalent per 30 days).

## 1. API availability

**SLI**: proportion of requests that did not return a 5xx.

```promql
sum(rate(senti_requests_total{status!~"5.."}[5m]))
/
sum(rate(senti_requests_total[5m]))
```

**SLO**: 99.5% over rolling 30 days.
**Error budget**: 0.5% → ~3.6 hours of full-outage-equivalent per 30 days.

## 2. API latency

**SLI**: proportion of requests completing under 1000ms, using the existing
`senti_request_duration_ms` histogram (buckets already include 1000.0 —
`metrics.rs:29` — so this is a real bucket, not an interpolated one).

```promql
sum(rate(senti_request_duration_ms_bucket{le="1000"}[5m]))
/
sum(rate(senti_request_duration_ms_count[5m]))
```

**SLO**: 95% of requests under 1000ms, over rolling 30 days.
**Error budget**: 5% of requests may exceed 1000ms.

P99 tracking (diagnostic, not a hard SLO — useful for catching a slow long
tail before it drags the 95% figure down):

```promql
histogram_quantile(0.99, sum(rate(senti_request_duration_ms_bucket[5m])) by (le, mode, intent))
```

## 3. Chat pipeline correctness (safety gate)

**SLI**: proportion of chat turns that did NOT trip a safety violation, using
`senti_safety_events_total{event_type}` (`metrics.rs:103-115`).

```promql
1 - (
  sum(rate(senti_safety_events_total{event_type="violation"}[5m]))
  /
  sum(rate(senti_requests_total{intent="chat"}[5m]))
)
```

**SLO**: this is tracked as a rate, not bounded by a target the way latency is —
a rising violation rate is itself the alert signal (see "Alerting" below), since
"how many safety violations are acceptable" isn't a number to target, it's a
number to watch trend toward zero.

## 4. Auth availability

**SLI**: proportion of auth attempts that succeed, using
`senti_auth_events_total{event, tier}` (`metrics.rs:135-147`).

```promql
sum(rate(senti_auth_events_total{event="login_success"}[5m]))
/
sum(rate(senti_auth_events_total{event=~"login_success|login_failure"}[5m]))
```

**SLO**: 99% over rolling 7 days. A wider dip than expected here is a stronger
signal of an actual outage than of legitimate bad-password attempts, since
`AUTH_EVENTS` is a system metric, not a per-user one — a spike in aggregate
failure rate across all users at once is what matters.

## 5. Real-time (WebSocket) availability

**SLI**: `senti_websocket_connections_active` (`metrics.rs:165-176`) staying
non-zero when the platform otherwise reports healthy. This is a liveness gauge,
not a ratio — track it as "did active connections drop to 0 and stay there
while /health reported ok" (a real bug: connections silently dying without the
gauge reflecting a dependency outage) rather than a percentage.

**SLO**: no sustained (>2 min) drop to zero outside of a genuine zero-traffic
period. Alert on `senti_websocket_connections_active == 0 for 2m` correlated
with `senti_requests_total` still showing non-zero traffic (proves it's a WS
bug, not just quiet traffic).

## 6. ML worker availability

**SLI**: `senti_ml_calls_total{worker, status}` (`metrics.rs:72-84`) success
ratio, per worker (llm_worker, embedding_worker, rlm_worker, etc. — the real
worker names from `docker-compose.yml`).

```promql
sum(rate(senti_ml_calls_total{status="ok"}[5m])) by (worker)
/
sum(rate(senti_ml_calls_total[5m])) by (worker)
```

**SLO**: 98% over rolling 24 hours, per worker — set slightly lower than API
availability since ML workers are a real external-process dependency
(`docker-compose.yml`'s `ollama`-backed workers) with more inherent variance
than the core API path.

## Alerting: burn-rate, not raw threshold

A raw "SLI dropped below X" alert either fires too often (noisy at short
windows) or too late (a slow burn over hours goes unnoticed on a 30-day window).
The standard fix — multi-window burn-rate alerting — applies directly to the
availability SLI above:

- **Fast burn** (page immediately): error rate high enough that this SLO's error
  budget would fully exhaust in <2 hours if sustained. Concretely: 5m error rate
  ≥ 14.4× the SLO's error budget rate, sustained for 5 minutes AND corroborated
  by a 1h window at the same multiplier — this is the standard two-window
  pattern (Google SRE workbook), preventing a single 5-minute blip from paging.
- **Slow burn** (ticket, not page): error rate elevated enough to exhaust the
  budget in ~1-6 days — worth investigating before it becomes urgent, not worth
  waking anyone up.

This repo does not yet have an Alertmanager/rule-file wiring these PromQL
expressions into actual pages — that's the concrete next step once this doc is
adopted (see Gaps).

## Gaps (honest, not hidden)

- **No payment-rail-specific SLI**: `resilience.rs`'s circuit breakers
  (M-Pesa/MoMo/Airtel, this session) give qualitative resilience (fail fast,
  self-heal after 60s) but there's no Prometheus counter/histogram tracking
  payment success rate or latency specifically — `senti_requests_total` covers
  the HTTP layer generically, but a dedicated `senti_payment_calls_total{rail,
  status}` counter (same shape as `ML_CALLS`) would give a real payment-specific
  SLI. Not built in this pass; flagged as the most valuable next metric to add.
- **Alertmanager rule files: built** (Phase 2, infra roadmap) —
  `infrastructure/prometheus/rules/senti_slo_alerts.yml` turns this doc's PromQL
  into real firing alerts (fast/slow burn-rate pairs, latency, auth
  availability, Kafka DLQ writes), `senti_slo_recording_rules.yml` gives
  attainment/error-budget-remaining a real, dashboardable named series, and
  `infrastructure/alertmanager/alertmanager.yml` routes by severity
  (page/ticket) with real inhibition logic. `prometheus`/`alertmanager` are
  now real services in `docker-compose.yml`. **Still open**: the
  Alertmanager receivers' webhook URLs are placeholders — real delivery
  needs a real Slack/PagerDuty/webhook URL from whoever owns the paging
  tool, per `docs/runbooks/oncall_and_postmortems.md`'s own stated gap.
- **No historical baseline** — these SLO targets (99.5%, 95% <1s, etc.) are
  reasonable starting points for a platform this stage, not derived from
  measured historical performance (no time-series history was available to
  analyze in this pass). Revisit after 30 days of real production traffic and
  tighten or loosen based on what's actually achievable.
