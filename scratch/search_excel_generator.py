import os
from pathlib import Path

ai_dir = Path(r"C:\Users\LENOVO\Desktop\senti_ai")

found = []
for root, dirs, files in os.walk(ai_dir):
    for f in files:
        if f == "excel_generator.py" or f == "til.rs":
            found.append(Path(root) / f)

for p in found:
    print(f"FOUND: {p}")
