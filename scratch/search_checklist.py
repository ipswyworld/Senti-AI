import sys

def main():
    sys.stdout.reconfigure(encoding='utf-8')
    path = r"c:\Users\LENOVO\Desktop\senti_v2\SENTI_V2_CHECKLIST.md"
    with open(path, "r", encoding="utf-8") as f:
        lines = f.readlines()
    for i, line in enumerate(lines, 1):
        if "superadmin" in line.lower() or "admin" in line.lower():
            print(f"L{i}: {line.strip()}")

if __name__ == "__main__":
    main()
