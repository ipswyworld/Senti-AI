import os

def main():
    web_dir = r"c:\Users\LENOVO\Desktop\senti_v2\web"
    for root, dirs, files in os.walk(web_dir):
        for f in files:
            if f.endswith((".js", ".jsx", ".json", ".html")):
                path = os.path.join(root, f)
                with open(path, "r", encoding="utf-8", errors="ignore") as file:
                    content = file.read()
                    if "frontend" in content or "apps/superadmin" in content:
                        print(f"Found reference in {path}")

if __name__ == "__main__":
    main()
