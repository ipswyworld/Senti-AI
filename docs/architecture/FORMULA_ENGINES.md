# Formula engines: what runs where

Senti has two formula engines. They are not copies of each other: each serves different surfaces, and only the
statutory East African rules are shared between them. This page is the reference for describing them accurately
(for example as "a Rust engine and a Python engine that share one set of versioned statutory rule files").

Counts are as of 2026-12-07 (branch `ci/unblock-security-gates`).

## Rust engine: `fee/`

| | |
|---|---|
| Crate | `fee` (workspace member), sub-crates under `fee/*` (engine, registry, jurisdictions, version_manager, formulas, ...) |
| Size | 58 formula source files across 57 category folders in `fee/formulas/`; 1,259 formulas registered in `fee/src/engine.rs` |
| Who calls it | Linked in-process into `senti_core` (`core/`): the chat pipeline (`core/src/brain/pipeline.rs`), compliance checks (`core/src/compliance.rs`) and the tool executor (`core/src/tools/executor.rs`) call `fee::engine::execute`. Also linked by the MCP client (`connectors/ai/mcp/client`) and compiled to WebAssembly (`fee/wasm`) |
| Network | None: it is a library, not a service |
| Statutory rules | `fee/jurisdictions/<country>/rules_*.json`, compiled in with `include_str!` and selected by date (`senti_fee_jurisdiction::select_pack`) |

## Python engine: `models/senti_ml/tools/formulas/`

| | |
|---|---|
| Modules | 46 modules in `models/senti_ml/tools/formulas/` (Kenya tax: `ke_tax_kra.py`; plus banking, insurance, valuation, quant, ...) |
| Registries | `formula_registry.py` (tools copy): 659 formulas in 15 categories; the older root `formula_registry.py`: 324. The six unverified generic tax formulas are not registered in either (A-56) |
| Who calls it | The `fee_engine` service (`models/senti_ml/fee_engine/main.py`, image `Dockerfile.fee`, port 8300), which the gateway proxies as `/api/v2/financial/*` (PAYE, VAT, ToT, NSSF, housing levy, payroll, EMI, PAR, ...); and the agent tools and formula-chain planner that read the registry |
| Statutory rules | The same `fee/jurisdictions/<country>/rules_*.json`, read through `rule_versions.select_pack` (the worker images copy the folder to `/app/fee/jurisdictions`) |

## Which statutory calculations exist in both

| Calculation | Rust | Python | Shared rule field |
|---|---|---|---|
| Kenya PAYE (bands, relief, deductible contributions, housing relief) | `fee/formulas/taxation/paye.rs` | `ke_tax_kra.paye_kenya_2024` | `paye_bands`, `personal_relief`, `paye_deductions`, `housing_levy_relief_*` |
| NSSF tiers | `fee/formulas/payroll/nssf.rs` | `calc_nssf_tier_1_and_2` | `nssf_tiers` |
| SHIF | `fee/formulas/payroll/sha.rs` | `calc_shif_deduction` | `sha_rate`, `sha_minimum` |
| Housing levy | in `paye.rs`, `fee/src/engine.rs` | `calc_housing_levy` | `housing_levy_rate` |
| VAT (exclusive by default in both) | `fee/formulas/taxation/vat.rs` | `vat_kenya` | `vat_standard_rate` |
| Turnover tax (rate + annual window) | `fee/formulas/taxation/tot.rs` | `turnover_tax_kenya` | `tot_rate`, `tot_band_min`, `tot_band_max` |
| Withholding on rent | `JurisdictionRules::wht_rate`, `taxation::kenya_withholding_tax` | `withholding_tax_kenya` | `wht_rent_commercial_resident`, `rental_income_tax_residential` |
| Withholding by payment type (resident / non-resident) (A-30) | `JurisdictionRules::wht_rate`, `taxation::kenya_withholding_tax` | `withholding_tax_kenya(resident=)`, `registry_fallback.withholding_tax`, registry `dividend_tax` | `wht_rates_resident`, `wht_rates_non_resident` |
| Stamp duty urban/rural (A-30) | `real_estate` `stamp_duty_kenya`, `taxation::kenya_stamp_duty` | `ke_real_estate.calc_stamp_duty`, registry `stamp_duty` | `stamp_duty_rate_urban`, `stamp_duty_rate_rural` |
| Capital gains tax (A-30) | `taxation::kenya_capital_gains_tax` | `ke_real_estate.calc_capital_gains_tax_property`, registry `capital_gains_tax` | `cgt_rate` |
| Corporate tax (A-30) | `taxation::kenya_corporate_income_tax` | `ke_business.calc_corporate_tax`, registry `corporate_tax` | `corporate_tax_rate_resident`, `corporate_tax_rate_non_resident` |
| Digital service tax (A-30) | `taxation::kenya_digital_service_tax` | registry `digital_service_tax` | `digital_service_tax_rate` |
| VAT registration threshold (A-30) | field only | `vat_kenya` `registration_required` | `vat_registration_threshold` |

The A-30 rows carry over the values the code held before, and each pack lists them as unverified.
`tests/regression/ke_shared_rates_cross_engine_check.py` checks them. It also checks `registry_fallback`'s Kenya
PAYE/NSSF/SHIF/levy/ToT/VAT, which now go through `ke_tax_kra` instead of their old stale constants.

The constants cannot drift because both engines read the same files. The algorithms are kept equal by
`tests/regression/kra_cross_engine_check.py` and `tests/regression/nssf_cross_engine_check.py`, which re-apply the
Rust algorithm to every Kenya rule version and compare it with the Python output.

Gift, inheritance and carbon-emission tax formulas are still registered in the Rust engine (owner decision
2026-12-07); their Python counterparts are not registered.

## Rule versions held

| Jurisdiction | Versions (in force from) | Notes |
|---|---|---|
| Kenya | 2024-02-01, 2024-03-19 (ToT 1.5%), 2024-10-01 (SHIF), 2024-12-27 (SHIF/levy deductible), 2025-02-01 (NSSF Year 3), 2026-02-01 (NSSF Year 4, current) | Dates before 2024-02-01: NO_RULE |
| Uganda | 2025-01-01, 2026-07-01 (revised PAYE schedule, commencement date unverified) | |
| Tanzania | 2025-01-01 | Mainland only |
| Rwanda, Ethiopia, Nigeria, South Africa | 2025-01-01 | Stubs: VAT rate only, other rates zero |

Every pack lists its sources and an `unverified` list of figures not checked against the statute or the
authority's own publication. A question about a date no version covers is refused with NO_RULE; the engines never
fall back to another year's rules. A formula given no date uses today's rules (it used to default to 2025-01-01).
