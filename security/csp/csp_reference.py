# security/csp/csp_reference.py
#
# Layer 13: was an empty pre-scaffolded folder. Real: OWASP ASVS V14.4
# security headers (CSP + others), already global middleware on every
# response - core/api/src/api/middleware/security_headers.rs, confirmed
# directly. Not an HTTP endpoint to call - a real, always-on response
# header, so this folder's "client" is a fact reference, not a caller.

REAL_BACKEND = "core/api/src/api/middleware/security_headers.rs"
REAL_STANDARD = "OWASP ASVS V14.4"

if __name__ == "__main__":
    print(f"[security/csp] real backend: {REAL_BACKEND} ({REAL_STANDARD}) - global middleware, not a callable endpoint")
