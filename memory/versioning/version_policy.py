# memory/versioning/version_policy.py
#
# Layer 12: was an empty pre-scaffolded folder. Real, honest gap
# report - confirmed by reading core/api/src/company_memory.rs
# directly: no version field or history table exists for Company
# Memory entities today (link_decision/link_knowledge_article/
# list_memory_entities are all real, but none carry a version number
# or edit history). A decision linked to an outcome that later gets
# corrected currently has no real audit trail of the correction beyond
# whatever the underlying decision_log/knowledge_hub tables already
# track independently.

REAL_GAP_NOTE = (
    "No real versioning exists for Company Memory entities specifically. "
    "Company Memory's own real endpoints (list_memory_entities, "
    "link_decision, link_knowledge_article) do not carry a version "
    "field. The closest real precedent in this codebase is "
    "models/registry/'s real 3-state version lifecycle "
    "(candidate/active/retired, with real set_active()/retire() - see "
    "registry/versions/version_registry.py's own note on it) - worth "
    "reusing that shape rather than inventing a third if this gets built."
)

if __name__ == "__main__":
    print(f"[memory/versioning] {REAL_GAP_NOTE}")
