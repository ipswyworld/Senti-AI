with open(r"C:\Users\LENOVO\.gemini\antigravity\brain\5b1b3aa0-e23a-44d3-b59e-b51c242e65fe\scratch\phase5_prompt.txt", "r", encoding="utf-8") as f:
    content = f.read()

start_marker = "Create backend\\src\\api\\middleware\\rate_limit_middleware.rs:"
end_marker = "Create backend\\src\\api\\middleware\\mod.rs:"

start_idx = content.find(start_marker)
end_idx = content.find(end_marker)

if start_idx != -1 and end_idx != -1:
    code = content[start_idx + len(start_marker):end_idx].strip()
    lines = code.splitlines()
    if lines and "═══" in lines[0] or "───" in lines[0]:
        lines = lines[1:]
    clean_code = "\n".join(lines).strip()
    
    import os
    os.makedirs(r"C:\Users\LENOVO\Desktop\senti_v2\backend\src\api\middleware", exist_ok=True)
    with open(r"C:\Users\LENOVO\Desktop\senti_v2\backend\src\api\middleware\rate_limit_middleware.rs", "w", encoding="utf-8") as out:
        out.write(clean_code)
    print("Successfully extracted rate_limit_middleware.rs")
else:
    print(f"Markers not found: start_idx={start_idx}, end_idx={end_idx}")
