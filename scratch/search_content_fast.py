import os
from pathlib import Path

dirs_to_search = [
    Path(r"C:\Users\LENOVO\Desktop\senti_ai"),
    Path(r"C:\Users\LENOVO\Desktop\senti_v2")
]

found = []
for d in dirs_to_search:
    for root, dirs, files in os.walk(d):
        if ".git" in root or "target" in root or "__pycache__" in root or ".gemini" in root:
            continue
        for f in files:
            if f.endswith(".rs") or f.endswith(".py"):
                path = Path(root) / f
                try:
                    content = path.read_text(encoding='utf-8', errors='ignore')
                    if "ToolIntelligenceLayer" in content or "ToolRegistry" in content:
                        found.append(path)
                except Exception:
                    pass

for p in found:
    print(f"FOUND CONTENT IN: {p}")
