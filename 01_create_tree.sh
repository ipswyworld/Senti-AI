#!/usr/bin/env bash
# Phase 0 — Step 1
# Creates the complete Senti V2 new directory tree.
# Run from the root of the senti/ monorepo.
# Safe to run multiple times (mkdir -p is idempotent).

set -euo pipefail

ROOT="$(pwd)"
echo "Creating new Senti tree in: $ROOT"

# ────────────────────────────────────────────────────────
# REPO ROOT FILES
# ────────────────────────────────────────────────────────
touch openapi.yaml
touch README.md
touch LICENSE
touch CONTRIBUTING.md
touch CHANGELOG.md
touch .gitignore
touch .env.example

# ────────────────────────────────────────────────────────
# .GITHUB
# ────────────────────────────────────────────────────────
mkdir -p .github/workflows
mkdir -p .github/ISSUE_TEMPLATE
touch .github/workflows/backend-ci.yml
touch .github/workflows/frontend-ci.yml
touch .github/workflows/mobile-ci.yml
touch .github/workflows/security-scan.yml
touch .github/workflows/release.yml
touch .github/workflows/docs.yml
touch .github/workflows/deploy.yml
touch .github/PULL_REQUEST_TEMPLATE.md
touch .github/CODEOWNERS
touch .github/dependabot.yml

# ────────────────────────────────────────────────────────
# DOCS
# ────────────────────────────────────────────────────────
mkdir -p docs/architecture
mkdir -p docs/api
mkdir -p docs/development
mkdir -p docs/deployment
mkdir -p docs/operations
mkdir -p docs/security
mkdir -p docs/integrations
mkdir -p docs/user-guides
mkdir -p docs/tutorials
mkdir -p docs/decisions
mkdir -p docs/images

# ────────────────────────────────────────────────────────
# SCRIPTS
# ────────────────────────────────────────────────────────
mkdir -p scripts/setup
mkdir -p scripts/deployment
mkdir -p scripts/backup
mkdir -p scripts/migration
mkdir -p scripts/benchmarking
mkdir -p scripts/cleanup
mkdir -p scripts/maintenance
mkdir -p scripts/utilities

# ────────────────────────────────────────────────────────
# CONFIGS
# ────────────────────────────────────────────────────────
mkdir -p configs/development
mkdir -p configs/staging
mkdir -p configs/production
mkdir -p configs/testing
mkdir -p configs/local

# ────────────────────────────────────────────────────────
# TESTS
# ────────────────────────────────────────────────────────
mkdir -p tests/integration
mkdir -p tests/unit
mkdir -p tests/performance
mkdir -p tests/load
mkdir -p tests/security
mkdir -p tests/regression
mkdir -p tests/ui
mkdir -p tests/acceptance

# ────────────────────────────────────────────────────────
# DOCKER
# ────────────────────────────────────────────────────────
mkdir -p docker/backend
mkdir -p docker/frontend
mkdir -p docker/workers
mkdir -p docker/databases
mkdir -p docker/infrastructure
mkdir -p docker/monitoring

# ────────────────────────────────────────────────────────
# BRAIN — Core reasoning, orchestration, intelligence coordination
# ────────────────────────────────────────────────────────
mkdir -p brain/shujaa/inference
mkdir -p brain/shujaa/tokenizer
mkdir -p brain/shujaa/runtime
mkdir -p brain/shujaa/checkpoints
mkdir -p brain/shujaa/adapters/sentinel_adapter
mkdir -p brain/shujaa/adapters/markets_adapter
mkdir -p brain/shujaa/adapters/legal_adapter
mkdir -p brain/shujaa/adapters/finance_adapter
mkdir -p brain/shujaa/cognitive_core/meta_reasoning
mkdir -p brain/shujaa/cognitive_core/executive_function/goal_decomposition
mkdir -p brain/shujaa/cognitive_core/executive_function/task_scheduler
mkdir -p brain/shujaa/cognitive_core/executive_function/progress_monitor
mkdir -p brain/shujaa/cognitive_core/executive_function/task_switching
mkdir -p brain/shujaa/cognitive_core/executive_function/completion_review
mkdir -p brain/shujaa/cognitive_core/executive_function/replanning
mkdir -p brain/shujaa/cognitive_core/strategy_selection
mkdir -p brain/shujaa/cognitive_core/cognitive_modes/fast
mkdir -p brain/shujaa/cognitive_core/cognitive_modes/finance
mkdir -p brain/shujaa/cognitive_core/cognitive_modes/markets
mkdir -p brain/shujaa/cognitive_core/cognitive_modes/planning
mkdir -p brain/shujaa/cognitive_core/cognitive_modes/research
mkdir -p brain/shujaa/cognitive_core/cognitive_modes/sentinel
mkdir -p brain/shujaa/cognitive_core/cognitive_modes/creative
mkdir -p brain/shujaa/cognitive_core/cognitive_modes/teaching
mkdir -p brain/shujaa/cognitive_core/confidence_engine
mkdir -p brain/shujaa/cognitive_core/capability_awareness/tool_registry_reader
mkdir -p brain/shujaa/cognitive_core/capability_awareness/service_capability_api
mkdir -p brain/shujaa/cognitive_core/capability_awareness/model_availability
mkdir -p brain/shujaa/cognitive_core/capability_awareness/fee_availability
mkdir -p brain/shujaa/cognitive_core/capability_awareness/agent_pool_status
mkdir -p brain/shujaa/cognitive_core/capability_awareness/fallback_planner
mkdir -p brain/shujaa/cognitive_core/temporal_reasoning/calendar
mkdir -p brain/shujaa/cognitive_core/temporal_reasoning/deadline_tracker
mkdir -p brain/shujaa/cognitive_core/temporal_reasoning/historical
mkdir -p brain/shujaa/cognitive_core/temporal_reasoning/forecasting
mkdir -p brain/shujaa/cognitive_core/temporal_reasoning/relative_time
mkdir -p brain/shujaa/cognitive_core/predictive/simulation
mkdir -p brain/shujaa/cognitive_core/predictive/forecasting
mkdir -p brain/shujaa/cognitive_core/predictive/scenario_reasoning
mkdir -p brain/shujaa/cognitive_core/resource_awareness/gpu_monitor
mkdir -p brain/shujaa/cognitive_core/resource_awareness/model_selector
mkdir -p brain/shujaa/cognitive_core/resource_awareness/compute_budget
mkdir -p brain/shujaa/cognitive_core/resource_awareness/queue_manager
mkdir -p brain/shujaa/cognitive_core/resource_awareness/degradation_planner
mkdir -p brain/shujaa/cognitive_core/thinking_budget/allocator
mkdir -p brain/shujaa/cognitive_core/thinking_budget/mode_budgets
mkdir -p brain/shujaa/cognitive_core/thinking_budget/resource_adjuster
mkdir -p brain/shujaa/cognitive_core/thinking_budget/early_exit
mkdir -p brain/shujaa/cognitive_core/introspection
mkdir -p brain/shujaa/cognitive_core/self_improvement/post_mission_reflection
mkdir -p brain/shujaa/cognitive_core/self_improvement/pattern_store
mkdir -p brain/shujaa/cognitive_core/self_improvement/routing_optimizer
mkdir -p brain/shujaa/cognitive_core/self_improvement/failure_learner
mkdir -p brain/shujaa/cognitive_core/self_improvement/human_feedback
mkdir -p brain/shujaa/perception/text
mkdir -p brain/shujaa/perception/voice
mkdir -p brain/shujaa/perception/vision
mkdir -p brain/shujaa/perception/document
mkdir -p brain/shujaa/perception/multimodal
mkdir -p brain/shujaa/perception/intent_extractor
mkdir -p brain/shujaa/perception/entity_extractor
mkdir -p brain/shujaa/perception/context_builder
mkdir -p brain/shujaa/perception/emotion_detector
mkdir -p brain/shujaa/perception/attachment_handler
mkdir -p brain/shujaa/perception/normalizer
mkdir -p brain/shujaa/world_model/entities
mkdir -p brain/shujaa/world_model/relationships
mkdir -p brain/shujaa/world_model/finance
mkdir -p brain/shujaa/world_model/organization
mkdir -p brain/shujaa/world_model/user
mkdir -p brain/shujaa/world_model/projects
mkdir -p brain/shujaa/world_model/time
mkdir -p brain/shujaa/world_model/knowledge_graph/entity_graph
mkdir -p brain/shujaa/world_model/knowledge_graph/financial_graph
mkdir -p brain/shujaa/world_model/knowledge_graph/relationship_graph
mkdir -p brain/shujaa/reasoning/deductive
mkdir -p brain/shujaa/reasoning/inductive
mkdir -p brain/shujaa/reasoning/abductive
mkdir -p brain/shujaa/reasoning/causal
mkdir -p brain/shujaa/reasoning/financial
mkdir -p brain/shujaa/reasoning/legal
mkdir -p brain/shujaa/reasoning/mathematical
mkdir -p brain/shujaa/reasoning/temporal
mkdir -p brain/shujaa/reasoning/graph
mkdir -p brain/shujaa/reasoning/traces
mkdir -p brain/shujaa/reasoning/confidence
mkdir -p brain/shujaa/reasoning/explanations
mkdir -p brain/shujaa/reasoning/validation
mkdir -p brain/shujaa/planning/task_planning
mkdir -p brain/shujaa/planning/workflow_planning
mkdir -p brain/shujaa/planning/financial_planning
mkdir -p brain/shujaa/planning/strategic_planning
mkdir -p brain/shujaa/planning/scheduling
mkdir -p brain/shujaa/planning/execution_plan
mkdir -p brain/shujaa/orchestration/request_manager
mkdir -p brain/shujaa/orchestration/tool_router
mkdir -p brain/shujaa/orchestration/model_router
mkdir -p brain/shujaa/orchestration/pack_router
mkdir -p brain/shujaa/orchestration/agent_router
mkdir -p brain/shujaa/orchestration/workflow_router
mkdir -p brain/shujaa/orchestration/response_builder
mkdir -p brain/shujaa/orchestration/retrieval_router/intent_classifier
mkdir -p brain/shujaa/orchestration/retrieval_router/source_selector
mkdir -p brain/shujaa/orchestration/retrieval_router/parallel_fetcher
mkdir -p brain/shujaa/orchestration/retrieval_router/evidence_fusion
mkdir -p brain/shujaa/orchestration/retrieval_router/source_ranker
mkdir -p brain/shujaa/orchestration/inference_orchestrator/request_classifier
mkdir -p brain/shujaa/orchestration/inference_orchestrator/model_selector
mkdir -p brain/shujaa/orchestration/inference_orchestrator/compute_router
mkdir -p brain/shujaa/orchestration/inference_orchestrator/cache_checker
mkdir -p brain/shujaa/orchestration/inference_orchestrator/tool_decider
mkdir -p brain/shujaa/orchestration/inference_orchestrator/retrieval_decider
mkdir -p brain/shujaa/orchestration/inference_orchestrator/cost_estimator
mkdir -p brain/shujaa/reflection
mkdir -p brain/shujaa/narration
mkdir -p brain/shujaa/prompting
mkdir -p brain/shujaa/personalities
mkdir -p brain/shujaa/memory_bridge
mkdir -p brain/shujaa/tool_use
mkdir -p brain/shujaa/self_model
mkdir -p brain/shujaa/truth_validation
mkdir -p brain/shujaa/safety
mkdir -p brain/shujaa/policy
mkdir -p brain/shujaa/configuration
mkdir -p brain/shujaa/prompts
mkdir -p brain/shujaa/templates
mkdir -p brain/shujaa/evaluation
mkdir -p brain/shujaa/api

# ────────────────────────────────────────────────────────
# INTELLIGENCE — Domain routing and specialized intelligence
# ────────────────────────────────────────────────────────
mkdir -p intelligence/routing/meta_router
mkdir -p intelligence/routing/domain_router
mkdir -p intelligence/routing/capability_router/rag
mkdir -p intelligence/routing/capability_router/kag
mkdir -p intelligence/routing/capability_router/cag
mkdir -p intelligence/routing/capability_router/dag
mkdir -p intelligence/routing/capability_router/forecasting
mkdir -p intelligence/routing/capability_router/optimization
mkdir -p intelligence/routing/capability_router/simulation
mkdir -p intelligence/routing/capability_router/planning
mkdir -p intelligence/routing/capability_router/prediction
mkdir -p intelligence/routing/capability_router/graph_reasoning
mkdir -p intelligence/routing/capability_router/search
mkdir -p intelligence/routing/capability_router/ocr
mkdir -p intelligence/routing/capability_router/vision
mkdir -p intelligence/routing/capability_router/speech
mkdir -p intelligence/routing/capability_router/translation
mkdir -p intelligence/routing/capability_router/automation
mkdir -p intelligence/routing/priority_router
mkdir -p intelligence/routing/model_router
mkdir -p intelligence/routing/execution_router

for domain in finance accounting bookkeeping taxation payroll treasury banking lending \
  insurance pensions remittances wealth investments markets forex stocks commodities \
  derivatives crypto audit compliance governance legal aml fraud cybersecurity risk \
  analytics forecasting optimization business erp crm hr procurement inventory \
  manufacturing logistics healthcare education agriculture retail hospitality \
  government ngo developer coaching research global; do
  mkdir -p "intelligence/domain_intelligence/$domain"
done

mkdir -p intelligence/forecasting
mkdir -p intelligence/simulation
mkdir -p intelligence/optimization
mkdir -p intelligence/decision_support
mkdir -p intelligence/explainability
mkdir -p intelligence/evaluation
mkdir -p intelligence/digital_twin
mkdir -p intelligence/knowledge_graph

# ────────────────────────────────────────────────────────
# SENTINEL — Financial Crime Intelligence Platform
# ────────────────────────────────────────────────────────
mkdir -p sentinel/knowledge_graph/typologies
mkdir -p sentinel/knowledge_graph/laws
mkdir -p sentinel/knowledge_graph/enforcement_actions
mkdir -p sentinel/knowledge_graph/court_judgments
mkdir -p sentinel/knowledge_graph/academic_research
mkdir -p sentinel/knowledge_graph/internal_cases
mkdir -p sentinel/models/identity
mkdir -p sentinel/models/behavioral
mkdir -p sentinel/models/network
mkdir -p sentinel/models/typology
mkdir -p sentinel/models/anomaly
mkdir -p sentinel/models/risk
mkdir -p sentinel/sequence_engine/tokenizer
mkdir -p sentinel/sequence_engine/sequence_model
mkdir -p sentinel/sequence_engine/deviation_detector
mkdir -p sentinel/simulation_lab/synthetic_actors
mkdir -p sentinel/simulation_lab/synthetic_companies
mkdir -p sentinel/simulation_lab/synthetic_transactions
mkdir -p sentinel/simulation_lab/scenario_runner
mkdir -p sentinel/simulation_lab/results
mkdir -p sentinel/research_cluster/internet_crawler
mkdir -p sentinel/research_cluster/paper_ingestion
mkdir -p sentinel/research_cluster/hypothesis_builder
mkdir -p sentinel/research_cluster/validation
mkdir -p sentinel/research_cluster/recommendations
mkdir -p sentinel/detections
mkdir -p sentinel/monitoring
mkdir -p sentinel/investigations
mkdir -p sentinel/alerts
mkdir -p sentinel/responses
mkdir -p sentinel/playbooks
mkdir -p sentinel/domains/aml
mkdir -p sentinel/domains/fraud
mkdir -p sentinel/domains/sanctions
mkdir -p sentinel/domains/cyber
mkdir -p sentinel/domains/insider_risk
mkdir -p sentinel/domains/operational_risk
mkdir -p sentinel/domains/market_abuse
mkdir -p sentinel/domains/tax_evasion
mkdir -p sentinel/domains/trade_finance
mkdir -p sentinel/domains/crypto_intelligence
mkdir -p sentinel/domains/anti_bribery
mkdir -p sentinel/graph
mkdir -p sentinel/evidence
mkdir -p sentinel/correlation
mkdir -p sentinel/case_manager
mkdir -p sentinel/sar_generator
mkdir -p sentinel/learning
mkdir -p sentinel/api

# ────────────────────────────────────────────────────────
# WORLD MODEL — Living entity-relationship graph
# ────────────────────────────────────────────────────────
mkdir -p world_model/entities/people
mkdir -p world_model/entities/businesses
mkdir -p world_model/entities/institutions
mkdir -p world_model/entities/assets
mkdir -p world_model/entities/liabilities
mkdir -p world_model/entities/subscriptions
mkdir -p world_model/entities/accounts
mkdir -p world_model/relationships/ownership
mkdir -p world_model/relationships/employment
mkdir -p world_model/relationships/debt
mkdir -p world_model/relationships/supply_chain
mkdir -p world_model/relationships/economic_network
mkdir -p world_model/events
mkdir -p world_model/graph
mkdir -p world_model/synchronization
mkdir -p world_model/queries
mkdir -p world_model/simulation
mkdir -p world_model/collective_intelligence/aggregation
mkdir -p world_model/collective_intelligence/anonymization
mkdir -p world_model/collective_intelligence/trend_detection
mkdir -p world_model/api

# ────────────────────────────────────────────────────────
# MODELS — AI model artifacts and registries
# ────────────────────────────────────────────────────────
mkdir -p models/shujaa
mkdir -p models/embeddings
mkdir -p models/rerankers
mkdir -p models/classifiers
mkdir -p models/vision
mkdir -p models/ocr
mkdir -p models/speech
mkdir -p models/translation
mkdir -p models/fine_tuning
mkdir -p models/evaluation
mkdir -p models/datasets
mkdir -p models/registry

# ────────────────────────────────────────────────────────
# AI LAB — Research, training, red-teaming, safety
# ────────────────────────────────────────────────────────
mkdir -p ai_lab/datasets
mkdir -p ai_lab/synthetic_data
mkdir -p ai_lab/fine_tuning
mkdir -p ai_lab/reinforcement_learning
mkdir -p ai_lab/distillation
mkdir -p ai_lab/benchmarking
mkdir -p ai_lab/experiments
mkdir -p ai_lab/evaluations
mkdir -p ai_lab/red_team
mkdir -p ai_lab/safety
mkdir -p ai_lab/research

# ────────────────────────────────────────────────────────
# MEMORY — Memory Fabric
# ────────────────────────────────────────────────────────
mkdir -p memory/working/conversation
mkdir -p memory/working/temporary_context
mkdir -p memory/working/active_tasks
mkdir -p memory/working/tool_outputs
mkdir -p memory/working/session_state
mkdir -p memory/episodic/conversations
mkdir -p memory/episodic/projects
mkdir -p memory/episodic/events
mkdir -p memory/episodic/timelines
mkdir -p memory/episodic/experiences
mkdir -p memory/semantic/concepts
mkdir -p memory/semantic/entities
mkdir -p memory/semantic/facts
mkdir -p memory/semantic/relationships
mkdir -p memory/semantic/embeddings
mkdir -p memory/procedural/workflows
mkdir -p memory/procedural/skills
mkdir -p memory/procedural/execution_patterns
mkdir -p memory/procedural/automation
mkdir -p memory/long_term
mkdir -p memory/organizational
mkdir -p memory/conversations
mkdir -p memory/compression
mkdir -p memory/retrieval
mkdir -p memory/indexing
mkdir -p memory/retention
mkdir -p memory/versioning
mkdir -p memory/policies

# ────────────────────────────────────────────────────────
# KNOWLEDGE — RAG/KAG/CAG/DAG and ingestion
# ────────────────────────────────────────────────────────
mkdir -p knowledge/rag/parser
mkdir -p knowledge/rag/chunker
mkdir -p knowledge/rag/embedder
mkdir -p knowledge/rag/indexer
mkdir -p knowledge/rag/retriever
mkdir -p knowledge/kag/knowledge_graph
mkdir -p knowledge/kag/regulation_graph
mkdir -p knowledge/kag/ontology
mkdir -p knowledge/kag/traversal_engine
mkdir -p knowledge/cag/market_summaries
mkdir -p knowledge/cag/exchange_rates
mkdir -p knowledge/cag/tax_rules
mkdir -p knowledge/cag/company_profiles
mkdir -p knowledge/cag/embeddings_cache
mkdir -p knowledge/cag/ttl_manager
mkdir -p knowledge/dag/transaction_queries
mkdir -p knowledge/dag/portfolio_queries
mkdir -p knowledge/dag/budget_queries
mkdir -p knowledge/dag/market_feed_queries
mkdir -p knowledge/dag/compute_engine
mkdir -p knowledge/ingestion/documents
mkdir -p knowledge/ingestion/websites
mkdir -p knowledge/ingestion/apis
mkdir -p knowledge/ingestion/databases
mkdir -p knowledge/ingestion/emails
mkdir -p knowledge/ingestion/spreadsheets
mkdir -p knowledge/ingestion/images
mkdir -p knowledge/ingestion/videos
mkdir -p knowledge/ingestion/audio
mkdir -p knowledge/crawlers
mkdir -p knowledge/parsers
mkdir -p knowledge/extractors
mkdir -p knowledge/cleaners
mkdir -p knowledge/chunking
mkdir -p knowledge/indexing
mkdir -p knowledge/retrieval
mkdir -p knowledge/ranking
mkdir -p knowledge/embeddings
mkdir -p knowledge/citations
mkdir -p knowledge/provenance
mkdir -p knowledge/graph
mkdir -p knowledge/synchronization

# ────────────────────────────────────────────────────────
# CORE — Deterministic platform services
# ────────────────────────────────────────────────────────
mkdir -p core/ledger/journal
mkdir -p core/ledger/posting
mkdir -p core/ledger/balancing
mkdir -p core/ledger/reconciliation
mkdir -p core/ledger/reporting
mkdir -p core/accounting
mkdir -p core/payments
mkdir -p core/validation
mkdir -p core/policy_engine
mkdir -p core/security
mkdir -p core/identity
mkdir -p core/authorization
mkdir -p core/authentication
mkdir -p core/encryption
mkdir -p core/auditing
mkdir -p core/provenance
mkdir -p core/state_machine
mkdir -p core/transaction_manager
mkdir -p core/command_processor
mkdir -p core/event_processor
mkdir -p core/scheduler
mkdir -p core/cache
mkdir -p core/utilities
mkdir -p core/api

# ────────────────────────────────────────────────────────
# FEE — Financial Execution Engine
# ────────────────────────────────────────────────────────
mkdir -p fee/engine
mkdir -p fee/registry
mkdir -p fee/formulas/taxation
mkdir -p fee/formulas/payroll
mkdir -p fee/formulas/banking
mkdir -p fee/formulas/lending
mkdir -p fee/formulas/insurance
mkdir -p fee/formulas/pensions
mkdir -p fee/formulas/investments
mkdir -p fee/formulas/markets
mkdir -p fee/formulas/accounting
mkdir -p fee/formulas/business
mkdir -p fee/formulas/real_estate
mkdir -p fee/formulas/valuation
mkdir -p fee/formulas/actuarial
mkdir -p fee/formulas/statistics
mkdir -p fee/formulas/optimization
mkdir -p fee/formulas/quantitative_finance
mkdir -p fee/formulas/treasury
mkdir -p fee/formulas/asset_management
mkdir -p fee/formulas/private_equity
mkdir -p fee/formulas/venture_capital
mkdir -p fee/formulas/trade_finance
mkdir -p fee/formulas/procurement
mkdir -p fee/formulas/payment_systems
mkdir -p fee/formulas/banking_risk
mkdir -p fee/formulas/behavioral_finance
mkdir -p fee/formulas/carbon_esg
mkdir -p fee/formulas/crypto
mkdir -p fee/formulas/agriculture_finance
mkdir -p fee/formulas/healthcare_finance
mkdir -p fee/validators
mkdir -p fee/calculators
mkdir -p fee/double_entry
mkdir -p fee/compliance
mkdir -p fee/rounding
mkdir -p fee/precision
mkdir -p fee/compute_engines/loan_engine
mkdir -p fee/compute_engines/tax_engine
mkdir -p fee/compute_engines/payroll_engine
mkdir -p fee/compute_engines/markets_engine
mkdir -p fee/compute_engines/accounting_engine
mkdir -p fee/compute_engines/insurance_engine
mkdir -p fee/compute_engines/banking_risk_engine
mkdir -p fee/compute_engines/treasury_engine
mkdir -p fee/compute_engines/investments_engine
mkdir -p fee/compute_engines/crypto_engine
mkdir -p fee/rule_packs
mkdir -p fee/compute_graph_builder
mkdir -p fee/parallel_execution
mkdir -p fee/simd_math
mkdir -p fee/memory_pools
mkdir -p fee/cache/l1
mkdir -p fee/cache/l2
mkdir -p fee/units_engine
mkdir -p fee/version_manager
mkdir -p fee/explanation_layer
mkdir -p fee/audit_engine
mkdir -p fee/benchmark_profiler
mkdir -p fee/jurisdictions/kenya
mkdir -p fee/jurisdictions/uganda
mkdir -p fee/jurisdictions/tanzania
mkdir -p fee/jurisdictions/rwanda
mkdir -p fee/jurisdictions/ethiopia
mkdir -p fee/jurisdictions/nigeria
mkdir -p fee/jurisdictions/south_africa
mkdir -p fee/jurisdictions/africa
mkdir -p fee/jurisdictions/global
mkdir -p fee/tests

# ────────────────────────────────────────────────────────
# FINANCE — Finance business layer
# ────────────────────────────────────────────────────────
for mod in accounting treasury payroll banking lending taxation investments wealth \
  pensions insurance remittance bookkeeping reporting forecasting; do
  mkdir -p "finance/$mod"
done

# ────────────────────────────────────────────────────────
# JURISDICTIONS — Laws, regulations, taxes per country
# ────────────────────────────────────────────────────────
for country in kenya uganda tanzania rwanda ethiopia nigeria south_africa usa uk eu india china middle_east global; do
  mkdir -p "jurisdictions/$country/laws"
  mkdir -p "jurisdictions/$country/regulations"
  mkdir -p "jurisdictions/$country/taxes"
  mkdir -p "jurisdictions/$country/languages"
  mkdir -p "jurisdictions/$country/templates"
  mkdir -p "jurisdictions/$country/fee_extensions"
  mkdir -p "jurisdictions/$country/packs"
  mkdir -p "jurisdictions/$country/agents"
  mkdir -p "jurisdictions/$country/sentinel_rules"
done

# ────────────────────────────────────────────────────────
# MARKETS — Senti Markets Global Market Intelligence
# ────────────────────────────────────────────────────────
mkdir -p markets/data_engine/providers/africa/nse
mkdir -p markets/data_engine/providers/africa/use
mkdir -p markets/data_engine/providers/africa/dse
mkdir -p markets/data_engine/providers/africa/rse
mkdir -p markets/data_engine/providers/africa/ngx
mkdir -p markets/data_engine/providers/africa/jse
mkdir -p markets/data_engine/providers/africa/gse
mkdir -p markets/data_engine/providers/africa/ese
mkdir -p markets/data_engine/providers/africa/brvm
mkdir -p markets/data_engine/providers/global/yfinance
mkdir -p markets/data_engine/providers/global/polygon
mkdir -p markets/data_engine/providers/global/tiingo
mkdir -p markets/data_engine/providers/global/alpaca
mkdir -p markets/data_engine/providers/global/binance
mkdir -p markets/data_engine/providers/global/coinbase
mkdir -p markets/data_engine/providers/global/fred
mkdir -p markets/data_engine/providers/global/coingecko
mkdir -p markets/data_engine/providers/global/newsapi
mkdir -p markets/data_engine/providers/global/finnhub
mkdir -p markets/data_engine/providers/global/cbk
mkdir -p markets/data_engine/normalization
mkdir -p markets/data_engine/real_time
mkdir -p markets/data_engine/historical
mkdir -p markets/data_engine/corporate_actions
mkdir -p markets/data_engine/sessions
mkdir -p markets/data_engine/freshness
mkdir -p markets/data_engine/quality
mkdir -p markets/data_engine/staleness_detection
mkdir -p markets/intelligence/news/ingestion
mkdir -p markets/intelligence/news/nlp
mkdir -p markets/intelligence/news/entities
mkdir -p markets/intelligence/news/sentiment
mkdir -p markets/intelligence/news/clustering
mkdir -p markets/intelligence/news/deduplication
mkdir -p markets/intelligence/news/credibility
mkdir -p markets/intelligence/macro/inflation
mkdir -p markets/intelligence/macro/rates
mkdir -p markets/intelligence/macro/growth
mkdir -p markets/intelligence/macro/yields
mkdir -p markets/intelligence/macro/money_supply
mkdir -p markets/intelligence/macro/fiscal
mkdir -p markets/intelligence/events/earnings
mkdir -p markets/intelligence/events/central_bank
mkdir -p markets/intelligence/events/economic_calendar
mkdir -p markets/intelligence/events/geopolitical
mkdir -p markets/intelligence/cross_asset
mkdir -p markets/intelligence/equities/fundamentals
mkdir -p markets/intelligence/equities/valuation
mkdir -p markets/intelligence/equities/dividends
mkdir -p markets/intelligence/equities/ownership
mkdir -p markets/intelligence/equities/esg
mkdir -p markets/intelligence/equities/swot
mkdir -p markets/intelligence/equities/competitors
mkdir -p markets/intelligence/equities/catalysts
mkdir -p markets/intelligence/equities/risks
mkdir -p markets/intelligence/portfolio_builder/goal_alignment
mkdir -p markets/intelligence/portfolio_builder/risk_profiling
mkdir -p markets/intelligence/portfolio_builder/allocation
mkdir -p markets/intelligence/portfolio_builder/diversification
mkdir -p markets/intelligence/portfolio_builder/rebalancing
mkdir -p markets/intelligence/portfolio_builder/simulation
mkdir -p markets/intelligence/portfolio_builder/execution_preparation
mkdir -p markets/intelligence/conversational_research/goal_extractor
mkdir -p markets/intelligence/conversational_research/constraint_processor
mkdir -p markets/intelligence/conversational_research/adaptive_recommender
mkdir -p markets/technical/indicators
mkdir -p markets/technical/patterns
mkdir -p markets/technical/chart_intelligence
mkdir -p markets/technical/volume
mkdir -p markets/technical/order_flow
mkdir -p markets/technical/regimes
mkdir -p markets/quant_lab/strategy_library
mkdir -p markets/quant_lab/alpha_factory
mkdir -p markets/quant_lab/backtesting
mkdir -p markets/quant_lab/walk_forward
mkdir -p markets/quant_lab/strategy_ranking
mkdir -p markets/quant_lab/strategy_decay
mkdir -p markets/quant_lab/factor_research
mkdir -p markets/quant_lab/portfolio_research
mkdir -p markets/prediction/direction
mkdir -p markets/prediction/volatility
mkdir -p markets/prediction/regime
mkdir -p markets/prediction/scenarios
mkdir -p markets/prediction/uncertainty
mkdir -p markets/risk/exposure
mkdir -p markets/risk/correlation
mkdir -p markets/risk/drawdown
mkdir -p markets/risk/tail
mkdir -p markets/risk/liquidity
mkdir -p markets/risk/stress_testing
mkdir -p markets/portfolio/analytics
mkdir -p markets/portfolio/optimization
mkdir -p markets/portfolio/heatmaps
mkdir -p markets/portfolio/factor_exposure
mkdir -p markets/portfolio/hedging
mkdir -p markets/trading_intelligence/trade_plans
mkdir -p markets/trading_intelligence/trade_filtering
mkdir -p markets/trading_intelligence/session_intelligence
mkdir -p markets/trading_intelligence/execution_awareness
mkdir -p markets/research_institute/paper_ingestion
mkdir -p markets/research_institute/factor_discovery
mkdir -p markets/research_institute/anomaly_research
mkdir -p markets/research_institute/validations
mkdir -p markets/research_institute/publications
mkdir -p markets/research_institute/knowledge_graph
mkdir -p markets/digital_twin/asset_nodes
mkdir -p markets/digital_twin/relationship_graph
mkdir -p markets/digital_twin/propagation
mkdir -p markets/digital_twin/updates
mkdir -p markets/market_memory
mkdir -p markets/knowledge_graph
mkdir -p markets/screeners
mkdir -p markets/watchlists
mkdir -p markets/alerts
mkdir -p markets/calendar
mkdir -p markets/fundamentals
mkdir -p markets/learning
mkdir -p markets/replay
mkdir -p markets/api

# ────────────────────────────────────────────────────────
# RUNTIME — Execution engine
# ────────────────────────────────────────────────────────
mkdir -p runtime/executor
mkdir -p runtime/scheduler
mkdir -p runtime/dispatcher
mkdir -p runtime/queues
mkdir -p runtime/orchestration
mkdir -p runtime/pipeline
mkdir -p runtime/sessions
mkdir -p runtime/state
mkdir -p runtime/recovery
mkdir -p runtime/retries
mkdir -p runtime/checkpoints
mkdir -p runtime/sandbox
mkdir -p runtime/monitoring
mkdir -p runtime/metrics
mkdir -p runtime/tracing
mkdir -p runtime/logging
mkdir -p runtime/api

# ────────────────────────────────────────────────────────
# SWARMS — Three separate ecosystems
# ────────────────────────────────────────────────────────
mkdir -p swarms/control_plane/state_management
mkdir -p swarms/control_plane/event_orchestration
mkdir -p swarms/control_plane/cross_service_sync
mkdir -p swarms/control_plane/agent_coordination
mkdir -p swarms/control_plane/distributed_locks
mkdir -p swarms/control_plane/idempotency
mkdir -p swarms/control_plane/ordering_guarantees
mkdir -p swarms/control_plane/conflict_resolution
mkdir -p swarms/control_plane/real_time_propagation
mkdir -p swarms/control_plane/multi_device_sync
mkdir -p swarms/control_plane/memory_sync
mkdir -p swarms/control_plane/search_sync
mkdir -p swarms/control_plane/ai_sync/canary_deployment
mkdir -p swarms/control_plane/ai_sync/health_checks
mkdir -p swarms/control_plane/ai_sync/traffic_shifting
mkdir -p swarms/control_plane/ai_sync/auto_rollback
mkdir -p swarms/control_plane/regional_sync
mkdir -p swarms/team_swarm/executive/ceo
mkdir -p swarms/team_swarm/executive/cfo
mkdir -p swarms/team_swarm/executive/cto
mkdir -p swarms/team_swarm/executive/coo
mkdir -p swarms/team_swarm/executive/clo
mkdir -p swarms/team_swarm/executive/ciso
mkdir -p swarms/team_swarm/executive/cpo
for dept in engineering finance legal security operations support marketing research ai; do
  mkdir -p "swarms/team_swarm/$dept"
done
mkdir -p swarms/platform_swarm/infrastructure
mkdir -p swarms/platform_swarm/data
mkdir -p swarms/platform_swarm/security
mkdir -p swarms/platform_swarm/billing
mkdir -p swarms/platform_swarm/monitoring
mkdir -p swarms/customer_swarm/personal
mkdir -p swarms/customer_swarm/business
mkdir -p swarms/customer_swarm/institutional
mkdir -p swarms/planner/goal_decomposition
mkdir -p swarms/planner/dependency_graph
mkdir -p swarms/planner/resource_estimation
mkdir -p swarms/planner/execution_plan
mkdir -p swarms/coordinator
for tmpl in tax_return mortgage_application aml_investigation business_plan \
  loan_approval monthly_close payroll_run market_analysis audit_preparation board_report; do
  mkdir -p "swarms/templates/$tmpl"
done
mkdir -p swarms/missions/lifecycle
mkdir -p swarms/missions/long_running
mkdir -p swarms/missions/checkpoints
mkdir -p swarms/missions/replay
mkdir -p swarms/missions/versioning
mkdir -p swarms/governance/charters
mkdir -p swarms/governance/constitution
mkdir -p swarms/governance/budgets
mkdir -p swarms/governance/hitl_policies
mkdir -p swarms/governance/audit
mkdir -p swarms/communication/message_types
mkdir -p swarms/communication/routing
mkdir -p swarms/communication/logging
mkdir -p swarms/communication/schemas
mkdir -p swarms/monitoring/live_dashboard
mkdir -p swarms/monitoring/timeline
mkdir -p swarms/monitoring/cost_tracker
mkdir -p swarms/monitoring/performance
mkdir -p swarms/monitoring/health
mkdir -p swarms/resource_manager
mkdir -p swarms/security
mkdir -p swarms/versioning
mkdir -p swarms/api

# ────────────────────────────────────────────────────────
# AGENTS — All agent implementations
# ────────────────────────────────────────────────────────
mkdir -p agents/runtime/scheduler
mkdir -p agents/runtime/pool_manager
mkdir -p agents/runtime/resource_manager
mkdir -p agents/runtime/lifecycle
mkdir -p agents/base/identity
mkdir -p agents/base/constitution
mkdir -p agents/base/memory
mkdir -p agents/base/messaging
mkdir -p agents/base/lifecycle
mkdir -p agents/base/governance
mkdir -p agents/base/security
mkdir -p agents/base/audit
mkdir -p agents/base/versioning
mkdir -p agents/base/confidence
mkdir -p agents/base/ethics
mkdir -p agents/base/slas
mkdir -p agents/base/kpis
mkdir -p agents/base/learning
mkdir -p agents/academy/onboarding
mkdir -p agents/academy/evaluations
mkdir -p agents/academy/certifications
mkdir -p agents/academy/graduation
mkdir -p agents/hiring/design
mkdir -p agents/hiring/validation
mkdir -p agents/hiring/training
mkdir -p agents/hiring/testing
mkdir -p agents/hiring/certification
mkdir -p agents/hiring/deployment
mkdir -p agents/retirement/deprecated
mkdir -p agents/retirement/shadow_mode
mkdir -p agents/retirement/read_only
mkdir -p agents/retirement/archive
mkdir -p agents/simulation_world
mkdir -p agents/skills/accounting
mkdir -p agents/skills/tax
mkdir -p agents/skills/planning
mkdir -p agents/skills/negotiation
mkdir -p agents/skills/translation
mkdir -p agents/skills/summarization
mkdir -p agents/skills/reasoning
mkdir -p agents/skills/coding
mkdir -p agents/skills/communication
mkdir -p agents/work_agents/personal_work_agent/modules/calendar
mkdir -p agents/work_agents/personal_work_agent/modules/tasks
mkdir -p agents/work_agents/personal_work_agent/modules/communications
mkdir -p agents/work_agents/personal_work_agent/modules/knowledge
mkdir -p agents/work_agents/personal_work_agent/modules/workflow
mkdir -p agents/work_agents/personal_work_agent/modules/reporting
mkdir -p agents/work_agents/personal_work_agent/role_modules
mkdir -p agents/work_agents/team_agents
mkdir -p agents/work_agents/company_agent
mkdir -p agents/executive/chief_of_staff
mkdir -p agents/executive/coordinator
mkdir -p agents/executive/planner
mkdir -p agents/executive/reviewer

for agent in finance tax accounting bookkeeping payroll audit compliance aml fraud banking \
  insurance pensions investments markets forex stocks crypto treasury legal risk business \
  procurement inventory crm hr analytics forecasting optimization planning research coaching \
  writing translation presentation communication developer testing documentation monitoring; do
  mkdir -p "agents/$agent"
done

# ────────────────────────────────────────────────────────
# DIGITAL WORKERS — Persistent AI roles
# ────────────────────────────────────────────────────────
mkdir -p digital_workers/personal/finance_assistant
mkdir -p digital_workers/personal/budgeting
mkdir -p digital_workers/personal/reminders
mkdir -p digital_workers/personal/planning
mkdir -p digital_workers/personal/concierge
for worker in accountant bookkeeper payroll_officer finance_manager procurement_officer \
  inventory_manager hr_assistant customer_support sales_assistant compliance_officer operations_manager; do
  mkdir -p "digital_workers/business/$worker"
done
for worker in risk_officer aml_officer fraud_analyst auditor treasury_officer \
  investment_officer credit_officer portfolio_manager executive_assistant; do
  mkdir -p "digital_workers/institutional/$worker"
done
mkdir -p digital_workers/shared
mkdir -p digital_workers/memory
mkdir -p digital_workers/scheduling
mkdir -p digital_workers/reporting
mkdir -p digital_workers/objectives
mkdir -p digital_workers/monitoring
mkdir -p digital_workers/api

# ────────────────────────────────────────────────────────
# PLANNING — Long-running stateful planning engine
# ────────────────────────────────────────────────────────
mkdir -p planning/goal_decomposition
mkdir -p planning/execution_engine
mkdir -p planning/state_manager/checkpoints
mkdir -p planning/state_manager/pause_resume
mkdir -p planning/state_manager/long_running
mkdir -p planning/state_manager/re_planning
mkdir -p planning/dependency_graph
mkdir -p planning/budgeting
mkdir -p planning/forecasting
mkdir -p planning/scenarios
mkdir -p planning/simulations
mkdir -p planning/optimization
mkdir -p planning/strategic
mkdir -p planning/retirement
mkdir -p planning/investments

# ────────────────────────────────────────────────────────
# PACKS — Modular capability extensions
# ────────────────────────────────────────────────────────
mkdir -p packs/foundation
for d in finance markets healthcare legal education agriculture research; do
  mkdir -p "packs/domain/$d"
done
for i in banking sacco insurance retail manufacturing logistics hospitality ngo government; do
  mkdir -p "packs/industry/$i"
done
for b in hr erp crm payroll procurement; do
  mkdir -p "packs/business_function/$b"
done
for c in ocr forecasting simulation optimization translation; do
  mkdir -p "packs/capability/$c"
done
for j in kenya uganda tanzania rwanda nigeria south_africa usa uk eu india global; do
  mkdir -p "packs/jurisdiction/$j"
done
for intg in mpesa zoho quickbooks sage odoo; do
  mkdir -p "packs/integration/$intg"
done
mkdir -p packs/workflow
mkdir -p packs/agent
mkdir -p packs/template
mkdir -p packs/developer
mkdir -p packs/marketplace

# ────────────────────────────────────────────────────────
# REGISTRY
# ────────────────────────────────────────────────────────
for r in agents packs workflows connectors channels models prompts dashboards \
  templates policies tools skills versions marketplace; do
  mkdir -p "registry/$r"
done

# ────────────────────────────────────────────────────────
# WORKFLOWS
# ────────────────────────────────────────────────────────
mkdir -p workflows/personal
mkdir -p workflows/business
mkdir -p workflows/institutional
mkdir -p workflows/approvals
mkdir -p workflows/automation/triggers
mkdir -p workflows/automation/schedules
mkdir -p workflows/automation/conditions
mkdir -p workflows/automation/actions
mkdir -p workflows/automation/pipelines
mkdir -p workflows/automation/builder
mkdir -p workflows/scheduled
mkdir -p workflows/templates
mkdir -p workflows/marketplace

# ────────────────────────────────────────────────────────
# RESEARCH
# ────────────────────────────────────────────────────────
mkdir -p research/internet/web_search
mkdir -p research/internet/financial_news
mkdir -p research/internet/regulatory_feeds
mkdir -p research/internet/company_filings
mkdir -p research/internet/earnings_feeds
mkdir -p research/internet/economic_data
mkdir -p research/internet/source_credibility
mkdir -p research/internet/citation_builder
mkdir -p research/papers
mkdir -p research/regulations
mkdir -p research/news
mkdir -p research/markets
mkdir -p research/competitor_analysis
mkdir -p research/reports
mkdir -p research/citations

# ────────────────────────────────────────────────────────
# CONNECTORS
# ────────────────────────────────────────────────────────
mkdir -p connectors/banking/kcb
mkdir -p connectors/banking/equity_jenga
mkdir -p connectors/banking/cooperative
mkdir -p connectors/banking/absa
mkdir -p connectors/banking/standard_chartered
mkdir -p connectors/banking/dtb
mkdir -p connectors/banking/ncba
mkdir -p connectors/banking/generic
mkdir -p connectors/payments/mpesa
mkdir -p connectors/payments/stripe
mkdir -p connectors/payments/paypal
mkdir -p connectors/accounting
mkdir -p connectors/erp/zoho
mkdir -p connectors/erp/quickbooks
mkdir -p connectors/erp/sage
mkdir -p connectors/erp/odoo
mkdir -p connectors/crm/salesforce
mkdir -p connectors/crm/hubspot
mkdir -p connectors/crm/zoho
mkdir -p connectors/hr
mkdir -p connectors/cloud/gcs
mkdir -p connectors/cloud/s3
mkdir -p connectors/productivity/google_drive
mkdir -p connectors/productivity/dropbox
mkdir -p connectors/productivity/onedrive
mkdir -p connectors/productivity/sharepoint
mkdir -p connectors/productivity/notion
mkdir -p connectors/productivity/google_sheets
mkdir -p connectors/productivity/excel
mkdir -p connectors/project_management/github
mkdir -p connectors/project_management/gitlab
mkdir -p connectors/project_management/jira
mkdir -p connectors/project_management/trello
mkdir -p connectors/project_management/asana
mkdir -p connectors/enterprise/sap
mkdir -p connectors/enterprise/oracle
mkdir -p connectors/enterprise/dynamics
mkdir -p connectors/communication/whatsapp
mkdir -p connectors/communication/telegram
mkdir -p connectors/communication/slack
mkdir -p connectors/communication/teams
mkdir -p connectors/ai/mcp/client
mkdir -p connectors/ai/mcp/server/finance_mcp
mkdir -p connectors/ai/mcp/server/markets_mcp
mkdir -p connectors/ai/mcp/server/tax_mcp
mkdir -p connectors/ai/mcp/server/accounting_mcp
mkdir -p connectors/ai/mcp/server/payroll_mcp
mkdir -p connectors/ai/mcp/server/documents_mcp
mkdir -p connectors/ai/mcp/server/analytics_mcp
mkdir -p connectors/ai/mcp/server/sentinel_mcp
mkdir -p connectors/ai/mcp/registry
mkdir -p connectors/ai/mcp/authentication
mkdir -p connectors/ai/mcp/permissions
mkdir -p connectors/ai/mcp/quotas
mkdir -p connectors/ai/mcp/audit
mkdir -p connectors/ai/mcp/versioning
mkdir -p connectors/ai/mcp/health
mkdir -p connectors/ai/mcp/caching
mkdir -p connectors/ai/mcp/discovery
mkdir -p connectors/ai/openai
mkdir -p connectors/ai/anthropic
mkdir -p connectors/ai/gemini
mkdir -p connectors/ai/generic_llm
mkdir -p connectors/external_data/weather
mkdir -p connectors/external_data/news
mkdir -p connectors/external_data/government
mkdir -p connectors/external_data/exchange_rates
mkdir -p connectors/external_data/maps
mkdir -p connectors/external_data/geospatial
mkdir -p connectors/external_data/business_registry
mkdir -p connectors/external_data/credit_bureau
mkdir -p connectors/external_data/payment_providers
mkdir -p connectors/developer
mkdir -p connectors/marketplace

# ────────────────────────────────────────────────────────
# CHANNELS — All human communication channels
# ────────────────────────────────────────────────────────
for ch in web android ios whatsapp telegram sms email slack discord teams voice api; do
  mkdir -p "channels/adapters/$ch"
done
mkdir -p channels/normalization
mkdir -p channels/session_manager
mkdir -p channels/delivery
mkdir -p channels/notifications
mkdir -p channels/outbound/campaigns
mkdir -p channels/outbound/broadcasts
mkdir -p channels/outbound/templates
mkdir -p channels/outbound/scheduling
mkdir -p channels/continuity
mkdir -p channels/routing

# ────────────────────────────────────────────────────────
# EVENTS — Kafka KRaft event mesh
# ────────────────────────────────────────────────────────
mkdir -p events/broker
mkdir -p events/producers
mkdir -p events/consumers
mkdir -p events/topics
mkdir -p events/schemas
mkdir -p events/schema_registry
mkdir -p events/dead_letter_queue
mkdir -p events/replay
mkdir -p events/event_store
mkdir -p events/subscriptions
mkdir -p events/versioning

# ────────────────────────────────────────────────────────
# EXPERIENCE — Everything the user sees and interacts with
# ────────────────────────────────────────────────────────
mkdir -p experience/response_composer/intent_detector
mkdir -p experience/response_composer/output_selector
mkdir -p experience/response_composer/artifact_router
mkdir -p experience/response_composer/visualization_router
mkdir -p experience/response_composer/renderer_coordinator
mkdir -p experience/response_composer/living_document_engine
mkdir -p experience/artifact_engine/generators/pdf
mkdir -p experience/artifact_engine/generators/docx
mkdir -p experience/artifact_engine/generators/pptx
mkdir -p experience/artifact_engine/generators/xlsx
mkdir -p experience/artifact_engine/generators/csv
mkdir -p experience/artifact_engine/generators/html
mkdir -p experience/artifact_engine/generators/markdown
mkdir -p experience/artifact_engine/business_plans
mkdir -p experience/artifact_engine/financial_models
mkdir -p experience/artifact_engine/pitch_decks
mkdir -p experience/artifact_engine/reports
mkdir -p experience/artifact_engine/invoices
mkdir -p experience/artifact_engine/contracts
mkdir -p experience/artifact_engine/board_packs
mkdir -p experience/artifact_engine/templates
mkdir -p experience/artifact_engine/exporters
mkdir -p experience/artifact_engine/previews
mkdir -p experience/artifact_engine/versioning
mkdir -p experience/artifact_engine/collaboration
mkdir -p experience/artifact_engine/artifact_graph
mkdir -p experience/artifact_engine/audit
mkdir -p experience/visualization_engine/charts/financial
mkdir -p experience/visualization_engine/charts/market
mkdir -p experience/visualization_engine/charts/statistical
mkdir -p experience/visualization_engine/charts/custom
mkdir -p experience/visualization_engine/dashboards
mkdir -p experience/visualization_engine/maps
mkdir -p experience/visualization_engine/timelines
mkdir -p experience/visualization_engine/sankey
mkdir -p experience/visualization_engine/treemap
mkdir -p experience/visualization_engine/gantt
mkdir -p experience/visualization_engine/flowcharts
mkdir -p experience/visualization_engine/orgcharts
mkdir -p experience/visualization_engine/network_graphs
mkdir -p experience/visualization_engine/business_intelligence
mkdir -p experience/visualization_engine/realtime
mkdir -p experience/interactive_engine/spreadsheets
mkdir -p experience/interactive_engine/calculators
mkdir -p experience/interactive_engine/editable_tables
mkdir -p experience/interactive_engine/forms
mkdir -p experience/interactive_engine/invoice_builder
mkdir -p experience/interactive_engine/pdf_viewer
mkdir -p experience/interactive_engine/scenario_sliders
mkdir -p experience/interactive_engine/interactive_cards
mkdir -p experience/interactive_engine/mini_apps
mkdir -p experience/interactive_engine/planners
mkdir -p experience/ui_runtime/renderers/chat_renderer
mkdir -p experience/ui_runtime/renderers/dashboard_renderer
mkdir -p experience/ui_runtime/renderers/report_renderer
mkdir -p experience/ui_runtime/renderers/spreadsheet_renderer
mkdir -p experience/ui_runtime/renderers/presentation_renderer
mkdir -p experience/ui_runtime/renderers/pdf_renderer
mkdir -p experience/ui_runtime/renderers/card_renderer
mkdir -p experience/ui_runtime/renderers/form_renderer
mkdir -p experience/ui_runtime/composers
mkdir -p experience/ui_runtime/channel_adapters
mkdir -p experience/ui_runtime/streaming
mkdir -p experience/workspace/projects
mkdir -p experience/workspace/chats
mkdir -p experience/workspace/artifacts
mkdir -p experience/workspace/notes
mkdir -p experience/workspace/folders
mkdir -p experience/workspace/pinned
mkdir -p experience/workspace/recents
mkdir -p experience/workspace/favorites
mkdir -p experience/workspace/collaboration
mkdir -p experience/collaboration/co_editing
mkdir -p experience/collaboration/presence
mkdir -p experience/collaboration/comments
mkdir -p experience/collaboration/approvals
mkdir -p experience/collaboration/conflict_resolution
mkdir -p experience/collaboration/suggested_revisions
mkdir -p experience/collaboration/discussion_history
mkdir -p experience/collaboration/notifications
mkdir -p experience/conversations/threads
mkdir -p experience/conversations/memory
mkdir -p experience/conversations/context
mkdir -p experience/conversations/summarization
mkdir -p experience/conversations/branching
mkdir -p experience/conversations/history
mkdir -p experience/conversations/citations
mkdir -p experience/personalization/preferences
mkdir -p experience/personalization/learning
mkdir -p experience/personalization/ui
mkdir -p experience/personalization/memory
mkdir -p experience/personalization/profiles
mkdir -p experience/recommendations/finance
mkdir -p experience/recommendations/investments
mkdir -p experience/recommendations/budgeting
mkdir -p experience/recommendations/taxes
mkdir -p experience/recommendations/savings
mkdir -p experience/recommendations/businesses
mkdir -p experience/recommendations/workflows
mkdir -p experience/recommendations/packs
mkdir -p experience/recommendations/marketplace
mkdir -p experience/recommendations/proactive
mkdir -p experience/semantic_commands/parser
mkdir -p experience/semantic_commands/executor
mkdir -p experience/semantic_commands/confirmation
mkdir -p experience/semantic_commands/rollback
mkdir -p experience/semantic_commands/history
mkdir -p experience/semantic_commands/suggestions
mkdir -p experience/search/internal_search
mkdir -p experience/search/knowledge_search
mkdir -p experience/search/live_web_search/source_intelligence
mkdir -p experience/search/live_web_search/citation_builder
mkdir -p experience/search/live_web_search/freshness_detector
mkdir -p experience/search/financial_data_search
mkdir -p experience/search/deep_research/source_aggregator
mkdir -p experience/search/deep_research/report_reader
mkdir -p experience/search/deep_research/table_extractor
mkdir -p experience/search/deep_research/trend_analyzer
mkdir -p experience/search/deep_research/chart_generator
mkdir -p experience/search/deep_research/report_generator
mkdir -p experience/search/multi_source
mkdir -p experience/search/permissions_filter
mkdir -p experience/notification_center
mkdir -p experience/localization
mkdir -p experience/accessibility
mkdir -p experience/themes
mkdir -p experience/onboarding
mkdir -p experience/ui

# ────────────────────────────────────────────────────────
# DOCUMENTS
# ────────────────────────────────────────────────────────
for d in pdf word excel powerpoint html markdown invoices receipts contracts reports board_packs; do
  mkdir -p "documents/$d"
done

# ────────────────────────────────────────────────────────
# APPS — All customer-facing frontends
# ────────────────────────────────────────────────────────
mkdir -p apps/web/landing
mkdir -p apps/web/personal/sidebar
mkdir -p apps/web/personal/home
mkdir -p apps/web/personal/chat
mkdir -p apps/web/personal/projects
mkdir -p apps/web/personal/marketplace
mkdir -p apps/web/personal/settings
mkdir -p apps/web/business/sidebar
mkdir -p apps/web/business/home
mkdir -p apps/web/business/chat
mkdir -p apps/web/business/spaces
mkdir -p apps/web/business/projects
mkdir -p apps/web/business/marketplace
mkdir -p apps/web/business/settings
mkdir -p apps/web/institutional/workspace
mkdir -p apps/web/institutional/admin
mkdir -p apps/web/institutional/marketplace
mkdir -p apps/web/institutional/settings
mkdir -p apps/web/developer_portal
mkdir -p apps/web/marketplace
mkdir -p apps/web/regulator
mkdir -p apps/web/shared
mkdir -p apps/mobile/personal
mkdir -p apps/mobile/business
mkdir -p apps/mobile/institutional
mkdir -p apps/mobile/shared
mkdir -p apps/desktop

# ────────────────────────────────────────────────────────
# CONTROL PANEL — Internal operations headquarters
# ────────────────────────────────────────────────────────
mkdir -p control_panel/superadmin
mkdir -p control_panel/workspace_composer/components
mkdir -p control_panel/workspace_composer/policies
mkdir -p control_panel/workspace_composer/renderer
mkdir -p control_panel/workspace_composer/personalization
mkdir -p control_panel/command_palette/parser
mkdir -p control_panel/command_palette/executor
mkdir -p control_panel/command_palette/history
mkdir -p control_panel/command_palette/suggestions
mkdir -p control_panel/personal_home
mkdir -p control_panel/work_inbox
mkdir -p control_panel/activity_timeline
mkdir -p control_panel/notification_center/grouping
mkdir -p control_panel/notification_center/channels
mkdir -p control_panel/notification_center/preferences
mkdir -p control_panel/digital_org_chart
mkdir -p control_panel/decision_log
mkdir -p control_panel/knowledge_hub/policies
mkdir -p control_panel/knowledge_hub/architecture
mkdir -p control_panel/knowledge_hub/runbooks
mkdir -p control_panel/knowledge_hub/guides
mkdir -p control_panel/knowledge_hub/playbooks
mkdir -p control_panel/knowledge_hub/training
mkdir -p control_panel/knowledge_hub/wiki
mkdir -p control_panel/knowledge_hub/faqs
mkdir -p control_panel/company_memory/architectural_decisions
mkdir -p control_panel/company_memory/incident_postmortems
mkdir -p control_panel/company_memory/policy_changes
mkdir -p control_panel/company_memory/strategic_decisions
mkdir -p control_panel/company_memory/lessons_learned
mkdir -p control_panel/company_memory/recurring_patterns
mkdir -p control_panel/team_workspaces/business_intelligence
mkdir -p control_panel/team_workspaces/data_analytics
mkdir -p control_panel/team_workspaces/data_science
mkdir -p control_panel/team_workspaces/big_data
mkdir -p control_panel/team_workspaces/ai_research
mkdir -p control_panel/team_workspaces/product_analytics
mkdir -p control_panel/team_workspaces/executive
mkdir -p control_panel/team_workspaces/security_operations
mkdir -p control_panel/team_workspaces/platform_operations
mkdir -p control_panel/team_workspaces/customer_success
mkdir -p control_panel/team_workspaces/compliance_audit
mkdir -p control_panel/team_workspaces/legal
mkdir -p control_panel/team_workspaces/risk_management
mkdir -p control_panel/team_workspaces/marketing_analytics
mkdir -p control_panel/team_workspaces/sales_crm
mkdir -p control_panel/team_workspaces/finance_operations
mkdir -p control_panel/team_workspaces/engineering
mkdir -p control_panel/team_workspaces/devops_sre
mkdir -p control_panel/team_workspaces/knowledge_management
mkdir -p control_panel/data_governance_office/data_catalog
mkdir -p control_panel/data_governance_office/data_quality
mkdir -p control_panel/data_governance_office/lineage_viewer
mkdir -p control_panel/data_governance_office/retention_manager
mkdir -p control_panel/data_governance_office/access_approvals
mkdir -p control_panel/data_governance_office/classification_manager
mkdir -p control_panel/data_governance_office/master_data
mkdir -p control_panel/data_governance_office/privacy_controls
mkdir -p control_panel/ai_governance/deployment_approvals
mkdir -p control_panel/ai_governance/bias_testing
mkdir -p control_panel/ai_governance/financial_reasoning_tests
mkdir -p control_panel/ai_governance/compliance_checks
mkdir -p control_panel/ai_governance/model_versioning
mkdir -p control_panel/ai_governance/rollback_controls
mkdir -p control_panel/ai_governance/safety_dashboard
mkdir -p control_panel/knowledge_engineering/knowledge_graph_editor
mkdir -p control_panel/knowledge_engineering/ontology_management
mkdir -p control_panel/knowledge_engineering/taxonomy_builder
mkdir -p control_panel/knowledge_engineering/formula_validation
mkdir -p control_panel/knowledge_engineering/regulatory_knowledge
mkdir -p control_panel/knowledge_engineering/embedding_management
mkdir -p control_panel/knowledge_engineering/rag_kag_index_management
mkdir -p control_panel/experimentation_platform/ab_testing
mkdir -p control_panel/experimentation_platform/prompt_experiments
mkdir -p control_panel/experimentation_platform/ui_experiments
mkdir -p control_panel/experimentation_platform/routing_experiments
mkdir -p control_panel/experimentation_platform/model_comparisons
mkdir -p control_panel/experimentation_platform/agent_comparisons
mkdir -p control_panel/experimentation_platform/results_dashboard
mkdir -p control_panel/cost_intelligence/gpu_costs
mkdir -p control_panel/cost_intelligence/inference_costs
mkdir -p control_panel/cost_intelligence/storage_costs
mkdir -p control_panel/cost_intelligence/api_costs
mkdir -p control_panel/cost_intelligence/agent_costs
mkdir -p control_panel/cost_intelligence/cost_per_customer
mkdir -p control_panel/cost_intelligence/cost_per_conversation
mkdir -p control_panel/cost_intelligence/cost_per_organization
mkdir -p control_panel/cost_intelligence/profitability_tracker
mkdir -p control_panel/capacity_planning/gpu_utilization
mkdir -p control_panel/capacity_planning/storage_growth
mkdir -p control_panel/capacity_planning/database_growth
mkdir -p control_panel/capacity_planning/kafka_throughput
mkdir -p control_panel/capacity_planning/redis_memory
mkdir -p control_panel/capacity_planning/network_bandwidth
mkdir -p control_panel/capacity_planning/peak_concurrent_users
mkdir -p control_panel/capacity_planning/six_month_forecast
mkdir -p control_panel/simulation_lab/user_load_simulation
mkdir -p control_panel/simulation_lab/market_crash_simulation
mkdir -p control_panel/simulation_lab/fraud_attack_simulation
mkdir -p control_panel/simulation_lab/outage_simulation
mkdir -p control_panel/simulation_lab/regulatory_change_simulation
mkdir -p control_panel/simulation_lab/agent_failure_simulation
mkdir -p control_panel/simulation_lab/results
mkdir -p control_panel/data_marketplace/catalog
mkdir -p control_panel/data_marketplace/access_requests
mkdir -p control_panel/data_marketplace/sample_preview
mkdir -p control_panel/data_marketplace/subscriptions
mkdir -p control_panel/internal_assistant/operations_queries
mkdir -p control_panel/internal_assistant/report_generation
mkdir -p control_panel/internal_assistant/data_queries
mkdir -p control_panel/internal_assistant/knowledge_search
mkdir -p control_panel/internal_assistant/task_automation
mkdir -p control_panel/automation_builder
mkdir -p control_panel/governance_center
mkdir -p control_panel/sandbox
mkdir -p control_panel/command_center
mkdir -p control_panel/shared

# ────────────────────────────────────────────────────────
# AI STUDIO — No-code agent builder for organizations
# ────────────────────────────────────────────────────────
mkdir -p ai_studio/agent_builder
mkdir -p ai_studio/knowledge_configurator
mkdir -p ai_studio/permission_configurator
mkdir -p ai_studio/personality_configurator
mkdir -p ai_studio/workflow_configurator
mkdir -p ai_studio/testing_sandbox
mkdir -p ai_studio/deployment
mkdir -p ai_studio/monitoring
mkdir -p ai_studio/marketplace_publisher

# ────────────────────────────────────────────────────────
# ENTERPRISE — Organization-level customization
# ────────────────────────────────────────────────────────
mkdir -p enterprise/branding
mkdir -p enterprise/dashboards
mkdir -p enterprise/workflows
mkdir -p enterprise/policies
mkdir -p enterprise/approvals
mkdir -p enterprise/custom_fields
mkdir -p enterprise/integrations
mkdir -p enterprise/departments

# ────────────────────────────────────────────────────────
# MARKETPLACE
# ────────────────────────────────────────────────────────
mkdir -p marketplace/store
mkdir -p marketplace/publisher
mkdir -p marketplace/verification
mkdir -p marketplace/review
mkdir -p marketplace/payments
mkdir -p marketplace/analytics
mkdir -p marketplace/rankings
mkdir -p marketplace/licensing

# ────────────────────────────────────────────────────────
# PLATFORM — All platform services
# ────────────────────────────────────────────────────────
mkdir -p platform/iam
mkdir -p platform/organizations
mkdir -p platform/tenants
mkdir -p platform/billing
mkdir -p platform/subscriptions
mkdir -p platform/licensing
mkdir -p platform/quotas
mkdir -p platform/feature_flags
mkdir -p platform/configuration
mkdir -p platform/templates
mkdir -p platform/reports
mkdir -p platform/governance
mkdir -p platform/assets
mkdir -p platform/asset_lifecycle
mkdir -p platform/identity_graph
mkdir -p platform/digital_twin/personal
mkdir -p platform/digital_twin/business
mkdir -p platform/digital_twin/institutional
mkdir -p platform/reputation_engine/scoring
mkdir -p platform/reputation_engine/signals
mkdir -p platform/reputation_engine/consent
mkdir -p platform/reputation_engine/history
mkdir -p platform/customer_success/adoption
mkdir -p platform/customer_success/feature_usage
mkdir -p platform/customer_success/health_scores
mkdir -p platform/customer_success/churn_prediction
mkdir -p platform/customer_success/onboarding
mkdir -p platform/customer_success/milestones
mkdir -p platform/customer_success/anomaly_detection
mkdir -p platform/customer_success/proactive
mkdir -p platform/policy_engine/jurisdictional
mkdir -p platform/policy_engine/organizational
mkdir -p platform/policy_engine/departmental
mkdir -p platform/policy_engine/user
mkdir -p platform/policy_engine/ai_policies
mkdir -p platform/policy_engine/simulation
mkdir -p platform/policy_engine/conflict_detection
mkdir -p platform/policy_engine/versioning
mkdir -p platform/policy_engine/audit
mkdir -p platform/api/gateway/rest
mkdir -p platform/api/gateway/graphql
mkdir -p platform/api/gateway/grpc
mkdir -p platform/api/gateway/websocket
mkdir -p platform/api/gateway/streaming
mkdir -p platform/api/gateway/event_api
mkdir -p platform/api/authentication/api_keys
mkdir -p platform/api/authentication/oauth
mkdir -p platform/api/authentication/oidc
mkdir -p platform/api/authentication/scopes
mkdir -p platform/api/authentication/service_accounts
mkdir -p platform/api/rate_limiting
mkdir -p platform/api/billing_hooks
mkdir -p platform/api/versioning
mkdir -p platform/api/usage_analytics
mkdir -p platform/api/playground
mkdir -p platform/api/documentation
mkdir -p platform/authentication/oauth
mkdir -p platform/authentication/oidc
mkdir -p platform/authentication/saml
mkdir -p platform/authentication/scim
mkdir -p platform/authentication/passkeys
mkdir -p platform/authentication/webauthn
mkdir -p platform/authentication/api_keys
mkdir -p platform/authentication/service_accounts
mkdir -p platform/authentication/machine_identity
mkdir -p platform/authentication/rbac
mkdir -p platform/authentication/abac
mkdir -p platform/authentication/tenant_isolation
mkdir -p platform/time_machine/snapshots
mkdir -p platform/time_machine/replay
mkdir -p platform/time_machine/regulations
mkdir -p platform/time_machine/ledger
mkdir -p platform/time_machine/conversations
mkdir -p platform/time_machine/reports
mkdir -p platform/time_machine/state
mkdir -p platform/time_machine/comparisons
mkdir -p platform/monitoring
mkdir -p platform/observability/logs
mkdir -p platform/observability/traces
mkdir -p platform/observability/metrics
mkdir -p platform/observability/profiling
mkdir -p platform/observability/health
mkdir -p platform/observability/diagnostics
mkdir -p platform/observability/request_traces
mkdir -p platform/observability/latency
mkdir -p platform/telemetry
mkdir -p platform/search
mkdir -p platform/backups
mkdir -p platform/disaster_recovery
mkdir -p platform/secrets
mkdir -p platform/certificates
mkdir -p platform/compliance
mkdir -p platform/audit_logs
mkdir -p platform/data_lineage
mkdir -p platform/versioning
mkdir -p platform/webhooks

# ────────────────────────────────────────────────────────
# DATA — Full data platform
# ────────────────────────────────────────────────────────
mkdir -p data/lake/ingestion/chat_events
mkdir -p data/lake/ingestion/market_feeds
mkdir -p data/lake/ingestion/web_search_results
mkdir -p data/lake/ingestion/news
mkdir -p data/lake/ingestion/documents
mkdir -p data/lake/ingestion/audio
mkdir -p data/lake/ingestion/agent_events
mkdir -p data/lake/ingestion/payment_events
mkdir -p data/lake/ingestion/logs
mkdir -p data/lake/ingestion/interaction_events
mkdir -p data/lake/storage
mkdir -p data/lake/partitioning
mkdir -p data/lake/lifecycle
mkdir -p data/lake/catalog
mkdir -p data/knowledge_lake/tax_laws
mkdir -p data/knowledge_lake/accounting_standards
mkdir -p data/knowledge_lake/financial_formulas
mkdir -p data/knowledge_lake/regulatory_guidance
mkdir -p data/knowledge_lake/corporate_actions
mkdir -p data/knowledge_lake/company_fundamentals
mkdir -p data/knowledge_lake/economic_indicators
mkdir -p data/knowledge_lake/ontologies
mkdir -p data/knowledge_lake/knowledge_graphs
mkdir -p data/knowledge_lake/embeddings
mkdir -p data/knowledge_lake/rag_kag_indexes
mkdir -p data/warehouse
mkdir -p data/feature_store
mkdir -p data/model_store
mkdir -p data/streaming
mkdir -p data/analytics/bi_api
mkdir -p data/analytics/product_api
mkdir -p data/analytics/research_api
mkdir -p data/analytics/executive_api
mkdir -p data/governance/consent_management
mkdir -p data/governance/pii_detection
mkdir -p data/governance/anonymization
mkdir -p data/governance/data_classification
mkdir -p data/governance/retention_policies
mkdir -p data/governance/access_approvals
mkdir -p data/governance/lineage
mkdir -p data/governance/quality
mkdir -p data/governance/master_data
mkdir -p data/governance/privacy_controls
mkdir -p data/ai_training_pipeline/conversation_filtering
mkdir -p data/ai_training_pipeline/permission_check
mkdir -p data/ai_training_pipeline/pii_redaction
mkdir -p data/ai_training_pipeline/quality_scoring
mkdir -p data/ai_training_pipeline/human_review
mkdir -p data/ai_training_pipeline/synthetic_generation
mkdir -p data/ai_training_pipeline/dataset_versioning
mkdir -p data/ai_training_pipeline/experiment_tracking
mkdir -p data/marketplace/catalog
mkdir -p data/marketplace/metadata
mkdir -p data/marketplace/access_requests
mkdir -p data/marketplace/sample_preview
mkdir -p data/marketplace/subscriptions
mkdir -p data/vector
mkdir -p data/graph
mkdir -p data/cache
mkdir -p data/catalog
mkdir -p data/lineage
mkdir -p data/quality
mkdir -p data/encryption
mkdir -p data/replication
mkdir -p data/backups

# ────────────────────────────────────────────────────────
# SDK
# ────────────────────────────────────────────────────────
for lang in typescript python rust go java php ruby csharp; do
  mkdir -p "sdk/$lang"
done
mkdir -p sdk/cli
mkdir -p sdk/terraform_provider
mkdir -p sdk/postman_collection
mkdir -p sdk/mcp_sdk
mkdir -p sdk/agent_sdk
mkdir -p plugin_sdk/agent_builder
mkdir -p plugin_sdk/connector_builder
mkdir -p plugin_sdk/dashboard_builder
mkdir -p plugin_sdk/workflow_builder
mkdir -p plugin_sdk/pack_builder
mkdir -p plugin_sdk/template_builder
mkdir -p plugin_sdk/documentation

# ────────────────────────────────────────────────────────
# INFRASTRUCTURE
# ────────────────────────────────────────────────────────
mkdir -p infrastructure/kubernetes
mkdir -p infrastructure/docker
mkdir -p infrastructure/nginx
mkdir -p infrastructure/monitoring
mkdir -p infrastructure/logging
mkdir -p infrastructure/tracing
mkdir -p infrastructure/networking
mkdir -p infrastructure/storage
mkdir -p infrastructure/security
mkdir -p infrastructure/deployment
mkdir -p infrastructure/scaling/horizontal_scaling
mkdir -p infrastructure/scaling/regional_deployment
mkdir -p infrastructure/scaling/load_balancing
mkdir -p infrastructure/scaling/autoscaling
mkdir -p infrastructure/scaling/capacity_planning
mkdir -p infrastructure/caching_strategy/l1_cache
mkdir -p infrastructure/caching_strategy/l2_cache
mkdir -p infrastructure/caching_strategy/l3_storage
mkdir -p infrastructure/caching_strategy/l4_archive
mkdir -p infrastructure/async_processing/background_workers
mkdir -p infrastructure/async_processing/progress_notifications
mkdir -p infrastructure/async_processing/job_queue
mkdir -p infrastructure/async_processing/priority_lanes
mkdir -p infrastructure/smart_routing/request_classifier
mkdir -p infrastructure/smart_routing/model_tier_router
mkdir -p infrastructure/smart_routing/service_router

echo ""
echo "New Senti tree created successfully."
echo "Run: find . -type d | wc -l"
echo "to count total directories created."
