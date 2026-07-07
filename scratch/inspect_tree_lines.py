import sys

sys.stdout.reconfigure(encoding='utf-8')

with open('scratch/clean_repo_tree.txt', 'r', encoding='utf-8') as f:
    lines = f.readlines()

print("Total lines in clean tree:", len(lines))
print("\n--- FIRST 100 LINES ---")
for l in lines[:100]:
    print(l.rstrip())

print("\n--- LAST 100 LINES ---")
for l in lines[-100:]:
    print(l.rstrip())
