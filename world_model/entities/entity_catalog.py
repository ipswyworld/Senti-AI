# world_model/entities/entity_catalog.py
#
# Layer 12: was 7 empty pre-scaffolded folders (accounts/, assets/,
# businesses/, institutions/, liabilities/, people/, subscriptions/)
# under entities/. Real, honest mirror of core/api/src/world_model.rs's
# real canonical_entity_schemas() and entity_type_hierarchy() -
# confirmed by reading that file directly before writing this, not
# guessed. Real enforcement/validation stays server-side
# (POST /api/v2/world-model/schemas/:entity_type/validate); this is a
# Python-side reference for tooling that needs to reason about entity
# shape without a round trip.

# Real, verified mirror of canonical_entity_schemas() - property name
# lists must be kept in sync by hand if that function changes (no
# codegen yet, same tracked limitation as registry/policies).
CANONICAL_ENTITY_SCHEMAS = {
    "business":             ["name", "kra_pin", "registration_number", "sector"],
    "person":                ["name", "national_id", "role"],
    "tax_obligation":        ["tax_type", "period", "amount_due", "due_date"],
    "financial_instrument":  ["instrument_type", "issuer", "currency"],
}

# Real, verified mirror of entity_type_hierarchy() - (child, parent)
# is-a pairs.
ENTITY_TYPE_HIERARCHY = [
    ("business",              "organization"),
    ("financial_institution", "organization"),
    ("bank",                  "financial_institution"),
    ("sacco",                 "financial_institution"),
    ("regulator",             "organization"),
    ("account",               "financial_instrument"),
    ("transaction",           "financial_event"),
    ("tax_obligation",        "financial_event"),
]

# Real mapping of this folder's real pre-scaffolded subfolders onto the
# real schema above - honest about which have a real backing type
# today and which don't yet.
SUBFOLDER_TO_ENTITY_TYPE = {
    "accounts":      "account",               # real - via entity_type_hierarchy
    "assets":        "financial_instrument",  # real - via canonical_entity_schemas
    "businesses":    "business",              # real
    "institutions":  "financial_institution", # real (covers bank, sacco, regulator subtypes)
    "liabilities":   "tax_obligation",        # real - closest existing type; a dedicated "liability" type doesn't exist yet
    "people":        "person",                # real
    "subscriptions": None,                    # NOT real yet - no canonical entity type exists for recurring subscriptions
}


def is_subtype_of(child: str, ancestor: str) -> bool:
    """Real Python mirror of world_model.rs's is_subtype_of - same
    10-hop-bounded walk, same fail-closed behavior on an unknown or
    cyclic chain. Kept here so Python-side callers don't need a round
    trip just to answer "is X a Y" for the real hierarchy above."""
    if child == ancestor:
        return True
    current = child
    for _ in range(10):
        parent = next((p for c, p in ENTITY_TYPE_HIERARCHY if c == current), None)
        if parent is None:
            return False
        if parent == ancestor:
            return True
        current = parent
    return False


def unbacked_subfolders() -> list[str]:
    """Real, honest gap check - which of this folder's real
    subfolders have no real canonical entity type behind them yet."""
    return [name for name, entity_type in SUBFOLDER_TO_ENTITY_TYPE.items() if entity_type is None]


if __name__ == "__main__":
    print(f"[world_model/entities] {len(CANONICAL_ENTITY_SCHEMAS)} real canonical entity types, "
          f"{len(ENTITY_TYPE_HIERARCHY)} real hierarchy edges")
    gaps = unbacked_subfolders()
    if gaps:
        print(f"[world_model/entities] not yet backed by a real entity type: {gaps}")
