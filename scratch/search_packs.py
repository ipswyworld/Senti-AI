import os

workspace = r"c:\Users\LENOVO\Desktop\senti_v2"

packs_list = [
    "Senti Personal",
    "Senti Business",
    "Senti Institutional",
    "Senti Markets",
    "Senti Finance",
    "Senti Invest",
    "Senti Treasury",
    "Senti RIST",
    "Senti Data",
    "Senti Analytics",
    "Senti Research",
    "Senti Automation",
    "Senti Developer",
    "Senti Government",
    "Senti Platform"
]

results = {}

for pack in packs_list:
    results[pack] = {
        "code_path": None,
        "schema_path": None,
        "doc_path": None,
        "status": "Not found"
    }

# Search directories
for r, ds, fs in os.walk(workspace):
    ds[:] = [d for d in ds if d not in ['node_modules', 'target', '.git', '.gemini', '.agents', 'brain', 'scratch']]
    for d in ds:
        # Check if pack name is in directory name
        d_lower = d.lower()
        for pack in packs_list:
            p_name = pack.replace("Senti ", "").lower()
            if p_name == d_lower or (p_name in d_lower and len(p_name) > 3):
                results[pack]["code_path"] = os.path.join(r, d)
                
    for f in fs:
        f_lower = f.lower()
        # Check files
        for pack in packs_list:
            p_name = pack.replace("Senti ", "").lower()
            # code files
            if p_name in f_lower:
                fp = os.path.join(r, f)
                if f.endswith('.rs') or f.endswith('.py') or f.endswith('.js') or f.endswith('.ts') or f.endswith('.toml'):
                    results[pack]["code_path"] = fp
                elif f.endswith('.sql'):
                    results[pack]["schema_path"] = fp
                elif f.endswith('.md'):
                    results[pack]["doc_path"] = fp

# Let's also search contents of files if we don't find them by name
for r, ds, fs in os.walk(workspace):
    ds[:] = [d for d in ds if d not in ['node_modules', 'target', '.git', '.gemini', '.agents', 'brain', 'scratch']]
    for f in fs:
        if f.endswith('.rs') or f.endswith('.toml') or f.endswith('.sql') or f.endswith('.md') or f.endswith('.py'):
            fp = os.path.join(r, f)
            try:
                with open(fp, "r", encoding="utf-8", errors="ignore") as file:
                    content = file.read()
                for pack in packs_list:
                    if pack in content or pack.lower() in content:
                        # categorize by file type
                        if f.endswith('.sql'):
                            if not results[pack]["schema_path"]:
                                results[pack]["schema_path"] = fp
                        elif f.endswith('.md'):
                            if not results[pack]["doc_path"]:
                                results[pack]["doc_path"] = fp
                        else:
                            if not results[pack]["code_path"]:
                                results[pack]["code_path"] = fp
            except Exception:
                pass

for pack, data in results.items():
    # Determine status:
    # Exists as code | Exists as DB schema only | Mentioned in docs only | Not found
    has_code = data["code_path"] is not None
    has_schema = data["schema_path"] is not None
    has_docs = data["doc_path"] is not None
    
    if has_code:
        data["status"] = "Exists as code"
    elif has_schema:
        data["status"] = "Exists as DB schema only"
    elif has_docs:
        data["status"] = "Mentioned in docs only"
    else:
        data["status"] = "Not found"
        
    print(f"Pack: {pack} | Status: {data['status']} | Code: {data['code_path']} | Schema: {data['schema_path']} | Docs: {data['doc_path']}")
