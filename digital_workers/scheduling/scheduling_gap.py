# digital_workers/scheduling/scheduling_gap.py
#
# Layer 12: was an empty pre-scaffolded folder. Real, honest gap -
# same finding as workflows/scheduled/scheduled_gap.py and
# workflows/automation/automation_client.py's schedules/ note: no
# cron/timer-based trigger mechanism exists anywhere in this codebase
# yet. A persona's goal starts only via a real, caller-initiated
# POST /api/v2/digital-workers/:key/goals call.

REAL_GAP_NOTE = "No real scheduled/recurring persona-goal trigger exists - same gap as workflows/scheduled/."

if __name__ == "__main__":
    print(f"[digital_workers/scheduling] REAL GAP: {REAL_GAP_NOTE}")
