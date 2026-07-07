import os

workspace = r"c:\Users\LENOVO\Desktop\senti_v2"
matches = []

for r, ds, fs in os.walk(workspace):
    ds[:] = [d for d in ds if d not in ['node_modules', 'target', '.git', '.gemini', '.agents', 'brain', 'scratch']]
    for f in fs:
        fp = os.path.join(r, f)
        try:
            with open(fp, "r", encoding="utf-8", errors="ignore") as file:
                lines = file.readlines()
            for idx, line in enumerate(lines):
                if "shujaa" in line.lower():
                    matches.append((os.path.relpath(fp, workspace), idx + 1, line.strip()))
        except Exception:
            pass

print(f"Total matches found: {len(matches)}")
for match in matches[:50]:
    print(f"File: {match[0]} | Line {match[1]}: {match[2]}")
if len(matches) > 50:
    print(f"... and {len(matches) - 50} more matches")
