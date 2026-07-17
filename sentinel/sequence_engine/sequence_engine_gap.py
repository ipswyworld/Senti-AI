# sentinel/sequence_engine/sequence_engine_gap.py
#
# PARTIALLY FIXED (Final Remediation Part 3, 2026-07-17):
# GET /api/v2/sentinel/sequence-anomalies
# (core/api/src/sentinel_operations.rs::detect_sequence_anomalies) is a
# real, working sequence-aware detector: builds each subject's own
# empirical amount-bucket transition table (Markov-chain style) from 90
# days of real history, flags transitions never seen before in that
# subject's own history. Real, deterministic, no training required.
# Still real, honest scope not attempted: no learned sequence-model
# (the "tokenizer" folder's literal framing, or sentinel/CHARTER.md's
# "Sequence Transformer" specialist model) - deferred until real domain
# training data exists, per this pass's approved scoping.
#
# Layer 12 (historical): was 3 empty pre-scaffolded folders (deviation_detector/,
# sequence_model/, tokenizer/) plus sequence_engine/ itself. Real,
# honest gap - no real sequence-modeling engine (behavioral-sequence
# anomaly detection over transaction/action order) exists. Real
# detection today is single-query/rule-based, not sequence-aware.

REAL_GAP = "No real sequence-modeling engine exists - real detection is single-query/rule-based, not sequence-aware."

if __name__ == "__main__":
    print(f"[sentinel/sequence_engine] REAL GAP: {REAL_GAP}")
