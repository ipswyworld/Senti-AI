import psycopg2

def main():
    conn_str = "postgres://senti:senti_dev_password@127.0.0.1:54321/senti_db"
    try:
        conn = psycopg2.connect(conn_str)
        cur = conn.cursor()
        
        # Get tables
        cur.execute("""
            SELECT table_name 
            FROM information_schema.tables 
            WHERE table_schema = 'public' 
            ORDER BY table_name;
        """)
        tables = [r[0] for r in cur.fetchall()]
        print("Tables in database:")
        for t in tables:
            print(f" - {t}")
            
        cur.close()
        conn.close()
    except Exception as e:
        print("Error connecting to database:", e)

if __name__ == "__main__":
    main()
