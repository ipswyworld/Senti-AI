# markets/data_engine/staleness_detection/staleness_detection_reference.py
#
# Layer 15 (gap found and closed on verification pass): was an empty
# leaf folder. Real, reference-only: staleness detection is the same
# real check markets/data_engine/freshness/freshness_checker.py already
# does (an unfresh reading IS a stale reading) - a second, separately-
# named implementation of the same age-vs-SLA check would drift from
# the real one.

REAL_BACKEND = "markets/data_engine/freshness/freshness_checker.py::check_freshness()"
REAL_NOTE = "Staleness is the inverse of freshness against the same real SLA table - not a second check."

if __name__ == "__main__":
    print(f"[data_engine/staleness_detection] real backend: {REAL_BACKEND}")
    print(f"[data_engine/staleness_detection] {REAL_NOTE}")
