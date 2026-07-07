---
type: community
members: 27
---

# Community 95

**Members:** 27 nodes

## Members
- [[.__init__()_6]] - code - intelligence/domain_intelligence/superpacks/shared/base_classifier.py
- [[.forward()]] - code - intelligence/domain_intelligence/superpacks/shared/base_classifier.py
- [[Base PyTorch classifier for all superpacks. Tiny MLP 8 inputs → 32 hidden → 3 o]] - rationale - intelligence/domain_intelligence/superpacks/shared/base_classifier.py
- [[Convert text list to feature tensors.]] - rationale - models/senti_ml/training/superpacks/train_superpacks.py
- [[Convert text to feature vector using keyword presence.]] - rationale - intelligence/domain_intelligence/superpacks/shared/base_classifier.py
- [[Inference Host — port 8200 Single process. All 19 superpack classifiers. Routes]] - rationale - intelligence/domain_intelligence/superpacks/shared/inference_host.py
- [[Load trained weights for a domain. Returns None if not found.]] - rationale - intelligence/domain_intelligence/superpacks/shared/base_classifier.py
- [[Load training data for a domain from     1. Superpack JSONL files (domain-speci]] - rationale - models/senti_ml/training/superpacks/train_superpacks.py
- [[Pre-load the most common domains at startup.]] - rationale - intelligence/domain_intelligence/superpacks/shared/inference_host.py
- [[Score a query for a domain.     Returns (score, confidence) both in 0, 1.]] - rationale - intelligence/domain_intelligence/superpacks/shared/base_classifier.py
- [[SentiFeedforward]] - code - intelligence/domain_intelligence/superpacks/shared/base_classifier.py
- [[Superpack V2 Training Trains 19 tiny domain classifiers on V2 scraped + template]] - rationale - models/senti_ml/training/superpacks/train_superpacks.py
- [[Train classifier for one domain. Returns metrics.]] - rationale - models/senti_ml/training/superpacks/train_superpacks.py
- [[base_classifier.py]] - code - intelligence/domain_intelligence/superpacks/shared/base_classifier.py
- [[build_tensors()]] - code - models/senti_ml/training/superpacks/train_superpacks.py
- [[classify()_3]] - code - intelligence/domain_intelligence/superpacks/shared/inference_host.py
- [[get_model()]] - code - intelligence/domain_intelligence/superpacks/shared/inference_host.py
- [[health()_11]] - code - intelligence/domain_intelligence/superpacks/shared/inference_host.py
- [[inference_host.py]] - code - intelligence/domain_intelligence/superpacks/shared/inference_host.py
- [[load_domain_data()]] - code - models/senti_ml/training/superpacks/train_superpacks.py
- [[load_model()_1]] - code - intelligence/domain_intelligence/superpacks/shared/base_classifier.py
- [[preload_common()]] - code - intelligence/domain_intelligence/superpacks/shared/inference_host.py
- [[score_query()]] - code - intelligence/domain_intelligence/superpacks/shared/base_classifier.py
- [[text_to_features()]] - code - intelligence/domain_intelligence/superpacks/shared/base_classifier.py
- [[train_all()]] - code - models/senti_ml/training/superpacks/train_superpacks.py
- [[train_domain()]] - code - models/senti_ml/training/superpacks/train_superpacks.py
- [[train_superpacks.py]] - code - models/senti_ml/training/superpacks/train_superpacks.py

## Live Query (requires Dataview plugin)

```dataview
TABLE source_file, type FROM #community/Community_95
SORT file.name ASC
```

## Connections to other communities
- 9 edges to [[_COMMUNITY_Community 7]]

## Top bridge nodes
- [[train_domain()]] - degree 7, connects to 1 community
- [[text_to_features()]] - degree 5, connects to 1 community
- [[score_query()]] - degree 5, connects to 1 community
- [[build_tensors()]] - degree 5, connects to 1 community
- [[load_model()_1]] - degree 4, connects to 1 community