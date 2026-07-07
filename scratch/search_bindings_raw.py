import os

workspace = r"c:\Users\LENOVO\Desktop\senti_v2"
agents_dir = os.path.join(workspace, "agents")

tools_refs = []
workers_refs = []

for r, ds, fs in os.walk(agents_dir):
    ds[:] = [d for d in ds if d not in ['node_modules', 'target', '.git', '.gemini', '.agents', 'brain', 'scratch']]
    for f in fs:
        if f.endswith('.toml') and f != "Cargo.toml":
            fp = os.path.join(r, f)
            with open(fp, "r", encoding="utf-8") as file:
                content = file.read()
            if "[[tools]]" in content or "tools =" in content:
                tools_refs.append(fp)
            if "[[workers]]" in content or "workers =" in content:
                workers_refs.append(fp)

print("Agents with tools:", len(tools_refs))
print("Agents with workers:", len(workers_refs))
if tools_refs:
    print("Example tools agent:", tools_refs[0])
if workers_refs:
    print("Example workers agent:", workers_refs[0])
