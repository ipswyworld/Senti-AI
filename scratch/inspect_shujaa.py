import os

workspace = r"c:\Users\LENOVO\Desktop\senti_v2"
shujaa_dir = os.path.join(workspace, "brain", "shujaa")

total_dirs = 0
empty_dirs = 0
populated_dirs = []

for r, ds, fs in os.walk(shujaa_dir):
    total_dirs += 1
    if not fs:
        # Check if any subdirectories have files
        has_files_deep = False
        for sub_r, sub_ds, sub_fs in os.walk(r):
            if sub_fs:
                has_files_deep = True
                break
        if not has_files_deep:
            empty_dirs += 1
    else:
        populated_dirs.append((os.path.relpath(r, workspace), len(fs)))

print(f"Total directories in brain/shujaa: {total_dirs}")
print(f"Empty directories (with no files anywhere under them): {empty_dirs}")
print("Populated directories:")
for d, fc in populated_dirs:
    print(f"  {d} ({fc} files)")
