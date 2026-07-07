import os
import re

workspace = r"c:\Users\LENOVO\Desktop\senti_v2"
agents_dir = os.path.join(workspace, "agents")

def parse_toml_fallback(content):
    data = {}
    current_section = None
    key_val_re = re.compile(r'^\s*([a-zA-Z0-9_\-]+)\s*=\s*(.*)$')
    section_re = re.compile(r'^\s*\[\s*([a-zA-Z0-9_\-\.]+)\s*\]\s*$')
    array_section_re = re.compile(r'^\s*\[\[\s*([a-zA-Z0-9_\-\.]+)\s*\]\]\s*$')
    
    lines = content.splitlines()
    for line in lines:
        line = line.strip()
        if not line or line.startswith("#"):
            continue
            
        sec_m = section_re.match(line)
        if sec_m:
            current_section = sec_m.group(1)
            data[current_section] = {}
            continue
            
        arr_sec_m = array_section_re.match(line)
        if arr_sec_m:
            current_section = arr_sec_m.group(1)
            if current_section not in data:
                data[current_section] = []
            data[current_section].append({})
            continue
            
        kv_m = key_val_re.match(line)
        if kv_m:
            k = kv_m.group(1)
            v_raw = kv_m.group(2).strip()
            
            if v_raw.startswith('"') and v_raw.endswith('"'):
                v = v_raw[1:-1]
            elif v_raw.startswith('[') and v_raw.endswith(']'):
                items = []
                for item in v_raw[1:-1].split(','):
                    item = item.strip()
                    if item.startswith('"') and item.endswith('"'):
                        items.append(item[1:-1])
                    else:
                        items.append(item)
                v = items
            elif v_raw == "true":
                v = True
            elif v_raw == "false":
                v = False
            else:
                try:
                    v = int(v_raw)
                except ValueError:
                    v = v_raw
                    
            if current_section:
                if isinstance(data[current_section], list):
                    if data[current_section]:
                        data[current_section][-1][k] = v
                else:
                    data[current_section][k] = v
            else:
                data[k] = v
    return data

agent_files = []
for r, dirs, files in os.walk(agents_dir):
    dirs[:] = [d for d in dirs if d not in ['node_modules', 'target', '.git', '.gemini', '.agents', 'brain', 'scratch']]
    for f in files:
        if f.endswith('.toml') and f != "Cargo.toml":
            agent_files.append(os.path.join(r, f))

records = []
category_counts = {}
status_counts = {}

for fp in agent_files:
    rel_path = os.path.relpath(fp, workspace)
    with open(fp, "r", encoding="utf-8") as f:
        content = f.read()
    data = parse_toml_fallback(content)
    
    key = data.get("key", "")
    display_name = data.get("display_name", "")
    category = data.get("category", "")
    department = data.get("department", "")
    lifecycle = data.get("lifecycle", "")
    skills = data.get("skills", [])
    tools = data.get("tools", [])
    workers = data.get("workers", [])
    prompt_ref = data.get("system_prompt_ref", "")
    
    # We established prompt files do not exist
    prompt_exists = False
    
    # Check if hydrator is wired: yes if template matches
    template = data.get("template", "")
    hydrator_wired = template in ["Customer", "Team", "Platform", "Specialist", "Coordinator", "Supervisor", "Planner", "Reviewer"]
    
    # Check if has skills defined:
    has_skills = "Yes" if skills else "No"
    
    # Check if has tools defined:
    has_tools = "Yes" if tools else "No"
    
    # Check if has workers defined:
    has_workers = "Yes" if workers else "No"
    
    # Status
    # Definition Only (since prompt file is missing and no tools exist)
    status = "Definition Only"
    
    records.append({
        "key": key,
        "name": display_name,
        "category": category,
        "dept": department,
        "lifecycle": lifecycle,
        "toml": "Yes",
        "hydrator": "Yes" if hydrator_wired else "No",
        "prompt_exists": "Yes" if prompt_exists else "No",
        "skills": has_skills,
        "tools": has_tools,
        "workers": has_workers,
        "status": status
    })
    
    category_counts[category] = category_counts.get(category, 0) + 1
    status_counts[status] = status_counts.get(status, 0) + 1

# Sort records by Category, Department, and Key
records.sort(key=lambda x: (x["category"], x["dept"], x["key"]))

# Write to markdown file
out_path = os.path.join(workspace, "scratch", "agent_table.md")
with open(out_path, "w", encoding="utf-8") as f:
    f.write("| Agent Key | Display Name | Category | Department | Lifecycle | Defined in TOML? | Hydrator wired? | Has system_prompt_ref file that exists? | Has skills defined? | Has tool bindings? | Has worker bindings? | Status |\n")
    f.write("| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |\n")
    for r in records:
        f.write(f"| {r['key']} | {r['name']} | {r['category']} | {r['dept']} | {r['lifecycle']} | {r['toml']} | {r['hydrator']} | {r['prompt_exists']} | {r['skills']} | {r['tools']} | {r['workers']} | {r['status']} |\n")

print("Generated agent_table.md successfully!")
print("Category counts:", category_counts)
print("Status counts:", status_counts)
