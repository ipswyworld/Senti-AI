#!/usr/bin/env python3
"""W8: bind agent tools by rule per domain (owner decision 2026-12-05).

  python scripts/agents/w8_bindings.py            # write docs/agents/W8_TOOL_MATRIX.md (review page), change nothing
  python scripts/agents/w8_bindings.py --apply    # append the added tools to each agent's TOML

Rules, in order:
  R1  An agent keeps the tools it already has (families were generated uniformly and are domain-aligned).
  R2  Every agent in a family gets that family's additions below.
  R3  Money tools (payments.*, the only External side effects) are bound only to banking.payment and
      banking.transfer, and every call is held for a second person's approval by the engine's gate.
  R4  Tools served by the five unbuilt worker ports (8303-8307: doc.*, bank.*, ins.*, sacco.* except
      loan_decision, audit.*; queue A-47) are never ADDED; existing ones stay and are flagged.
      Composite agent.* tools built on them (alco, audit_basic, par_remediate, sasra_return) are not added either.
  R5  Customer agents never get team.* or platform.* tools (also enforced at run time by tier).
  R6  At most 12 tools per agent.
"""
import re
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
REGISTRY = ROOT / "core" / "src" / "tools" / "registry.rs"
MAX_TOOLS = 12
UNBUILT_PORTS = {"8303", "8304", "8305", "8306", "8307"}
UNBUILT_COMPOSITES = {"agent.alco", "agent.audit_basic", "agent.par_remediate", "agent.sasra_return"}
MONEY_AGENTS = {"banking.payment", "banking.transfer", "integrations.m_pesa"}   # m_pesa: W7, owner OK 2026-12-10

# R2: additions per (group, family). Only tools with a working backend.
ADD = {
    ("customer", "accounting"):           ["analytics.budget_variance", "fee.vat_split", "gen.excel_cashflow", "gen.word_report", "agent.monthly_report"],
    ("customer", "agriculture"):          ["analytics.breakeven", "fee.emi", "gen.excel_budget"],
    ("customer", "automation"):           ["analytics.formula", "gen.csv_export"],
    ("customer", "banking"):              ["fee.emi", "gen.excel_loan_schedule", "know.cbk_circular"],
    ("customer", "banking_institutions"): ["know.cbk_circular", "gen.pptx_board_pack", "gen.word_report"],
    ("customer", "business_advisory"):    ["analytics.breakeven", "analytics.scenario_planner", "gen.pptx_exec_summary", "agent.board_pack"],
    ("customer", "communication"):        ["gen.word_report"],
    ("customer", "compliance"):           ["know.cbk_circular", "gen.word_report"],
    ("customer", "construction"):         ["analytics.breakeven", "fee.vat", "gen.excel_budget"],
    ("customer", "data_bi"):              ["analytics.formula", "gen.chart_bar", "gen.chart_pie", "gen.csv_export"],
    ("customer", "education"):            ["fee.budget", "gen.chart_trend"],
    ("customer", "education_advisory"):   ["gen.pdf_summary"],
    ("customer", "energy"):               ["analytics.breakeven", "gen.excel_budget"],
    ("customer", "erp"):                  ["analytics.budget_variance", "fee.vat", "fee.paye", "gen.excel_budget"],
    ("customer", "healthcare_finance"):   ["analytics.budget_variance", "fee.sha"],
    ("customer", "hospitality"):          ["analytics.breakeven", "fee.vat", "fee.tot"],
    ("customer", "insurance"):            ["know.regulation_lookup", "gen.pdf_summary"],
    ("customer", "integrations"):         ["gen.csv_export"],
    ("customer", "investments"):          ["analytics.formula", "fee.forex", "know.cbk_circular"],
    ("customer", "legal"):                ["know.regulation_lookup", "gen.word_letter", "gen.word_report"],
    ("customer", "logistics"):            ["analytics.breakeven", "fee.vat", "gen.excel_budget"],
    ("customer", "manufacturing"):        ["analytics.breakeven", "analytics.budget_variance", "fee.vat"],
    ("customer", "markets"):              ["analytics.formula", "gen.chart_trend", "know.cbk_circular"],
    ("customer", "personal_finance"):     ["fee.paye", "fee.nssf", "fee.sha", "fee.housing_levy", "fee.emi", "fee.chama_split", "gen.excel_budget"],
    ("customer", "property"):             ["analytics.breakeven", "fee.emi", "gen.excel_loan_schedule"],
    ("customer", "retail"):               ["analytics.breakeven", "fee.vat", "fee.tot"],
    ("customer", "sacco"):                ["fee.chama_split", "know.sasra_guideline", "gen.excel_loan_schedule", "agent.loan_originate"],
    ("customer", "tax"):                  ["fee.nssf", "fee.sha", "fee.housing_levy", "fee.vat_split", "gen.word_report", "agent.tax_filing"],
    ("team", "executive"):                ["gen.pptx_board_pack", "agent.board_pack"],
    ("team", "finance"):                  ["analytics.budget_variance", "fee.paye", "fee.vat", "gen.excel_budget"],
    ("team", "hr"):                       ["fee.paye", "fee.nssf", "fee.sha", "fee.housing_levy", "gen.pdf_payslip", "gen.pdf_offer_letter"],
    ("team", "legal"):                    ["know.regulation_lookup"],
    ("team", "marketing"):                ["gen.chart_trend"],
    ("team", "operations"):               ["analytics.budget_variance"],
    ("team", "sales"):                    ["gen.chart_trend"],
}
ADD_BY_AGENT = {k: ["payments.mpesa_status"] for k in MONEY_AGENTS}   # R3: let payment agents check a payment's status


def registry():
    src = REGISTRY.read_text(encoding="utf-8")
    tools = {}
    for m in re.finditer(r"fn (register_\w+)\(tools: &mut HashMap<String, ToolDef>\) \{(.*?)\n    \}\n", src, re.S):
        body = m.group(2)
        se = re.findall(r"SideEffect::(\w+)", body)
        port = re.findall(r"worker_port:\s*(\w+)", body)
        for n in re.findall(r'\(\s*"([a-z0-9_]+\.[a-z0-9_.]+)"', body):
            tools.setdefault(n, {"side_effect": se[0] if se else "?", "port": port[0] if port else None})
    return tools


def agents():
    out = []
    for group in ("customer", "team", "platform"):
        for f in sorted((ROOT / "agents" / group).rglob("*.toml")):
            d = tomllib.loads(f.read_text(encoding="utf-8"))
            if "key" in d:
                out.append({"key": d["key"], "group": group, "family": f.relative_to(ROOT / "agents" / group).parts[0],
                            "tools": [t["tool_key"] for t in d.get("tools", [])], "file": f})
    return out


def unbuilt(tool, reg):
    return reg[tool]["port"] in UNBUILT_PORTS or tool in UNBUILT_COMPOSITES


def plan(reg, ags):
    """Returns {agent_key: (agent, [tools to add])} and raises on any rule violation."""
    result, problems = {}, []
    for a in ags:
        wanted = ADD.get((a["group"], a["family"]), []) + ADD_BY_AGENT.get(a["key"], [])
        add = [t for t in wanted if t not in a["tools"]]
        for t in add:
            if t not in reg:
                problems.append(f"{a['key']}: {t} is not in the tool registry")
            elif unbuilt(t, reg):
                problems.append(f"{a['key']}: {t} has no working backend (R4)")
            elif t.startswith("payments.") and a["key"] not in MONEY_AGENTS:
                problems.append(f"{a['key']}: money tool {t} outside the payment agents (R3)")
            elif a["group"] == "customer" and t.split(".")[0] in ("team", "platform"):
                problems.append(f"{a['key']}: internal tool {t} on a customer agent (R5)")
        if len(a["tools"]) + len(add) > MAX_TOOLS:
            problems.append(f"{a['key']}: {len(a['tools']) + len(add)} tools exceeds {MAX_TOOLS} (R6)")
        for t in a["tools"]:
            if t.startswith("payments.") and a["key"] not in MONEY_AGENTS:
                problems.append(f"{a['key']}: already holds money tool {t} (R3)")
        result[a["key"]] = (a, add)
    if problems:
        raise SystemExit("W8 rule violations:\n  " + "\n  ".join(problems))
    return result


def write_matrix(reg, p):
    fams = {}
    for a, add in p.values():
        fams.setdefault((a["group"], a["family"]), []).append((a, add))
    lines = [
        "# W8 tool matrix (review page)",
        "",
        "Generated by `scripts/agents/w8_bindings.py`. Rules are in the script header: keep current tools, add the",
        "family's tools below, money tools only on `banking.payment`/`banking.transfer` (always approval-held), never add a",
        "tool whose worker is unbuilt (A-47; existing ones flagged with !), no internal tools on customer agents, max 12.",
        "",
        "| Family | Agents | Today (every agent in the family) | Added | Total |",
        "|---|---|---|---|---|",
    ]
    added_total = 0
    for (g, fm), rows in sorted(fams.items()):
        common = sorted(set.intersection(*(set(a["tools"]) for a, _ in rows)))
        today = ", ".join(f"{t}!" if t in reg and unbuilt(t, reg) else t for t in common) or "-"
        add = sorted(set(rows[0][1]))
        extra = {a["key"]: sorted(set(x) - set(add)) for a, x in rows if set(x) - set(add)}
        cell = ", ".join(add) or "-"
        if extra:
            cell += "; plus " + "; ".join(f"{k}: {', '.join(v)}" for k, v in sorted(extra.items()))
        added_total += sum(len(x) for _, x in rows)
        sizes = sorted({len(a["tools"]) + len(x) for a, x in rows})
        lines.append(f"| {g}/{fm} | {len(rows)} | {today} | {cell} | {'-'.join(map(str, [sizes[0], sizes[-1]])) if len(sizes) > 1 else sizes[0]} |")
    bound_after = {t for a, x in p.values() for t in a["tools"] + x}
    lines += ["", f"**{added_total} bindings added across {len(p)} agents.** Registry tools still bound to no agent: "
              + ", ".join(sorted(set(reg) - bound_after)) + ".",
              "", "Platform families are unchanged (internal infrastructure agents; their tools already match their role)."]
    out = ROOT / "docs" / "agents" / "W8_TOOL_MATRIX.md"
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text("\n".join(lines) + "\n", encoding="utf-8")
    return out, added_total


def apply(p):
    changed = 0
    for a, add in p.values():
        if not add:
            continue
        f = a["file"]
        raw = f.read_bytes()
        crlf = b"\r\n" in raw
        text = raw.decode("utf-8").replace("\r\n", "\n").rstrip("\n") + "\n"
        for t in add:
            text += (f'\n[[tools]]\ntool_key      = "{t}"\nrequired      = false\nmax_retries   = 2\ntimeout_ms    = 8000\n')
        tomllib.loads(text)   # must still parse
        f.write_bytes((text.replace("\n", "\r\n") if crlf else text).encode("utf-8"))
        changed += 1
    return changed


if __name__ == "__main__":
    reg, ags = registry(), agents()
    p = plan(reg, ags)
    out, n = write_matrix(reg, p)
    print(f"{len(ags)} agents, {n} bindings to add; matrix written to {out.relative_to(ROOT)}")
    if "--apply" in sys.argv:
        print(f"applied to {apply(p)} agent files")
