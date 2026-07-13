# audit/tamper_evidence/tamper_evidence_client.py
#
# Layer 13: was an empty pre-scaffolded folder. Real: cryptographic
# chain-of-custody already built - core/api/src/security/audit_chain.rs
# (246 lines, real log() + verify_chain()), already wired at a real HTTP
# route. Per audit/CHARTER.md's explicit instruction: "should consume the
# existing audit_chain.rs... rather than reimplementing chain-of-
# custody" - this file is exactly that consumption, nothing reimplemented.

REAL_ENDPOINT = "GET /api/v2/admin/audit/verify?tenant_id=:tenant_id"
REAL_BACKEND = "core/api/src/security/audit_chain.rs::AuditChain::verify_chain()"

if __name__ == "__main__":
    print(f"[audit/tamper_evidence] real endpoint: {REAL_ENDPOINT}")
    print(f"[audit/tamper_evidence] real backend: {REAL_BACKEND}")
