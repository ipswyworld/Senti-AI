---
source_file: "connectors/ml_integrations/erp/sync_orchestrator.py"
type: "code"
community: "Community 78"
location: "L16"
tags:
  - graphify/code
  - graphify/EXTRACTED
  - community/Community_78
---

# SyncOrchestrator

## Connections
- [[.__init__()_4]] - `method` [EXTRACTED]
- [[._emit_kafka_event()]] - `method` [EXTRACTED]
- [[._log_sync()]] - `method` [EXTRACTED]
- [[._upsert_canonical()]] - `method` [EXTRACTED]
- [[.detect_conflicts()]] - `method` [EXTRACTED]
- [[.process_inbound_webhook()]] - `method` [EXTRACTED]
- [[.push_mpesa_payment_to_erp()]] - `method` [EXTRACTED]
- [[.resolve_conflict()]] - `method` [EXTRACTED]
- [[.run_full_sync()]] - `method` [EXTRACTED]
- [[CanonicalCustomer]] - `uses` [INFERRED]
- [[CanonicalInvoice]] - `uses` [INFERRED]
- [[CanonicalPayment]] - `uses` [INFERRED]
- [[ConnectRequest]] - `uses` [INFERRED]
- [[ERPConnector]] - `uses` [INFERRED]
- [[Orchestrates bidirectional sync between ERPs and Senti.      Flow       ERP Web]] - `rationale_for` [EXTRACTED]
- [[SyncEvent]] - `uses` [INFERRED]
- [[startup()_1]] - `calls` [INFERRED]
- [[sync_orchestrator.py]] - `contains` [EXTRACTED]

#graphify/code #graphify/EXTRACTED #community/Community_78