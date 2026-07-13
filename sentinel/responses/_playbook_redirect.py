# sentinel/responses/_playbook_redirect.py
#
# Layer 12: was an empty pre-scaffolded folder. Real: a Sentinel
# "response" IS a real playbook run - sentinel_operations.rs's real
# start_playbook_run/advance_playbook_step - not a separate response
# system. See sentinel/playbooks/playbooks_client.py.

REAL_BACKEND_REFERENCE = "sentinel/playbooks/playbooks_client.py"

if __name__ == "__main__":
    print(f"[sentinel/responses] see: {REAL_BACKEND_REFERENCE}")
