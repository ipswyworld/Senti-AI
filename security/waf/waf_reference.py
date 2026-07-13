# security/waf/waf_reference.py
#
# Layer 13: was an empty pre-scaffolded folder. Partial: real per-
# tenant + per-IP rate limiting exists as global middleware
# (core/api/src/api/middleware/rate_limit.rs, OWASP ASVS V13.4),
# confirmed directly - the closest real thing to WAF-style edge
# protection this codebase has today. What's a real, honest gap: no WAF
# RULE-CONFIG surface exists (block/allow lists, request-pattern rules,
# managed rule sets) - rate_limit.rs is throttling, not rule-based
# filtering.

REAL_BACKEND = "core/api/src/api/middleware/rate_limit.rs (OWASP ASVS V13.4, per-tenant + per-IP)"

REAL_GAP_NOTE = (
    "No WAF rule-config product surface exists (block/allow lists, "
    "request-pattern rules, managed rule sets) - rate_limit.rs throttles "
    "request volume, it does not filter by request content/pattern."
)

if __name__ == "__main__":
    print(f"[security/waf] real backend (rate limiting): {REAL_BACKEND}")
    print(f"[security/waf] REAL GAP: {REAL_GAP_NOTE}")
