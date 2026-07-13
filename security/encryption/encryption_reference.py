# security/encryption/encryption_reference.py
#
# Layer 13: was an empty pre-scaffolded folder. Real, reference-only per
# security/CHARTER.md's explicit instruction: "core/api/src/security/
# (built) - API/edge-layer security: envelope encryption, audit chain,
# sanitizer. Keep as-is." Do not build here - this folder's only real
# job is pointing at the already-real implementation.

REAL_BACKEND = "core/api/src/security/envelope_encryption.rs"
DO_NOT_DUPLICATE = "security/CHARTER.md: 'Keep as-is' - this is a reference, not a second implementation."

if __name__ == "__main__":
    print(f"[security/encryption] real backend: {REAL_BACKEND}")
    print(f"[security/encryption] {DO_NOT_DUPLICATE}")
