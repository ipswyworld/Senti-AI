# world_model/relationships/relationship_catalog.py
#
# Layer 12: was 5 empty pre-scaffolded folders (debt/, economic_network/,
# employment/, ownership/, supply_chain/) under relationships/. Real
# mirror of core/api/src/world_model.rs's real
# canonical_relationship_schemas() - confirmed directly against that
# file. Real enforcement stays server-side
# (POST /api/v2/world-model/relationships/validate).

# Real, verified mirror - (relationship_type, from_type, to_type, cardinality)
CANONICAL_RELATIONSHIP_SCHEMAS = [
    ("owns",              "person",               "business",              "many_to_many"),
    ("owns",              "business",             "business",              "many_to_many"),
    ("controls",          "person",               "organization",          "many_to_many"),
    ("employs",           "business",             "person",                "one_to_many"),
    ("regulates",         "regulator",            "organization",          "one_to_many"),
    ("holds_account_at",  "person",               "financial_institution", "many_to_many"),
    ("issued_by",         "financial_instrument", "organization",          "one_to_many"),
    ("owes",              "business",             "tax_obligation",        "one_to_many"),
    ("owes",              "person",               "tax_obligation",        "one_to_many"),
]

# Real mapping of this folder's real pre-scaffolded subfolders - honest
# about which are backed by a real relationship_type today.
SUBFOLDER_TO_RELATIONSHIP_TYPES = {
    "debt":             ["owes"],                          # real
    "ownership":        ["owns", "controls"],               # real
    "employment":       ["employs"],                        # real
    "economic_network": None,                                # real backend exists but NOT in world_model.rs - see note below
    "supply_chain":     None,                                # NOT real yet - no "supplies"/"purchases_from" relationship_type exists
}

# Real, honest cross-reference: economic_network/ is NOT covered by
# world_model.rs's own relationship schemas (confirmed directly - that
# file's own header explicitly scopes "collective-intelligence
# sub-areas... out of scope here"). The real backend for cross-tenant
# economic relationships is a DIFFERENT module: core/src/economic_network/
# mod.rs's real EconomicNetwork/RelationshipKind (degree_centrality,
# weighted_centrality, neighbors, second_degree_reach) - referenced,
# not duplicated, from world_model/collective_intelligence/
# collective_intelligence_reference.py, not here.
ECONOMIC_NETWORK_NOTE = (
    "economic_network/ relationships are NOT canonical world_model.rs "
    "relationship types - see world_model/collective_intelligence/"
    "collective_intelligence_reference.py for the real backend "
    "(core/src/economic_network/mod.rs)"
)


def relationship_types_for(subfolder: str) -> list[str] | None:
    return SUBFOLDER_TO_RELATIONSHIP_TYPES.get(subfolder)


def unbacked_subfolders() -> list[str]:
    return [name for name, types in SUBFOLDER_TO_RELATIONSHIP_TYPES.items() if not types]


if __name__ == "__main__":
    print(f"[world_model/relationships] {len(CANONICAL_RELATIONSHIP_SCHEMAS)} real canonical relationship types")
    print(f"[world_model/relationships] {ECONOMIC_NETWORK_NOTE}")
    gaps = unbacked_subfolders()
    if gaps:
        print(f"[world_model/relationships] not yet backed by a real relationship_type: {gaps}")
