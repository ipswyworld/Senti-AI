import os
from pathlib import Path

v2_dir = Path(r"C:\Users\LENOVO\Desktop\senti_v2")

matches = []
for root, dirs, files in os.walk(v2_dir):
    # Skip target, .git
    if "target" in root or ".git" in root or "__pycache__" in root:
        continue
    for f in files:
        if "excel" in f or "generator" in f or "til" in f or "tools" in f or "schema" in f:
            matches.append(Path(root) / f)

for m in matches:
    print(m)
