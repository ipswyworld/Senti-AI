import os

def main():
    migrations_dir = r"c:\Users\LENOVO\Desktop\senti_v2\backend\migrations"
    for f in sorted(os.listdir(migrations_dir)):
        if f.endswith(".sql"):
            path = os.path.join(migrations_dir, f)
            with open(path, "r", encoding="utf-8") as sql_file:
                content = sql_file.read()
                if "mpesa" in content.lower():
                    print(f"Found 'mpesa' in {f}")
                if "mpesa_transactions" in content.lower():
                    print(f"Found 'mpesa_transactions' in {f}")

if __name__ == "__main__":
    main()
