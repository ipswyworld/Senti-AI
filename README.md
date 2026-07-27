# Senti

Senti is a Kenya-first, Africa-focused fintech platform: an AI financial assistant ("Shujaa")
grounded in real tool calls rather than guessed numbers, wrapped in a multi-tenant product
surface that scales from a single consumer chatting about their PAYE to an MSME running its
whole ledger to a regulated institution running loan origination, AML/compliance, and teller
operations — all on one Rust backend and one identity model.

This README is the map. For the deep dives, see [`PRODUCT.md`](PRODUCT.md) (who this is for),
[`DESIGN.md`](DESIGN.md) (visual/UX system), [`CHANGELOG.md`](CHANGELOG.md) (what shipped when),
and [`CONTRIBUTING.md`](CONTRIBUTING.md) (how to work in this repo).

## What's actually here

- **Senti Personal** — a consumer-facing financial assistant (chat, budgeting, PAYE/VAT/EMI
  calculators, memory, passkeys) for individuals.
- **Senti Business / Institutional** — the same assistant re-platformed for MSMEs (ledger, POS,
  payroll, questionnaire-driven onboarding into a widget-based workspace) and regulated
  institutions (loan origination, branch/teller operations, AML/CDD case management, Sentinel
  risk dashboards).
- **Senti Control Centre** — the internal operating headquarters: one adaptive UI shell that
  ~140 staff roles (engineering, finance, security, support, leadership) sign into, assembling a
  different workspace per role/department/context rather than maintaining N separate admin apps.
  See [`PRODUCT.md`](PRODUCT.md) for the full design rationale.
- **Shujaa (`brain/`)** — the cognitive core: planning, reasoning, memory, safety guardrails,
  world model, and the tool-calling discipline that keeps every numeric claim traceable to a
  real computation instead of an LLM guess.
- **Track 4 (`../senti-datasets`, sibling repo)** — the synthetic SFT/DPO dataset generator and
  Kaggle training pipeline for fine-tuning Shujaa's own model.

## Quickstart

```bash
# Backend + Postgres/Redis/Kafka via docker-compose
docker compose up -d

# Apply migrations (see migrations/ for the full schema history)
# ... run whichever migration runner core/api expects, per docker-compose.yml's service setup

# Frontends (each app/ is a standalone Vite/React project)
cd apps/web/personal && npm install && npm run dev
```

Check `docker-compose.yml` for the exact service list and `core/api/`'s own build setup for
backend specifics. This is intentionally a pointer, not a full walkthrough — `docs/` and
`walkthrough.md` go deeper.

## Preview

_Screenshots of the running apps go here — Senti Personal chat, Control Centre dashboard, and the
Business/Institutional workspaces. Not yet captured; see the open item in `CHANGELOG.md`._

## Directory map

Top-level structure, annotated. Build artifacts (`node_modules/`, `target/`, `build/`,
`__pycache__/`) are omitted — they're generated, not source.

```
senti_v2/
├── core/                Rust backend: core/api (HTTP/gRPC handlers, middleware, routes),
│                        core/src (domain logic), core/validation
├── brain/               Shujaa: cognitive_core, reasoning, planning, memory, safety,
│                        world_model, prompts, tool_use, inference — the AI's actual mind
├── apps/
│   ├── web/             personal, business, institutional, landing, marketplace,
│   │                    developer_portal — one Vite/React project per surface
│   └── mobile/           personal, business — React Native apps (real native android/ios
│                        scaffolding, not stubs)
├── senti_control_centre/ The internal ops shell described in PRODUCT.md
├── migrations/           Full Postgres schema history, applied in order
├── agents/               ~390+ typed agent definitions (platform + internal-team roles)
├── swarms/               Agent runtime: lifecycle, orchestration, control-plane, memory-sync
├── digital_workers/      Persona layer wrapping agents into schedulable, goal-driven workers
├── workflows/            Automation/workflow engine + scheduled/cron-triggered goals
├── packs/                Domain packs (finance/markets/research/analytics) + third-party
│                        pack marketplace mechanics
├── intelligence/         domain_intelligence/ superpacks (52 domains) + related engines
├── markets/              Market data engine, technical/pattern/regime analysis, quant
│                        research lab, trading intelligence, personalization
├── sentinel/             Risk platform: graph correlation, anomaly detection, simulation lab
├── security/             IAM, PKI, secrets vault, service mesh, governance center
├── compliance/           Jurisdiction rule packs, AML/CDD case management, audit hardening
├── finance/              Ledger/GL primitives shared across tenant tiers
├── connectors/           Payment rails and bank connectors (M-Pesa, Open Banking, etc.)
├── channels/             Notification/voice/multi-channel delivery
├── knowledge/            Knowledge graph, ontology/taxonomy, ingestion pipelines
├── memory/               Company Memory + personal memory subsystems
├── world_model/          Entity/relationship graph
├── planning/             Planning & execution engine (LLM decomposition + Rust delegation)
├── runtime/              Session/execution runtime, checkpoints, tokenizer budget mgmt
├── platform/             Fleet-level Agent Runtime Platform
├── registry/             Model/prompt/capability registry + agent prompt files
├── templates/            Workspace/business templates (MSME taxonomy, widget definitions)
├── infra/ + infrastructure/  IaC (Terraform/Helm), deployment configs
├── docker/ + nginx/      Container + reverse-proxy configs
├── config/ + configs/    Runtime configuration (environment-scoped)
├── jurisdictions/        Per-country legal/regulatory rule packs
├── analytics/            Analytics pipelines
├── research/             Research pack + quant research tooling
├── data/                 Data platform subsystem
├── ai_lab/               AI Studio / experimentation surface
├── experience/           UX/experience-layer concerns
├── fee/                  Fee engine
├── audit/                Audit chain / decision log
├── pki/                  PKI hierarchy (certs, rotation)
├── shared/               Cross-language shared library (contracts used by multiple services)
├── sdk/                  Plugin SDK
├── cli/                  Command-line tooling
├── ui/                   Shared UI runtime/type contracts (ui/web, ui/mobile block types)
├── scripts/              Operational/one-off scripts
├── tests/                Contract tests + suite
├── docs/                 Long-form documentation
├── graphify-out/         Knowledge-graph index of this codebase (see root CLAUDE.md)
└── senti-obsidian/       Notes/knowledge vault
```

## Status

This platform's build history is tracked task-by-task rather than in this README (250+ tracked
items, the large majority complete). For what's actually still open, see `CHANGELOG.md`'s
"Unreleased" section — kept honest, not aspirational.

## Sibling repo

`../senti-datasets` holds the Track 4 synthetic dataset generator (`src/generator.py`,
`src/verify_pipeline.py`) and the Kaggle training notebook
(`training/kaggle_qlora_sft_dpo.ipynb`) used to fine-tune Shujaa's own model via QLoRA SFT + DPO.
