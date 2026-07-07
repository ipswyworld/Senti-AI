import os

workspace = r"c:\Users\LENOVO\Desktop\senti_v2"
target_dirs = ["intelligence", "core", "models", "experience", "infrastructure", "platform", "data", "sdk", "nginx", "pki", "tests"]

for target in target_dirs:
    path = os.path.join(workspace, target)
    if os.path.exists(path):
        print(f"\n==================== FILES IN {target.upper()} ====================")
        files_found = []
        for r, dirs, files in os.walk(path):
            dirs[:] = [d for d in dirs if d not in ['node_modules', 'target', '.git', '.gemini', '.agents', 'brain', 'scratch']]
            for f in files:
                files_found.append(os.path.relpath(os.path.join(r, f), workspace))
        print(f"Total: {len(files_found)}")
        for f in sorted(files_found)[:50]:
            print(f)
        if len(files_found) > 50:
            print(f"... and {len(files_found) - 50} more files")
