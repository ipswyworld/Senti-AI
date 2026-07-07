import sys

sys.stdout.reconfigure(encoding='utf-8')

with open('scratch/non_empty_repo_tree.txt', 'r', encoding='utf-8') as f:
    lines = f.readlines()

print("Total lines:", len(lines))
# print lines from 200 to 300
print("\n--- LINES 200 TO 300 ---")
for i in range(200, min(300, len(lines))):
    print(f"{i}: {lines[i].rstrip()}")
