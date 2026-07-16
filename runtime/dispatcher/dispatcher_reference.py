# runtime/dispatcher/dispatcher_reference.py
#
# Layer 18: was an empty pre-scaffolded folder. Real: the real dispatch
# decision logic (Assigned/Queued/RejectedOverQuota) already lives in
# runtime/src/scheduler.rs::FleetScheduler::dispatch() - same real
# backend as runtime/scheduler/, this folder is the "dispatcher" framing
# of the identical real method, not a second implementation.

REAL_BACKEND = "runtime/src/scheduler.rs::FleetScheduler::dispatch()"
REAL_DECISION_TYPE = "DispatchDecision::{Assigned{slot_id}, Queued{task_id,queue_position}, RejectedOverQuota{tenant_id,reason}}"

FIXED_NOTE = "FIXED: core/api/src/runtime_ops.rs::dispatch handler calls this for real via POST /api/v2/runtime/dispatch."

if __name__ == "__main__":
    print(f"[runtime/dispatcher] real backend: {REAL_BACKEND}")
    print(f"[runtime/dispatcher] real decision type: {REAL_DECISION_TYPE}")
    print(f"[runtime/dispatcher] {FIXED_NOTE}")
