import os
import re

# Try to import tomllib (Python 3.11+)
try:
    import tomllib
except ImportError:
    tomllib = None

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

def parse_toml(content):
    if tomllib:
        try:
            return tomllib.loads(content)
        except Exception:
            return parse_toml_fallback(content)
    else:
        return parse_toml_fallback(content)

agent_files = []
for r, dirs, files in os.walk(agents_dir):
    dirs[:] = [d for d in dirs if d not in ['node_modules', 'target', '.git', '.gemini', '.agents', 'brain', 'scratch']]
    for f in files:
        if f.endswith('.toml') and f != "Cargo.toml":
            agent_files.append(os.path.join(r, f))

print(f"Total agent TOML files found: {len(agent_files)}")

agent_records = []
for fp in agent_files:
    rel_path = os.path.relpath(fp, workspace)
    try:
        with open(fp, "r", encoding="utf-8") as f:
            content = f.read()
        data = parse_toml(content)
    except Exception as e:
        print(f"Error parsing {rel_path}: {e}")
        continue
        
    key = data.get("key", "")
    display_name = data.get("display_name", "")
    category = data.get("category", "")
    department = data.get("department", "")
    lifecycle = data.get("lifecycle", "")
    skills = data.get("skills", [])
    tools = data.get("tools", [])
    workers = data.get("workers", [])
    system_prompt_ref = data.get("system_prompt_ref", "")
    
    # Check if system prompt file exists
    # If the ref is "prompts/executive_ceo.md", let's see where it would be. 
    # Usually it would be relative to something, but we know there are no markdown files.
    # Let's check if there is a file on disk matching this ref.
    # Let's try matching relative to workspace or agents/ directory or absolute.
    prompt_exists = False
    ref_paths = [
        os.path.join(workspace, system_prompt_ref),
        os.path.join(agents_dir, system_prompt_ref),
        os.path.join(workspace, "registry", system_prompt_ref)
    ]
    for rp in ref_paths:
        if os.path.exists(rp):
            prompt_exists = True
            break
            
    agent_records.append({
        "file": rel_path,
        "key": key,
        "display_name": display_name,
        "category": category,
        "department": department,
        "lifecycle": lifecycle,
        "prompt_ref": system_prompt_ref,
        "prompt_exists": prompt_exists,
        "skills": skills,
        "tools": tools,
        "workers": workers
    })

print(f"Parsed {len(agent_records)} agents successfully.")
# Print first 5 for verification
for rec in agent_records[:5]:
    print(rec)
