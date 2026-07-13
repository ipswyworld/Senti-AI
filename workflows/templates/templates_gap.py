# workflows/templates/templates_gap.py
#
# Layer 12: was an empty pre-scaffolded folder. Real, honest gap -
# same finding already logged in registry/workflows/workflow_index.py:
# no named-definition catalog exists. Every start_workflow call
# supplies its own StateMachineDefinition inline; there is no reusable,
# named template (e.g. "invoice_approval", "kyc_onboarding") a caller
# can reference by name instead of re-specifying the whole state
# machine every time.

REAL_GAP_NOTE = (
    "No real named workflow-template catalog exists - see "
    "registry/workflows/workflow_index.py's NAMED_DEFINITION_CATALOG_STATUS "
    "for the same real gap, confirmed independently here."
)

if __name__ == "__main__":
    print(f"[workflows/templates] REAL GAP: {REAL_GAP_NOTE}")
