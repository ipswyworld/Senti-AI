"""
Start all ML workers as subprocesses.
Run from senti_v2/senti_ml/ directory.
"""
import subprocess
import sys
import time
import os
import signal
from pathlib import Path

WORKERS_DIR    = Path(__file__).parent / "workers"
SUPERPACKS_DIR = Path(__file__).parent / "superpacks" / "shared"

WORKERS = [
    {"name": "LLM Worker",       "file": WORKERS_DIR / "llm_worker.py",       "port": 8100},
    {"name": "Embedding Worker",  "file": WORKERS_DIR / "embedding_worker.py",  "port": 8101},
    {"name": "RLM Worker",        "file": WORKERS_DIR / "rlm_worker.py",        "port": 8102},
    {"name": "Intent Worker",     "file": WORKERS_DIR / "intent_worker.py",     "port": 8103},
    {"name": "Summary Worker",    "file": WORKERS_DIR / "summary_worker.py",    "port": 8104},
    {"name": "Inference Host",    "file": SUPERPACKS_DIR / "inference_host.py", "port": 8200},
    {"name": "TIL Generator",     "file": Path(__file__).parent / "tools" / "generators" / "excel_generator.py", "port": 8301},
    {"name": "Markets Worker",    "file": Path(__file__).parent / "markets" / "global_data_worker.py", "port": 8315},
]

processes = []

def shutdown(sig, frame):
    print("\nShutting down workers...")
    for p in processes:
        p.terminate()
    sys.exit(0)

signal.signal(signal.SIGINT,  shutdown)
signal.signal(signal.SIGTERM, shutdown)

if __name__ == "__main__":
    print("Starting Senti ML Workers")
    print("=" * 40)

    for w in WORKERS:
        print(f"  Starting {w['name']} on port {w['port']}...")
        p = subprocess.Popen(
            [sys.executable, str(w["file"])],
            cwd=str(Path(__file__).parent),
        )
        processes.append(p)
        time.sleep(1.0)  # stagger startup

    print()
    print("All workers started:")
    for w in WORKERS:
        print(f"  http://localhost:{w['port']}/health")
    print()
    print("Press Ctrl+C to stop all workers")

    # Keep alive — wait for all processes
    try:
        for p in processes:
            p.wait()
    except KeyboardInterrupt:
        shutdown(None, None)
