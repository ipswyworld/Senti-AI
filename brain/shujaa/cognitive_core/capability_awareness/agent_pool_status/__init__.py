"""
capability_awareness/agent_pool_status/ - Discovers and monitors the status,
metadata, and categories of all configured agents in the Sentinel/Senti workspace.
"""
import os
import sys
from pathlib import Path
from typing import Dict, List, Any

# Add workspace root to load TOML safely if needed, or use python stdlib tomllib
if sys.version_info >= (3, 11):
    import tomllib
else:
    import tomli as tomllib


class AgentPoolStatusMonitor:
    """Discovers and parses agent definition TOML files to expose pool statistics."""

    def __init__(self, agents_dir: str = None):
        if agents_dir is None:
            # Default path relative to workspace or shujaa
            self.agents_dir = Path("c:/Users/LENOVO/Desktop/senti_v2/agents")
        else:
            self.agents_dir = Path(agents_dir)

    def list_agent_categories(self) -> List[str]:
        """Lists categories based on subdirectories under the agents folder."""
        if not self.agents_dir.exists():
            return []
        
        categories = []
        customer_dir = self.agents_dir / "customer"
        if customer_dir.exists():
            for entry in customer_dir.iterdir():
                if entry.is_dir():
                    categories.append(entry.name)
        return categories

    def get_agent_pool_summary(self) -> Dict[str, Any]:
        """Scans all TOML files under agents/customer and aggregates metadata."""
        summary = {"total_agents": 0, "categories": {}, "agents": []}
        
        if not self.agents_dir.exists():
            return summary

        customer_dir = self.agents_dir / "customer"
        if not customer_dir.exists():
            return summary

        for root, _, files in os.walk(customer_dir):
            for file in files:
                if file.endswith(".toml"):
                    file_path = Path(root) / file
                    try:
                        with open(file_path, "rb") as f:
                            data = tomllib.load(f)
                        
                        agent_id = data.get("id", file_path.stem)
                        name = data.get("name", agent_id)
                        category = Path(root).relative_to(customer_dir).parts[0]
                        
                        summary["total_agents"] += 1
                        if category not in summary["categories"]:
                            summary["categories"][category] = 0
                        summary["categories"][category] += 1
                        
                        summary["agents"].append({
                            "id": agent_id,
                            "name": name,
                            "category": category,
                            "file_path": str(file_path),
                            "description": data.get("description", "")
                        })
                    except Exception:
                        # Gracefully skip malformed agent files
                        continue

        return summary
