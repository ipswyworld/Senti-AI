import os
import re
import tomllib  # Or fallback

workspace = r"c:\Users\LENOVO\Desktop\senti_v2"
agents_dir = os.path.join(workspace, "agents")

# Use regex fallback to ensure it works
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
            
            # Simple value parser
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

has_skills = 0
has_tools = 0
has_workers = 0

for fp in agent_files:
    with open(fp, "r", encoding="utf-8") as f:
        content = f.read()
    data = parse_toml_fallback(content)
    
    skills = data.get("skills", [])
    tools = data.get("tools", [])
    workers = data.get("workers", [])
    
    if skills:
        has_skills += 1
    if tools:
        has_tools += 1
    if workers:
        has_workers += 1

print(f"Total: {len(agent_files)}")
print(f"Has Skills: {has_skills}")
print(f"Has Tools: {has_tools}")
print(f"Has Workers: {has_workers}")
