# sentinel/monitoring/monitoring_reference.py
#
# Layer 12: was an empty pre-scaffolded folder. Real: Sentinel's own
# operational monitoring should real-compose the already-real
# agents/monitoring crate (Layer 10), same principle as
# digital_workers/monitoring/monitoring_reference.py - not a third
# monitoring system. Same known gap noted there also applies here:
# agents/monitoring has zero real callers today (task #161).

REAL_BACKEND = "agents/monitoring::MonitoringEngine (real, Layer 10)"
KNOWN_GAP = "zero real callers today - see task #161"

if __name__ == "__main__":
    print(f"[sentinel/monitoring] real backend: {REAL_BACKEND}")
    print(f"[sentinel/monitoring] known gap: {KNOWN_GAP}")
