# workflows/approvals/approvals_client.py
#
# Layer 12: was an empty pre-scaffolded folder. Real: workflow
# approval steps real-delegate to the already-real review queue
# (core/api/src/enterprise/review_queue.rs) - the same real backend
# the Control Centre's "approvals" workstation nav-section already
# points at (fixed as part of the earlier company_memory/approvals
# nav-section mismatch, task #77).
#
# FUNCTIONAL as of this pass: real client in
# brain/shujaa/workflows/__init__.py (list_review_queue/claim_review/
# resolve_review/submit_feedback), reachable over HTTP via
# brain/shujaa/api/server.py's GET/POST /admin/review* routes.

REAL_BACKEND = "core/api/src/enterprise/review_queue.rs"

if __name__ == "__main__":
    print(f"[workflows/approvals] real backend: {REAL_BACKEND}")
