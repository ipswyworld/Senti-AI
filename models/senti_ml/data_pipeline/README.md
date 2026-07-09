# data_pipeline/ — scraper landing zone

This is where the webscraper's cleaned output goes so `training/build_dataset.py`
can pick it up. Nothing here is the scraper itself — that's built separately.
This directory defines the *contract* the scraper's output needs to satisfy,
plus a validator to check it before a full `build_dataset.py` run.

## Where output goes

Drop one or more `.jsonl` or `.jsonl.gz` files into:

```
models/senti_ml/data_pipeline/data/clean/
```

`build_dataset.py` globs `*.jsonl` and `*.jsonl.gz` in that directory directly
— no manifest file, no registration step. Any file matching that pattern gets
picked up the next time the dataset build runs. You can drop files in
incrementally as the scraper produces them; each run of `build_dataset.py`
re-reads everything currently in the directory.

## Required schema, per line

One JSON object per line (JSON Lines format). Fields, confirmed against the
actual loader (`training/build_dataset.py::load_scraped_docs`) and converter
(`training/converters/doc_to_instruction.py::convert_document`):

```json
{
  "text":          "<full raw document text>",
  "source":        "kra",
  "language":      "en",
  "domain":        "tax",
  "source_url":    "https://www.kra.go.ke/...",
  "quality_score": 0.8
}
```

| Field | Required | Notes |
|---|---|---|
| `text` | Yes | Full document text. `content` is also accepted as a fallback field name (kept for compatibility with an older v1 format) — use `text`, not `content`, for new scraping. Minimum 200 characters or the document is silently dropped. |
| `source` | Yes | Free text, but specific substrings are pattern-matched to pick the question-template set: `kenya_law`/`kenyalaw`, `cbk`/`centralbank`, `kra`/`kra.go.ke`, `sasra`/`sasra.go.ke`. Anything else falls back to a generic economics/report template. Use these substrings deliberately when the source genuinely is one of these regulators — it changes how the document gets converted into training examples. |
| `language` | No (default `"en"`) | `"en"`, `"sw"`, or `"sheng"`. Swahili/Sheng gets a distinct Swahili-language question template set. |
| `domain` | No (default `"general"`) | Should be one of the 19 domains below — this is the single field that determines which training-curriculum bucket the document counts toward. **This is the field to watch**: see "current coverage gap" below. |
| `source_url` | No | Used for source-detection substring matching (see `source` above) in addition to the `source` field itself. |
| `quality_score` | No (default `0.8` if omitted) | 0.0–1.0. Documents below **0.35** (converter-level) / **0.40** (dataset-builder-level, the stricter of the two) are dropped. If your scraper can produce any quality signal (length, structural completeness, whether it parsed cleanly, source authority), set this explicitly rather than relying on the default — the default assumes good quality, which silently hides genuinely poor scrapes instead of filtering them. |

Also dropped silently, regardless of quality_score: documents where no
"topic" can be extracted (the converter looks for capitalized multi-word
phrases in the first 1000 characters, e.g. "Finance Act", "Central Bank of
Kenya" — a document that's all lowercase or has no proper-noun-like phrases
near the top produces zero training examples from it). If your scraper
strips capitalization or you're scraping something like raw numeric filings,
be aware this document type won't convert to training examples through this
path as-is.

## Valid domains

The training pipeline's domain taxonomy (from `brain/shujaa/ml_workers/contracts.py::VALID_DOMAINS`
— that file is the source of truth; this list is duplicated here for
convenience, not authoritative):

```
tax, credit, risk, law, markets, planning, banking, insurance, pensions,
remittances, islamic, accounting, analysis, wealth, biz, corporate,
global, community, coach
```

Using a domain outside this list won't break the pipeline (nothing validates
`domain` against this set at ingestion time), but it means that document
won't count toward any curriculum-stage total the training run actually
tracks against. Stick to these 19 unless you're deliberately expanding the
taxonomy (in which case update `VALID_DOMAINS` in `contracts.py` first).

## Current coverage gap (as of the last dataset build)

From `training/data/dataset_stats.json`:

| Domain | Examples |
|---|---|
| credit, banking, general, tax | 3,000 each (capped) |
| planning | 9 |
| risk, markets, law | 2 each |
| *(all other 14 valid domains)* | 0 |

`credit`/`banking`/`tax`/`general` are already at the per-source cap
(`MAX_FROM_SOURCE = 3000` in `build_dataset.py`) — more scraping in those
domains won't move the needle further per source, though a *new* source
tagged with one of those domains still adds up to another 3,000. Everything
else, especially `risk`, `markets`, `law`, `planning`, and the 14 domains
with zero examples, is where more scraping has the most immediate effect on
training data breadth.

## Validate before running the full build

```
python models/senti_ml/data_pipeline/validate_scrape.py
```

Checks every file in `data/clean/` against the schema above, reports
per-file and aggregate stats (counts by source/domain/language, how many
lines would be dropped and why), and exits non-zero if anything is
malformed enough to break JSON parsing. Run this before `build_dataset.py`
so a broken scrape run doesn't burn a full rebuild on production data you
have to inspect after the fact.
