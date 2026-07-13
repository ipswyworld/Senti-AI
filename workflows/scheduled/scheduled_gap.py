# workflows/scheduled/scheduled_gap.py
#
# Layer 12: was an empty pre-scaffolded folder. Real, honest gap -
# same finding as workflows/automation/'s schedules/ subfolder: no
# cron/timer-based workflow trigger exists. Every real workflow starts
# via a real, caller-initiated POST /api/v2/workflows call.

REAL_GAP_NOTE = "No real scheduled/cron-triggered workflow mechanism exists - see workflows/automation/automation_client.py's own note."

if __name__ == "__main__":
    print(f"[workflows/scheduled] REAL GAP: {REAL_GAP_NOTE}")
