import os

workspace = r"c:\Users\LENOVO\Desktop\senti_v2"

def has_files_recursive(dir_path):
    for r, ds, fs in os.walk(dir_path):
        ds[:] = [d for d in ds if d not in ['node_modules', 'target', '.git', '.gemini', '.agents', 'brain', 'scratch']]
        # Check if there are any files that are not empty stubs
        real_files = [f for f in fs if f not in ['.gitkeep', '__init__.py'] and not f.endswith('.pyc')]
        if real_files:
            return True
    return False

def print_clean_tree(dir_path, max_depth=4, current_depth=0, indent=""):
    if current_depth > max_depth:
        return []
        
    try:
        entries = sorted(os.listdir(dir_path))
    except Exception:
        return []
        
    # Filter entries
    filtered_entries = []
    for entry in entries:
        if entry in ['node_modules', 'target', '.git', '.gemini', '.agents', 'brain', 'scratch']:
            continue
        filtered_entries.append(entry)
        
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
            branch_max_depth = 8
            
        if is_dir:
            if not has_files_recursive(full_path):
                lines.append(f"{indent}{prefix}{entry}/ (empty scaffolding)")
            else:
                # If it's a populated directory
                lines.append(f"{indent}{prefix}{entry}/")
                next_indent = indent + ("    " if is_last else "│   ")
                lines.extend(print_clean_tree(full_path, branch_max_depth, current_depth + 1, next_indent))
        else:
            lines.append(f"{indent}{prefix}{entry}")
            
    return lines

tree_lines = [f"{os.path.basename(workspace)}/"] + print_clean_tree(workspace, max_depth=4)

# Write to file
out_path = os.path.join(workspace, "scratch", "clean_repo_tree.txt")
with open(out_path, "w", encoding="utf-8") as f:
    for line in tree_lines:
        f.write(line + "\n")

print(f"Clean tree generated with {len(tree_lines)} lines!")
