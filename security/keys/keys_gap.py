# security/keys/keys_gap.py
#
# PARTIALLY FIXED (Final Remediation Part 5, 2026-07-17): real key
# INVENTORY now exists - GET /api/v2/security/keys/inventory
# (core/api/src/security_center.rs::key_inventory) confirms a tenant has
# an active, working DEK (via a real encrypt/decrypt roundtrip) without
# ever exposing key material. Rotation-scheduling UI/API is still a real,
# honest gap: envelope_encryption.rs's DEK is deterministically derived
# via HKDF(master_key, tenant_id, fixed info string), so there is no way
# to produce a genuinely different key without adding HKDF-info
# versioning to EnvelopeEncryption itself - a correctness-sensitive
# change to the encryption core not attempted without a compiler
# available to verify it. Building a "rotate" button that doesn't
# actually change the key would be dishonest, so it wasn't built.
#
# Layer 13 (historical): was an empty pre-scaffolded folder. Real, honest gap -
# security/CHARTER.md is explicit this is the "ongoing key-management
# *product* surface," distinct from Track 1's PKI certificate ROTATION
# work (operational/DevOps, already done - task #32). Confirmed directly:
# no key-management product surface (key lifecycle visibility, rotation
# scheduling UI/API, per-tenant key inventory) exists - only the
# operational rotation script/process from Track 1.

REAL_ADJACENT_WORK = "Track 1 #32: PKI hierarchy revocation/rotation (operational, already done - not this folder's scope)"

REAL_GAP = (
    "No key-management product surface exists - no key lifecycle "
    "visibility, no rotation-scheduling UI/API, no per-tenant key "
    "inventory. Track 1's PKI rotation is a real, separate, already-done "
    "operational process, not a product surface a caller queries."
)

if __name__ == "__main__":
    print(f"[security/keys] real adjacent (but distinct) work: {REAL_ADJACENT_WORK}")
    print(f"[security/keys] REAL GAP: {REAL_GAP}")
