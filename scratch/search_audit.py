import os

search_terms = [
    'stepup_events', 'step_up', 'tamper', 'append_only', 
    'legal_hold', 'consent', 'retention', 'backtesting', 
    'paper_trading', 'regime', 'attribution', 
    'ocr', 'sandbox', 'simulator', 'rls', 'acl',
    'announcement', 'lineage'
]
exclude_dirs = {'.git', 'target', 'node_modules', 'build', 'dist', '.svelte-kit', '.cargo', '__pycache__'}

found = []
for root, dirs, files in os.walk('.'):
    # Prune excluded directories in-place
    dirs[:] = [d for d in dirs if d not in exclude_dirs]
    for f in files:
        path = os.path.join(root, f)
        if 'backend\\src\\' in path or 'backend/src/' in path or 'backend\\migrations\\' in path or 'backend/migrations/' in path:
            try:
                with open(path, 'r', encoding='utf-8', errors='ignore') as file:
                    content = file.read()
                    for term in search_terms:
                        if term in content:
                            found.append((path, term))
            except Exception:
                pass

for path, term in found:
    print(f"{path}: matched '{term}'")
