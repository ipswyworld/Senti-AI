# sentinel/evidence/evidence_reference.py
#
# Layer 12: was an empty pre-scaffolded folder. Real: the real
# evidence vault already built as part of Track 1's compliance
# hardening ("core/api/src/compliance = working AML/KYC + evidence
# vault", confirmed in this session's own earlier notes on the
# Compliance cluster resolution) - not a second evidence system for
# Sentinel specifically.

REAL_BACKEND = "core/api/src/compliance (real AML/KYC + evidence vault)"

if __name__ == "__main__":
    print(f"[sentinel/evidence] real backend: {REAL_BACKEND}")
