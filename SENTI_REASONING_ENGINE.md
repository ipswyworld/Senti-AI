# The Senti Reasoning Engine (SRE)

Design doc — 2026-09-14. Not yet implemented. This supersedes items 7-9 in
[ALGORITHM_RECOMMENDATIONS.md](ALGORITHM_RECOMMENDATIONS.md) — the Formula Chain
Planner, the multi-solver consensus idea, and role-adaptive reasoning all turn out
to be *components* of this one engine, not three separate features.

Companion doc: [FINANCE_ALGORITHM_CATALOG.md](FINANCE_ALGORITHM_CATALOG.md) —
the standard finance algorithms (and a tracked list of fake-stub formulas to
fix) that would feed into the Formula Chain Planner section below.

## The core doctrine

> Senti does not generate financial answers. It constructs, verifies, computes,
> challenges, and explains financial conclusions.

The LLM is infrastructure inside Senti, not the thing that is Senti. If the model
changes — Qwen, Llama, Mistral, whatever comes next — the Senti Reasoning Engine
does not change. That's the whole point: the model is replaceable, the reasoning
protocol is not.

## The formula

This is the canonical, current version — refined twice under scrutiny since
the first sketch, each revision recorded below rather than silently
overwritten. Read the composition right to left.

```
S(x, Σ) → R
S = D ∘ V ∘ M ∘ A ∘ L
```

**`x`** — the input query/task. **`Σ`** — the complete frozen state relevant
to this computation (not just "context c" — see below, that was too narrow).

### Σ — the frozen state

```
Σ = ⟨ FinancialState @ version,
      FormulaRegistry @ version,
      TenantPolicySet,
      as_of: timestamp ⟩
```

Every operator reads from the same `Σ`. No operator may reference an
implicit "now" — `as_of` must be explicit, or the determinism guarantee
below breaks silently (e.g. a snapshot lookup that quietly uses wall-clock
time instead of a passed-in date).

### The five operators

```
L : (x, Σ) → Facts_given          STATUS: fully specified, zero code
A : (Intent, Σ) → Facts_needed    STATUS: undefined — no contract drafted yet
M : (Facts_needed, Σ) → Facts_raw STATUS: built — Financial State (versioned, period-aware)
V : Facts_raw → Facts_validated   STATUS: built partially — temporal decay only,
                                           no source-quality or contradiction dimension yet
D : Facts_validated → R           STATUS: built — Formula Chain Planner
```

**Shared contract between `L` and `M`** — this is what closes the
provenance gap between a user-stated number and an audited figure, and it's
a contract on existing operators, not a new operator:

```
Fact = (value, concept, time, source, provenance, confidence, status)
```

Both must emit facts in this shape. `V` then has exactly one input type to
validate regardless of where a fact came from — without this, a number a
user types in a query and a number pulled from a verified accounting
snapshot would be indistinguishable once inside the system.

`L`'s concept resolution (once built) is closed-vocabulary only — it can
never invent a concept that isn't already in the planner's registry:

```
match(phrase) → concept ∈ ConceptRegistry, or Unresolved
  tier 1: direct embedding match, confidence = similarity score
  tier 2: tied candidates + a context cue word breaks the tie →
          accept, but at a discounted confidence (it needed help)
  tier 3: still tied after checking cues → Unresolved (refuse this
          slot rather than guess)
```

### The result type

```
R = Answer(value, γ)      -- γ = confidence the VALUE is correct
  | Refused(reason, ρ)    -- ρ = certainty that refusing is the correct response

γ and ρ are not comparable. A highly-certain refusal ("insufficient
evidence to determine this") and a highly-confident answer ("probably
correct, γ=0.82") are different kinds of claims, not two points on one
scale — bundling them under one shared confidence field would blur that.
```

### The confidence formula

```
γ = e^( −Σᵢ kᵢ ),   kᵢ = −log(confidenceᵢ)
```

summed over every contributing signal: `L`'s match confidence (once built),
each fact's `V`-assigned confidence, each formula's `D`-assigned confidence
(see the Formula Chain Planner cost model below — this is the same math,
just applied to formulas specifically).

**Stated caveat, not hidden:** this multiplicative form assumes each `kᵢ`
is an independent signal. That is a tractability convention adopted for
this design, not a proven statistical property of the domain — two
formulas relying on the same underlying assumption (e.g. Kenya's current
corporate tax rate) fail *together* if that assumption breaks, not
independently, so true joint confidence can be lower than this product
implies.

### Priority ordering (unconditional, not a tiebreaker)

**Deterministic Math (`D`) > Validated Memory (`M`, `V`) > Specialist Agents
(`A`) > Language Model (`L`).** `D`'s output is never overruled by anything
upstream of it in this ordering.

### Structural guarantees

```
Determinism:  identical (x, Σ) → identical R, always.

Non-override: A's output can only reach D by passing through M then V.
              Currently VACUOUSLY true — A doesn't exist yet, so nothing
              can violate it. Once A is built, this must be enforced at
              the module/type level (A's package gets no import path to
              D's entry point; A's output type is only constructible as
              an input to M or V) — not merely implied by the equation's
              left-to-right ordering, which composition alone doesn't
              enforce at runtime.
```

### Formula version history

- **v0** (first sketch): `S(x,c) = D∘V∘M∘A∘L(x,c)`, output was a bare value,
  "context c" undefined, confidence not part of the equation at all.
- **v1**: added operator status (built/partial/designed/undefined), the
  shared `Fact` contract between `L`/`M`, `L`'s three-tier resolution.
- **v2**: `c` replaced by the precisely-scoped `Σ`; output
  became the tagged `R = Answer | Refused` instead of a bare value;
  confidence formalized as `γ = e^(−Σkᵢ)` with its independence assumption
  stated as a caveat rather than implied; the `A`-cannot-override-`D`
  guarantee marked explicitly as vacuous until `A` exists, with the actual
  enforcement mechanism specified for when it does.
- **v3** (this version): the equation and operator definitions are
  **unchanged**. Two design decisions recorded, no code changed; see
  "Design decisions recorded at v3" below. (Source: a separate design chat on
  RLHF vs RLCD and sequential/parallel computation, 2026-09-21. Both are
  recommendations and were not verified against a running system.)

### Design decisions recorded at v3

**1. Alignment method for the LLM layer: RLCD, not RLHF.** *(Future,
unscheduled. Not in the build order.)*

The LLM's role here is narrow: `L` (closed-vocabulary concept resolution)
and explanation. It is not a general chatbot. For that role, prefer RLCD
(contrastive preference pairs generated from positive/negative prompts) over
a full RLHF pipeline. Contrastive axes:

- (a) faithful to Σ-sourced facts vs. inventing numbers
- (b) correct refusal/hedging vs. false confidence
- (c) explanations cite only computed values

Why: the axes are well specified, so no financial-expert labelers are
needed; and RLHF reward models tend to reward fluent-but-wrong explanations,
which conflicts with the fail-closed design (hard gates, `HUMAN_REVIEW_REQUIRED`).
Caveat: RLCD is only as good as its contrastive prompts and will not capture
subjective quality (e.g. clarity for non-accountants). Cover that with a thin
human-correction loop through the existing Learning stage (memory/episodic),
not reward-model infrastructure.

*Correction found against the repo:* the original note assumed no LLM
fine-tuning pipeline exists. One does, outside this doc's build order: the
Track 4 synthetic SFT/DPO generation and Kaggle QLoRA pipeline. RLCD pairs
should be built on that existing DPO tooling rather than as a new pipeline.
This is why it stays unscheduled: it depends on Track 4 finishing, not on
anything in the SRE build order.

**2. Sequential across stages, parallel inside a stage.**

`S = D∘V∘M∘A∘L` stays strictly sequential across stages. That ordering is
what enforces Non-override (`A` reaches `D` only via `M` then `V`) and
Determinism. Do not parallelize across stages. Fork-join is allowed *inside*
a stage where sub-work is independent:

1. **`A` (Agent Challenge Loop):** specialist agents (accounting, tax, risk,
   forecasting, aml, forex) run concurrently over the same frozen Σ, then
   arbitrate.
2. **Formula Chain Planner:** the bounded k-shortest hyperpath alternatives
   (k capped at ~3) can be searched in parallel.
3. **`V`:** per-fact temporal-decay scoring is independent per fact.

Requirement: the merge step must be deterministic (fixed order by
agent/formula name, never completion order).

*Caveat added at v3:* a deterministic merge is necessary but **not
sufficient** for the Determinism guarantee. Specialist agents in `A` are
LLM-backed, so two runs over the same (x, Σ) can produce different claims
even with a fixed merge order. When `A` is designed (build item #6), its
contract must also say how claims become reproducible, e.g. claims are
recorded into Σ (or a versioned claim log) before `M`/`V` read them, so a
replay uses the recorded claims instead of re-asking the agents. Otherwise
the guarantee holds for `D` alone and not for `S` as a whole.

## The pipeline

```
Query → Intent → Financial State → Evidence → Formula Chain Plan
      → Computation (FEE) → Agent Challenge Loop → Validation
      → Confidence Scoring → Decision → Explanation → Learning
```

Each stage maps to something concrete in this repo:

| Stage | Repo component today | Gap to close |
|---|---|---|
| Intent | `brain/shujaa/ml_workers/intent_worker.py` (LLM zero-shot) | Add a lightweight classifier fast-path for common intents; keep LLM as fallback for novel phrasing |
| Financial State | *doesn't exist as a first-class object yet* | Build an `EntityFinancialState` struct: tenant-scoped, versioned, period-aware (via Chronos) |
| Evidence | `core/api/src/knowledge_graph.rs`, `memory/semantic` | Add {source, timestamp, confidence, dependencies} to every fact node — an actual **Evidence Graph**, not just a KV store |
| Formula Chain Plan | `formula_registry.py`, `formulas_audit.json`, `fee_engine.py` verification wrappers | Build the planner: typed I/O per formula, DAG search from known inputs to target output (see prior doc) |
| Computation | 766 Rust/Python formulas, already verified | Nothing — this is Senti's strongest existing asset |
| Agent Challenge Loop | `agents/*` (accounting, tax, risk, forecasting, aml, forex...), `swarms/coordinator`, `swarms/governance` | These exist independently; build the arbitration layer that runs relevant agents in parallel and reconciles disagreement |
| Validation | `compliance/evidence`, `sentinel/detections`, `sentinel/correlation` | Wire contradiction-detection into the reasoning loop instead of only fraud/AML use cases |
| Confidence Scoring | *doesn't exist* | New — formula below |
| Decision | `core/src/decision_engine/mod.rs` (weighted multi-criteria ranking, already built) | Extend output to a structured object including refusal states |
| Explanation | LLM reasoning solvers (`brain/shujaa/reasoning/*`) | Repurpose as explanation-only — they currently double as (fake) computation, that stops |
| Learning | `memory/episodic`, `memory/retention`, `memory/versioning` | Wire corrections/outcomes back into memory without letting the LLM rewrite financial truth |
| Time | `platform/chronos` — business days, fiscal periods, market sessions, recurrence, day counts | Already fully built. Wire it into Financial State so every fact carries a period, not just a value |
| Tenant policy | `memory/policies` | Layer Core → Tenant Policy → Industry → Company → User on top of the same reasoning engine |

The honest takeaway: **most of the hard infrastructure already exists.** The
missing piece is the reasoning engine that disciplines how these talk to each
other, plus the Financial State and Evidence Graph objects that don't exist yet.

## What makes this proprietary (not just "an LLM wrapper")

Not one clever formula — a stack of protocols that are each ordinary alone but
have never been assembled this way for financial reasoning:

1. **Formula Chain Planner** — treats the 766-formula registry as a typed DAG and
   searches it for a verified path from known inputs to the answer, instead of
   an LLM guessing at math. Full cost model below.
2. **Financial State Model** — a persistent, versioned representation of the
   entity being reasoned about (revenue, costs, debt, obligations, policies),
   so a session has continuity instead of every query starting from zero.
3. **Evidence Graph** — every fact carries source, timestamp, confidence, and
   dependencies, so a conclusion can be traced backward: *why* did Senti say
   the business can't afford this, all the way to the source transaction.
4. **Agent Challenge Loop** — specialist agents (already built per-domain in
   `agents/`) don't just answer, they can contradict each other, and FEE
   recalculates affected values when they do.
5. **Confidence Scoring** — a structured score, not a vibe. Early sketch was
   `C = w1·E + w2·V + w3·T + w4·A + w5·K − w6·U`; superseded by the Formula
   Chain Planner's cost model below, which is the same idea made concrete
   and pluggable — the weights are internal and never need to be published.
6. **Refusal states** — `INSUFFICIENT_DATA`, `CONFLICTING_DATA`,
   `CALCULATION_REQUIRED`, `HUMAN_REVIEW_REQUIRED` are valid outputs. Knowing
   when *not* to answer is the trust-building feature a generic LLM lacks.
7. **Time-aware reasoning** — via Chronos, every number is (value, period), not
   just value. "KES 10M revenue" is meaningless without "during FY2025."
8. **Tenant-layered policy** — one core algorithm, configurable per tenant
   (bank vs SACCO vs supermarket vs individual) without forking the reasoning
   engine itself.

## The Formula Chain Planner — full cost model

**Status:** built and running at
[models/senti_ml/tools/formula_chain_planner/](models/senti_ml/tools/formula_chain_planner/).
51 plannable formulas (4 hand-verified pilot + 50 auto-tagged Tax/Loan,
minus 3 hard-gated after the full registry audit — `vat_input_deduction`
and `prepayment_penalty`/`extra_payment_calculator` are confirmed fake/
buggy and are excluded from the hypergraph entirely, not merely
low-scored). The hard-gate + tiered-confidence model below is no longer
just a design — it's what `auto_tag.py` actually implements today, keyed
directly to specific findings in
[FORMULA_INVENTORY_AND_FIXES.md](FORMULA_INVENTORY_AND_FIXES.md). A real
bug in the planner's own cost accounting (a fact or intermediate concept
reused by more than one step was having its cost double-counted) was found
and fixed — see that file's audit trail for how it was caught.

### The core idea

Treat every formula as a hyperedge in a directed hypergraph (many required
inputs → one output). Find the cheapest chain from known facts to a goal
using Knuth's 1977 generalization of Dijkstra to hypergraphs — the same
correctness guarantee as plain Dijkstra (non-negative weights, first-pop is
optimal), just for "needs ALL of these inputs" (AND) instead of a single edge.

### Why a single confidence number isn't enough

A flat `cost = -log(confidence)` per formula hides four different questions
that actually matter here, one of which we hit directly while tagging the
Tax/Loan formulas: several of them reuse the parameter name `value` for
genuinely different things (a gift's value vs. a property's value). Treating
that as "just a number" would let the planner silently compose nonsense.

### The model: hard gates + weighted soft factors

Not every factor should behave the same way. Some should disqualify a
formula outright; others should just make it less attractive relative to
alternatives.

**Hard gates — formula excluded from the graph entirely for this query, not
merely penalized:**
- `jurisdiction_match(f, context)` — e.g. never use a US tax formula on a
  Kenyan entity, even if nothing else is available. Fail closed.
- `type_match_floor(f)` — if two formulas' shared concept type was inferred
  by name-matching rather than a human-confirmed unit match, and that
  match's confidence is below a safety floor (e.g. 0.2), the edge doesn't
  exist for this query. "No answer" beats "confident wrong answer."

**Soft factors — weighted and combined into one cost per edge:**

```
cost(edge) = w1 · (−log confidence_formula(f))
           + w2 · (−log confidence_type_match(f))
           + w3 · (−log confidence_temporal(f, t))
```

- `confidence_formula(f)` — 0.98 if FEE has a verification wrapper for it
  (like `calculate_paye_ke`), ~0.75 if it's an untagged registry lambda no
  one's checked against an authoritative source yet.
- `confidence_type_match(f)` — 1.0 for a hand-verified shared concept
  (`GrossSalaryKES` between `calculate_paye_ke` and `calc_net_pay`), low but
  above the hard-gate floor for a plausible-but-unconfirmed match.
- `confidence_temporal(f, t)` — decays with time since last verified:
  `e^(−λ · age_since_last_verified)`. A tax formula not re-checked against
  current KRA bands in 18 months should cost visibly more to use than one
  confirmed last month. This is where Chronos stops being "just a utility"
  and becomes part of the trust calculation.

All three sub-terms are clamped to `(ε, 1.0]` *before* combining — not just
the final result — so a bad input can't accidentally produce a negative
cost or a division blow-up.

Because it's still a sum of logs, **the search algorithm itself doesn't
change** — Knuth's generalized Dijkstra just adds up richer per-edge
numbers. Adding a future 5th factor (e.g. agent agreement, once the
Challenge Loop exists) is one more additive term, not a rewrite.

Weights (`w1, w2, w3`) live in one config table, not scattered in code —
that's what makes this upgradeable without touching the planner.

### Refusal is part of the math, not an afterthought

```
total_confidence(chain) = e^(−total_cost(chain))

if total_confidence(best_chain) < C_min:
    return HUMAN_REVIEW_REQUIRED, plus the best attempt and its full
    per-factor breakdown — never just "refused" with nothing to look at.
```

`C_min` is per use-case/tenant config, not one global constant — a
customer-facing net-pay answer and an internal exploratory query shouldn't
share the same trust bar.

### Hardening notes (why these aren't optional polish)

1. **Determinism.** Ties between equal-cost chains break on: fewer hops,
   then higher raw formula-confidence, then formula name — not insertion
   order into the priority queue. Needed for reproducible, testable, and
   auditable behavior.
2. **Explainability.** Every plan step carries its full factor breakdown
   (`confidence_formula`, `confidence_type_match`, `confidence_temporal`,
   which gates were checked) — not just a combined number. "82% confidence"
   is useless in an audit without knowing which factor dragged it down.
3. **Bounded alternatives.** If returning alternate chains (k-shortest
   hyperpaths) for cross-checking, cap `k` (e.g. 3) — don't let this become
   an unbounded search.
4. **Learning needs forgetting.** If `confidence_formula` becomes a Beta
   distribution (`α`/`β` updated by FEE re-verification or confirmed
   outcomes), decay old evidence over time. Otherwise one old, since-fixed
   contradiction can permanently poison a formula's trust with no way back.
5. **Performance.** Temporal decay and jurisdiction checks shouldn't be
   recomputed from scratch on every query — cache per formula per day,
   invalidate on re-verification.

### Cost model version history

- v0 (early sketch): `cost = -log(confidence)`, single scalar per formula.
- v1 (this section): hard gates (jurisdiction, type-match floor) + weighted
  soft factors (formula reliability, type-match, temporal freshness) +
  refusal threshold + determinism/explainability/learning-decay rules.

## Naming

- **Senti Reasoning Engine (SRE)** — the core algorithm/protocol described above.
- **Senti Intelligence Engine (SIE)** — the broader platform SRE sits inside,
  tying together FEE, Chronos, Memory, Agents, Swarms, Markets, Compliance,
  Sentinel, and the LLM interface.

```
SIE
├── Intent Engine
├── Financial State Engine      ← new
├── Evidence Engine             ← new (Evidence Graph)
├── Formula Chain Planner       ← new (uses existing FEE registry)
├── FEE                          ← exists
├── Agent Challenge Loop        ← new (uses existing agents/ + swarms/)
├── Validation Engine           ← partially exists (compliance/, sentinel/)
├── Confidence Engine           ← new
├── Decision Engine             ← exists (core/src/decision_engine), extend it
├── Memory Policy                ← exists (memory/policies)
├── Chronos                      ← exists, needs wiring in
└── LLM Interface (explanation only)
```

## Build order — actual progress against the original plan

1. ✅ **Financial State object** — built at
   [models/senti_ml/reasoning_engine/financial_state/](models/senti_ml/reasoning_engine/financial_state/).
   Narrow as planned (cash/revenue/payroll/debt, one entity type), versioned,
   proven to correctly trace backward through history via `as_of()`. Chronos
   integration still deferred, flagged in the code as a placeholder.
2. ✅ **Formula Chain Planner** — built and hardened, see above.
2b. ✅ **Minimal `V` step** (not in the original numbered list, added once
   the gap became concrete) —
   [financial_state/validation.py](models/senti_ml/reasoning_engine/financial_state/validation.py):
   temporal-decay confidence on Financial State facts, closing the `M→D`
   handoff that used to inject every fact at unconditional trust
   (`cost=0.0`). Source-quality and contradiction dimensions of `V` are
   still not built.
3. ❌ **Fact schema** `(value, concept, time, source, provenance,
   confidence, status)` — not built. Discovered mid-design to be a hard
   prerequisite for `L`, not just an Evidence-Graph nicety: without it, a
   user-stated number and an audited figure are indistinguishable once
   inside the system.
4. ❌ **`L` (language/intent)** — fully specified (Concept Registry,
   embedding-based closed-vocabulary matching, three-tier resolution with
   context-based disambiguation and confidence discount for tier 2), zero
   code. Needs #3 first.
5. ❌ **Concept Registry** — glosses/synonyms/disambiguating cues per
   concept name. Prerequisite for `L`; doesn't exist — concept names today
   are bare strings inside `FormulaMeta`.
6. ❌ **`A` (Agent Challenge Loop)** — not designed beyond "agents produce
   claims, never override `D`." No contract for what a claim object looks
   like or how `V`/`D` adjudicate disagreement. **v3 requirement:** the
   contract must specify the parallel fan-out over the frozen Σ, the
   deterministic merge order, and how claims are recorded so a replay is
   reproducible (see "Design decisions recorded at v3").
   **BUILT 2026-12-11:** `models/senti_ml/reasoning_engine/agent_challenge.py` (`challenge`, `adjudicate`,
   `Claim`, append-only `InMemoryClaimLog` / `JsonlClaimLog`), tests in `tests/test_agent_challenge.py`. Not yet
   wired into a live pipeline: real specialist agents still need adapting to the `Agent` callable.
   **Decided 2026-12-10 (owner): advisory, refuse on conflict.** Claims are
   recorded in a versioned claim log before `M`/`V`; agents never change `D`'s
   number; a high-confidence claim contradicting `D` yields `Refused(reason, ρ)`.
7. ❌ **Full Evidence Graph** — the minimal fact schema (#3) is a narrower,
   more urgent subset of this; the full graph (dependency tracing,
   contradiction detection across facts) is still just the original design.
8. ❌ **Tenant policy layering** — one paragraph of design, unchanged.
9. ❌ **`R`/`γ`/`Refused` result type in code** — specified in "The formula"
   above, not yet reflected anywhere in `D`. Today the planner only returns
   `Plan`/`unresolved`, not the tagged `Answer | Refused` type.
10. ⏸ **RLCD alignment of the LLM layer** — unscheduled, deliberately not
   started. Depends on the Track 4 SFT/DPO pipeline, not on items 1–9. See
   "Design decisions recorded at v3".

## Next step

The fact schema (#3) is now the highest-leverage next build — it blocks
`L` from being buildable at all, and it's small enough to scope on its own
before touching the Concept Registry or `L` itself.
