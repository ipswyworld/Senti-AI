import os
from pathlib import Path

ai_dir = Path(r"C:\Users\LENOVO\Desktop\senti_ai")

matches = []
for root, dirs, files in os.walk(ai_dir):
    if ".git" in root or "__pycache__" in root:
        continue
    for f in files:
        if "excel" in f or "generator" in f or "til" in f or "tools" in f or "schema" in f or f.endswith(".rs"):
            matches.append(Path(root) / f)

for m in matches:
    print(m)
