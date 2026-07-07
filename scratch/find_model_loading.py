import os

workspace = r"c:\Users\LENOVO\Desktop\senti_v2"
ml_dir = os.path.join(workspace, "models", "senti_ml")

loading_refs = []

for r, ds, fs in os.walk(ml_dir):
    for f in fs:
        if f.endswith('.py'):
            fp = os.path.join(r, f)
            with open(fp, 'r', encoding='utf-8', errors='ignore') as file:
                content = file.read()
            # Look for common model loading functions
            keywords = ["AutoModel", "AutoTokenizer", "pipeline", "torch.load", "load_state_dict", "Unsloth", "PeftModel"]
            for idx, line in enumerate(content.splitlines()):
                if any(kw in line for kw in keywords):
                    loading_refs.append((os.path.relpath(fp, workspace), idx + 1, line.strip()))

print(f"Total loading references found: {len(loading_refs)}")
for ref in loading_refs[:30]:
    print(f"File: {ref[0]} | Line {ref[1]}: {ref[2]}")
