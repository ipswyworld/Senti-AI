# connectors/erp/erp_gap.py
#
# Layer 19, Part 3: was an empty pre-scaffolded folder. Partial real
# coverage exists at connectors/ml_integrations/erp/ (real ERP sync/
# canonical-schema framework, referenced by server/accounting_mcp/
# mod.rs's header comment) - but that only covers the accounting-sync
# slice. This top-level connectors/erp/ folder is for full third-party
# ERP platform connectors (SAP, Oracle NetSuite, Microsoft Dynamics),
# none of which exist. Honest gap, not a duplicate of ml_integrations/erp/.

REAL_PARTIAL_COVERAGE = "connectors/ml_integrations/erp/ (real ERP sync/canonical framework, accounting-sync slice only)"
REAL_GAP = "No full third-party ERP platform connector (SAP, NetSuite, Dynamics) exists. Each is a substantial, vendor-specific integration - none built yet."

if __name__ == "__main__":
    print(f"[connectors/erp] real partial coverage elsewhere: {REAL_PARTIAL_COVERAGE}")
    print(f"[connectors/erp] REAL GAP: {REAL_GAP}")
