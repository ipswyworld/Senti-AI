import json

log_file = r"C:\Users\LENOVO\.gemini\antigravity\brain\5b1b3aa0-e23a-44d3-b59e-b51c242e65fe\.system_generated\logs\transcript_full.jsonl"
with open(log_file, "r", encoding="utf-8") as f:
    for i, line in enumerate(f):
        if i == 1894:
            data = json.loads(line)
            content = data.get("content", "")
            with open("old_query.txt", "w", encoding="utf-8") as out:
                out.write(content)
            print("Successfully wrote Line 1894 to old_query.txt")
            break
