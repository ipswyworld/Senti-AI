# digital_workers/shared/shared_plumbing_reference.py
#
# Layer 12: was an empty pre-scaffolded folder. Real, honest catalog
# question flagged (not resolved) per SENTI_TODO's own note: "worth
# deciding whether this and the 140-role catalog in roles.ts end up as
# one source of truth rather than two catalogs that drift apart."
# Confirmed still an open question - digital_workers.rs's real
# persona_registry() and roles.ts's real 140-role catalog are two
# separate, real, un-reconciled lists today.

REAL_GAP_NOTE = (
    "digital_workers.rs's persona_registry() (24 real personas) and "
    "roles.ts's real platform_roles catalog (140 roles, task #75) are "
    "two separate real lists with no confirmed reconciliation - a "
    "persona key and a platform role key can drift out of sync. Not "
    "resolved here - flagged as still open, matching SENTI_TODO's own "
    "unresolved note on this exact question."
)

if __name__ == "__main__":
    print(f"[digital_workers/shared] {REAL_GAP_NOTE}")
