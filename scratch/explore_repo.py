import os
import sys
import re
import datetime

# Try to import tomllib (Python 3.11+)
try:
    import tomllib
except ImportError:
    tomllib = None

workspace = r"c:\Users\LENOVO\Desktop\senti_v2"

def parse_toml_fallback(content):
    # A very simple fallback parser for our agent TOML structure
    data = {}
    current_section = None
    
    # Simple regexes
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
                # parse as list of strings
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
                    # update last item in array of tables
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

def get_last_modified_range(path):
    mtimes = []
    for r, dirs, files in os.walk(path):
        dirs[:] = [d for d in dirs if d not in ['node_modules', 'target', '.git', '.gemini', '.agents', 'brain', 'scratch']]
        for f in files:
            fp = os.path.join(r, f)
            try:
                mtimes.append(os.path.getmtime(fp))
            except Exception:
                pass
    if not mtimes:
        return "N/A"
    min_t = datetime.datetime.fromtimestamp(min(mtimes))
    max_t = datetime.datetime.fromtimestamp(max(mtimes))
    return f"{min_t.strftime('%Y-%m-%d')} to {max_t.strftime('%Y-%m-%d')}"

def count_files(path):
    count = 0
    for r, dirs, files in os.walk(path):
        dirs[:] = [d for d in dirs if d not in ['node_modules', 'target', '.git', '.gemini', '.agents', 'brain', 'scratch']]
        count += len(files)
    return count

def check_build_descriptors(path):
    descriptors = []
    if os.path.exists(os.path.join(path, "Cargo.toml")):
        descriptors.append("Cargo.toml")
    if os.path.exists(os.path.join(path, "package.json")):
        descriptors.append("package.json")
    if os.path.exists(os.path.join(path, "requirements.txt")):
        descriptors.append("requirements.txt")
    return ", ".join(descriptors) if descriptors else "None"

print("--- TOP LEVEL DIRECTORY ANALYSIS ---")
for entry in sorted(os.listdir(workspace)):
    full_path = os.path.join(workspace, entry)
    if os.path.isdir(full_path) and entry not in ['.git', 'node_modules', 'target', '.gemini', '.agents', 'brain', 'scratch']:
        fc = count_files(full_path)
        bd = check_build_descriptors(full_path)
        dm = get_last_modified_range(full_path)
        print(f"Directory: {entry} | Files: {fc} | Descriptors: {bd} | ModRange: {dm}")

print("\n--- FINDING ALL PROMPT FILES ---")
prompts_found = []
for r, dirs, files in os.walk(workspace):
    dirs[:] = [d for d in dirs if d not in ['node_modules', 'target', '.git', '.gemini', '.agents', 'brain', 'scratch']]
    for f in files:
        if "prompt" in f.lower() or "prompt" in r.lower():
            prompts_found.append(os.path.join(r, f))
print(f"Total prompt-related files found: {len(prompts_found)}")
for p in prompts_found[:30]:
    print("Prompt file:", os.path.relpath(p, workspace))
