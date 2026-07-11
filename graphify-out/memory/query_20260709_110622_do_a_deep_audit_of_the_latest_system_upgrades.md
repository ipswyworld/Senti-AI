---
type: "query"
date: "2026-07-09T11:06:22.037981+00:00"
question: "do a deep audit of the latest system upgrades"
contributor: "graphify"
---

# Q: do a deep audit of the latest system upgrades

## Answer

# Senti AI V2 — Deep Upgrade Audit Report

This report performs a comprehensive, deep audit of the recent commits (`45d1e27d`, `f2cbf689`, `f8d333f7`, and `292d8caf`) that implement the remaining items of Track 2, Track 3, and Wave 5 & 6.

---

## 1. GCP Production Infrastructure (Terraform & GKE Ingress)

The infrastructure block has transitioned from **AWS-only** to a fully-configured **GCP production layout** matching the monorepo's architectural design.

### 1.1 Terraform Infrastructure (`infrastructure/terraform/providers/gcp/main.tf`)
- **VPC Subnets:** Sets up private networking (`senti-vpc`) with dedicated secondary IP ranges for Kubernetes Pods (`10.20.0.0/16`) and Services (`10.30.0.0/20`), ensuring databases and worker services have no public internet exposure.
- **GKE Cluster & Node Pools:**
  - `senti-critical`: 3 nodes (min 2, max 6) using `e2-standard-4` machines for the Axum control plane.
  - `senti-workers`: 2 nodes (min 1, max 8) using `e2-standard-8` machines for standard Python worker agents.
  - `senti-gpu`: Scaled to 0 by default (max 2) using `n1-standard-4` nodes with `nvidia-tesla-t4` accelerators for high-performance ML workloads (Tainted with `NO_SCHEDULE`).
- **Workload Identity:** Maps GKE service accounts to GCP IAM roles securely, bypassing static access keys.
- **Cloud SQL PostgreSQL HA:** Configures Postgres 16 instances with private IP configurations and automatic point-in-time recovery backups (Multi-AZ / Regional replication).
- **Memorystore Redis HA:** Standard HA Redis instances with TLS transit encryption and `AUTH` enabled.
- **KMS & Storage Security:** Generates KMS Key Rings and Auto-Rotated Keys (every 90 days) to encrypt document storage buckets (`senti-documents-*`).

### 1.2 Kubernetes & Istio Service Mesh Hardening
- **GKE Ingress (`gke-ingress.yaml`):** Configures Google Managed Certificate ingress with custom SSL rules.
- **Strict Mutual TLS (`peer-authentication.yaml`):** Sets up strict peer authentication across the `senti` namespace:
  ```yaml
  spec:
    mtls:
      mode: STRICT
  ```
- **Istio Destination Rules (`destination-rules.yaml`):** Forces `ISTIO_MUTUAL` TLS for all internal microservices (`control-plane`, `node-registry`, `formula-registry`, `agent-runtime`, etc.).

---

## 2. Pluggable Secrets Manager (HashiCorp Vault)

To resolve secrets-manager lock-in, `core/api/src/integrations/secrets.rs` has been refactored into an abstract trait model:

```rust
#[async_trait::async_trait]
pub trait SecretsBackend: Send + Sync {
    async fn fetch(&self, secret_name: &str) -> Option<String>;
    async fn store(&self, secret_name: &str, value: &str) -> bool;
}
```

### 2.1 Backend Options:
1. **Google Secret Manager (`GcpSecretManagerBackend`):** Authenticates via internal GCP metadata token service.
2. **HashiCorp Vault (`VaultBackend`):** Communicates with the KV v2 secrets engine HTTP API using `X-Vault-Token` authentication (configurable via `VAULT_ADDR`, `VAULT_TOKEN`, and `VAULT_MOUNT_PATH`).
3. **Local/Dev:** Fallback to caching in memory and un-prefixed environment variables.
*Plugging behavior is controlled via the `SECRETS_BACKEND` environment variable (`gcp` vs `vault` vs `local`).*

---

## 3. Onboarding Access Enforcement (`can_onboard`)

Previously, `canOnboard` was a non-persisted TypeScript-only attribute in the frontend. This update adds real server-side gatekeeping and DB persistence.

### 3.1 Persistence Migration (`20250101000042_can_onboard.sql`)
- Extends the onboarding-capable roles from 5 roles to 34 roles (superadmin, founder, CEO, CFO, CIO, CTO, CISO, CLO, CMO, CRO, etc. and all roles with `_director` suffix).
- Adds the `can_onboard` boolean column to the `platform_roles` database table.

### 3.2 Server-Side Gatekeeping (`core/api/src/api/team.rs`)
- In `invite_member`, the server validates the incoming `role_keys` of the new invitee:
  ```rust
  let non_onboardable: Vec<String> = sqlx::query!(
      "SELECT role_key FROM platform_roles WHERE role_key = ANY($1) AND can_onboard = FALSE",
      &req.role_keys,
  ).fetch_all(db)...
  ```
- If any requested role is not onboarding-capable, the invite is blocked with a `403 Forbidden` response (`role_not_onboarding_capable`), preventing direct API invitation bypass.

---

## 4. Control Centre UI Overhaul (WCAG AA & Accessibility)

A complete UX refactoring pass was done on the React frontend to fix accessibility issues and light-mode contrast bugs:

### 4.1 Accessibility & Theme Contrast
- **Muted Text Contrast:** Increased `--text-muted` (`Dim Channel` token) from `#3A5570` to `#6B8AA8` to clear the WCAG AA 4.5:1 floor against a dark background.
- **Light Theme Foreground Safe-Contrast:** Saturated status/accent colors (blue/green/amber/red) were failing WCAG AA on light backgrounds. Deepened text-specific CSS variables were added for light mode:
  - Blue: `#2A5CCC` (5.19:1)
  - Green: `#007A55` (4.64:1)
  - Amber: `#8A5C00` (5.03:1)
  - Red: `#C81E42` (4.88:1)
- **Solid Accent Contrast:** Replaced white text sitting directly on solid fills with a theme-independent dark ink (`--ink-on-accent` `#030810`), raising contrast ratios to 5.4:1+.
- **Interactive Helpers:** Added keyboard navigation and ARIA attribute support to the `CommandPalette`, required-reason confirmations to critical action buttons, and a toast feedback stack (`ToastStack.tsx`).
- **Approvals Fix:** Resolved a bug in the Approvals maker-checker flow that was causing backend validation failures.
- **Dead Code Cleanup:** Deleted unused layout containers (`ControlPanel.tsx` and `DashboardLayout.tsx`).

---

## 5. Multi-Region Data Residency Foundations

- **Database Tagging (`20250101000043_tenant_data_residency.sql`):** Adds a `data_residency_region` text column to the `tenants` table, defaulting existing tenants to `africa_east` (Kenya).
- **Geography Truth Lookup:** Wired into `core/api/src/api/handlers/auth.rs::business_register`. On registration, the tenant's region is set by calling `senti_geography_truth::lookup(&req.country_code)`, defaulting to `africa_east` if country lookup fails.
- **Multi-Region DB Failovers:** GCP Terraform provisions a secondary regional database read replica (`postgres_secondary`) which is promotable to primary once regional proxy/routing middleware is established.

---

## 6. Complete Agent Personas & Shujaa Training

- **300+ Agent Toml Profiles:** Every agent is configured with concrete `.toml` metadata profiles containing keys, descriptions, risk levels, and specific tool allow-lists.
- **40+ Sector Knowledge Bases:** Provisioned domain-specific folders inside `intelligence/domain_intelligence/` (e.g. `aml`, `taxation`, `lending`, `compliance`, `banking`, `accounting`) containing `knowledge_base.py` files with specific rule parsing, validation checks, and data queries.
- **Agent Override Design (`OVERRIDE_LAYER_DESIGN.md`):** Outlines the partial-patch override system to allow custom system prompts and tools per tenant/deployment without changing shared base configurations.

---

## 7. Operational & Build Caveats

- **Rust Compile Status:** Run checks (`cargo check`) currently fail in environments without active database access. 
  - **Reason:** SQLx compile-time query verification requires a running Postgres instance, or a fresh offline metadata cache.
  - **Resolution:** Start the Postgres docker container (once Docker Daemon is active) and run `cargo sqlx prepare` to rebuild the `.sqlx/` query cache.
