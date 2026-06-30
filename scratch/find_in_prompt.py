import re
import sys

file_path = r"C:\Users\LENOVO\.gemini\antigravity\brain\5b1b3aa0-e23a-44d3-b59e-b51c242e65fe\scratch\phase5_prompt.txt"
with open(file_path, "r", encoding="utf-8") as f:
    content = f.read()

matches = re.finditer(r"(Create|Replace|Update)\s+(backend\\[^\s:]+|[a-zA-Z0-9_\-\.\\]+)", content, re.IGNORECASE)
with open("find_in_prompt_results.txt", "w", encoding="utf-8") as out:
    for m in matches:
        out.write(f"Match: {m.group(0)} at position {m.start()}\n")
        snippet = content[m.start():m.start()+800]
        out.write(snippet)
        out.write("\n" + "-" * 50 + "\n")

print("Wrote matches to find_in_prompt_results.txt")
