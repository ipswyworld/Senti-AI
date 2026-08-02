# Zero Trust Networking — The Real, Applied Pattern

This documents what's actually deployed, as three real, complementary
layers — not a design aspiration. Formalized here per Phase 4 of
`nested-swimming-milner.md` so "should a new namespace/service follow
this pattern" has one real reference to check against, instead of
reverse-engineering it from separate Terraform/Istio files each time.

## Layer 1 — L3/L4 default-deny (Kubernetes NetworkPolicy)

`infrastructure/terraform/modules/kubernetes/main.tf`:
`kubernetes_network_policy.default_deny` (ingress) and
`kubernetes_network_policy.default_deny_egress` (egress), both gated by
`var.enable_network_policy`.

- **Ingress**: deny all, except intra-namespace traffic (`senti` pods can
  reach each other; nothing else can reach them by default).
- **Egress**: deny all, except DNS (port 53), intra-namespace, and
  standard web ports (80/443) to anywhere *except* the cloud metadata
  server (`169.254.169.254/32` — blocks the classic SSRF/credential-theft
  target outright).

This is coarse but foundational: it closes the two highest-value generic
attack paths (lateral movement across namespaces, metadata-server SSRF)
with zero per-service configuration. Its own known limit — IP/CIDR
matching can't express "only `api.safaricom.co.ke`" — is what Layer 2
exists to close.

## Layer 2 — L7 per-domain egress allowlist (Istio ServiceEntry + Sidecar)

`infrastructure/istio/service-entries.yaml` declares every external
domain a real integration in this codebase actually calls — grepped
directly out of source, not guessed: Safaricom Daraja (M-Pesa), MTN MoMo,
KCB Buni (Open Banking), Twelve Data (market data), Google APIs (KMS,
Storage, Secret Manager, OIDC), WhatsApp Graph API, Telegram, Slack, and
Hugging Face Hub (ml-worker's model-weight downloads).

`infrastructure/istio/sidecar-egress.yaml` is what actually enforces it:
`outboundTrafficPolicy.mode: REGISTRY_ONLY` means a sidecar-injected pod
can reach in-mesh services and *only* the domains registered above —
everything else is rejected at the sidecar. Without this Sidecar
resource, ServiceEntries are additive registrations on top of still-open
general internet egress (Istio's default is `ALLOW_ANY`), not a real
allowlist — this is the fail-closed switch.

**Operational contract**: adding a new external integration requires
adding its domain to `service-entries.yaml` in the same change. Forgetting
this shows up immediately as a broken integration (connection refused at
the sidecar) — a loud, obvious failure, not a silent security gap. This
is the intended trade: safety over convenience.

## Layer 3 — mTLS (Istio PeerAuthentication)

`infrastructure/istio/peer-authentication.yaml`: `STRICT` mode mesh-wide —
rejects plaintext connections between any two mesh members. Runs
alongside (not instead of) the application-level PKI (Track 1's rotated
CA + per-service certs) — two independent layers of transport
authentication, not a duplicate.

## Applying this pattern to a new namespace or service

1. New namespace: set `enable_network_policy = true` (or inherit the
   module default) — Layer 1 applies automatically via the same
   Terraform module.
2. New external integration: add its real domain(s) to
   `service-entries.yaml` — verify the domain by grepping the actual
   client code/config for it, the same discipline used to build the
   current list, not by assumption.
3. New in-mesh service: no action needed for mTLS — `PeerAuthentication`
   is namespace-wide, not per-service.

## What this does NOT cover (explicitly, so it isn't assumed to)

- **DDoS / WAF**: handled at Layer 0, before traffic reaches the mesh —
  see `google_compute_security_policy.senti_waf` in
  `infrastructure/terraform/providers/gcp/main.tf` (Phase 3), attached via
  `infrastructure/kubernetes/gke-ingress.yaml`'s BackendConfig.
- **The ML/Python docker-compose services** (`docker-compose.yml`) are a
  separate deployment path from the K8s `senti` namespace and are not
  covered by these Istio resources — this doc's Layer 2/3 apply only to
  what's actually deployed to GKE via `infrastructure/kubernetes/`.
