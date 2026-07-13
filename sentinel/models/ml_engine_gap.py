# sentinel/models/ml_engine_gap.py
#
# Layer 12: was 6 empty pre-scaffolded folders (anomaly/, behavioral/,
# identity/, network/, risk/, typology/) plus models/ itself. Real,
# honest gap - confirmed by reading sentinel.rs/sentinel_operations.rs/
# sentinel_simulation.rs directly: the real "first slice" covers
# detections/alerts/playbooks/simulation (rule-based/query-driven), not
# the deeper specialist ML models SENTI_TODO's own framing named -
# "Graph, Behavioral, Risk, Typology, Rule, Simulation engines +
# specialist ML models." The Rule and Simulation engines are real
# (detections/, simulation_lab/); Graph/Behavioral/Risk/Typology as
# dedicated ML models are not.

REAL_GAP = (
    "No dedicated anomaly/behavioral/identity/network/risk/typology ML "
    "model exists yet. Real detection today is rule-based/query-driven "
    "(sentinel_operations.rs's real SQL-query detectors), not model-scored."
)

if __name__ == "__main__":
    print(f"[sentinel/models] REAL GAP: {REAL_GAP}")
