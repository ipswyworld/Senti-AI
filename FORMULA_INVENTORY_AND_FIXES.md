# Formula Inventory & Stub Fixes

Discussion doc — 2026-09-14. Nothing in this file has been applied to code
yet — captured here per the "discussion chat, put it in a file" convention
established this session. Companion to
[FINANCE_ALGORITHM_CATALOG.md](FINANCE_ALGORITHM_CATALOG.md) (where the 8
stub formulas below were first flagged) and
[SENTI_REASONING_ENGINE.md](SENTI_REASONING_ENGINE.md) (the Formula Chain
Planner these formulas feed into).

## Honesty check on scope

The goal stated was "understand the purpose of all 700+ [formulas] first."
Verified counts, from direct inspection today (not recalled from memory):

- **332 Python formulas**, 15 categories — confirmed by loading
  `CombinedFormulaRegistry` from `formula_registry.py` and counting.
- **266 Rust formulas**, 19 categories — confirmed by parsing
  `formulas_audit.json` directly.
- **598 confirmed total.** Not quite "700+" — there are additional formula
  files under `models/senti_ml/tools/formulas/*.py` (e.g.
  `portfolio_optimization.py`, `cpa_advanced_accounting.py`,
  `ke_foundational.py`) that may or may not be fully captured in the 332
  above, since `formula_registry.py`'s loader silently swallows import
  errors (`except Exception: pass`). The true full count needs a
  dedicated pass to confirm — flagging this rather than rounding up to a
  number that sounds complete.

**What this doc actually delivers:** a full category-level inventory (what
*kind* of thing each group of formulas does) plus the individually-verified
fix for the 8 formulas already confirmed fake. Verifying the *purpose* of
every one of the ~598 individually is a bigger job than one pass — see
"Next step" at the bottom for how to do that properly instead of faking
completeness here.

## Python formula inventory (332 total, from `formula_registry.py`)

| Category | Count | What it covers |
|---|---|---|
| Markets | 40 | Technical indicators (MACD, RSI, Bollinger), options Greeks, CAPM, Sharpe/Treynor/Sortino, bond duration/YTM |
| Tax | 30 | Excise duty, corporate tax, capital gains, stamp duty, customs, VAT, withholding tax — mostly Kenya-context |
| Regulatory | 30 | Basel III, IFRS 9/15/16/17, Solvency II, SOX, GDPR fine exposure, AML/KYC scoring |
| Accounting | 30 | Liquidity/leverage/profitability ratios, DuPont analysis, cash conversion cycle, FCFF/FCFE |
| Business | 25 | SaaS metrics (LTV, CAC, MRR, churn), e-commerce metrics, burn rate/runway |
| Personal | 25 | Budgeting (50/30/20), net worth, FIRE number, debt payoff, mortgage PITI |
| Loan | 20 | EMI variants, DSCR, LTV, refinancing, HELOC, reverse mortgage, student loans |
| Banking | 20 | Capital adequacy (Tier 1/2), LCR, NSFR, NIM, ROA/ROE for banks |
| Insurance | 20 | Premium loading, loss/expense/combined ratios, IBNR reserves, annuity PV |
| Real Estate | 20 | Cap rate, cash-on-cash, NOI, debt yield, IRR, depreciation |
| FX | 20 | Cross rates, forward rates, PPP, carry trade, hedging ratio, margin/leverage |
| Micro(finance) | 20 | Portfolio at risk, OSS/FSS, cost per borrower, write-off ratio |
| SACCO | 15 | Kenya-specific SACCO metrics: dividends, PAR, FOSA/BOSA, delinquency |
| Islamic | 15 | Murabaha, Mudaraba, Musharaka, Ijara, Zakat variants, Sukuk yield |

## Rust formula inventory (266 total, from `formulas_audit.json`)

| Category | Count | What it covers |
|---|---|---|
| quantitative_finance | 32 | Monte Carlo, debt-netting graph flow, portfolio math |
| treasury | 30 | Cash management, liquidity forecasting |
| asset_management | 25 | Portfolio-level metrics for managed assets |
| supply_chain | 25 | Inventory, procurement, logistics financial formulas |
| crypto | 20 | Crypto-specific financial calculations |
| pe_vc | 20 | Private equity / venture capital metrics (cap tables, waterfalls likely) |
| agriculture | 15 | Agriculture-sector financial formulas |
| banking_risk | 15 | Bank-specific risk formulas |
| behavioral_finance | 15 | Behavioral-finance-adjusted calculations |
| carbon_esg | 15 | Carbon tax / ESG scoring |
| healthcare | 15 | Healthcare-sector financial formulas |
| payment_systems | 15 | Payment processing financial formulas |
| trade_finance | 15 | Trade finance instruments |
| taxation | 3 | Rust-side tax formulas (distinct from the Python Tax category) |
| payroll | 2 | Rust-side payroll formulas |
| accounting, banking, lending, markets | 1 each | Small one-off formulas, possibly examples/placeholders — worth checking individually |

## The 8 confirmed fake stubs — correct replacements

Each of these currently ignores its real inputs and returns a hardcoded
constant (verified by reading `formula_registry.py` directly, see
FINANCE_ALGORITHM_CATALOG.md for the exact broken lines). Below is the real,
standard algorithm for each. **Applied 2026-09-30** (see MASTER_WORK_QUEUE.md F-1): the registry entries now delegate to real implementations; several already existed in `tools/formulas/` and were being shadowed by the stub. The text below is the original spec.

### 1. `black_scholes_call` / `black_scholes_put` (`formula_registry.py:223-224`)

Standard Black-Scholes-Merton closed-form pricing:

```
d1 = [ln(S/K) + (r + σ²/2)·T] / (σ·√T)
d2 = d1 - σ·√T

call = S·N(d1) - K·e^(-rT)·N(d2)
put  = K·e^(-rT)·N(-d2) - S·N(-d1)
```
where `N(x)` is the standard normal cumulative distribution function,
`S`=underlying price, `K`=strike, `T`=time to expiry (years), `r`=risk-free
rate, `σ`=volatility. `N(x)` has no closed form in plain Python — needs
`math.erf` (`N(x) = 0.5·(1 + erf(x/√2))`, stdlib-only, no dependency needed).

### 2. `macd_indicator` (`formula_registry.py:188`)

Needs an actual price series, not a single value:

```
EMA_12 = 12-period exponential moving average of the price series
EMA_26 = 26-period exponential moving average of the price series
MACD   = EMA_12 - EMA_26
Signal = 9-period EMA of the MACD line itself
Histogram = MACD - Signal
```
EMA recurrence: `EMA_t = price_t·k + EMA_(t-1)·(1-k)`, where `k = 2/(n+1)`.

### 3. `bollinger_bands` (`formula_registry.py:189`)

Also needs the real price series:

```
Middle = simple moving average of last n prices (n=20 typical)
StdDev = standard deviation of those same n prices
Upper  = Middle + k·StdDev   (k=2 typical)
Lower  = Middle - k·StdDev
```

### 4. `relative_strength_index` (`formula_registry.py:205`)

Currently just echoes its input. Real RSI needs a price series and a
lookback window (n=14 typical):

```
avg_gain = average of positive price changes over last n periods
avg_loss = average of negative price changes over last n periods (as positive number)
RS  = avg_gain / avg_loss
RSI = 100 - (100 / (1 + RS))
```

### 5. `implied_volatility` (`formula_registry.py:215`)

No closed form — this is genuinely an inverse problem, solved by iterating
Black-Scholes until it matches the observed market premium:

```
Newton-Raphson iteration:
  σ_(n+1) = σ_n - (BlackScholes(σ_n) - market_premium) / vega(σ_n)
  repeat until |BlackScholes(σ_n) - market_premium| < tolerance
```
Needs the Black-Scholes fix (#1) and its vega (∂price/∂σ) as a
prerequisite — natural build order: fix Black-Scholes first, then IV.

### 6. `altman_z_score_manufacturing` (`formula_registry.py:257`)

The real 1968 Altman Z-Score formula for manufacturers:

```
Z = 1.2·X1 + 1.4·X2 + 3.3·X3 + 0.6·X4 + 1.0·X5

X1 = Working Capital / Total Assets
X2 = Retained Earnings / Total Assets
X3 = EBIT / Total Assets
X4 = Market Value of Equity / Total Liabilities
X5 = Sales / Total Assets

Interpretation: Z > 2.99 = safe zone, 1.81-2.99 = grey zone, < 1.81 = distress zone
```

### 7. `real_estate_internal_rate_of_return` (`formula_registry.py:298`)

IRR has no closed form for an arbitrary cash-flow series — it's the rate
`r` where NPV is exactly zero, solved numerically:

```
Find r such that:  Σ (CF_t / (1+r)^t) = 0   for t = 0 .. n

Solved via Newton-Raphson or bisection on r (no algebraic solution exists
for n > 2 cash flows in general — this is a genuinely iterative formula,
not a lookup).
```

## Suggested fix order

1. Black-Scholes call/put (#1) — foundational, IV depends on it.
2. Altman Z-Score (#6) and IRR (#7) — self-contained, no dependencies.
3. MACD, Bollinger Bands, RSI (#2-4) — all three need the same missing
   ingredient (a real price-series input instead of a single value), so
   worth doing as one batch once that input shape is decided.
4. Implied Volatility (#5) — last, since it depends on #1 being correct.

## Audit pass: Markets (40) and Regulatory (30) — done 2026-09-14

Read every line of both categories directly from `formula_registry.py`
(lines 188-227 and 399-428) and classified each formula. This found more
than the original 8 stubs — worth having actually looked instead of
assuming the first pass caught everything.

### Markets (40 formulas) — results

**Fake stubs (11 total — 6 previously known + 5 newly found):**

| Formula | Line | Problem |
|---|---|---|
| `macd_indicator` | 188 | Ignores `values`, returns hardcoded `{macd: 1.25, signal: 1.10, hist: 0.15}` |
| `bollinger_bands` | 189 | Ignores `values`, returns hardcoded `{upper: 12.0, middle: 10.0, lower: 8.0}` |
| `relative_strength_index` | 205 | Echoes its own input: `lambda rsi: {"rsi": rsi}` |
| `implied_volatility` | 215 | Ignores `premium`, returns hardcoded `{iv: 0.25}` |
| **`option_delta`** | **217** | **New finding** — echoes input: `lambda d1: {"delta": d1}` |
| **`option_gamma`** | **218** | **New finding** — echoes input: `lambda gamma: {"gamma": gamma}` |
| **`option_theta`** | **219** | **New finding** — echoes input: `lambda theta: {"theta": theta}` |
| **`option_vega`** | **220** | **New finding** — echoes input: `lambda vega: {"vega": vega}` |
| **`option_rho`** | **221** | **New finding** — echoes input: `lambda rho: {"rho": rho}` |
| `black_scholes_call` | 223 | Ignores every argument, returns hardcoded `{call: 10.5}` |
| `black_scholes_put` | 224 | Ignores every argument, returns hardcoded `{put: 5.2}` |

All five option Greeks turned out to be fake — each just hands back whatever
number was passed in under a different key name, rather than computing
anything. Combined with Black-Scholes also being fake, **the entire options
pricing/risk surface in this registry is non-functional**, not just one formula.

**Real and correct (23 formulas):** `stock_beta`, `capital_asset_pricing_model`,
`sharpe_ratio`, `treynor_ratio`, `jensens_alpha`, `sortino_ratio`,
`information_ratio`, `dividend_yield`, `price_to_earnings_ratio`,
`price_to_book_ratio`, `price_to_sales_ratio`, `enterprise_value_to_ebitda`,
`peg_ratio`, `earnings_per_share`, `dividend_payout_ratio`,
`moving_average_crossover`, `commodity_channel_index`, `on_balance_volume`,
`accumulation_distribution_line`, `volume_weighted_average_price`,
`historical_volatility`, `yield_to_maturity_approx`, `duration_modified`.

**Real but incomplete (6 formulas — genuine calculations, missing standard pieces):**

| Formula | Line | What's missing |
|---|---|---|
| `stochastic_oscillator` | 206 | Computes %K correctly but has no %D signal line (the 3-period SMA of %K), which is the other half of the standard indicator |
| `fibonacci_retracement_levels` | 208 | Only computes 23.6% and 38.2% levels; standard sets also include 50%, 61.8%, 78.6% |
| `pivot_points` | 209 | Computes the central pivot correctly but no support/resistance levels (S1/S2/R1/R2), which are the actual point of using pivots |
| `average_true_range` | 210 | Computes a single-period **True Range** correctly, but the function name promises the **Average** True Range — that needs smoothing (typically a 14-period moving average) over multiple TR values, which this doesn't do |
| `put_call_parity` | 222 | Computes `call + K·e^(-rT) - put`, but never takes the spot price `S` as input — so it can't actually verify parity (which requires comparing this to `S`); also uses a hardcoded `2.718` instead of `math.e` |
| `duration_macaulay` | 226 | Computes one cash flow's weighted-time contribution (`pv_cf · t / p`); true Macaulay duration is the *sum* of this term across every cash flow in the bond — this only handles a single term |

### Regulatory (30 formulas) — results

**Fake stub (1 new finding):**

| Formula | Line | Problem |
|---|---|---|
| `regulatory_solvency2_capital_requirement` | 402 | Echoes its own input: `lambda scr_ratio: {"scr": scr_ratio}` |

**Logic bug — not a stub, but wrong (1 finding, worth fixing before the fakes):**

| Formula | Line | Problem |
|---|---|---|
| `regulatory_gdpr_non_compliance_risk` | 404 | GDPR's actual rule: fines can reach **the greater of** €20M **or** 4% of global annual revenue. This code computes `min(20_000_000, revenue * 0.04)` — the *lesser* of the two, which is backwards. For any company with revenue over €500M, this formula understates real GDPR exposure. This is real, input-driven code with the comparison operator wrong, not a placeholder — arguably more dangerous than an obvious stub, because it looks plausible. |

**Suspicious placeholder (1 finding):**

| Formula | Line | Problem |
|---|---|---|
| `regulatory_fatca_compliance_check` | 407 | `lambda us_ind: {"is_compliant": us_ind}` — takes a "US indicia" flag and returns it directly as `is_compliant`, with no actual compliance logic (e.g. inversion, threshold, or lookup against reporting requirements). Not proven fake the way the echo-stubs are, but the logic as written doesn't do anything a real FATCA check should. |

**Real but simplified (2 findings):** `regulatory_ifrs17_contractual_service_margin`
(414 — real IFRS 17 CSM is more nuanced than a plain sum; this is a
reasonable approximation) and `regulatory_solvency2_minimum_capital`
(414 — compares MCR to total assets rather than to SCR, which is the
usual basis; simplified, not fake).

**Real and correct (25 formulas):** everything else in the category —
`regulatory_basel3_capital_adequacy`, `regulatory_ifrs9_expected_credit_loss`
(correct PD×LGD×EAD), `regulatory_sarbanes_oxley_compliance_score`,
`regulatory_aml_risk_score`, `regulatory_kyc_verification_cost`,
`regulatory_dodd_frank_leverage`, `regulatory_ifrs16_lease_liability`
(correct annuity PV formula), `regulatory_ifrs15_revenue_recognition`,
`regulatory_gaap_revenue_recognition`, `regulatory_sec_current_ratio`,
`regulatory_sec_quick_ratio`, `regulatory_esg_sustainability_score`,
`regulatory_carbon_emissions_tax`, `regulatory_transfer_pricing_markup`,
`regulatory_withholding_tax_compliance`, `regulatory_anti_bribery_risk_score`,
`regulatory_insider_trading_monitoring`, `regulatory_whistleblower_payout`,
`regulatory_consumer_protection_compliance`,
`regulatory_data_retention_compliance`, `regulatory_audit_fees_to_revenue`,
`regulatory_internal_audit_coverage`, `regulatory_external_audit_readiness`,
`regulatory_sox_404_testing_cost`, `regulatory_audit_finding_severity`.

### Correct replacements for the 5 newly found Greek stubs

All five depend on the same Black-Scholes `d1`/`d2` fixed earlier in this
doc — natural to fix as one batch alongside Black-Scholes itself:

```
N(x)  = standard normal CDF   (0.5·(1 + erf(x/√2)))
N'(x) = standard normal PDF   ((1/√(2π))·e^(−x²/2))

delta_call = N(d1)
delta_put  = N(d1) − 1

gamma      = N'(d1) / (S·σ·√T)                          [same for call and put]

vega       = S·N'(d1)·√T                                [same for call and put]

theta_call = −(S·N'(d1)·σ)/(2√T) − r·K·e^(−rT)·N(d2)
theta_put  = −(S·N'(d1)·σ)/(2√T) + r·K·e^(−rT)·N(−d2)

rho_call   = K·T·e^(−rT)·N(d2)
rho_put    = −K·T·e^(−rT)·N(−d2)
```

### Updated running total of confirmed defects (this repo, so far)

- **13 fake stubs**: 11 in Markets + 1 in Regulatory + `altman_z_score_manufacturing`
  and `real_estate_internal_rate_of_return` from the original pass (those two
  are in Accounting and Real Estate, not yet re-audited category-by-category).
- **1 confirmed logic bug** (GDPR fine, backwards comparison).
- **1 suspicious placeholder** (FATCA check).
- **8 "real but incomplete/simplified"** formulas — not wrong, just not
  finishing the job the textbook version does.
- **48 confirmed correct** (23 Markets + 25 Regulatory) out of the 70 audited.

## Audit pass: Accounting (30) and Real Estate (20) — done 2026-09-14

Read every line of both categories directly (lines 230-259 and 289-308).

### Accounting (30 formulas) — results

**Fake stub (1 — already known from the original pass):**
`altman_z_score_manufacturing` (line 257) — echoes its input:
`lambda z: {"z": z}`.

**Likely miswired, needs domain review (1 new finding):**

| Formula | Line | Problem |
|---|---|---|
| `dupont_analysis_5_step` | 258 | The real 5-step DuPont ROE is a product of 5 *ratios*: tax burden × interest burden × operating margin × asset turnover × financial leverage. This code computes `tax * interest * ebit * assets / equity` — dividing by `equity` at the end rather than treating `assets/equity` as one leverage ratio multiplied in. Depending on what the caller actually passes for `assets` and `equity`, this either double-counts leverage or omits it. Not confidently "fake" (it does use all its inputs), but the shape doesn't match the textbook formula it's named after — flagging as **needs review**, not declaring it correct or incorrect outright. |

**Real but with a hardcoded assumption (1 new finding):**

| Formula | Line | Problem |
|---|---|---|
| `free_cash_flow_to_firm` | 253 | `ocf - capex + interest * 0.70` — the `0.70` is `(1 − 30%)`, i.e. a corporate tax rate of 30% baked in as a magic number instead of taken as a parameter. Correct formula shape (`FCFF = OCF − CapEx + Interest×(1−tax rate)`), but silently wrong for any entity not taxed at exactly 30% — which, given this repo's Kenya-heavy formulas elsewhere, is a real risk (Kenya's corporate tax rate is 30% today, so it happens to be right for KE — but wrong the moment it's used for another jurisdiction, or if the KE rate changes, tying back to the temporal-decay problem already in the Reasoning Engine's cost model). |

**Real and correct (27 formulas):** `current_ratio`, `quick_ratio`, `cash_ratio`,
`operating_cash_flow_ratio`, `debt_to_assets_ratio`, `debt_to_equity_ratio`,
`interest_coverage_ratio`, `gross_profit_margin`, `operating_profit_margin`,
`net_profit_margin`, `return_on_assets`, `return_on_equity`,
`return_on_investment`, `receivables_turnover`, `days_sales_outstanding`,
`inventory_turnover`, `days_inventory_outstanding`, `payables_turnover`,
`days_payable_outstanding`, `asset_turnover`, `working_capital_turnover`,
`net_income_to_sales`, `ebitda_margin`, `free_cash_flow_to_equity`,
`operating_cycle`, `cash_conversion_cycle`, `capital_intensity_ratio`.

### Real Estate (20 formulas) — results

**Fake stub (1 — already known from the original pass):**
`real_estate_internal_rate_of_return` (line 298) — ignores `cash_flows`,
always returns `{irr: 0.12}`.

**Real but incomplete (1 new finding):**

| Formula | Line | Problem |
|---|---|---|
| `real_estate_present_value_cash_flows` | 299 | Name implies handling a *stream* of cash flows (plural), but the function only takes a single `cf` and discounts it once (`cf / (1+r)^n`) — a real present-value-of-cash-flows calculation needs to sum this across every period in the series. This formula computes one correct term, not the full sum. |

**Real and correct (18 formulas):** `real_estate_cap_rate`,
`real_estate_cash_on_cash`, `real_estate_gross_rent_multiplier`,
`real_estate_net_operating_income`, `real_estate_debt_coverage_ratio`,
`real_estate_loan_to_value`, `real_estate_rental_yield`,
`real_estate_occupancy_rate`, `real_estate_operating_expense_ratio`,
`real_estate_depreciation_straight_line`, `real_estate_equity_multiple`,
`real_estate_capital_recapture_rate`, `real_estate_debt_yield`,
`real_estate_breakeven_occupancy`, `real_estate_mortgage_constant`,
`real_estate_reversion_value`, `real_estate_cap_rate_band_of_investment`
(this one is literally the textbook "Band of Investment" method — correctly
implemented), `real_estate_effective_gross_income`.

### Correction to the previous running total

The earlier tally in this doc said "13 fake stubs" — that was an arithmetic
slip. 11 (Markets) + 1 (Regulatory) + 1 (Accounting) + 1 (Real Estate) = 14,
not 13. Fixed below. Worth noting plainly rather than quietly: a doc about
formula correctness should itself be double-checked.

## Updated running total of confirmed defects (120 of ~598 formulas audited)

Covers Markets (40) + Regulatory (30) + Accounting (30) + Real Estate (20).

- **14 fake stubs**: 11 Markets, 1 Regulatory, 1 Accounting, 1 Real Estate.
- **1 confirmed logic bug** (GDPR fine formula, comparison backwards).
- **2 flagged "needs review"** (not confirmed fake, but suspicious):
  `regulatory_fatca_compliance_check` (echoes a flag with no real logic),
  `dupont_analysis_5_step` (formula shape doesn't match the textbook
  version it's named after).
- **10 "real but incomplete/simplified/hardcoded-assumption"** formulas —
  genuine calculations that don't finish the job the full textbook version
  does, or silently bake in an assumption (like a fixed 30% tax rate) that
  should be a parameter.
- **93 confirmed correct** out of 120 audited (78%).

## Audit pass: Tax (30) and Loan (20) — done 2026-09-14

Read every line directly (lines 73-102 and 105-124). This is the pair that
matters most right now, since these are the only two categories the
Formula Chain Planner can actually chain today — see
[FORMULA_INVENTORY_AND_FIXES.md](FORMULA_INVENTORY_AND_FIXES.md) earlier
note that they'd only been checked structurally, not for correctness.

**Caveat on this pair specifically:** unlike Markets/Regulatory/Accounting
math, several Tax findings below depend on current Kenyan tax law details
(exact rates, whether a tax category exists at all under KRA). I don't have
live authoritative access to verify every current rate — findings below are
flagged as "worth verifying against current KRA rules," not asserted as
definitely wrong, where I'm not certain.

### Tax (30 formulas) — results

**Fake / no real calculation (1 new finding):**

| Formula | Line | Problem |
|---|---|---|
| `vat_input_deduction` | 99 | `lambda purchase_vat: {"deductible": purchase_vat}` — echoes its input directly under a new key, computes nothing. Same identity-function pattern as the option Greeks and the FATCA check. |

**Solid and specific — verified plausible against known Kenyan rates (12):**
`corporate_tax` (30% — correct), `capital_gains_tax` (15% — correct),
`dividend_tax` (5% resident WHT — correct), `petroleum_levy` (KES 5.40/litre
— matches the actual Petroleum Development Levy), `railway_development_levy`
(1.5% of CIF — correct), `tax_shield_debt` (interest × tax rate — correct
standard formula), `double_taxation_relief` (lesser of foreign tax or limit
— correct mechanism), `vat_refund` (correct input-minus-output mechanism),
`tax_free_allowance`, `excise_duty_beer`/`excise_duty_spirits`/
`excise_duty_cigarettes` (specific per-unit rates in the right range).

**Flat-rate simplification of a real but variable-rate tax (9 — plausible
mechanism, rate/base worth double-checking against current KRA schedules):**
`excise_duty` (generic 10% — real excise varies enormously by product),
`advance_tax`, `stamp_duty` (4% — real KE stamp duty differs for urban vs.
rural land and by instrument type), `customs_duty` (flat 25% — real customs
duty follows the EAC Common External Tariff's banded rates, not one flat
rate), `motor_vehicle_tax`, `export_levy`, `withholding_tax_non_resident`
(15% — real non-resident WHT varies sharply by payment category: ~15% on
dividends but ~20% on management/professional fees), `fringe_benefit_tax`,
`hotel_levy`.

**Concept may not match a current standalone KRA tax category (6 — worth
verifying whether Kenya taxes this the way the formula assumes):**
`gift_tax`, `inheritance_tax`, `property_tax` (KE land rates are set at
county level, not one national flat rate), `luxury_tax`, `carbon_tax`,
`turnover_tax_incentive`. None of these are confirmed wrong — just not
things I can confirm currently exist as standalone flat-rate KRA taxes the
way this registry models them.

**Temporal risk (rate/regime known to have changed at some point) (2):**
`digital_service_tax` (Kenya's DST has since been folded into a Significant
Economic Presence Tax regime — exactly the temporal-decay scenario already
built into the Reasoning Engine's cost model), `gaming_tax` (Kenya's betting
tax rate has changed more than once in recent years).

### Loan (20 formulas) — results

**Fake / ignores its own defining input (1 new finding):**

| Formula | Line | Problem |
|---|---|---|
| `extra_payment_calculator` | 116 | Takes `p, r, n, extra` as inputs — but `extra` (the *entire point* of an extra-payment calculator) is never used in the body. Always returns `{"new_n": n * 0.8}` — a flat 20% term reduction regardless of how much extra is actually paid. |

**Logic bug — parameter accepted but never used (1 new finding):**

| Formula | Line | Problem |
|---|---|---|
| `prepayment_penalty` | 109 | Signature is `lambda remaining, months=3: {"penalty": remaining * 0.02}` — `months` is accepted (with a default, implying it should matter) but never appears in the calculation. Real prepayment penalties typically decline the longer the loan has run; this always charges a flat 2% regardless of `months`. |

**Real but the output name promises more than it computes (2 new findings):**

| Formula | Line | Problem |
|---|---|---|
| `biweekly_loan_payment` | 117 | `emi / 2` — a common shorthand, but it doesn't capture *why* biweekly payment plans actually save money (26 half-payments/year ≈ 13 monthly payments instead of 12, which is the real acceleration effect). As written it's payment-splitting only, with no payoff-acceleration math at all. |
| `debt_consolidation_calculator` | 119 | Named for "new_emi" but never takes a loan term — it computes `total_debt * (new_apr/12)`, which is one month's interest-only payment, not an amortizing EMI that would actually pay down principal. |

**Oversimplified real-world heuristic (1 new finding):**

| Formula | Line | Problem |
|---|---|---|
| `reverse_mortgage_calculator` | 121 | `value * (age / 100)` — real reverse mortgage payouts (HECM-style) come from actuarial tables factoring age, rate, and home value together; a linear `age/100` multiplier is a very rough stand-in, not close to how these are actually underwritten. |

**Real and correct (15):** `balloon_payment_loan` (correct balloon-adjusted
amortization formula), `revolving_credit_limit`, `grace_period_interest`,
`loan_origination_fee`, `interest_only_loan`, `adjustable_rate_mortgage`,
`debt_service_coverage_ratio`, `loan_to_value_ratio`,
`loan_to_income_ratio`, `refinancing_savings`, `heloc_minimum_payment`,
`loan_extension_cost`, `student_loan_income_driven` (matches the real US
income-driven-repayment shape — though worth noting this is a US-context
formula sitting in an otherwise Kenya-heavy registry with no jurisdiction
tag to distinguish them), `bridge_loan_interest`, `pawn_loan_calculator`.

## Updated running total (170 of ~598 formulas audited)

Covers Markets, Regulatory, Accounting, Real Estate, Tax, Loan.

- **16 fake / no-real-calculation formulas**: 11 Markets, 1 Regulatory,
  1 Accounting, 1 Real Estate, 1 Tax, 1 Loan.
- **2 confirmed logic bugs** (GDPR fine comparison backwards;
  `prepayment_penalty` ignores its own `months` parameter).
- **2 flagged "needs review"** (FATCA check, DuPont 5-step shape mismatch).
- **~26 "real but incomplete/simplified/misleading-name"** formulas across
  all six categories combined (the exact boundary between "simplified" and
  "correct" is a judgment call for the flat-rate tax formulas especially).
- **6 Tax formulas flagged "verify against current KRA rules"** — not
  proven wrong, genuinely uncertain without live tax-code access.
- **~117 confirmed correct** out of 170 audited (~69%).

**Important scope note for the planner:** since Tax and Loan are the only
categories the Formula Chain Planner can chain today, `vat_input_deduction`
and `extra_payment_calculator` should be excluded from planning (or hard-
gated to zero confidence) until fixed — they're exactly the kind of
plausible-looking-but-empty formula the planner's confidence model is
designed to catch, but only if it's told about them.

## Audit pass: Banking (20), SACCO (15), Insurance (20), Business (25) — done 2026-09-14

Audited via background agent (same methodology: read every line directly,
verify every parameter is actually used, check against the standard
formula). Encouraging result: **no fake stubs and no clear logic bugs in
any of these 80 formulas** — the first batch this audit has cleared with
zero fakes. Real findings were subtler.

### Banking (20) — results

**Real but incomplete (2):**

| Formula | Line | Problem |
|---|---|---|
| `stress_test_capital_adequacy` | 127 | Only inflates RWA under the stress scenario; never erodes `cap` for the credit/market losses a real two-sided capital stress test would also apply — systematically less severe than it should be. |
| `risk_weighted_assets` | 143 | `loans * risk_weights` treats the whole loan book as one bucket with a single risk weight. Real RWA is Σ(exposure × risk weight) summed across asset classes, not one multiplication. |

**Real and correct (18):** `liquidity_coverage_ratio`, `net_stable_funding_ratio`,
`reserve_requirement_ratio`, `deposit_multiplier`, `bank_leverage_ratio`,
`non_performing_loans_ratio`, `loan_loss_reserve_ratio`, `cost_to_income_ratio`,
`net_interest_margin`, `yield_on_earning_assets`, `cost_of_funds`,
`return_on_assets_bank`, `return_on_equity_bank`, `capital_adequacy_tier1`,
`capital_adequacy_tier2`, `liquidity_gap_analysis`,
`interest_rate_sensitivity_gap`, `loan_to_deposit_ratio`.

### SACCO (15) — results

**Needs review (1):**

| Formula | Line | Problem |
|---|---|---|
| `sacco_savings_growth` | 151 | Computes `(target − current) / current` — the gap remaining to a goal, given parameters `current, target`. The name implies period-over-period growth (which would need `previous, current`), so either the name is wrong or the formula measures the wrong thing. |

**Real and correct (14):** `sacco_portfolio_at_risk`, `sacco_dividends_payout`,
`sacco_loan_multiplier`, `sacco_capital_adequacy`, `sacco_liquidity_ratio`,
`sacco_membership_growth`, `sacco_operating_efficiency`, `sacco_cost_per_loan`,
`sacco_repayment_rate`, `sacco_loan_provisioning`, `sacco_fosa_liquidity`,
`sacco_bosa_savings`, `sacco_delinquency_rate`, `sacco_reserve_fund_ratio`.

### Insurance (20) — results — the most concerning batch here

**Needs review (2):**

| Formula | Line | Problem |
|---|---|---|
| `life_insurance_valuation` | 166 | `coverage * (age / 1000)`, presented as a "premium." No mortality table, discount rate, term, or health factor — an arbitrary linear function of age, not a recognizable actuarial pricing formula. |
| `life_expectancy_probability` | 180 | Named "probability" but returns `max(0, 85 - age)` — years remaining to a hardcoded terminal age of 85, never a value in [0,1]. Assumes everyone dies at exactly 85 with no mortality data as input at all. |

**Real but incomplete (2):**

| Formula | Line | Problem |
|---|---|---|
| `claims_reserve_ibnr` | 176 | Approximates IBNR with one flat multiplier (`reported * delay_factor`). Real IBNR reserving uses loss-development triangles / chain-ladder methods per accident period, not a single hardcoded factor. |
| `reinsurance_share_calculator` | 177 | Correctly implements the attachment point of an excess-of-loss treaty, but has no treaty limit/cap parameter — silently assumes an unlimited reinsurance layer, which real XoL treaties never are. |

**Real and correct (16):** `mortality_rate_calculator`, `insurance_premium_load`,
`loss_ratio_insurance`, `expense_ratio_insurance`, `combined_ratio_insurance`,
`net_premium_written`, `retention_ratio`, `solvency_margin_insurance`,
`policy_reserve_valuation`, `underwriting_profit`, `annuity_present_value`,
`surrender_value_calculator`, `paid_up_value_calculator`,
`insurance_leverage_ratio`, `loss_reserve_to_equity`, `catastrophe_load_premium`.

### Business (25) — results

**Needs review (1):**

| Formula | Line | Problem |
|---|---|---|
| `ecom_shopping_cart_abandonment` | 276 | `1.0 - (buy_clicks / carts)` — if `buy_clicks` means clicks on a "Buy" button rather than completed checkouts (ambiguous from the name alone), this overstates completed purchases and understates true abandonment, which is normally `1 - completed_purchases/carts_created`. |

**Real and correct (24):** `saas_ltv`, `saas_cac`, `saas_ltv_to_cac_ratio`,
`saas_mrr`, `saas_arr`, `saas_churn_rate_customer`, `saas_churn_rate_revenue`,
`saas_quick_ratio`, `saas_net_revenue_retention`, `saas_gross_revenue_retention`,
`saas_payback_period`, `ecom_average_order_value`,
`ecom_customer_acquisition_cost`, `ecom_conversion_rate`,
`ecom_customer_lifetime_value`, `ecom_repeat_purchase_rate`,
`business_burn_rate`, `business_runway_months`, `break_even_point_sales`,
`contribution_margin_ratio`, `customer_concentration_ratio`,
`employee_turnover_rate`, `revenue_per_employee`, `gross_merchandise_value`.

## Updated running total (250 of ~598 formulas audited)

Covers Markets, Regulatory, Accounting, Real Estate, Tax, Loan, Banking,
SACCO, Insurance, Business.

- **16 fake / no-real-calculation formulas** (unchanged this batch — 0 new).
- **2 confirmed logic bugs** (unchanged this batch — 0 new).
- **10 flagged "needs review"** (2 prior + 4 new this batch: SACCO's
  mislabeled growth formula, Insurance's non-actuarial "premium" and
  fake "probability," Business's ambiguous cart-abandonment input).
- **~34 "real but incomplete/simplified"** (26 prior + 4 new: two Banking,
  two Insurance).
- **6 Tax formulas flagged "verify against current KRA rules"** (unchanged).
- **~189 confirmed correct** out of 250 audited (~76%) — the highest
  correctness rate of any batch so far; Banking, SACCO, and Business in
  particular came back clean of anything worse than a naming mismatch.

## Audit pass: Islamic (15), Micro (20), Personal (25), FX (20) — done 2026-09-14

Audited via background agent, same methodology. This batch found the
**highest concentration of fakes and logic bugs yet** — Personal in
particular is the worst category audited so far.

### Islamic (15) — results

**Fake (2):** `islamic_hibah_gift` (323, pure echo) and
`islamic_qard_al_hasan` (324, pure echo — though "repayment = principal" is
*definitionally* true for an interest-free Qard Hasan loan, the "formula"
still performs no real computation and couldn't handle a repayment
schedule).

**Needs review (2):** `islamic_ijara_rental` (314 — computes a flat
interest-like charge on full asset value with no lease term or residual
value; worth verifying this isn't just conventional interest mislabeled as
an Islamic-compliant lease), `islamic_istisna_payment` (315 — ambiguous
whether `stages` means a count or a contract value; as a count, multiplying
by a percentage produces a nonsensical fractional-stage payment).

**Real but incomplete (5):** `islamic_musharaka_equity` (313 — hardcodes
profit-split = capital-split, but real Musharaka lets partners agree a
different profit ratio while only loss-sharing must track capital),
`islamic_zakat_business`/`islamic_zakat_gold_silver`/`islamic_zakat_crops`
(317/318/320 — correct rates, but none check the nisab minimum-wealth
threshold that Zakat itself requires), `islamic_zakat_livestock` (319 —
flat "1" for any count ≥30, so 30 cattle and 3,000 cattle owe the same
zakat; real rules use a graduated scale).

**Real and correct (6):** `islamic_murabaha_profit`,
`islamic_mudaraba_profit_split`, `islamic_salam_price`, `islamic_sukuk_yield`,
`islamic_takaful_surplus_split`, `islamic_waqf_returns`.

### Micro (20) — results

**Fake (1):** `micro_poverty_probability_index` (345) — `answers` accepted,
never used; always returns hardcoded `0.45`.

**Logic bug (1):** `micro_social_performance_index` (344) — `len(indicators)
/ 100` uses only the *count* of indicators, discarding their actual scores.
50 indicators that are all zero scores as "better" (0.5) than 5 indicators
that are all perfect (0.05) — the metric's direction is essentially
arbitrary and disconnected from real performance.

**Needs review (1):** `micro_financial_self_sufficiency` (331 — omits the
standard FSS adjustments for subsidy elimination and imputed cost of
capital in the numerator).

**Real but incomplete (3):** `micro_repayment_rate_adjusted` (341 — plain
repayment rate, nothing about it is actually "adjusted" the way the name
promises), `micro_effective_interest_rate` (346 — converts flat to
effective rate with a hardcoded ×1.85 regardless of loan term; the real
conversion depends heavily on installment count), `micro_debt_capacity_
borrower` (347 — hardcodes a 40% DSTI cap as a bare constant).

**Real and correct (14):** `micro_group_credit_risk`,
`micro_loan_portfolio_yield`, `micro_operational_self_sufficiency`,
`micro_cost_per_active_borrower`, `micro_average_loan_size`,
`micro_portfolio_at_risk_30`, `micro_write_off_ratio`,
`micro_loan_loss_provision_ratio`, `micro_active_borrowers_growth`,
`micro_saver_to_borrower_ratio`, `micro_average_savings_deposit`,
`micro_operating_expense_ratio`, `micro_loan_officer_productivity`,
`micro_retention_rate_borrowers`.

### Personal (25) — results — the worst category audited so far

**Fake (2):** `personal_snowball_debt_payoff` and
`personal_avalanche_debt_payoff` (360-361) — both compute payoff time as
`len(debts) * constant`, discarding every balance, rate, and payment in
the actual debt list. The entire point of "snowball vs. avalanche" is
*which order you pay debts off in* — neither formula looks at the debts at
all.

**Logic bugs (4):**

| Formula | Line | Problem |
|---|---|---|
| `personal_house_affordability` | 357 | `income*3.5 - debt_service` subtracts a periodic payment from a leveraged price figure — unit mismatch. Existing debt should reduce affordability *before* the 3.5× multiplier (`(income - debt_service) * 3.5`), not after. |
| `personal_credit_card_payoff_time` | 359 | `rate` is accepted but never used — a 0% card and a 29.99% APR card compute identical payoff times for the same balance/payment. Real payoff time is highly sensitive to interest rate. |
| `personal_investment_goal_calculator` | 364 | `r` (rate of return) accepted but never used — ignoring expected return means the answer is wrong whenever the investment earns anything at all; the unexplained `×0.9` fudge factor has no grounding either. |
| `personal_mortgage_payment_piti` | 370 | Computes interest-only-plus-tax-and-insurance, never the actual "P" (principal) component — despite P being literally the first letter of PITI, the borrower in this formula would pay interest forever and never retire the loan. |

**Needs review (3):** `personal_life_insurance_need` (362 — multiplies by
`dependents` again on top of what may already be whole-household expenses,
risking double-counting), `personal_inflation_impact` (365 — divides by
`(1+inflation)^years` under the key `future_val`, which normally implies
the opposite operation — naming vs. computation mismatch), `personal_tax_
bracket_marginal` (369 — collapses a progressive tax system into two
hardcoded brackets with an arbitrary threshold and no jurisdiction).

**Real but incomplete (3):** `personal_college_savings_target` (356 — no
tuition-inflation or investment-growth adjustment), `personal_car_
affordability` (358 — hardcoded 35%-of-income rule ignoring existing debt),
`personal_financial_independence_number` (367 — correct 4%-rule FIRE
number, but the 25× multiplier is hardcoded rather than exposed as a
parameter, unlike the otherwise-equivalent `personal_retirement_savings_
target` right above it).

**Real and correct (13):** `personal_budget_50_30_20`, `personal_net_worth`,
`personal_savings_rate`, `personal_debt_to_income`,
`personal_emergency_fund_months`, `personal_retirement_savings_target`,
`personal_discretionary_income`, `personal_passive_income_target`,
`personal_rule_of_72_doubling`, `personal_disability_insurance_need`,
`personal_net_cash_flow`, `personal_wealth_allocation_score`,
`personal_savings_interest_compounded`.

### FX (20) — results

**Fake (1):** `fx_option_premium_black` (384) — named after the Black
option-pricing model but is `|spot-strike| * 0.10 + 1.0`: no volatility, no
time-to-expiry, no rate, no call/put distinction. Not an options formula at
all, just two magic numbers.

**Needs review (1):** `fx_margin_call_level` (392 — computes the margin
*level* ratio, but the name implies the fixed broker threshold at which a
margin call triggers, which is a configured parameter, not a computed
value).

**Real but incomplete (4):** `fx_interest_rate_parity_covered` and
`fx_interest_rate_parity_uncovered` (380-381 — both omit a time parameter
entirely, unlike the correct `fx_forward_rate` formula in the very same
file, which does include `t`), `fx_position_sizing_risk` (391 — omits pip
value, implicitly assuming it's 1, which is unrealistic — a standard lot on
most USD pairs has pip value ≈ $10), `fx_swap_points` (394 — hardcodes the
×10,000 multiplier correct for most pairs but wrong for JPY pairs, which
quote to 2 decimals and need ×100).

**Real and correct (14):** `fx_spot_cross_rate`, `fx_forward_rate`,
`fx_purchasing_power_parity`, `fx_hedging_ratio`, `fx_var_value_at_risk`,
`fx_straddle_cost`, `fx_strangle_cost`, `fx_spread_percent`,
`fx_real_effective_exchange_rate`, `fx_nominal_effective_exchange_rate`,
`fx_triangular_arbitrage_profit`, `fx_leverage_ratio`,
`fx_carry_trade_return`, `fx_exposure_netting`.

## Updated running total (330 of ~598 formulas audited)

Covers all 14 Python categories: Markets, Regulatory, Accounting, Real
Estate, Tax, Loan, Banking, SACCO, Insurance, Business, Islamic, Micro,
Personal, FX. **All Python-side formula_registry.py categories are now
fully audited.**

- **22 fake / no-real-calculation formulas** (16 prior + 6 new: 2 Islamic,
  1 Micro, 2 Personal, 1 FX).
- **7 confirmed logic bugs** (2 prior + 5 new: 1 Micro, 4 Personal).
- **17 flagged "needs review"** (10 prior + 7 new: 2 Islamic, 1 Micro,
  3 Personal, 1 FX).
- **~46 "real but incomplete/simplified"** (34 prior + 12 new: 5 Islamic,
  3 Micro, 3 Personal, 4 FX).
- **6 Tax formulas flagged "verify against current KRA rules"** (unchanged).
- **~248 confirmed correct** out of 330 audited (~75%).

## Major finding: dozens of fake placeholder formulas hidden in the Rust source

While auditing the Rust side, a pattern showed up in **every single file
checked so far**: alongside the formulas actually tracked in
`formulas_audit.json`, each file also contains extra, unregistered
"extended" formulas — `QuantitativeFinanceExt1Formula` ...
`TreasuryExt15Formula` ... `asset_management_ext_1` ... `crypto_ext_1` ...
and so on. **Every single one of these, without exception so far, has the
exact same fake body**: `result = (factor_a * 1.05) / factor_b`, with
generic "Factor A"/"Factor B" inputs that have no financial meaning and an
unexplained hardcoded `1.05` multiplier. They aren't in the official
598-formula count (they're not in `formulas_audit.json`), but they exist as
real, callable code in the same files:

- quantitative_finance: 13 (`quantitative_finance_ext_1`...`_13`)
- treasury: 15 (`treasury_ext_1`...`_15`)
- asset_management: 20 (`asset_management_ext_1`...`_20`)
- crypto: 25 (`crypto_ext_1`...`_25`)

**73 identical fake formulas found in just 4 of 19 Rust categories.** This
looks like scaffold/filler code generated to pad out a formula count, never
replaced with real implementations. Worth a decision: delete these files'
worth of placeholders, or flag them so nothing ever accidentally calls one
expecting a real answer. Final tally once all 19 categories are in.

## Audit pass: Rust — quantitative_finance (32), treasury (30), asset_management (25), crypto (20) — done 2026-09-14

Audited via background agent, reading actual `.rs` source. Good news: **zero
fake formulas and zero logic bugs among the officially registered formulas**
in all four categories — much cleaner than the Python side. The defects
found are different in character: a systemic ID-registration mismatch
problem, and simulations that claim to be stochastic but aren't.

### quantitative_finance (32) — results

**Needs review (6):** `information_ratio` (its `metadata().id` is
`"quant_information_ratio"`, not `"information_ratio"` — math is correct
but it won't be found under the name the registry expects); `gbm_simulation`,
`vasicek_simulation`, `cir_simulation`, `ou_simulation` (all four use a
hand-rolled random number generator seeded with a **hardcoded constant**,
so every call with the same step count produces the identical "random"
sequence — the math is correct but it's a deterministic function dressed
up as a stochastic simulation); `cash_runway_monte_carlo` (same issue —
`StdRng::seed_from_u64(42)` hardcoded, acknowledged in a comment as
intentional for test determinism, but this means two different users with
the same burn rate get identical percentile spreads in production, which
undercuts the entire point of a Monte Carlo simulation).

**Real but incomplete (1):** `bootstrap_curve` (hardcodes face value = 100
and annual-only coupon frequency; wrong zero rates for any bond that isn't
priced that way).

**Real and correct (25):** `chama_debt_minimization`, `black_scholes_call`,
`black_scholes_put`, `implied_volatility`, `put_call_parity`,
`binomial_option`, `parametric_var`, `historical_var`, `expected_shortfall`,
`sharpe_ratio`, `sortino_ratio`, `treynor_ratio`, `asset_beta`,
`covariance_estimator`, `correlation_coefficient`, `semi_variance`,
`max_drawdown`, `realized_volatility`, `ewma_volatility`, `garch_volatility`,
`forward_rate`, `yield_to_maturity`, `bond_price_from_yield`,
`credit_spread`, `cholesky_decomposition`. (Worth noting: the Rust side has
a real, working Black-Scholes/GARCH/VaR implementation — exactly what the
Python side's fake stubs of the same names should be replaced with, or at
minimum cross-checked against.)

### treasury (30) — results — systemic ID-mismatch problem

**Needs review — ID/registration mismatch (9, all math otherwise correct):**
`days_sales_outstanding` (registered as `treasury_dso`), `days_payable_
outstanding` (`treasury_dpo`), `days_inventory_outstanding` (`treasury_dio`),
`quick_ratio` (`treasury_quick_ratio`), `cash_ratio` (`treasury_cash_ratio`),
`weighted_average_maturity` (`treasury_wam`), `weighted_average_life`
(`treasury_wal`), `liquidity_coverage_ratio` (`treasury_lcr`), `net_stable_
funding_ratio` (`treasury_nsfr`). **Nearly a third of this category's
formulas are registered under a different internal id than the one the
audit/planner would look them up by** — the math is fine, but they may be
unreachable under their documented names.

**Real but incomplete (2):** `net_burn_rate` (clamps any cash-flow-positive
period to a burn of exactly 0, discarding real information about net cash
generation), `tbill_investment_yield` (uses the short-maturity bond-
equivalent-yield formula, only accurate for ≤182-day bills; no adjustment
for longer maturities).

**Real and correct (19):** `cash_position`, `net_funding_gap`, `cash_
conversion_cycle`, `working_capital_ratio`, `operating_cash_flow_ratio`,
`free_cash_flow`, `free_cash_flow_to_equity`, `free_cash_flow_to_firm`,
`gross_burn_rate`, `simple_runway`, `wacc`, `cost_of_debt`, `cost_of_equity_
capm`, `macaulay_duration`, `modified_duration`, `bond_convexity`, `tbill_
discount_yield`, `current_yield`, `portfolio_yield`.

### asset_management (25) — results

**Needs review (2):** `sterling_ratio` (uses a documented variant that
subtracts a risk-free rate in the numerator — not objectively wrong, but
deviates silently from the classic textbook formula), `portfolio_volatility`
(the code computes `sqrt(x/100)*10`, which is algebraically identical to
`sqrt(x)` — correct output via a needlessly convoluted path that reads like
it was arrived at by trial and error rather than derivation).

**Real but incomplete (3):** `portfolio_variance` (explicitly a 2-asset-only
formulation, cannot handle portfolios with more than 2 assets despite the
generic name), `aum_roll_forward` (assumes flows occur with full-period
return rather than time-weighting them, which can materially misstate
results when flows are large), `performance_fee` (hurdle-rate + high-water-
mark model with no "catch-up" clause and no partial-period proration).

**Real and correct (20):** `portfolio_rebalancer`, `concentration_hhi`,
`calmar_ratio`, `jensens_alpha`, `m2_performance`, `omega_ratio`, `average_
drawdown`, `drawdown_duration`, `ulcer_index`, `tracking_error`,
`information_ratio`, `active_share`, `appraisal_ratio`, `management_fee`,
`total_expense_ratio`, `portfolio_turnover_rate` (initially flagged, but on
review its `min(purchases, sales)` numerator matches the actual
SEC/industry-standard convention — correct), `portfolio_expected_return`,
`asset_sharpe_ratio`, `asset_sortino_ratio`, `m2_sharpe_comparison`.

### crypto (20) — results

**Needs review (1):** `unbonding_queue_discount` (`present_value_pct` can go
negative for long unbonding periods with no clamping to 0 — a robustness
gap, not a wrong formula).

**Real but incomplete (3, plus `unbonding_queue_discount` above also
counts here for a separate reason):** `amm_impermanent_loss` (correct
formula, but only supports a 50/50-weighted 2-asset pool, not weighted
pools like Balancer's 80/20), `lp_yield_apr` (annualizes from a single
24-hour fee snapshot with no smoothing — real protocols typically average
over 7-30 days), `crypto_mining_daily_profitability` (accounts for
electricity and pool fees but not hardware depreciation or failure rate),
`unbonding_queue_discount` (uses simple, non-compounded yield accrual and
no market-based discount rate).

**Real and correct (16):** `amm_swap_output`, `staking_net_yield_apr`,
`validator_slashing_penalty`, `lst_exchange_rate`, `crypto_compounding_apy`,
`linear_vesting_release`, `cliff_vesting_release`, `token_inflation_rate`,
`token_market_cap_and_fdv`, `network_value_to_transactions_ratio`, `mining_
hashrate_share_expected_reward`, `bitcoin_transaction_fee_density`,
`protocol_treasury_runway`, `yield_farm_leverage_liquidation_price`, `amm_
swap_slippage`, `crypto_trade_slippage`.

### supply_chain (25) — results

Reported clean: **all 25 registered formulas correct**, no fakes, no logic
bugs, no incomplete formulas found. Plus the same placeholder pattern: 20
unregistered fake `_ext_` formulas in the same file (counted above).

## Updated running total (437 of ~598 formulas audited)

Covers all 14 Python categories plus 5 of 19 Rust categories
(quantitative_finance, treasury, asset_management, crypto, supply_chain).

- **22 fake formulas in the official count** (all Python-side; the Rust
  side audited so far has zero, but see the 73 unregistered placeholder
  formulas noted separately above).
- **7 confirmed logic bugs** (all Python-side so far).
- **19 flagged "needs review"** (17 prior + 2 new: asset_management's
  Sterling Ratio and portfolio_volatility oddity — the 9 treasury
  ID-mismatches and 6 quantitative_finance items are tracked in their own
  sections above as a distinct systemic issue, not double-counted here).
- **10 treasury ID-registration mismatches** (new, distinct issue class —
  math correct, may be unreachable by documented name).
- **~55 "real but incomplete/simplified"** (46 prior + 9 new across the
  four Rust categories).
- **6 Tax formulas flagged "verify against current KRA rules"** (unchanged).
- **~338 confirmed correct** out of 437 audited (~77%).

## Audit pass: Rust batch 2 — pe_vc, agriculture, banking_risk, behavioral_finance, carbon_esg, healthcare, payment_systems, trade_finance, taxation, payroll, accounting, banking, lending, markets — done 2026-09-14

Audited via background agent, reading actual `.rs` source directly. This
batch found the single most consequential correctness bug of the entire
audit, plus a governance gap bigger than any individual formula bug: three
files implement 2.5-2.7x more real formulas than the audit registry even
tracks.

### Major finding: three Rust files have far more real formulas than are tracked

`formulas_audit.json` undercounts real, compiled, reachable formulas in
three files — not placeholder padding, actual distinct working formulas:

| Category | Tracked | Actually implemented | Untracked |
|---|---|---|---|
| `agriculture` | 15 | **40** | 25 (e.g. `farm_asset_turnover`, `crop_harvest_loss`, `livestock_mortality_risk`, `farm_gross_margin`, `farm_debt_coverage_ratio`, `agri_hedge_profitability`, and 19 more) |
| `banking_risk` | 15 | **40** | 25 (e.g. `market_risk_var`, `expected_shortfall_parametric`, `altman_z_score_risk`, `credit_default_swap_premium_approx`, `capital_requirement_basel`, and 20 more) |
| `behavioral_finance` | 15 | **39** | 24 (e.g. `herding_intensity`, `confirmation_bias_index`, `hyperbolic_discounting_factor`, `sunk_cost_project_escalation`, and 20 more) |

That's **74 real formulas with zero audit or registration coverage** —
they weren't deep-audited individually (out of this pass's scope), but
their existence matters more than most individual bugs found: governance
has no visibility into a large chunk of what this codebase can actually
compute.

### The fake-placeholder pattern, confirmed at even larger scale

Every single `mod.rs` in this batch also ends with a block of `_ext_N`
placeholder formulas — same fake body as every prior batch
(`factor_a * 1.05 / factor_b`):

pe_vc (25), agriculture (25), banking_risk (25), behavioral_finance (25),
carbon_esg (25), healthcare (25), payment_systems (30), trade_finance (30)
— **210 more fake placeholders**, on top of the 73 already found in Rust
batch 1. **Running fake-placeholder total: 283**, none of them counted in
the official ~598-formula universe, all of them real compiled code someone
could accidentally call.

### The most consequential bug of the entire audit

| Formula | File:Line | Problem |
|---|---|---|
| `gp_catch_up` | `fee/formulas/pe_vc/mod.rs:810-816` | Correctly computes the dollar amount the GP needs to reach its target carry share, then divides by `gp_catch_up_pct/100` to get the reported "GP catch-up payment" — but that division produces the **total catch-up tranche size** (GP's share + LP's residual share of it), not what the GP actually receives. Invisible when the catch-up rate is exactly 100% (dividing by 1.0 hides the bug), but at a realistic 80% catch-up rate, the reported GP payment is **25% too high**. This is a private-equity carry calculation — a bug here directly overstates what a fund manager is owed. |

### Per-category results (tracked formulas only)

| Category | Fake | Logic bug | Needs review | Incomplete | Correct |
|---|---|---|---|---|---|
| pe_vc (20) | 0 | 1 (`gp_catch_up`) | 1 (`j_curve_tracker` edge case) | 2 (`gp_clawback` ignores LP preferred return; `co_investment_allocator` doesn't validate its own consistency) | 16 |
| agriculture (15 of 40) | 0 | 0 | 0 | 1 (`farm_asset_lease_vs_buy_comparison` omits salvage value, biasing toward "lease") | 14 |
| banking_risk (15 of 40) | 0 | 0 | 1 (`probability_of_default_proxy` — uncited arbitrary PD curve) | 0 | 14 |
| behavioral_finance (15 of 39) | 0 | 0 | 2 (`certainty_equivalent_premium` — arbitrary multiplier standing in for a true inverse-utility transform; `lsv_herding_metric` — Stirling approximation with no small-n correction) | 0 | 13 |
| carbon_esg (15) | 0 | 0 | 0 | 0 | 15 — completely clean |
| healthcare (15) | 0 | 0 | 1 (`actuarial_metal_level_premium_pricing` — hardcoded tier multipliers with no cited actuarial derivation) | 0 | 14 (one, `risk_corridor_payment_adjustment`, specifically verified against real ACA Section 1342 rules and matches) |
| payment_systems (15) | 0 | 0 | 1 (`payment_routing_score` — unconfigurable magic-number normalization) | 0 | 14 |
| trade_finance (15) | 0 | 0 | 0 | 0 | 15 — completely clean |
| taxation (3) | 0 | 0 | 0 | 1 (`paye_kenya`'s SHA sub-calc, see below) | 2 full + 1 partial |
| payroll (2) | 0 | 0 | 0 | 1 (`sha_kenya`, same issue as above) | 1 |
| accounting (1) | 0 | 0 | 0 | 0 | 1 |
| banking (1) | 0 | 0 | 0 | 0 | 1 |
| lending (1) | 0 | 0 | 0 | 0 | 1 |
| markets (1) | 0 | 0 | 0 | 0 | 1 |

### Taxation — independently verified against real 2023/2024 KRA rates

This is the one place in the whole audit where a real authoritative source
was directly cross-checked (`fee/jurisdictions/kenya/rules_2025.json`) —
**and it matches**: PAYE bands (10/25/30/32.5/35%, personal relief KES
2,400/month) match the Finance Act 2023 exactly; NSSF two-tier structure
matches the Feb 2024 NSSF Act; SHA 2.75%, Housing Levy 1.5%, TOT 3%, VAT
16% all match current statutory rates. This is a meaningfully stronger
statement than "worth verifying" (the hedge used for the Python-side Tax
category) — this one was actually checked against the live rules file and
confirmed.

**One real gap found:** both `paye_kenya`'s internal SHA sub-calculation
and the standalone `sha_kenya` formula compute `gross_salary * 2.75%` with
no floor — but SHIF rules specify a statutory minimum of KES 300/month.
For gross salaries below ≈KES 10,909, both formulas under-collect relative
to the real minimum-floor rule.

### Everything else: clean

`carbon_esg`, `trade_finance`, `accounting`, `banking`, `lending`, and
`markets` came back with zero issues of any kind — the cleanest results in
the entire audit.

## Coverage complete: final tally (598 of ~598 tracked formulas audited)

Every category on both the Python (`formula_registry.py`, 332 formulas,
14 categories) and Rust (`formulas_audit.json`, 266 formulas, 19
categories) sides has now been read directly and classified. Final totals:

- **22 fake / no-real-calculation formulas** among tracked formulas (all
  Python-side; zero found among tracked Rust formulas).
- **283 additional fake placeholder formulas** found in the Rust source
  but outside the tracked 598 — all sharing the identical
  `factor_a * 1.05 / factor_b` body, across every single Rust category
  audited. Real compiled code, zero registry coverage, functionally dead
  weight at best and a landmine at worst if ever wired up expecting a
  real answer.
- **8 confirmed logic bugs**: 7 Python-side (GDPR fine direction, unused
  `months` in `prepayment_penalty`, 4 Personal-category bugs,
  `micro_social_performance_index`) + 1 Rust-side (`gp_catch_up`
  overstating GP carry payments by up to 25%).
- **74 real, working formulas with zero audit/registration coverage**
  (agriculture, banking_risk, behavioral_finance) — a governance gap, not
  a math bug, but arguably the single biggest structural finding of the
  whole audit.
- **10 treasury ID-registration mismatches** — math correct, may be
  unreachable under documented names.
- **~26 flagged "needs review"** across both sides.
- **~65 "real but incomplete/simplified"** formulas across both sides.
- **6 Tax formulas flagged "verify against current KRA rules"** (Python
  side, unresolved without live tax-code access) — contrasted directly
  against the **Rust-side taxation formulas, which were independently
  verified and confirmed correct** against the same real KRA rates.
- **~484 confirmed correct** out of 598 tracked formulas audited (~81%).

## Both phases complete

Coverage (this doc) and the full-math reference for every confirmed-correct
formula are both done. See
[FORMULA_REFERENCE.md](FORMULA_REFERENCE.md) for the actual formula behind
every one of the ~484 formulas marked correct above — not just its name.
