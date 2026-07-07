import os

workspace = r"c:\Users\LENOVO\Desktop\senti_v2"
scaffold_dirs = []

for r, ds, fs in os.walk(workspace):
    # Prune heavy directories
    ds[:] = [d for d in ds if d not in ['node_modules', 'target', '.git', '.gemini', '.agents', 'brain', 'scratch']]
    
    # If a directory has no files or only __pycache__, or is empty
    # Check if there are any files recursively under this directory
    has_real_files = False
    for sub_r, sub_ds, sub_fs in os.walk(r):
        real_files = [f for f in sub_fs if f not in ['.gitkeep', '__init__.py'] and not f.endswith('.pyc')]
        if real_files:
            has_real_files = True
            break
            
    if not has_real_files:
        scaffold_dirs.append(r)

print(f"Total empty/scaffold directories found: {len(scaffold_dirs)}")
for sd in sorted(scaffold_dirs)[:100]:
    print("Scaffold directory:", os.path.relpath(sd, workspace))
if len(scaffold_dirs) > 100:
    print(f"... and {len(scaffold_dirs) - 100} more")
