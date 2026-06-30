import sys

def main():
    print("Python version:", sys.version)
    
    # Try importing common PG adapters
    for adapter in ["psycopg2", "psycopg", "pg8000", "asyncpg"]:
        try:
            mod = __import__(adapter)
            print(f"Success: {adapter} is installed")
        except ImportError:
            print(f"Failed: {adapter} is not installed")

if __name__ == "__main__":
    main()
