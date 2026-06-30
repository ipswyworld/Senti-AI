import urllib.request
import json
import urllib.error
import sys
import time

base_url = "http://localhost:8000"

def request(path, payload=None, method="POST", headers=None, query_params=""):
    url = base_url + path
    if query_params:
        url += "?" + query_params
    if headers is None:
        headers = {}
    if "Content-Type" not in headers:
        headers["Content-Type"] = "application/json"
    
    data = json.dumps(payload).encode("utf-8") if payload is not None else None
    req = urllib.request.Request(url, data=data, headers=headers, method=method)
    try:
        with urllib.request.urlopen(req, timeout=10) as response:
            res_body = response.read().decode("utf-8")
            try:
                return response.status, json.loads(res_body) if res_body else None
            except Exception:
                return response.status, res_body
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
    print("TEST 1: Register User & Obtain JWT")
    print("=========================================")
    phone = f"0799{int(time.time()) % 1000000:06d}"
    reg_payload = {"phone": phone, "name": "Dev User"}
    status, reg_body = request("/api/v2/auth/register", payload=reg_payload)
    print(f"Register status: {status}")
    if status != 200:
        print("Registration failed.")
        sys.exit(1)
        
    token = reg_body["token"]
    jwt_headers = {"Authorization": f"Bearer {token}"}
    print("Obtained JWT successfully.")

    print("\n=========================================")
    print("TEST 2: Create API Key")
    print("=========================================")
    key_payload = {
        "name": "My test key",
        "environment": "sandbox",
        "permissions": ["read", "write"],
        "rate_limit_rpm": 100,
        "expires_in_days": 30
    }
    status, key_body = request("/api/v2/developer/keys", payload=key_payload, headers=jwt_headers)
    print(f"Create key status: {status}")
    print(f"Key body keys: {list(key_body.keys()) if key_body else None}")
    
    if status != 200 or "key" not in key_body:
        print("Key creation failed.")
        sys.exit(1)
        
    full_key = key_body["key"]
    key_id = key_body["key_id"]
    print(f"Created API Key successfully: {full_key[:12]}...")

    print("\n=========================================")
    print("TEST 3: List API Keys")
    print("=========================================")
    status, list_body = request("/api/v2/developer/keys", method="GET", headers=jwt_headers)
    print(f"List status: {status}")
    print(f"Keys found: {len(list_body) if list_body else 0}")
    if status != 200 or not list_body:
        print("Listing keys failed.")
        sys.exit(1)

    print("\n=========================================")
    print("TEST 4: Authenticate with X-Senti-Key header")
    print("=========================================")
    senti_key_headers = {"X-Senti-Key": full_key}
    query_payload = {"query": "Calculate PAYE for KES 60000"}
    status, query_body = request("/api/v2/personal/process", payload=query_payload, headers=senti_key_headers)
    print(f"Process query status: {status}")
    print(f"Query response: {query_body.get('data', {}).get('response') if query_body else None}")
    if status != 200 or not query_body:
        print("Auth via X-Senti-Key failed.")
        sys.exit(1)

    print("\n=========================================")
    print("TEST 5: Authenticate with Authorization Bearer <api_key> header")
    print("=========================================")
    bearer_key_headers = {"Authorization": f"Bearer {full_key}"}
    status, query_body2 = request("/api/v2/personal/process", payload=query_payload, headers=bearer_key_headers)
    print(f"Process query status: {status}")
    print(f"Query response: {query_body2.get('data', {}).get('response') if query_body2 else None}")
    if status != 200 or not query_body2:
        print("Auth via Bearer API key failed.")
        sys.exit(1)

    print("\n=========================================")
    print("TEST 6: Register Webhook")
    print("=========================================")
    webhook_payload = {
        "url": "http://localhost:8000/health",
        "events": ["payment.succeeded", "sacco.breach"]
    }
    status, webhook_body = request("/api/v2/developer/webhooks", payload=webhook_payload, headers=jwt_headers)
    print(f"Create webhook status: {status}")
    if status != 200 or "secret" not in webhook_body:
        print("Webhook registration failed.")
        sys.exit(1)
    print("Registered webhook successfully.")

    print("\n=========================================")
    print("TEST 7: List Webhooks")
    print("=========================================")
    status, webhooks_list = request("/api/v2/developer/webhooks", method="GET", headers=jwt_headers)
    print(f"List webhooks status: {status}")
    print(f"Webhooks found: {len(webhooks_list) if webhooks_list else 0}")
    if status != 200 or not webhooks_list:
        print("Listing webhooks failed.")
        sys.exit(1)

    print("\n=========================================")
    print("TEST 8: Revoke API Key")
    print("=========================================")
    status, revoke_body = request(f"/api/v2/developer/keys/{key_id}", method="DELETE", headers=jwt_headers)
    print(f"Revoke key status: {status}")
    print(f"Revoke response: {revoke_body}")
    if status != 200:
        print("Revoking key failed.")
        sys.exit(1)

    print("\n=========================================")
    print("TEST 9: Accessing with Revoked API Key (expecting 401)")
    print("=========================================")
    status, query_body3 = request("/api/v2/personal/process", payload=query_payload, headers=senti_key_headers)
    print(f"Process query status: {status}")
    print(f"Response body: {query_body3}")
    if status != 401:
        print("Revoked API Key was not rejected.")
        sys.exit(1)
        
    print("\n=========================================")
    print("TEST 10: Usage Metrics Check")
    print("=========================================")
    status, usage_body = request("/api/v2/developer/usage", method="GET", headers=jwt_headers)
    print(f"Usage metrics status: {status}")
    print(f"Usage body: {usage_body}")
    if status != 200:
        print("Fetching usage metrics failed.")
        sys.exit(1)

    print("\nALL DEVELOPER LAYER TESTS COMPLETED SUCCESSFULLY!")
    sys.exit(0)

if __name__ == "__main__":
    run()
