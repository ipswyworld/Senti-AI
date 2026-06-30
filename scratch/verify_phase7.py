import urllib.request
import json
import urllib.error

def request(url, method="GET", headers=None, data=None):
    if headers is None:
        headers = {}
    req = urllib.request.Request(url, method=method, headers=headers)
    if data is not None:
        req.data = json.dumps(data).encode("utf-8")
        req.add_header("Content-Type", "application/json")
    try:
        with urllib.request.urlopen(req) as res:
            return res.status, json.loads(res.read().decode("utf-8"))
    except urllib.error.HTTPError as e:
        try:
            body = json.loads(e.read().decode("utf-8"))
        except Exception:
            body = e.reason
        return e.code, body

def run_tests():
    print("=== STARTING PHASE 7 & 8 VERIFICATION ===")
    
    # 1. Register user
    payload = {"phone": "0711122233", "name": "jb"}
    status, body = request("http://localhost:8000/api/v2/auth/register", "POST", data=payload)
    print(f"Register status: {status}")
    if status != 200:
        print("Registration failed.")
        return
        
    token = body["token"]
    headers = {"Authorization": f"Bearer {token}"}
    
    # 2. Create chat thread
    thread_payload = {"title": "Test Thread", "thread_type": "chat"}
    status, thread_body = request("http://localhost:8000/api/v2/chat/thread", "POST", headers=headers, data=thread_payload)
    print(f"Create thread status: {status}")
    print(f"Create thread body: {json.dumps(thread_body, indent=2)}")
    if status != 200:
        return
        
    thread_id = thread_body["thread_id"]
    
    # 3. List threads
    status, threads = request("http://localhost:8000/api/v2/chat/thread", "GET", headers=headers)
    print(f"List threads status: {status}")
    print(f"Threads count: {len(threads)}")
    
    # 4. Send chat message
    msg_payload = {"content": "Calculate PAYE for KES 50000", "thread_id": thread_id}
    status, msg_res = request("http://localhost:8000/api/v2/chat/message", "POST", headers=headers, data=msg_payload)
    print(f"Send message status: {status}")
    print(f"Send message body: {json.dumps(msg_res, indent=2)}")
    
    # 5. List documents (expecting empty/none yet)
    status, docs = request("http://localhost:8000/api/v2/documents", "GET", headers=headers)
    print(f"List documents status: {status}")
    print(f"Docs count: {len(docs)}")
    
    # 6. List tasks
    status, tasks = request("http://localhost:8000/api/v2/tasks", "GET", headers=headers)
    print(f"List tasks status: {status}")
    print(f"Tasks count: {len(tasks)}")

    # 7. Reload capabilities
    status, reload_res = request("http://localhost:8000/api/v2/admin/capabilities/reload", "POST", headers=headers)
    print(f"Reload capabilities status: {status}")
    print(f"Reload body: {json.dumps(reload_res, indent=2)}")

if __name__ == "__main__":
    run_tests()
