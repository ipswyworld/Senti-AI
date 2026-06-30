import os
import psycopg2

def main():
    conn_str = "postgres://senti:senti_dev_password@127.0.0.1:54321/senti_db"
    migrations_dir = r"c:\Users\LENOVO\Desktop\senti_v2\backend\migrations"
    
    try:
        conn = psycopg2.connect(conn_str)
        conn.autocommit = True
        cur = conn.cursor()
        
        # List and sort migrations
        files = sorted([f for f in os.listdir(migrations_dir) if f.endswith(".sql")])
        
        print(f"Found {len(files)} migration files.")
        for f in files:
            path = os.path.join(migrations_dir, f)
            print(f"Applying migration: {f}...")
            with open(path, "r", encoding="utf-8") as sql_file:
                sql_content = sql_file.read()
                
            try:
                # We split by semicolon if we want to run them statement by statement or just run the whole block
                # psycopg2 handles multi-statement query blocks well, but let's run them in a transaction/block
                cur.execute(sql_content)
                print(f" - Success")
            except Exception as e:
                print(f" - Error applying {f}: {e}")
                # Some migrations might have minor syntax or duplicate constraint errors, let's continue
                
        cur.close()
        conn.close()
        print("Migration application finished.")
    except Exception as e:
        print("Database connection error:", e)

if __name__ == "__main__":
    main()
