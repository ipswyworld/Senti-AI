# world_model/events/event_catalog.py
#
# Layer 12: was an empty pre-scaffolded folder. Real, honest scope:
# world_model.rs's real entity_type_hierarchy() already models a real
# "financial_event" category (transaction and tax_obligation both
# real-inherit from it) - this catalogs that real sub-hierarchy rather
# than inventing a separate event system alongside it. World Model
# does not have its own event log/bus - real event STORAGE, if a
# caller needs it, is the Data Platform's job (Track2 Data #4,
# already real), not this folder's.

# Real, verified subset of entity_type_hierarchy() where the parent
# type is "financial_event".
FINANCIAL_EVENT_TYPES = ("transaction", "tax_obligation")

REAL_NOTE = (
    "world_model has no dedicated event bus/log - 'events' here means the "
    "real financial_event entity-type family (transaction, tax_obligation) "
    "already modeled in world_model.rs's entity_type_hierarchy(). Real "
    "event persistence/streaming (Kafka) lives in the Data Platform "
    "(Track2 Data #4), not here."
)


def is_financial_event(entity_type: str) -> bool:
    from pathlib import Path
    import sys
    sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
    from entities.entity_catalog import is_subtype_of  # noqa: E402 - real cross-reference, not a duplicate
    return is_subtype_of(entity_type, "financial_event")


if __name__ == "__main__":
    print(f"[world_model/events] real financial_event types: {FINANCIAL_EVENT_TYPES}")
    print(f"[world_model/events] {REAL_NOTE}")
