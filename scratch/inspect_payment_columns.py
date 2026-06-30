import psycopg2

def main():
    conn_str = "postgres://senti:senti_dev_password@127.0.0.1:54321/senti_db"
    
    try:
        conn = psycopg2.connect(conn_str)
        cur = conn.cursor()
        
        print("\nColumns in table 'canonical_payments':")
        cur.execute("""
            SELECT column_name, data_type, is_nullable
            FROM information_schema.columns
            WHERE table_schema = 'public' AND table_name = 'canonical_payments'
            ORDER BY ordinal_position;
        """)
        for r in cur.fetchall():
            print(f"  - {r[0]} ({r[1]}, nullable={r[2]})")
            
        cur.close()
        conn.close()
    except Exception as e:
        print("Error connecting to database:", e)

if __name__ == "__main__":
    main()
