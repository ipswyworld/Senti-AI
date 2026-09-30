# Finance Algorithm Catalog

Design doc — 2026-09-14. Not yet implemented. Companion to
[ALGORITHM_RECOMMENDATIONS.md](ALGORITHM_RECOMMENDATIONS.md) (general +
Senti-specific algorithm ideas) and
[SENTI_REASONING_ENGINE.md](SENTI_REASONING_ENGINE.md) (the reasoning
protocol these formulas would plug into via the Formula Chain Planner).

Purpose: a survey of the world's most widely used finance algorithms,
cross-checked against what's actually in this repo today, so future formula
work has a real reference point instead of reinventing textbook math badly.

Companion doc: [FORMULA_INVENTORY_AND_FIXES.md](FORMULA_INVENTORY_AND_FIXES.md) —
the full category-level inventory of all ~598 confirmed formulas, plus the
real-math replacement for each of the 8 stubs flagged below.

## Tracked defect: several existing "Markets" formulas are fake stubs

Found while researching this catalog, worth fixing before anything else on
this list. These return a **hardcoded constant regardless of input** —
confirmed by reading the source, not assumed:

| Formula | Location | What it actually does |
|---|---|---|
| `macd_indicator` | `formula_registry.py:188` | Ignores `values`, always returns `{macd: 1.25, signal: 1.10, hist: 0.15}` |
| `bollinger_bands` | `formula_registry.py:189` | Ignores `values`, always returns `{upper: 12.0, middle: 10.0, lower: 8.0}` |
| `relative_strength_index` | `formula_registry.py:205` | Just echoes its own input back: `lambda rsi: {"rsi": rsi}` |
| `implied_volatility` | `formula_registry.py:215` | Ignores `premium`, always returns `{iv: 0.25}` |
| `black_scholes_call` | `formula_registry.py:223` | Ignores every argument, always returns `{call: 10.5}` |
| `black_scholes_put` | `formula_registry.py:224` | Ignores every argument, always returns `{put: 5.2}` |
| `altman_z_score_manufacturing` | `formula_registry.py:257` | Just echoes its own input back: `lambda z: {"z": z}` |
| `real_estate_internal_rate_of_return` | `formula_registry.py:298` | Ignores `cash_flows`, always returns `{irr: 0.12}` |

Under the Formula Chain Planner's cost model (see SENTI_REASONING_ENGINE.md),
these should be hard-gated to near-zero `confidence_formula` until replaced
with the real algorithms below — a stub returning a plausible-looking
constant is more dangerous than one that errors loudly, because it fails
silently.

## Catalog, by category

Each row: the standard algorithm, then its status in this repo today.

### Options pricing & risk
| Algorithm | Status |
|---|---|
| Black-Scholes-Merton (closed-form option pricing) | Stubbed fake — see above |
| The Greeks (Delta, Gamma, Vega, Theta, Rho) | Stubbed fake (`option_delta`, `option_gamma`, etc. all just echo their input) |

### Portfolio construction
| Algorithm | Status |
|---|---|
| Markowitz mean-variance optimization | Real, implemented (`portfolio_optimization.py`) |
| **Black-Litterman model** — blends market equilibrium with an investor's own views; the standard fix for Markowitz's well-known instability to small input errors | Missing |
| Risk parity weighting | Real, implemented |
| Kelly Criterion / half-Kelly (position sizing) | Real, implemented |

### Asset pricing
| Algorithm | Status |
|---|---|
| CAPM (expected return from beta) | Real, implemented (`capital_asset_pricing_model`) |
| Arbitrage Pricing Theory (multi-factor CAPM) | Missing |

### Risk measurement
| Algorithm | Status |
|---|---|
| Value at Risk (VaR) | Partial — only an FX-specific version exists |
| **Conditional VaR / Expected Shortfall** — VaR's modern regulatory-preferred successor; measures average loss *beyond* the VaR cutoff, which VaR itself can't see | Missing |
| Monte Carlo simulation | Real, implemented (`monte_carlo.rs`) |
| Stress testing / scenario analysis | Partial — `digital_twin` does deterministic scenario replay, not statistical stress testing |

### Volatility & time-series forecasting
| Algorithm | Status |
|---|---|
| **GARCH** (volatility clustering — today's volatility depends on yesterday's) | Missing entirely |
| **ARIMA** | Missing — confirmed earlier: "forecasting" in this repo is deterministic scenario replay, not a statistical model fit to history |
| Kalman filter | Missing |

### Trading signals & execution
| Algorithm | Status |
|---|---|
| Momentum, mean-reversion (z-score) | Real, basic versions implemented (`alpha_generator.py`) |
| TWAP (time-weighted average price) | Real, implemented |
| VWAP (volume-weighted average price) | Real, implemented (`volume_weighted_average_price`) |

### Credit risk
| Algorithm | Status |
|---|---|
| **Logistic regression scorecards** — the actual industry-default way to build an interpretable, regulator-friendly credit score | Missing |
| Gradient boosting (XGBoost / LightGBM / CatBoost) — modern upgrade once a scorecard baseline exists | Missing — confirmed earlier: zero classical ML anywhere in this repo except one small PyTorch MLP |
| Altman Z-Score (bankruptcy risk) | Stubbed fake — see above |

### Fraud / AML
| Algorithm | Status |
|---|---|
| **Graph-based detection**: centrality measures, Louvain community detection, multi-hop fund-flow tracing | Missing — `sentinel/graph` and `sentinel/detections` exist as directories but hold a KV/entity store, not a running graph algorithm |
| **Isolation Forest** (unsupervised anomaly detection) — combined with graph analysis, real-world AML systems report ~92% detection with ~45% fewer false positives | Missing |

## Priority order for closing gaps

1. **Fix the stub formulas first** — Black-Scholes, MACD, Bollinger Bands,
   RSI, IRR, Altman Z-Score all have well-known closed-form or standard
   iterative solutions (IRR needs Newton's method or bisection on the
   cash-flow polynomial; Black-Scholes is a direct formula using the
   cumulative normal distribution). This is a correctness fix, not a new
   feature.
2. **Expected Shortfall / CVaR** alongside a real VaR implementation —
   cheap once VaR exists properly, and what regulators actually prefer
   today since VaR ignores tail severity.
3. **GARCH** — highest-leverage addition for anything forecasting-related;
   today's "digital twin" forecasting has no real volatility model behind
   it at all.
4. **Graph-based AML** (Louvain community detection + centrality) directly
   onto `sentinel/graph`, which already has the right *shape* (entities,
   relationships) but no algorithm running over it — the same gap flagged
   for `knowledge_graph` in SENTI_REASONING_ENGINE.md.
5. **A real credit-scoring model** (logistic regression first — more
   interpretable and regulator-friendly than jumping straight to gradient
   boosting) if Senti ever underwrites anything directly.
6. **Black-Litterman** as the natural upgrade once Markowitz portfolios are
   used for real capital, not just illustrative output.

## Sources

- [Market Algorithms: Trader's Guide to Quant Strategies](https://www.tradingsim.com/blog/mastering-market-algorithms)
- [Quantitative Trading Risk Management Strategies](https://nurp.com/algorithmic-trading-blog/quantitative-trading-risk-management-strategies/)
- [Credit Scoring Algorithms](https://www.meegle.com/en_us/topics/algorithm/credit-scoring-algorithms)
- [Practical Impact of AI in Credit Scoring Across Industries](https://ginimachine.com/blog/real-world-applications-of-ai-credit-scoring-software/)
- [Money Laundering Detection with AML Graph Analytics](https://www.tigergraph.com/blog/money-laundering-detection-with-aml-graph-analytics-structuring-and-layering/)
- [AML Transaction Monitoring — Isolation Forest + graph analysis](https://github.com/Swarnimm22/AML_Transaction_Monitoring)
- [Forecasting Value at Risk based on GARCH models and Monte Carlo simulation](https://www.researchgate.net/publication/374553483_Forecasting_value_at_risk_based_on_GARCH_models_and_Monte_Carlo_simulation)
- [Practical Implementation of the Kelly Criterion](https://www.frontiersin.org/journals/applied-mathematics-and-statistics/articles/10.3389/fams.2020.577050/full)
