import os

workspace = r"c:\Users\LENOVO\Desktop\senti_v2"

def print_tree(dir_path, max_depth=4, current_depth=0, indent=""):
    if current_depth > max_depth:
        return []
    
    entries = []
    try:
        entries = sorted(os.listdir(dir_path))
    except Exception:
        return []
        
    lines = []
    for i, entry in enumerate(entries):
        if entry in ['node_modules', 'target', '.git', '.gemini', '.agents', 'brain', 'scratch']:
            continue
            
        full_path = os.path.join(dir_path, entry)
        is_dir = os.path.isdir(full_path)
        
        # Determine depth limit for this branch
        rel_path = os.path.relpath(full_path, workspace).replace('\\', '/')
        branch_max_depth = max_depth
        
        # Deeper folders
        if (rel_path.startswith("agents") or 
            rel_path.startswith("swarms") or 
            rel_path.startswith("models/senti_ml") or 
            rel_path.startswith("core/api/src") or 
            rel_path.startswith("frontend/apps")):
            branch_max_depth = 7
            
        is_last = (i == len(entries) - 1)
        dir_marker = "/" if is_dir else ""
        
        # Add to lines
        lines.append(f"{indent}{'└── ' if is_last else '├── '}{entry}{dir_marker}")
        
        if is_dir:
            next_indent = indent + ("    " if is_last else "│   ")
            lines.extend(print_tree(full_path, branch_max_depth, current_depth + 1, next_indent))
            
    return lines

tree_lines = [f"{os.path.basename(workspace)}/"] + print_tree(workspace, max_depth=4)

# Write to file
out_path = os.path.join(workspace, "scratch", "repo_tree.txt")
with open(out_path, "w", encoding="utf-8") as f:
    for line in tree_lines:
        f.write(line + "\n")

print(f"Tree generated with {len(tree_lines)} lines!")
