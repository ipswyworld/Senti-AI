import urllib.request
import json
import sys

base_url = "http://localhost:8000"

def request(path, payload):
    url = base_url + path
    headers = {"Content-Type": "application/json"}
    data = json.dumps(payload).encode("utf-8")
    req = urllib.request.Request(url, data=data, headers=headers, method="POST")
    try:
        with urllib.request.urlopen(req, timeout=10) as response:
            res_body = response.read().decode("utf-8")
            return response.status, json.loads(res_body) if res_body else None
    except urllib.error.HTTPError as e:
        try:
            res_body = e.read().decode("utf-8")
            return e.code, json.loads(res_body) if res_body else e.reason
        except Exception:
            return e.code, e.reason
    except Exception as e:
        return 999, str(e)

def run():
    print("=========================================")
    print("TEST: Register Telegram User")
    print("=========================================")
    status, body = request("/api/v2/auth/telegram/register", {
        "telegram_id": 123456789,
        "name": "Test Telegram User",
        "username": "test_tg_user"
    })
    print(f"Status: {status}")
    print(f"Response: {json.dumps(body, indent=2)}")
    
    if status != 200:
        print("Telegram registration failed.")
        sys.exit(1)
        
    print("\n=========================================")
    print("TEST: Login Telegram User")
    print("=========================================")
    status, body = request("/api/v2/auth/telegram/login", {
        "telegram_id": 123456789,
        "name": "Test Telegram User",
        "username": "test_tg_user"
    })
    print(f"Status: {status}")
    print(f"Response: {json.dumps(body, indent=2)}")
    
    if status == 200:
        print("\nALL TELEGRAM AUTH VERIFICATION TESTS PASSED SUCCESSFULLY!")
        sys.exit(0)
    else:
        print("Telegram login failed.")
        sys.exit(1)

if __name__ == "__main__":
    run()
