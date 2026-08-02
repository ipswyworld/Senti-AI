# Hardware-Rooted Security — DESIGN-ONLY

Per this project's established discipline (see
`docs/architecture/sharding_strategy.md` for the precedent): these controls
are documented with explicit trigger conditions, not built speculatively.
Each protects against a threat model Senti isn't actually in yet. Building
any of them now would be scaffolding with nowhere real to plug into —
worse than not building them, because it would look load-bearing without
being load-bearing.

## What's already real (so this doc doesn't re-litigate it)

Senti already has real cryptographic infrastructure: envelope encryption
at rest, TLS in transit, mTLS between services (`infrastructure/istio/`),
a real PKI hierarchy with rotation (Track 1/Track 3), Cloud KMS-backed key
management (`google_kms_crypto_key.senti` in
`infrastructure/terraform/providers/gcp/main.tf`), and Secret Manager for
runtime secrets. This doc is only about the hardware-attestation layer on
top of that — HSM, TPM, TEE, secure boot, remote attestation, white-box
crypto — none of which currently protects anything Senti doesn't already
protect a different way.

## HSM (Hardware Security Module)

**What it would add**: private keys that never leave tamper-resistant
hardware, vs. today's KMS-managed keys (software-protected, cloud-provider
custody).

**Trigger**: a real compliance requirement mandating hardware-backed key
custody (some payment-network certifications, some banking regulator
requirements for a full banking license rather than a payment-facilitator
relationship), or a proven key-exfiltration threat model that Cloud KMS's
software protection genuinely doesn't cover. Not triggered by "more
security is always better" — Cloud KMS already meets FIPS 140-2 Level 3
for the operations that matter today.

## TPM / Secure Boot / Binary Hardening

**What it would add**: verified boot chain and tamper-evidence for a
specific physical or virtual machine Senti controls.

**Trigger**: Senti shipping its own hardware (a branch POS terminal, a
dedicated appliance) or needing to prove a specific cloud VM hasn't been
tampered with at the hypervisor level. Senti today runs on standard cloud
VMs/GKE nodes with no custom hardware and no scenario where "prove this
specific server booted a specific unmodified kernel" is a real
requirement — the threat model this defends against (a compromised
hypervisor or physical attacker with node access) is out of scope for a
managed-cloud deployment.

## TEE (Trusted Execution Environment / Confidential Computing)

**What it would add**: computation that stays encrypted even from the
cloud provider's own privileged access (e.g. GCP Confidential VMs, AWS
Nitro Enclaves) — protects against an insider-at-the-cloud-provider threat
model.

**Trigger**: processing data under a contract or regulation that
specifically requires "not even the cloud provider can read this" (some
government/defense workloads, some multi-party computation scenarios).
Senti's current data-protection model (envelope encryption + RLS +
tenant isolation) assumes a trusted cloud provider, consistent with every
other SaaS platform at this stage — revisit only if a specific customer
contract requires confidential computing.

## Remote Attestation

**What it would add**: cryptographic proof to a remote party that a
specific piece of code, unmodified, is what's actually running.

**Trigger**: only meaningful once TEE or TPM-based secure boot exists to
attest to (see above) — this is a capability built on top of those, not
independently useful. No standalone trigger; inherits theirs.

## White-Box Cryptography

**What it would add**: cryptographic operations that stay secure even
when an attacker has full access to the executing binary and can inspect
memory during the operation (obfuscated key material embedded in code).

**Trigger**: a client-side secret that must remain confidential even
against a user with full access to their own device/app binary — e.g. a
DRM key embedded in a mobile app. Checked directly: Senti's client apps
hold no embedded API keys or secret credentials (auth is bearer-token/
session-based against the real backend per
`docs/architecture/mobile_hardening_scope.md`), so there is no secret
white-box crypto would actually be protecting today.

## Summary table

| Control | Real trigger exists today? | Revisit when |
|---|---|---|
| HSM | No | Hardware-backed-custody compliance requirement or proven KMS-exfiltration threat |
| TPM / Secure Boot | No | Senti ships its own hardware/appliance |
| TEE / Confidential Computing | No | A contract requires "not even the cloud provider can read this" |
| Remote Attestation | No | Only after TEE/TPM exists to attest to |
| White-box Crypto | No | A client app embeds a secret that must survive full binary access |
