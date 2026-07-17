# swarms/templates/mortgage_application - Layer 11 honest gap (task #152)

No real implementation of this concept exists anywhere in the codebase
(verified by direct search this pass). This is not being fabricated
with a plausible-sounding stub.

**Real gap:** No named workflow-template catalog exists anywhere in the codebase - same real gap already logged at workflows/templates/templates_gap.py and registry/workflows/workflow_index.py's NAMED_DEFINITION_CATALOG_STATUS. Every start_workflow call supplies its own inline StateMachineDefinition; there is no reusable, named template (e.g. this folder's own 'aml_investigation') a caller can reference by name. Ten empty per-template folders would just be ten more instances of the same one real gap - documenting it once per folder, all pointing at the same root cause, rather than fabricating ten fake template definitions.
