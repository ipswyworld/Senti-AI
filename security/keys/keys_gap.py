# security/keys/keys_gap.py
#
# Layer 13: was an empty pre-scaffolded folder. Real, honest gap -
# security/CHARTER.md is explicit this is the "ongoing key-management
# *product* surface," distinct from Track 1's PKI certificate ROTATION
# work (operational/DevOps, already done - task #32). Confirmed directly:
# no key-management product surface (key lifecycle visibility, rotation
# scheduling UI/API, per-tenant key inventory) exists - only the
# operational rotation script/process from Track 1.

REAL_ADJACENT_WORK = "Track 1 #32: PKI hierarchy revocation/rotation (operational, already done - not this folder's scope)"

REAL_GAP = (
    "No key-management product surface exists - no key lifecycle "
    "visibility, no rotation-scheduling UI/API, no per-tenant key "
    "inventory. Track 1's PKI rotation is a real, separate, already-done "
    "operational process, not a product surface a caller queries."
)

if __name__ == "__main__":
    print(f"[security/keys] real adjacent (but distinct) work: {REAL_ADJACENT_WORK}")
    print(f"[security/keys] REAL GAP: {REAL_GAP}")
