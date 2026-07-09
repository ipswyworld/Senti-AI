# CHARTER: shared/ (root)

**Scope:** Cross-language source-of-truth definitions for values that
Rust and Python both need and would otherwise redefine independently —
exactly the drift risk flagged in `SENTI_TODO.md`'s "Part 3" enrichments
and picked up here as Track 3 Wave 3.5.

**Confirmed concrete duplication this first slice addresses:**
- `Intent` enum: defined only in Rust (`fee/src/types.rs`), with zero
  Python equivalent — Python-side code that needs to reason about intent
  names had nothing to check against.
- Tool names: Rust's `core::tools::registry::TOOL_REGISTRY` and Python's
  own independently-defined tool lists (e.g.
  `models/senti_ml/tools/senti_markets_tools.py`) can silently drift.

**Approach taken:** `shared/schemas/*.json` as the language-agnostic
source of truth. Rust stays authoritative for the actual enum/registry
definitions (unchanged) — the JSON here is generated *from* them by hand
this pass (see each file's own header comment for exactly which Rust
source it mirrors and the date it was last synced). `shared/python_lib/`
is the thin Python-side reader that validates against the JSON instead of
hardcoding a second copy.

**Deliberately not attempted this pass:** a real one-shot codegen
pipeline (e.g. a Rust build script that emits the JSON automatically on
every build, with a CI check that fails if committed JSON drifts from the
enum). That's a reasonable follow-up once this manual-sync first slice
proves the shape is right — attempting full codegen automation in the
same pass as picking the shape risks getting both wrong at once.

**Do not build here:** the actual business logic these values describe
(tax math stays in `fee/`, tool execution stays in `core::tools`) — this
folder is reference data and validation helpers only.
