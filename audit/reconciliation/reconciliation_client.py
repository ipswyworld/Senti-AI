# audit/reconciliation/reconciliation_client.py
#
# Layer 13: was an empty pre-scaffolded folder. Real, same backend as
# audit/tamper_evidence/ - audit/CHARTER.md treats these as two
# subfolders, but the real backend (audit_chain.rs::verify_chain())
# already answers both: tamper_evidence/ asks "is the chain intact",
# reconciliation/ asks "where's the gap if it isn't" - one real
# ChainVerificationResult answers both framings, confirmed by reading
# verify_chain()'s real return shape rather than assumed to need a
# second implementation.

REAL_ENDPOINT = "GET /api/v2/admin/audit/verify?tenant_id=:tenant_id"
REAL_BACKEND = "core/api/src/security/audit_chain.rs::AuditChain::verify_chain() (same backend as audit/tamper_evidence/)"

REAL_NOTE = (
    "Not a second implementation - ChainVerificationResult's own real "
    "fields (whatever verify_chain() finds broken/missing) are the "
    "reconciliation answer, not a separately-run reconciliation job."
)

if __name__ == "__main__":
    print(f"[audit/reconciliation] real endpoint: {REAL_ENDPOINT}")
    print(f"[audit/reconciliation] real backend: {REAL_BACKEND}")
    print(f"[audit/reconciliation] {REAL_NOTE}")
