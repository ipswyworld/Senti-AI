---
type: community
members: 31
---

# Community 78

**Members:** 31 nodes

## Members
- [[.__init__()_4]] - code - connectors/ml_integrations/erp/sync_orchestrator.py
- [[._emit_kafka_event()]] - code - connectors/ml_integrations/erp/sync_orchestrator.py
- [[._log_sync()]] - code - connectors/ml_integrations/erp/sync_orchestrator.py
- [[._upsert_canonical()]] - code - connectors/ml_integrations/erp/sync_orchestrator.py
- [[.detect_conflicts()]] - code - connectors/ml_integrations/erp/sync_orchestrator.py
- [[.process_inbound_webhook()]] - code - connectors/ml_integrations/erp/sync_orchestrator.py
- [[.push_mpesa_payment_to_erp()]] - code - connectors/ml_integrations/erp/sync_orchestrator.py
- [[.resolve_conflict()]] - code - connectors/ml_integrations/erp/sync_orchestrator.py
- [[.run_full_sync()]] - code - connectors/ml_integrations/erp/sync_orchestrator.py
- [[.to_dict()]] - code - connectors/ml_integrations/erp/canonical.py
- [[.to_dict()_1]] - code - connectors/ml_integrations/erp/canonical.py
- [[.to_dict()_2]] - code - connectors/ml_integrations/erp/canonical.py
- [[.to_dict()_3]] - code - connectors/ml_integrations/erp/canonical.py
- [[Apply a conflict resolution decision.]] - rationale - connectors/ml_integrations/erp/sync_orchestrator.py
- [[CanonicalAccount]] - code - connectors/ml_integrations/erp/canonical.py
- [[CanonicalCustomer]] - code - connectors/ml_integrations/erp/canonical.py
- [[CanonicalInvoice]] - code - connectors/ml_integrations/erp/canonical.py
- [[CanonicalPayment]] - code - connectors/ml_integrations/erp/canonical.py
- [[Compare ERP data vs canonical (Senti) data.         Returns list of field names]] - rationale - connectors/ml_integrations/erp/sync_orchestrator.py
- [[Insert or update a canonical record. Returns canonical_id.]] - rationale - connectors/ml_integrations/erp/sync_orchestrator.py
- [[Orchestrates bidirectional sync between ERPs and Senti.      Flow       ERP Web]] - rationale - connectors/ml_integrations/erp/sync_orchestrator.py
- [[Process an inbound webhook from an ERP.         Returns list of canonical IDs th]] - rationale - connectors/ml_integrations/erp/sync_orchestrator.py
- [[Run a full bidirectional sync for specified modules.         Called on initial s]] - rationale - connectors/ml_integrations/erp/sync_orchestrator.py
- [[SyncEvent]] - code - connectors/ml_integrations/erp/canonical.py
- [[SyncOrchestrator]] - code - connectors/ml_integrations/erp/sync_orchestrator.py
- [[When an M-Pesa payment is received in Senti (Phase C callback),         automati]] - rationale - connectors/ml_integrations/erp/sync_orchestrator.py
- [[__init__.py]] - code - connectors/ml_integrations/erp/__init__.py
- [[canonical.py]] - code - connectors/ml_integrations/erp/canonical.py
- [[from_mpesa()]] - code - connectors/ml_integrations/erp/canonical.py
- [[startup()_1]] - code - connectors/ml_integrations/erp/erp_main.py
- [[sync_orchestrator.py]] - code - connectors/ml_integrations/erp/sync_orchestrator.py

## Live Query (requires Dataview plugin)

```dataview
TABLE source_file, type FROM #community/Community_78
SORT file.name ASC
```

## Connections to other communities
- 5 edges to [[_COMMUNITY_Community 146]]
- 3 edges to [[_COMMUNITY_Community 113]]
- 3 edges to [[_COMMUNITY_Community 128]]

## Top bridge nodes
- [[SyncOrchestrator]] - degree 18, connects to 2 communities
- [[sync_orchestrator.py]] - degree 5, connects to 2 communities
- [[SyncEvent]] - degree 6, connects to 1 community
- [[CanonicalCustomer]] - degree 4, connects to 1 community
- [[CanonicalInvoice]] - degree 4, connects to 1 community