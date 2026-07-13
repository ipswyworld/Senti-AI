# sentinel/sequence_engine/sequence_engine_gap.py
#
# Layer 12: was 3 empty pre-scaffolded folders (deviation_detector/,
# sequence_model/, tokenizer/) plus sequence_engine/ itself. Real,
# honest gap - no real sequence-modeling engine (behavioral-sequence
# anomaly detection over transaction/action order) exists. Real
# detection today is single-query/rule-based, not sequence-aware.

REAL_GAP = "No real sequence-modeling engine exists - real detection is single-query/rule-based, not sequence-aware."

if __name__ == "__main__":
    print(f"[sentinel/sequence_engine] REAL GAP: {REAL_GAP}")
