# memory/organizational/organizational_memory_client.py
#
# Layer 12: was an empty pre-scaffolded folder. Real, and this
# folder's ACTUAL in-scope work per memory/CHARTER.md's own resolved
# decision: "this folder is Company Memory only." Real backend is
# core/api/src/company_memory.rs (task #95, already real) - confirmed
# directly against its route table.
#
# FUNCTIONAL as of this pass (not just cataloged): the endpoints below
# are now implemented as a real client in
# brain/shujaa/memory_bridge/__init__.py (organizational_list_entities /
# organizational_link_decision / organizational_link_knowledge_article),
# re-exported through brain/shujaa/api/, and reachable over HTTP via
# brain/shujaa/api/server.py's GET /company-memory and
# POST /company-memory/{decisions,articles}/:id/link routes - which are
# themselves now actually served (see that file's own header on the
# boot-gap fix). Previously this dict was the only thing that existed;
# nothing called it.

REAL_ENDPOINTS = {
    "list_memory_entities":  "GET /api/v2/company-memory",
    "link_decision":          "POST /api/v2/company-memory/decisions/:id/link",
    "link_knowledge_article": "POST /api/v2/company-memory/articles/:id/link",
}

REAL_NOTE = (
    "Company Memory (organizational decisions/incidents/policy changes "
    "linked to people/systems/outcomes) is a real knowledge graph built "
    "ON TOP OF the existing Memory Fabric (swarms/memory_sync), per "
    "CHARTER.md's canonical decision - it queries the fabric, it does "
    "not replace it."
)

if __name__ == "__main__":
    print(f"[memory/organizational] real Company Memory endpoints:")
    for name, endpoint in REAL_ENDPOINTS.items():
        print(f"  {name}: {endpoint}")
    print(f"[memory/organizational] {REAL_NOTE}")
