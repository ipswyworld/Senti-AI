import os
import sys

sys.stdout.reconfigure(encoding='utf-8')
workspace = r"c:\Users\LENOVO\Desktop\senti_v2"

def print_limited_tree(dir_path, max_depth=3, current_depth=0, indent=""):
    try:
        entries = sorted(os.listdir(dir_path))
    except Exception:
        return []
        
    filtered_entries = []
    for entry in entries:
        if entry in ['node_modules', 'target', '.git', '.gemini', '.agents', 'brain', 'scratch']:
            continue
        filtered_entries.append(entry)
        
    # Check if this folder contains ONLY agent TOML files
    is_agent_toml_only_dir = False
    rel_path_from_ws = os.path.relpath(dir_path, workspace).replace('\\', '/')
    
    if ("agents/team" in rel_path_from_ws or "agents/platform" in rel_path_from_ws or "agents/customer" in rel_path_from_ws) and os.path.isdir(dir_path):
        subdirs = [d for d in filtered_entries if os.path.isdir(os.path.join(dir_path, d))]
        toml_files = [f for f in filtered_entries if f.endswith('.toml')]
        if not subdirs and toml_files:
            is_agent_toml_only_dir = True
            
    if is_agent_toml_only_dir:
        toml_files = [f for f in filtered_entries if f.endswith('.toml')]
        return [f"{indent}└── (Contains {len(toml_files)} agent TOML files: {', '.join(toml_files[:3])}...)" ]

    lines = []
    for i, entry in enumerate(filtered_entries):
        full_path = os.path.join(dir_path, entry)
        is_dir = os.path.isdir(full_path)
        is_last = (i == len(filtered_entries) - 1)
        prefix = '└── ' if is_last else '├── '
        
        # Determine depth limit for this branch
        rel_path = os.path.relpath(full_path, workspace).replace('\\', '/')
        branch_max_depth = max_depth
        
        if (rel_path.startswith("agents") or 
            rel_path.startswith("swarms") or 
            rel_path.startswith("models/senti_ml") or 
            rel_path.startswith("core/api/src") or 
            rel_path.startswith("frontend/apps")):
            branch_max_depth = 5
            
        if current_depth > branch_max_depth:
            continue
            
        if is_dir:
            # Check if directory has files recursively
            has_files = False
            for r, ds, fs in os.walk(full_path):
                ds[:] = [d for d in ds if d not in ['node_modules', 'target', '.git', '.gemini', '.agents', 'brain', 'scratch']]
                real_fs = [f for f in fs if f not in ['.gitkeep', '__init__.py'] and not f.endswith('.pyc')]
                if real_fs:
                    has_files = True
                    break
            if not has_files:
                lines.append(f"{indent}{prefix}{entry}/ (empty scaffolding)")
            else:
                lines.append(f"{indent}{prefix}{entry}/")
                next_indent = indent + ("    " if is_last else "│   ")
                lines.extend(print_limited_tree(full_path, branch_max_depth, current_depth + 1, next_indent))
        else:
            lines.append(f"{indent}{prefix}{entry}")
            
    return lines

tree_lines = [f"{os.path.basename(workspace)}/"] + print_limited_tree(workspace, max_depth=3)

# Write to file
out_path = os.path.join(workspace, "scratch", "limited_repo_tree.txt")
with open(out_path, "w", encoding="utf-8") as f:
    for line in tree_lines:
        f.write(line + "\n")

print(f"Limited tree generated with {len(tree_lines)} lines!")
for l in tree_lines[:50]:
    print(l)
