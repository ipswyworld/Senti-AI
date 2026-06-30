import subprocess
import time
import urllib.request
import json
import sys

def request(url, payload=None):
    headers = {"Content-Type": "application/json"}
    data = json.dumps(payload).encode("utf-8") if payload is not None else None
    req = urllib.request.Request(url, data=data, headers=headers, method="POST" if payload is not None else "GET")
    try:
        with urllib.request.urlopen(req, timeout=5) as response:
            return response.status, json.loads(response.read().decode("utf-8"))
    except Exception as e:
        return 999, str(e)

def run():
    print("=========================================")
    print("STARTING SERVICES...")
    print("=========================================")
    
    # Start M-Pesa Worker on Port 8312
    mpesa_proc = subprocess.Popen(
        [sys.executable, "senti_ml/payments/mpesa.py"],
        cwd="."
    )
    
    # Start Subscription Service on Port 8313
    subs_proc = subprocess.Popen(
        [sys.executable, "senti_ml/subscriptions/detector.py"],
        cwd="."
    )
    
    # Wait for startup
    time.sleep(3)
    
    success = True
    try:
        # Test 1: M-Pesa Health
        print("\nTEST 1: M-Pesa Worker Health check...")
        status, body = request("http://localhost:8312/health")
        print(f"Status: {status}")
        print(f"Response: {json.dumps(body, indent=2)}")
        if status != 200:
            success = False
            
        # Test 2: Subscriptions Health
        print("\nTEST 2: Subscription Intelligence Health check...")
        status, body = request("http://localhost:8313/health")
        print(f"Status: {status}")
        print(f"Response: {json.dumps(body, indent=2)}")
        if status != 200:
            success = False
            
        # Test 3: Subscription Detection Functional Test
        print("\nTEST 3: Subscription Detection functional validation...")
        payload = {
            "user_hash": "test_user_001",
            "transactions": [
                {"description": "Pay to Netflix", "amount": 1100.0, "date": "2026-05-19T10:00:00"},
                {"description": "Pay to Netflix", "amount": 1100.0, "date": "2026-06-19T10:00:00"}
            ]
        }
        status, body = request("http://localhost:8313/subscriptions/detect", payload)
        print(f"Status: {status}")
        print(f"Response: {json.dumps(body, indent=2)}")
        
        if status != 200 or body.get("detected") != 1:
            print("ERROR: Expected to detect 1 subscription!")
            success = False
        else:
            sub = body["subscriptions"][0]
            if sub["merchant"] != "Netflix" or sub["cadence"] != "monthly" or sub["amount"] != 1100.0:
                print("ERROR: Incorrect subscription details detected!")
                success = False
                
    finally:
        print("\n=========================================")
        print("SHUTTING DOWN SERVICES...")
        print("=========================================")
        mpesa_proc.terminate()
        subs_proc.terminate()
        mpesa_proc.wait()
        subs_proc.wait()
        
    if success:
        print("\nALL VERIFICATION TESTS FOR C1 AND C2 PASSED SUCCESSFULLY!")
        sys.exit(0)
    else:
        print("\nSOME VERIFICATION TESTS FAILED.")
        sys.exit(1)

if __name__ == "__main__":
    run()
