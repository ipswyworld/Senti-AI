import os

def main():
    root_dir = r"c:\Users\LENOVO\Desktop\senti_v2"
    for root, dirs, files in os.walk(root_dir):
        # Skip some common large dirs to avoid slow search
        for d in ["node_modules", "target", ".git", ".gemini", "dist"]:
            if d in dirs:
                dirs.remove(d)
        for f in files:
            if f == "package.json":
                print(os.path.join(root, f))

if __name__ == "__main__":
    main()
