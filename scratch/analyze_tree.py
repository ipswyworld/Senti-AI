with open('scratch/repo_tree.txt', 'r', encoding='utf-8') as f:
    lines = f.readlines()

print('Total lines:', len(lines))
# Count lines containing a slash (directory) vs file lines
dirs = 0
files = 0
for l in lines:
    if l.strip().endswith('/'):
        dirs += 1
    else:
        files += 1

print('Directory lines:', dirs)
print('File lines:', files)
