# Governance & DevOps — Consolidated

Per Phase 7: most of this checklist is already real and just needed
consolidating into one reference rather than being scattered across
individual PRs/comments. This doc is that reference.

## Real, already built

- **CI/CD** — `.github/workflows/ci.yml`: security gate (secret scan,
  Rust/Python/Node dependency scan, Semgrep SAST, Trivy container scan +
  SBOM generation as of Phase 3) → build (per-service Docker images,
  SLSA provenance) → test (Rust + Python + integration smoke tests) →
  staged/production deploy. A genuinely complete pipeline, not a partial
  scaffold.
- **Deployment strategies** — two real strategies as of this phase:
  - **Blue-green** (`scripts/deploy/blue_green_deploy.sh`) — full-cutover
    switch between two slots, with automated health-check-gated rollback.
  - **Canary** (`scripts/deploy/canary_deploy.sh`, new this phase) —
    percentage-ramped rollout (10/25/50/100%) with a soak period and live
    health check at each step, for lower-risk changes where gradual
    exposure matters more than deploy speed. Both write to the same
    `security_events` deployment-history table, so either strategy's
    history is queryable the same way.
  - **Known gap, stated honestly**: neither script's traffic control is
    currently live-wired into nginx's real per-service routing (see the
    canary script's own header comment and the spawned follow-up task) —
    the slot lifecycle (start/health-check/rollback) is real; the
    traffic-percentage effect needs one nginx location-block change to
    become fully live.
- **Feature flags** — `core/api/src/feature_flags.rs`: real
  `global_feature_flags` table, deterministic hash-bucket rollout-percent
  evaluation, tenant/tier overrides, admin CRUD in `api/admin.rs`.
- **Infrastructure as Code** — `infrastructure/terraform/`: real
  multi-cloud provider modules (AWS/GCP/Azure/Oracle/DigitalOcean/
  Hetzner), a cloud-agnostic Kubernetes module, and (as of Phase 3) a
  real Cloud Armor WAF policy resource replacing what used to be a manual
  `gcloud` step.

## Real remaining gap, closed this phase

**Canary deployments** — previously the only deployment strategy was
blue-green (all-or-nothing traffic cutover). Canary now exists as a
second, complementary strategy for changes where gradual rollout is
worth the extra deploy time — see above.

## DESIGN-ONLY: DDD / Event Sourcing / CQRS retrofits

**Not building these as wholesale architectural patterns.** The checklist
item is real, but retrofitting Domain-Driven Design tactical patterns,
event sourcing, or CQRS onto the existing codebase wholesale would be a
large, risky rewrite chasing a pattern for its own sake, not a response to
a concrete problem.

**What's already real and DDD-adjacent, without the formal label**:
- Module boundaries in `core/api`/`core/src` already separate domains
  (ledger, fee, compliance, markets) — the organizational benefit DDD's
  bounded-context concept aims for is already present structurally, see
  `docs/architecture/service_boundaries.md`.
- The Saga pattern (`core/src/transaction_manager/mod.rs`) already gives
  event-sourcing-*adjacent* capability exactly where it's actually needed
  — multi-step financial transactions with compensation — without paying
  the cost (audit-log-as-source-of-truth, event replay infrastructure,
  eventual-consistency handling) of full event sourcing everywhere.
- Kafka (`kafka/topics.rs`) already gives CQRS-*adjacent* separation for
  the specific things it's used for (write happens, event published, a
  separate consumer builds a read-optimized view — exactly what the
  Phase 2 analytics/DLQ work does).

**Trigger for going further**: a specific bounded context with a real,
demonstrated need — heavy audit/compliance requirements needing a full
replayable event log (beyond what audit_log + Kafka already give), or a
read/write load profile skewed enough that a dedicated read-model store
would measurably help (beyond what the existing materialized-views work,
Phase 1, already covers for the current hot paths). Retrofit that one
context deliberately when the need is concrete, not the whole codebase
speculatively.
