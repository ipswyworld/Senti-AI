import os

workspace = r"c:\Users\LENOVO\Desktop\senti_v2"
md_files = []

for r, dirs, files in os.walk(workspace):
    dirs[:] = [d for d in dirs if d not in ['node_modules', 'target', '.git', '.gemini', '.agents', 'brain', 'scratch']]
    for f in files:
        if f.endswith('.md'):
            md_files.append(os.path.join(r, f))

print(f"Total markdown files: {len(md_files)}")
for f in sorted(md_files):
    print(os.path.relpath(f, workspace))
