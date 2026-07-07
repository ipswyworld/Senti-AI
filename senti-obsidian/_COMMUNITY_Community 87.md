---
type: community
members: 29
---

# Community 87

**Members:** 29 nodes

## Members
- [[.__init__()_25]] - code - models/senti_ml/migrate_from_v1.py
- [[._load_existing_hashes()]] - code - models/senti_ml/migrate_from_v1.py
- [[._open_next_shard()]] - code - models/senti_ml/migrate_from_v1.py
- [[.close()_2]] - code - models/senti_ml/migrate_from_v1.py
- [[.write()_1]] - code - models/senti_ml/migrate_from_v1.py
- [[Convert global knowledge pack JSONL to v2 format.]] - rationale - models/senti_ml/migrate_from_v1.py
- [[Convert markets intelligence rules to v2 format.]] - rationale - models/senti_ml/migrate_from_v1.py
- [[Convert v1 domain JSON doc to v2 text format.]] - rationale - models/senti_ml/migrate_from_v1.py
- [[Convert v1 training format (systemuserassistant) to v2 text format.]] - rationale - models/senti_ml/migrate_from_v1.py
- [[Load hashes from existing shards to avoid cross-stream dupes.]] - rationale - models/senti_ml/migrate_from_v1.py
- [[Map a domain string to v2 pack name.]] - rationale - models/senti_ml/migrate_from_v1.py
- [[ShardWriter]] - code - models/senti_ml/migrate_from_v1.py
- [[Stream 1 Training JSONL files.]] - rationale - models/senti_ml/migrate_from_v1.py
- [[Stream 2 Domain-specific modules (sentibanking, sentitax, etc.).]] - rationale - models/senti_ml/migrate_from_v1.py
- [[Stream 3 Senti Markets data (knowledge, data_lake, intelligence).]] - rationale - models/senti_ml/migrate_from_v1.py
- [[Stream 4 Global knowledge packs (25 categories).]] - rationale - models/senti_ml/migrate_from_v1.py
- [[Write a record. Returns True if written, False if duplicate.]] - rationale - models/senti_ml/migrate_from_v1.py
- [[Writes deduplicated JSONL shards per domain.]] - rationale - models/senti_ml/migrate_from_v1.py
- [[_domain_to_pack()]] - code - models/senti_ml/migrate_from_v1.py
- [[main()_3]] - code - models/senti_ml/migrate_from_v1.py
- [[migrate_domain_modules()]] - code - models/senti_ml/migrate_from_v1.py
- [[migrate_from_v1.py]] - code - models/senti_ml/migrate_from_v1.py
- [[migrate_global_knowledge_packs()]] - code - models/senti_ml/migrate_from_v1.py
- [[migrate_senti_markets()]] - code - models/senti_ml/migrate_from_v1.py
- [[migrate_training_data()]] - code - models/senti_ml/migrate_from_v1.py
- [[normalize_domain_doc()]] - code - models/senti_ml/migrate_from_v1.py
- [[normalize_knowledge_pack_doc()]] - code - models/senti_ml/migrate_from_v1.py
- [[normalize_markets_intelligence()]] - code - models/senti_ml/migrate_from_v1.py
- [[normalize_training_record()]] - code - models/senti_ml/migrate_from_v1.py

## Live Query (requires Dataview plugin)

```dataview
TABLE source_file, type FROM #community/Community_87
SORT file.name ASC
```

## Connections to other communities
- 7 edges to [[_COMMUNITY_Community 7]]
- 1 edge to [[_COMMUNITY_Community 34]]

## Top bridge nodes
- [[.write()_1]] - degree 8, connects to 1 community
- [[migrate_senti_markets()]] - degree 8, connects to 1 community
- [[migrate_domain_modules()]] - degree 7, connects to 1 community
- [[normalize_domain_doc()]] - degree 5, connects to 1 community
- [[.__init__()_25]] - degree 4, connects to 1 community