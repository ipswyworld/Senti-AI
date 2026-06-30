import os

search_dir = r"C:\Users\LENOVO\Desktop\senti_v2\core\src"
for root, dirs, files in os.walk(search_dir):
    for file in files:
        if file.endswith(".rs"):
            path = os.path.join(root, file)
            with open(path, "r", encoding="utf-8") as f:
                content = f.read()
                if "LoadedContext" in content:
                    print(f"Found LoadedContext in {path}")
                    # Find line numbers of LoadedContext
                    lines = content.splitlines()
                    for idx, line in enumerate(lines):
                        if "LoadedContext" in line:
                            print(f"  Line {idx+1}: {line}")
