#!/usr/bin/env python3
"""O-5: turns pack manifests into MCP connection registrations.

    python packs/compile_to_mcp.py [--out FILE] [--strict]

A plugin is an MCP server, and a pack's manifest only describes one. A pack that has a server says so in its manifest:

    "mcp": {"server_url": "https://...", "auth_type": "bearer",
            "contract": {"dataset": "...", "purpose": "...", "allowed_fields": ["..."],
                         "retention_days": 0, "processing_location": "..."}}

The output lists one entry per such pack: `connection` is the body for POST /api/v2/mcp/connections and `contract` the
body for PUT /api/v2/mcp/connections/:id/contract. Packs without an `mcp` block are listed as `not_servers`: nothing is
registered for them. Tokens never belong in a manifest and are refused; --strict exits 1 if any manifest is wrong.
"""
import argparse
import json
import sys
from pathlib import Path
from urllib.parse import urlsplit

ROOT = Path(__file__).resolve().parent
AUTH_TYPES = {"none", "bearer", "oauth2", "api_key"}
CONTRACT_FIELDS = {"dataset": str, "purpose": str, "allowed_fields": list, "retention_days": int, "processing_location": str}


def compile_pack(manifest: dict) -> dict | None:
    """The registration for one manifest, or None when it has no server. ValueError says what is wrong with it."""
    mcp = manifest.get("mcp")
    if mcp is None:
        return None
    if not isinstance(mcp, dict):
        raise ValueError("mcp must be an object")
    if unknown := set(mcp) - {"server_url", "auth_type", "contract"}:
        raise ValueError(f"unknown mcp field(s): {', '.join(sorted(unknown))}")
    url = urlsplit(str(mcp.get("server_url", "")))
    if url.scheme != "https" or not url.hostname or url.username or url.password:
        raise ValueError("server_url must be an https address without credentials")
    auth = mcp.get("auth_type", "none")
    if auth not in AUTH_TYPES:
        raise ValueError(f"auth_type must be one of {', '.join(sorted(AUTH_TYPES))}")
    contract = mcp.get("contract")
    if not isinstance(contract, dict) or set(contract) != set(CONTRACT_FIELDS):
        raise ValueError(f"contract needs exactly: {', '.join(CONTRACT_FIELDS)}")
    for name, kind in CONTRACT_FIELDS.items():
        if type(contract[name]) is not kind:
            raise ValueError(f"contract.{name} must be a {kind.__name__}")
    if contract["retention_days"] < 0 or not all(isinstance(f, str) and f for f in contract["allowed_fields"]):
        raise ValueError("contract has a negative retention or an empty field name")
    return {
        "pack_key": manifest["pack_key"],
        "version": manifest.get("version", "1.0.0"),
        "required_permissions": manifest.get("required_permissions", []),
        "connection": {"item_slug": manifest["pack_key"], "server_name": manifest["display_name"],
                       "server_url": url.geturl(), "auth_type": auth},
        "contract": contract,
    }


def compile_all(root: Path = ROOT) -> dict:
    out: dict = {"servers": [], "not_servers": [], "errors": []}
    for path in sorted(root.rglob("manifest.json")):
        name = path.relative_to(root).as_posix()
        try:
            manifest = json.loads(path.read_text(encoding="utf-8"))
            entry = compile_pack(manifest)
        except KeyError as e:
            out["errors"].append({"manifest": name, "error": f"missing {e}"})
        except ValueError as e:
            out["errors"].append({"manifest": name, "error": str(e)})
        else:
            if entry:
                out["servers"].append(entry)
            else:
                out["not_servers"].append(manifest.get("pack_key", name))
    return out


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--out", type=Path)
    ap.add_argument("--strict", action="store_true")
    args = ap.parse_args()
    result = compile_all()
    text = json.dumps(result, indent=2) + "\n"
    if args.out:
        args.out.write_text(text, encoding="utf-8")
    else:
        print(text, end="")
    print(f"{len(result['servers'])} server(s), {len(result['not_servers'])} pack(s) without a server, "
          f"{len(result['errors'])} error(s)", file=sys.stderr)
    return 1 if args.strict and result["errors"] else 0


if __name__ == "__main__":
    sys.exit(main())
