import os
import re

workspace = r"c:\Users\LENOVO\Desktop\senti_v2"
todo_patterns = [
    (re.compile(r'\bTODO\b'), "TODO"),
    (re.compile(r'\bFIXME\b'), "FIXME"),
    (re.compile(r'unimplemented!'), "unimplemented!"),
    (re.compile(r'todo!'), "todo!"),
    (re.compile(r'pass\s*#\s*TODO'), "pass # TODO")
]

todo_list = []

for r, ds, fs in os.walk(workspace):
    ds[:] = [d for d in ds if d not in ['node_modules', 'target', '.git', '.gemini', '.agents', 'brain', 'scratch']]
    for f in fs:
        fp = os.path.join(r, f)
        if not (f.endswith('.rs') or f.endswith('.py') or f.endswith('.ts') or f.endswith('.tsx') or f.endswith('.js') or f.endswith('.toml')):
            continue
        try:
            with open(fp, "r", encoding="utf-8", errors="ignore") as file:
                lines = file.readlines()
            for idx, line in enumerate(lines):
                # Search patterns
                for pat, p_name in todo_patterns:
                    if pat.search(line):
                        todo_list.append({
                            "file": os.path.relpath(fp, workspace),
                            "line": idx + 1,
                            "type": p_name,
                            "content": line.strip()
                        })
        except Exception:
            pass

print(f"Total TODO/FIXME/unimplemented markers found: {len(todo_list)}")
# Group and print first 100 markers
for t in todo_list[:100]:
    print(f"File: {t['file']} | Line {t['line']} | {t['type']} | {t['content']}")
if len(todo_list) > 100:
    print(f"... and {len(todo_list) - 100} more markers")
