import os
from pathlib import Path

v2_dir = Path(r"C:\Users\LENOVO\Desktop\senti_v2")

matches = []
for root, dirs, files in os.walk(v2_dir):
    for f in files:
        if "excel" in f or "generator" in f or "til" in f or "tools" in f:
            matches.append(Path(root) / f)

for m in matches:
    print(m)
