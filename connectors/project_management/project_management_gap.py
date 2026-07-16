# connectors/project_management/project_management_gap.py
#
# Layer 19, Part 3: was an empty pre-scaffolded folder. Real, honest
# gap - verified no connector to any external project-management tool
# (Jira, Asana, Trello, Linear, etc.) exists anywhere in this codebase
# (no matches for "project_management"/"projectmanagement" under
# core/api/src or core/src).

REAL_GAP = "No connector to an external project-management tool (Jira, Asana, Trello, Linear, etc.) exists. Would need a real OAuth client + issue/task sync per vendor - none built yet."

if __name__ == "__main__":
    print(f"[connectors/project_management] REAL GAP: {REAL_GAP}")
