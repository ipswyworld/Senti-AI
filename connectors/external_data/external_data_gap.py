# connectors/external_data/external_data_gap.py
#
# Layer 19, Part 3: was an empty pre-scaffolded folder. Real, honest
# gap - distinct from markets/'s real intelligence/news, intelligence/
# macro, and knowledge/search proxies (core/api/src/api/handlers/
# markets.rs, already real and market-domain-specific). This folder is
# for general-purpose external data feeds (weather, census, satellite,
# generic web/API ingestion) outside the markets/compliance/finance
# domains already covered elsewhere - none of that general-purpose
# ingestion exists.

REAL_ADJACENT_BUT_DOMAIN_SPECIFIC = "core/api/src/api/handlers/markets.rs (real, but markets-domain-specific: news/macro/fundamentals only)"
REAL_GAP = "No general-purpose external data connector (weather, census, satellite, generic web/API feeds) exists outside the markets-domain-specific proxies already built."

if __name__ == "__main__":
    print(f"[connectors/external_data] real adjacent (domain-specific, not a substitute): {REAL_ADJACENT_BUT_DOMAIN_SPECIFIC}")
    print(f"[connectors/external_data] REAL GAP: {REAL_GAP}")
