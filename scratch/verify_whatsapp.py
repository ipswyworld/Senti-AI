import urllib.request
import json
import sys

base_url = "http://localhost:8000"

def request(path, payload=None, method="POST", query_params=""):
    url = base_url + path
    if query_params:
        url += "?" + query_params
    headers = {"Content-Type": "application/json"}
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
    print("TEST: WhatsApp Webhook Challenge Verification (GET)")
    print("=========================================")
    query_params = "hub.mode=subscribe&hub.challenge=test_challenge_123&hub.verify_token=senti_whatsapp_verify_token_dev_%21%21%21"
    status, body = request("/api/v2/webhook/whatsapp", method="GET", query_params=query_params)
    print(f"Status: {status}")
    print(f"Response: {body}")
    
    if status != 200 or body != "test_challenge_123":
        print("WhatsApp webhook challenge verification failed.")
        sys.exit(1)
        
    print("\n=========================================")
    print("TEST: WhatsApp Webhook Message Processing (POST)")
    print("=========================================")
    payload = {
        "object": "whatsapp_business_account",
        "entry": [
            {
                "id": "123456789",
                "changes": [
                    {
                        "field": "messages",
                        "value": {
                            "messaging_product": "whatsapp",
                            "metadata": {
                                "display_phone_number": "254700000000",
                                "phone_number_id": "987654321"
                            },
                            "contacts": [
                                {
                                    "profile": {
                                        "name": "WhatsApp Test User"
                                    },
                                    "wa_id": "254712345678"
                                }
                            ],
                            "messages": [
                                {
                                    "from": "254712345678",
                                    "id": "wamid.mockmsgid12345",
                                    "timestamp": "1675200000",
                                    "type": "text",
                                    "text": {
                                        "body": "Calculate PAYE for KES 50000"
                                    }
                                }
                            ]
                        }
                    }
                ]
            }
        ]
    }
    
    status, body = request("/api/v2/webhook/whatsapp", payload=payload, method="POST")
    print(f"Status: {status}")
    print(f"Response: {body}")
    
    if status == 200:
        print("\nALL WHATSAPP WEBHOOK TESTS PASSED SUCCESSFULLY!")
        sys.exit(0)
    else:
        print("WhatsApp message processing failed.")
        sys.exit(1)

if __name__ == "__main__":
    run()
