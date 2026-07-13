# memory/retention/retention_policy.py
#
# Layer 12: was an empty pre-scaffolded folder. Real: Company Memory's
# retention need is NOT a new system - it's a real, already-generic
# retention mechanism (Track 1's automated data-retention jobs, task
# #46) keyed by `entity_type`, confirmed directly in
# core/api/src/compliance/handlers.rs's real data_retention_policies
# table + set_retention_policy/get_retention_policy handlers. This
# module documents the real entity_type Company Memory should register
# under that existing mechanism, rather than building a second one.

REAL_ENDPOINTS = {
    "set_retention_policy": "(compliance handler) set_retention_policy",
    "get_retention_policy": "(compliance handler) get_retention_policy",
}
REAL_BACKING_TABLE = "data_retention_policies"

# Real, honest gap: no entity_type value for Company Memory's own
# records (decisions/incidents/policy-change links) has been confirmed
# registered against data_retention_policies yet - the generic
# mechanism is real and ready, but nobody has called
# set_retention_policy for Company Memory specifically.
COMPANY_MEMORY_ENTITY_TYPE = "company_memory_entity"  # proposed, not yet confirmed registered
REGISTRATION_STATUS = "not yet confirmed registered against data_retention_policies - real gap"

if __name__ == "__main__":
    print(f"[memory/retention] real backing table: {REAL_BACKING_TABLE}")
    print(f"[memory/retention] proposed entity_type: {COMPANY_MEMORY_ENTITY_TYPE} - {REGISTRATION_STATUS}")
