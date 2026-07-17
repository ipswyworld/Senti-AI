# security/iam/iam_gap.py
#
# FIXED (Final Remediation Part 5, 2026-07-17): this gap is closed.
# core/api/src/security_center.rs now has a real IAM product surface:
# GET /api/v2/security/iam/my-access (consolidated self-service view of
# a caller's real RBAC roles from user_roles + real ABAC clearance from
# user_security_attributes, one call instead of two) and
# GET /api/v2/security/iam/clearances (admin visibility over every ABAC
# grant for a tenant). Kept as a historical record below, not deleted.
#
# Layer 13 (historical): was an empty pre-scaffolded folder. Real, honest gap -
# confirmed directly, not assumed: no identity/access-management PRODUCT
# surface exists beyond core::policies' RBAC and security_center.rs's
# real ABAC (check_abac/grant_clearance) - that file's own header calls
# itself "first real slice covering two of the four named capabilities
# [SIEM, SOC, DLP, ABAC]", confirmed directly. security/CHARTER.md
# itself frames this folder as the "genuinely new" SIEM/SOC/DLP/ABAC
# work - ABAC exists now (security_center.rs), IAM as its own product
# surface (user/role/permission self-service UI-facing management
# beyond what RBAC+ABAC already gate) does not. Note: task #102
# (Track2 DevOps: Security/Governance Center) is still tracked pending
# despite this real progress - worth reconciling separately.

REAL_ADJACENT_BACKENDS = {
    "RBAC":  "core::policies",
    "ABAC":  "core/api/src/security_center.rs::check_abac / grant_clearance (real)",
}

REAL_GAP = (
    "No IAM product surface exists - no self-service identity/access "
    "management beyond what RBAC (core::policies) and ABAC "
    "(security_center.rs) already gate under the hood."
)

if __name__ == "__main__":
    for name, backend in REAL_ADJACENT_BACKENDS.items():
        print(f"[security/iam] real adjacent backend ({name}): {backend}")
    print(f"[security/iam] REAL GAP: {REAL_GAP}")
