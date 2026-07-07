import os
import re

workspace = r"c:\Users\LENOVO\Desktop\senti_v2"
ml_dir = os.path.join(workspace, "models", "senti_ml")

for r, ds, fs in os.walk(ml_dir):
    for f in fs:
        if f.endswith('.py'):
            fp = os.path.join(r, f)
            with open(fp, 'r', encoding='utf-8', errors='ignore') as file:
                content = file.read()
            # search for Qwen, HuggingFace, model, weight, or load
            matches = []
            for idx, line in enumerate(content.splitlines()):
                if any(x in line.lower() for x in ["qwen", "huggingface", "unsloth", "model_name", "model_path", "lora"]):
                    matches.append((idx + 1, line.strip()))
            if matches:
                print(f"File: {os.path.relpath(fp, workspace)}")
                for match in matches[:5]:
                    print(f"  Line {match[0]}: {match[1]}")
