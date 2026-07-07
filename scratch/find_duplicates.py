import os
import hashlib

workspace = r"c:\Users\LENOVO\Desktop\senti_v2"
hashes = {}
duplicates = []

for r, ds, fs in os.walk(workspace):
    ds[:] = [d for d in ds if d not in ['node_modules', 'target', '.git', '.gemini', '.agents', 'brain', 'scratch']]
    for f in fs:
        fp = os.path.join(r, f)
        # Skip directories or zero byte files
        try:
            sz = os.path.getsize(fp)
            if sz == 0:
                continue
            with open(fp, "rb") as file:
                content = file.read()
            h = hashlib.sha256(content).hexdigest()
            rel_path = os.path.relpath(fp, workspace)
            if h in hashes:
                hashes[h].append((rel_path, sz))
            else:
                hashes[h] = [(rel_path, sz)]
        except Exception:
            pass

for h, files in hashes.items():
    if len(files) > 1:
        duplicates.append(files)

print(f"Total duplicate groups found: {len(duplicates)}")
# Sort by file size descending
duplicates.sort(key=lambda x: x[0][1], reverse=True)

for group in duplicates[:30]:
    print(f"Size: {group[0][1]} bytes")
    for f, sz in group:
        print(f"  {f}")
