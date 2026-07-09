# intelligence/domain_intelligence/developer/knowledge_base.py
# Superpacks — developer domain, backing the Plugin SDK / developer_portal
# and Senti's own API surface for third-party integrators.

KNOWLEDGE_BASE = {
    "api_authentication_models": {
        "name": "API Authentication Models",
        "regulatory_basis": "General API design practice",
        "authority": "General practice",
        "description": (
            "API key (simple, static, suitable for server-to-server), OAuth2 (delegated "
            "user-authorization, suitable when acting on behalf of an end user), and mTLS "
            "(certificate-based, suitable for high-trust service-to-service — the model this "
            "platform's own internal services use via the PKI infrastructure) each fit "
            "different integration trust levels."
        ),
        "common_edge_cases": [
            "Using a static API key for an integration that should really be acting on behalf of individual end users (rather than the integrating business as a whole) loses the ability to scope/audit actions per actual end user — the wrong auth model for the actual trust relationship.",
        ],
    },
    "rate_limiting_and_quotas": {
        "name": "Rate Limiting and API Quotas",
        "regulatory_basis": "General API design practice",
        "authority": "General practice",
        "description": (
            "Rate limiting (requests per time window) protects service stability; quotas "
            "(total usage over a longer period, e.g. monthly) often tie to a commercial plan "
            "tier — the platform's own tiered rate limiting (personal/business/institutional, "
            "core/api/src/auth/rate_limit) is a direct example of quota-tier design applied to "
            "Senti's own users."
        ),
        "common_edge_cases": [
            "A legitimate integration with bursty-but-low-total usage (e.g. a nightly batch sync) can hit a rate limit designed for steady traffic despite never approaching its actual monthly quota — burst allowances distinct from steady-state rate limits address this.",
        ],
    },
    "webhook_reliability_patterns": {
        "name": "Webhook Reliability Patterns",
        "regulatory_basis": "General API design practice",
        "authority": "General practice",
        "description": (
            "Retry-with-backoff, delivery signing (HMAC signature so the receiver can verify "
            "authenticity), and idempotency keys (so a retried delivery doesn't double-process) "
            "are the standard reliability patterns for webhook-based integrations — this "
            "platform's own M-Pesa callback handling (idempotent reconciliation, Track 1 Phase "
            "3.14) already applies the idempotency half of this pattern."
        ),
        "common_edge_cases": [
            "A webhook consumer that acknowledges receipt before finishing processing (to avoid a timeout-triggered retry) risks silently losing an event if processing then fails after acknowledgment — acknowledgment timing needs to match actual processing completion, not just fast response.",
        ],
    },
}


def list_topics() -> list[str]:
    return list(KNOWLEDGE_BASE.keys())
