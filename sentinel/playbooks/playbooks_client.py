# sentinel/playbooks/playbooks_client.py
#
# Layer 12: was an empty pre-scaffolded folder. Real:
# sentinel_operations.rs's real start_playbook_run/advance_playbook_step,
# plus real seed_default_playbooks. This is also the real backend for
# sentinel/responses/ (playbooks ARE the real response mechanism - a
# response is a playbook run, not a separate concept).

REAL_ENDPOINTS = {
    "start_playbook_run":     "POST /api/v2/sentinel/playbooks/start",
    "advance_playbook_step":  "POST /api/v2/sentinel/playbooks/runs/:run_id/advance",
}
REAL_SEEDING = "sentinel_operations::seed_default_playbooks"

if __name__ == "__main__":
    for name, endpoint in REAL_ENDPOINTS.items():
        print(f"[sentinel/playbooks] {name}: {endpoint}")
    print(f"[sentinel/playbooks] real seeding: {REAL_SEEDING}")
    print(f"[sentinel/responses] real backend: same as sentinel/playbooks - a response IS a playbook run")
