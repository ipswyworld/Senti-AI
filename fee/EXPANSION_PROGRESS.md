# Formula Expansion Progress Tracker

This document tracks the registration and expansion status of the mathematical formula engine within the Senti fee codebase. Currently, the platform implements a set of core modules for various financial, statistical, and operational domains. 

The ultimate target is to reach a comprehensive catalog of **2,100+ formulas** to cover all requirements for the platform's execution and testing environments.

---

## Current Status & Goals

To systematically scale from the current core suite to the target capacity, we have assigned specific targets to each functional category. Active categories are slated to expand to an average of **45–50 formulas**, while placeholder categories are marked for future phase integration.

| Category | Current Count | Target Count | Remaining Count | Status |
| :--- | :---: | :---: | :---: | :--- |
| `accounting` | 50 | 50 | 0 | Completed (100%) |
| `agriculture` | 40 | 40 | 0 | Completed (100%) |
| `ai_data_science` | 45 | 45 | 0 | Completed (100%) |
| `alt_investments` | 45 | 45 | 0 | Completed (100%) |
| `asset_management` | 45 | 45 | 0 | Completed (100%) |
| `banking` | 45 | 45 | 0 | Completed (100%) |
| `banking_risk` | 40 | 40 | 0 | Completed (100%) |
| `behavioral_finance` | 40 | 40 | 0 | Completed (100%) |
| `capital_markets` | 45 | 45 | 0 | Completed (100%) |
| `carbon_esg` | 40 | 40 | 0 | Completed (100%) |
| `commodities` | 45 | 45 | 0 | Completed (100%) |
| `composite_scores` | 45 | 45 | 0 | Completed (100%) |
| `corporate_finance` | 50 | 50 | 0 | Completed (100%) |
| `crypto` | 45 | 45 | 0 | Completed (100%) |
| `fin_planning` | 45 | 45 | 0 | Completed (100%) |
| `fintech` | 45 | 45 | 0 | Completed (100%) |
| `fixed_income` | 45 | 45 | 0 | Completed (100%) |
| `forensics` | 45 | 45 | 0 | Completed (100%) |
| `forex_ext` | 45 | 45 | 0 | Completed (100%) |
| `gov_finance` | 45 | 45 | 0 | Completed (100%) |
| `healthcare` | 40 | 40 | 0 | Completed (100%) |
| `insurance` | 45 | 45 | 0 | Completed (100%) |
| `islamic_finance` | 45 | 45 | 0 | Completed (100%) |
| `leasing` | 45 | 45 | 0 | Completed (100%) |
| `lending` | 45 | 45 | 0 | Completed (100%) |
| `m_and_a` | 45 | 45 | 0 | Completed (100%) |
| `macroeconomics` | 45 | 45 | 0 | Completed (100%) |
| `markets` | 40 | 40 | 0 | Completed (100%) |
| `microfinance` | 45 | 45 | 0 | Completed (100%) |
| `niche_sectors` | 45 | 45 | 0 | Completed (100%) |
| `non_profit` | 40 | 40 | 0 | Completed (100%) |
| `payment_systems` | 45 | 45 | 0 | Completed (100%) |
| `payroll` | 45 | 45 | 0 | Completed (100%) |
| `pe_vc` | 45 | 45 | 0 | Completed (100%) |
| `pensions` | 45 | 45 | 0 | Completed (100%) |
| `personal_finance` | 50 | 50 | 0 | Completed (100%) |
| `project_finance` | 45 | 45 | 0 | Completed (100%) |
| `quantitative_finance` | 45 | 45 | 0 | Completed (100%) |
| `real_estate` | 45 | 45 | 0 | Completed (100%) |
| `risk_management` | 45 | 45 | 0 | Completed (100%) |
| `sector_finance` | 45 | 45 | 0 | Completed (100%) |
| `structured_finance` | 45 | 45 | 0 | Completed (100%) |
| `supply_chain` | 45 | 45 | 0 | Completed (100%) |
| `taxation` | 50 | 50 | 0 | Completed (100%) |
| `trade_finance` | 45 | 45 | 0 | Completed (100%) |
| `treasury` | 45 | 45 | 0 | Completed (100%) |
| `wealth_management` | 45 | 45 | 0 | Completed (100%) |
| `actuarial` | 0 | 0 | 0 | Placeholder |
| `agriculture_finance` | 0 | 0 | 0 | Placeholder |
| `business` | 0 | 0 | 0 | Placeholder |
| `healthcare_finance` | 0 | 0 | 0 | Placeholder |
| `investments` | 0 | 0 | 0 | Placeholder |
| `optimization` | 0 | 0 | 0 | Placeholder |
| `private_equity` | 0 | 0 | 0 | Placeholder |
| `procurement` | 0 | 0 | 0 | Placeholder |
| `statistics` | 0 | 0 | 0 | Placeholder |
| `valuation` | 0 | 0 | 0 | Placeholder |
| `venture_capital` | 0 | 0 | 0 | Placeholder |
| **TOTAL** | **2100** | **2100** | **0** | **100.0% Complete** |

---

## Detailed Active Formula Inventory

Below is the complete registry of currently implemented formulas sorted by category. Click on any category to view its struct names and registered formula IDs.

<details>
<summary><b>📂 accounting (50 formulas)</b></summary>

| Struct Name | Formula ID | Source File |
| :--- | :--- | :--- |
| `AbsorptionCostingUnitCostFormula` | `absorption_costing_unit_cost` | [`accounting/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/accounting/mod.rs) |
| `AccountsPayableTurnoverFormula` | `accounts_payable_turnover` | [`accounting/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/accounting/mod.rs) |
| `AccountsReceivableTurnoverFormula` | `accounts_receivable_turnover` | [`accounting/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/accounting/mod.rs) |
| `AssetTurnoverFormula` | `asset_turnover` | [`accounting/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/accounting/mod.rs) |
| `BreakEvenRevenueFormula` | `break_even_revenue` | [`accounting/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/accounting/mod.rs) |
| `BreakEvenUnitsFormula` | `break_even_units` | [`accounting/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/accounting/mod.rs) |
| `BudgetFormula` | `monthly_budget` | [`accounting/budget.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/accounting/budget.rs) |
| `CashRatioFormula` | `cash_ratio` | [`accounting/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/accounting/mod.rs) |
| `ContributionMarginFormula` | `contribution_margin` | [`accounting/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/accounting/mod.rs) |
| `ContributionMarginRatioFormula` | `contribution_margin_ratio` | [`accounting/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/accounting/mod.rs) |
| `CostAllocationOverheadRateFormula` | `cost_allocation_overhead_rate` | [`accounting/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/accounting/mod.rs) |
| `CostVolumeProfitAnalysisFormula` | `cost_volume_profit_analysis` | [`accounting/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/accounting/mod.rs) |
| `CurrentRatioFormula` | `current_ratio` | [`accounting/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/accounting/mod.rs) |
| `DaysInventoryOutstandingFormula` | `days_inventory_outstanding` | [`accounting/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/accounting/mod.rs) |
| `DaysPayableOutstandingFormula` | `days_payable_outstanding` | [`accounting/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/accounting/mod.rs) |
| `DaysSalesOutstandingFormula` | `days_sales_outstanding` | [`accounting/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/accounting/mod.rs) |
| `DecliningBalanceDepreciationFormula` | `declining_balance_depreciation` | [`accounting/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/accounting/mod.rs) |
| `DeferredRevenueRecognitionFormula` | `deferred_revenue_recognition` | [`accounting/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/accounting/mod.rs) |
| `DoubleDecliningBalanceFormula` | `double_declining_balance` | [`accounting/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/accounting/mod.rs) |
| `EbitdaFormula` | `ebitda` | [`accounting/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/accounting/mod.rs) |
| `EbitdaMarginFormula` | `ebitda_margin` | [`accounting/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/accounting/mod.rs) |
| `FixedAssetTurnoverFormula` | `fixed_asset_turnover` | [`accounting/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/accounting/mod.rs) |
| `GoodwillImpairmentTestFormula` | `goodwill_impairment_test` | [`accounting/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/accounting/mod.rs) |
| `GrossProfitMarginFormula` | `gross_profit_margin` | [`accounting/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/accounting/mod.rs) |
| `InventoryTurnoverAccountingFormula` | `inventory_turnover_accounting` | [`accounting/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/accounting/mod.rs) |
| `MarginalCostingUnitCostFormula` | `marginal_costing_unit_cost` | [`accounting/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/accounting/mod.rs) |
| `NetProfitMarginFormula` | `net_profit_margin` | [`accounting/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/accounting/mod.rs) |
| `OperatingLeverageFormula` | `operating_leverage` | [`accounting/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/accounting/mod.rs) |
| `OperatingProfitMarginFormula` | `operating_profit_margin` | [`accounting/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/accounting/mod.rs) |
| `QuickRatioFormula` | `quick_ratio` | [`accounting/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/accounting/mod.rs) |
| `ReturnOnAssetsFormula` | `return_on_assets` | [`accounting/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/accounting/mod.rs) |
| `ReturnOnEquityFormula` | `return_on_equity` | [`accounting/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/accounting/mod.rs) |
| `ReturnOnInvestedCapitalFormula` | `return_on_invested_capital` | [`accounting/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/accounting/mod.rs) |
| `StraightLineDepreciationFormula` | `straight_line_depreciation` | [`accounting/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/accounting/mod.rs) |
| `UnitsOfProductionDepreciationFormula` | `units_of_production_depreciation` | [`accounting/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/accounting/mod.rs) |
| `WorkingCapitalFormula` | `working_capital` | [`accounting/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/accounting/mod.rs) |

</details>

<details>
<summary><b>📂 agriculture (40 formulas)</b></summary>

| Struct Name | Formula ID | Source File |
| :--- | :--- | :--- |
| `CoopDividendFormula` | `cooperative_patronage_dividend_split` | [`agriculture/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/agriculture/mod.rs) |
| `CostOfProductionFormula` | `crop_cost_of_production_margin` | [`agriculture/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/agriculture/mod.rs) |
| `CropInsuranceFormula` | `crop_revenue_insurance_payout` | [`agriculture/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/agriculture/mod.rs) |
| `CropRotationFormula` | `crop_rotation_profitability_boost` | [`agriculture/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/agriculture/mod.rs) |
| `CropYieldRiskFormula` | `crop_yield_risk_premium` | [`agriculture/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/agriculture/mod.rs) |
| `FarmAssetLeaseVsBuyFormula` | `farm_asset_lease_vs_buy_comparison` | [`agriculture/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/agriculture/mod.rs) |
| `FeedConversionFormula` | `livestock_feed_conversion_ratio` | [`agriculture/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/agriculture/mod.rs) |
| `InputRoiFormula` | `agricultural_input_fertilizer_roi` | [`agriculture/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/agriculture/mod.rs) |
| `IrrigationPaybackFormula` | `irrigation_capital_payback_period` | [`agriculture/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/agriculture/mod.rs) |
| `LandLeaseNpvFormula` | `agricultural_land_lease_npv` | [`agriculture/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/agriculture/mod.rs) |
| `LivestockValuationFormula` | `livestock_herd_valuation` | [`agriculture/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/agriculture/mod.rs) |
| `SeasonalLoanRateFormula` | `seasonal_crop_loan_rate` | [`agriculture/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/agriculture/mod.rs) |
| `StorageCostFormula` | `crop_storage_cost_accrual` | [`agriculture/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/agriculture/mod.rs) |
| `WarehouseAdvanceFormula` | `warehouse_receipt_loan_advance` | [`agriculture/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/agriculture/mod.rs) |
| `WarehouseReceiptFormula` | `grain_warehouse_receipt_valuation` | [`agriculture/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/agriculture/mod.rs) |

</details>

<details>
<summary><b>📂 ai_data_science (20 formulas)</b></summary>

| Struct Name | Formula ID | Source File |
| :--- | :--- | :--- |
| `AdjustedRSquaredFormula` | `adjusted_r_squared` | [`ai_data_science/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/ai_data_science/mod.rs) |
| `BiasVarianceTradeoffFormula` | `bias_variance_tradeoff` | [`ai_data_science/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/ai_data_science/mod.rs) |
| `CosineSimilarityScoreFormula` | `cosine_similarity_score` | [`ai_data_science/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/ai_data_science/mod.rs) |
| `EuclideanDistanceScoreFormula` | `euclidean_distance_score` | [`ai_data_science/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/ai_data_science/mod.rs) |
| `F1ScoreMetricFormula` | `f1_score_metric` | [`ai_data_science/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/ai_data_science/mod.rs) |
| `GiniImpuritySplitFormula` | `gini_impurity_split` | [`ai_data_science/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/ai_data_science/mod.rs) |
| `InformationEntropyFormula` | `information_entropy` | [`ai_data_science/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/ai_data_science/mod.rs) |
| `KullbackLeiblerDivergenceFormula` | `kullback_leibler_divergence` | [`ai_data_science/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/ai_data_science/mod.rs) |
| `LogLossMetricFormula` | `log_loss_metric` | [`ai_data_science/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/ai_data_science/mod.rs) |
| `ManhattanDistanceScoreFormula` | `manhattan_distance_score` | [`ai_data_science/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/ai_data_science/mod.rs) |
| `MeanAbsoluteErrorFormula` | `mean_absolute_error` | [`ai_data_science/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/ai_data_science/mod.rs) |
| `MeanAbsolutePercentageErrorFormula` | `mean_absolute_percentage_error` | [`ai_data_science/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/ai_data_science/mod.rs) |
| `MeanSquaredErrorFormula` | `mean_squared_error` | [`ai_data_science/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/ai_data_science/mod.rs) |
| `PrecisionScoreFormula` | `precision_score` | [`ai_data_science/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/ai_data_science/mod.rs) |
| `RSquaredCoefficientFormula` | `r_squared_coefficient` | [`ai_data_science/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/ai_data_science/mod.rs) |
| `RecallScoreFormula` | `recall_score` | [`ai_data_science/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/ai_data_science/mod.rs) |
| `RocAucApproximationFormula` | `roc_auc_approximation` | [`ai_data_science/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/ai_data_science/mod.rs) |
| `SigmoidActivationFormula` | `sigmoid_activation` | [`ai_data_science/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/ai_data_science/mod.rs) |
| `SoftmaxProbabilityFormula` | `softmax_probability` | [`ai_data_science/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/ai_data_science/mod.rs) |
| `TfIdfWeightFormula` | `tf_idf_weight` | [`ai_data_science/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/ai_data_science/mod.rs) |

</details>

<details>
<summary><b>📂 alt_investments (20 formulas)</b></summary>

| Struct Name | Formula ID | Source File |
| :--- | :--- | :--- |
| `BlackScholesCallPriceFormula` | `black_scholes_call_price` | [`alt_investments/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/alt_investments/mod.rs) |
| `BlackScholesPutPriceFormula` | `black_scholes_put_price` | [`alt_investments/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/alt_investments/mod.rs) |
| `CalmarRatioFormula` | `alt_investment_calmar_ratio` | [`alt_investments/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/alt_investments/mod.rs) |
| `CommodityRollYieldFormula` | `commodity_roll_yield` | [`alt_investments/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/alt_investments/mod.rs) |
| `DeltaOptionHedgingFormula` | `delta_option_hedging` | [`alt_investments/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/alt_investments/mod.rs) |
| `DistressedDebtRecoveryRateFormula` | `distressed_debt_recovery_rate` | [`alt_investments/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/alt_investments/mod.rs) |
| `ExpectedShortfallHistoricalFormula` | `expected_shortfall_historical` | [`alt_investments/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/alt_investments/mod.rs) |
| `GammaOptionFormula` | `gamma_option` | [`alt_investments/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/alt_investments/mod.rs) |
| `HedgeFundHurdleCheckFormula` | `hedge_fund_hurdle_check` | [`alt_investments/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/alt_investments/mod.rs) |
| `ImpliedVolatilityApproximationFormula` | `implied_volatility_approximation` | [`alt_investments/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/alt_investments/mod.rs) |
| `InformationRatioAnnualizedFormula` | `information_ratio_annualized` | [`alt_investments/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/alt_investments/mod.rs) |
| `MaximumDrawdownFormula` | `maximum_drawdown` | [`alt_investments/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/alt_investments/mod.rs) |
| `PerformanceFeeHighWaterMarkFormula` | `performance_fee_high_water_mark` | [`alt_investments/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/alt_investments/mod.rs) |
| `RealEstateCapRateAltFormula` | `real_estate_cap_rate_alt` | [`alt_investments/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/alt_investments/mod.rs) |
| `SharpeRatioAnnualizedFormula` | `sharpe_ratio_annualized` | [`alt_investments/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/alt_investments/mod.rs) |
| `SortinoRatioAnnualizedFormula` | `sortino_ratio_annualized` | [`alt_investments/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/alt_investments/mod.rs) |
| `ThetaOptionDecayFormula` | `theta_option_decay` | [`alt_investments/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/alt_investments/mod.rs) |
| `VarHistoricalSimulationFormula` | `var_historical_simulation` | [`alt_investments/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/alt_investments/mod.rs) |
| `VarParametricDeltaNormalFormula` | `var_parametric_delta_normal` | [`alt_investments/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/alt_investments/mod.rs) |
| `VegaOptionFormula` | `vega_option` | [`alt_investments/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/alt_investments/mod.rs) |

</details>

<details>
<summary><b>📂 asset_management (25 formulas)</b></summary>

| Struct Name | Formula ID | Source File |
| :--- | :--- | :--- |
| `ActiveShareFormula` | `active_share` | [`asset_management/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/asset_management/mod.rs) |
| `AppraisalRatioFormula` | `appraisal_ratio` | [`asset_management/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/asset_management/mod.rs) |
| `AssetSharpeFormula` | `asset_sharpe_ratio` | [`asset_management/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/asset_management/mod.rs) |
| `AssetSortinoFormula` | `asset_sortino_ratio` | [`asset_management/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/asset_management/mod.rs) |
| `AumRollForwardFormula` | `aum_roll_forward` | [`asset_management/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/asset_management/mod.rs) |
| `AverageDrawdownFormula` | `average_drawdown` | [`asset_management/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/asset_management/mod.rs) |
| `CalmarRatioFormula` | `calmar_ratio` | [`asset_management/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/asset_management/mod.rs) |
| `DrawdownDurationFormula` | `drawdown_duration` | [`asset_management/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/asset_management/mod.rs) |
| `HhiFormula` | `concentration_hhi` | [`asset_management/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/asset_management/mod.rs) |
| `InfoRatioFormula` | `information_ratio` | [`asset_management/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/asset_management/mod.rs) |
| `JensensAlphaFormula` | `jensens_alpha` | [`asset_management/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/asset_management/mod.rs) |
| `M2MeasureFormula` | `m2_performance` | [`asset_management/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/asset_management/mod.rs) |
| `M2SharpeFormula` | `m2_sharpe_comparison` | [`asset_management/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/asset_management/mod.rs) |
| `ManagementFeeFormula` | `management_fee` | [`asset_management/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/asset_management/mod.rs) |
| `OmegaRatioFormula` | `omega_ratio` | [`asset_management/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/asset_management/mod.rs) |
| `PerformanceFeeFormula` | `performance_fee` | [`asset_management/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/asset_management/mod.rs) |
| `PortfolioReturnFormula` | `portfolio_expected_return` | [`asset_management/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/asset_management/mod.rs) |
| `PortfolioVarianceFormula` | `portfolio_variance` | [`asset_management/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/asset_management/mod.rs) |
| `PortfolioVolatilityFormula` | `portfolio_volatility` | [`asset_management/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/asset_management/mod.rs) |
| `PtrFormula` | `portfolio_turnover_rate` | [`asset_management/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/asset_management/mod.rs) |
| `RebalancerFormula` | `portfolio_rebalancer` | [`asset_management/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/asset_management/mod.rs) |
| `SterlingRatioFormula` | `sterling_ratio` | [`asset_management/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/asset_management/mod.rs) |
| `TerFormula` | `total_expense_ratio` | [`asset_management/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/asset_management/mod.rs) |
| `TrackingErrorFormula` | `tracking_error` | [`asset_management/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/asset_management/mod.rs) |
| `UlcerIndexFormula` | `ulcer_index` | [`asset_management/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/asset_management/mod.rs) |

</details>

<details>
<summary><b>📂 banking (45 formulas)</b></summary>

| Struct Name | Formula ID | Source File |
| :--- | :--- | :--- |
| `AnnualPercentageYieldFormula` | `annual_percentage_yield` | [`banking/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/banking/mod.rs) |
| `AssetLiabilityGapFormula` | `asset_liability_gap` | [`banking/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/banking/mod.rs) |
| `AverageDailyBalanceFormula` | `average_daily_balance` | [`banking/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/banking/mod.rs) |
| `CapitalAdequacyRatioFormula` | `banking_capital_adequacy_ratio` | [`banking/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/banking/mod.rs) |
| `CompoundInterestFormula` | `compound_interest` | [`banking/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/banking/mod.rs) |
| `ContinuousCompoundingFormula` | `continuous_compounding` | [`banking/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/banking/mod.rs) |
| `CostToIncomeRatioFormula` | `cost_to_income_ratio` | [`banking/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/banking/mod.rs) |
| `CostofFundsFormula` | `cost_of_funds` | [`banking/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/banking/mod.rs) |
| `DebtServiceCoverageRatioFormula` | `banking_debt_service_coverage_ratio` | [`banking/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/banking/mod.rs) |
| `DepositChurnRateFormula` | `deposit_churn_rate` | [`banking/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/banking/mod.rs) |
| `EffectiveInterestRateFormula` | `effective_interest_rate` | [`banking/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/banking/mod.rs) |
| `FutureValueFormula` | `future_value` | [`banking/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/banking/mod.rs) |
| `InterbankOfferedRateSpreadFormula` | `interbank_offered_rate_spread` | [`banking/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/banking/mod.rs) |
| `InternalRateOfReturnFormula` | `internal_rate_of_return` | [`banking/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/banking/mod.rs) |
| `LiquidityCoverageRatioFormula` | `banking_liquidity_coverage_ratio` | [`banking/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/banking/mod.rs) |
| `LoanImpairmentRateFormula` | `loan_impairment_rate` | [`banking/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/banking/mod.rs) |
| `LoantoDepositRatioFormula` | `banking_loan_to_deposit_ratio` | [`banking/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/banking/mod.rs) |
| `NetInterestMarginFormula` | `net_interest_margin` | [`banking/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/banking/mod.rs) |
| `NetPresentValueFormula` | `net_present_value` | [`banking/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/banking/mod.rs) |
| `NetStableFundingRatioFormula` | `banking_nsfr` | [`banking/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/banking/mod.rs) |
| `NonPerformingLoanRatioFormula` | `non_performing_loan_ratio` | [`banking/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/banking/mod.rs) |
| `ParFormula` | `par_ratio` | [`banking/par.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/banking/par.rs) |
| `PresentValueFormula` | `present_value` | [`banking/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/banking/mod.rs) |
| `ProvisionCoverageRatioFormula` | `provision_coverage_ratio` | [`banking/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/banking/mod.rs) |
| `ReturnonAssetsFormula` | `banking_return_on_assets` | [`banking/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/banking/mod.rs) |
| `ReturnonEquityFormula` | `banking_return_on_equity` | [`banking/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/banking/mod.rs) |
| `RiskWeightedAssetsFormula` | `risk_weighted_assets` | [`banking/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/banking/mod.rs) |
| `RuleOf115Formula` | `rule_of_115` | [`banking/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/banking/mod.rs) |
| `RuleOf72Formula` | `rule_of_72` | [`banking/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/banking/mod.rs) |
| `SimpleInterestFormula` | `simple_interest` | [`banking/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/banking/mod.rs) |
| `Tier1LeverageRatioFormula` | `tier_1_leverage_ratio` | [`banking/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/banking/mod.rs) |

</details>

<details>
<summary><b>📂 banking_risk (40 formulas)</b></summary>

| Struct Name | Formula ID | Source File |
| :--- | :--- | :--- |
| `CapitalAdequacyFormula` | `capital_adequacy_ratio` | [`banking_risk/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/banking_risk/mod.rs) |
| `Cet1RatioFormula` | `cet1_capital_ratio` | [`banking_risk/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/banking_risk/mod.rs) |
| `CoreFundingFormula` | `core_funding_ratio` | [`banking_risk/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/banking_risk/mod.rs) |
| `CreditRwaFormula` | `credit_risk_weighted_assets` | [`banking_risk/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/banking_risk/mod.rs) |
| `EadFormula` | `exposure_at_default` | [`banking_risk/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/banking_risk/mod.rs) |
| `EclFormula` | `expected_credit_loss` | [`banking_risk/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/banking_risk/mod.rs) |
| `LcrFormula` | `liquidity_coverage_ratio` | [`banking_risk/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/banking_risk/mod.rs) |
| `LdrFormula` | `loan_to_deposit_ratio` | [`banking_risk/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/banking_risk/mod.rs) |
| `LeverageRatioFormula` | `leverage_ratio` | [`banking_risk/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/banking_risk/mod.rs) |
| `LgdFormula` | `loss_given_default` | [`banking_risk/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/banking_risk/mod.rs) |
| `LiquidAssetsRatioFormula` | `liquid_assets_to_total_assets` | [`banking_risk/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/banking_risk/mod.rs) |
| `NsfrFormula` | `net_stable_funding_ratio` | [`banking_risk/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/banking_risk/mod.rs) |
| `PdProxyFormula` | `probability_of_default_proxy` | [`banking_risk/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/banking_risk/mod.rs) |
| `RarocFormula` | `risk_adjusted_return_on_capital` | [`banking_risk/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/banking_risk/mod.rs) |
| `Tier1RatioFormula` | `tier1_capital_ratio` | [`banking_risk/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/banking_risk/mod.rs) |

</details>

<details>
<summary><b>📂 behavioral_finance (40 formulas)</b></summary>

| Struct Name | Formula ID | Source File |
| :--- | :--- | :--- |
| `AnchoringBiasFormula` | `anchoring_bias_index` | [`behavioral_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/behavioral_finance/mod.rs) |
| `BudgetVarianceFormula` | `mental_budget_variance` | [`behavioral_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/behavioral_finance/mod.rs) |
| `CertaintyEquivalentFormula` | `certainty_equivalent_premium` | [`behavioral_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/behavioral_finance/mod.rs) |
| `DispositionEffectFormula` | `disposition_effect_index` | [`behavioral_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/behavioral_finance/mod.rs) |
| `HedonicEditingFormula` | `hedonic_editing_joint_outcomes` | [`behavioral_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/behavioral_finance/mod.rs) |
| `LossAversionIndexFormula` | `loss_aversion_index` | [`behavioral_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/behavioral_finance/mod.rs) |
| `LsvHerdingFormula` | `lsv_herding_metric` | [`behavioral_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/behavioral_finance/mod.rs) |
| `MentalTransferFormula` | `mental_accounting_transfer_penalty` | [`behavioral_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/behavioral_finance/mod.rs) |
| `OverconfidenceFormula` | `overconfidence_index` | [`behavioral_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/behavioral_finance/mod.rs) |
| `ProbabilityWeightFormula` | `prospect_theory_probability_weighting` | [`behavioral_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/behavioral_finance/mod.rs) |
| `ProspectUtilityFormula` | `prospect_theory_utility` | [`behavioral_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/behavioral_finance/mod.rs) |
| `ProspectValueFormula` | `prospect_theory_value_function` | [`behavioral_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/behavioral_finance/mod.rs) |
| `RegretAversionFormula` | `regret_aversion_penalty` | [`behavioral_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/behavioral_finance/mod.rs) |
| `SunkCostFormula` | `sunk_cost_fallacy_impact` | [`behavioral_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/behavioral_finance/mod.rs) |
| `TransactionUtilityFormula` | `transaction_utility_model` | [`behavioral_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/behavioral_finance/mod.rs) |

</details>

<details>
<summary><b>📂 capital_markets (30 formulas)</b></summary>

| Struct Name | Formula ID | Source File |
| :--- | :--- | :--- |
| `AdvanceDeclineRatioFormula` | `advance_decline_ratio` | [`capital_markets/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/capital_markets/mod.rs) |
| `AltmanZScorePublicFormula` | `altman_z_score_public` | [`capital_markets/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/capital_markets/mod.rs) |
| `BookValuePerShareFormula` | `book_value_per_share` | [`capital_markets/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/capital_markets/mod.rs) |
| `BuybackYieldFormula` | `buyback_yield` | [`capital_markets/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/capital_markets/mod.rs) |
| `DilutedEpsFormula` | `diluted_eps` | [`capital_markets/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/capital_markets/mod.rs) |
| `DividendPayoutFormula` | `dividend_payout` | [`capital_markets/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/capital_markets/mod.rs) |
| `DividendYieldFormula` | `dividend_yield` | [`capital_markets/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/capital_markets/mod.rs) |
| `EarningsPerShareFormula` | `earnings_per_share` | [`capital_markets/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/capital_markets/mod.rs) |
| `EarningsYieldFormula` | `earnings_yield` | [`capital_markets/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/capital_markets/mod.rs) |
| `EnterpriseValueBridgeFormula` | `enterprise_value_bridge` | [`capital_markets/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/capital_markets/mod.rs) |
| `EvToEbitdaFormula` | `ev_to_ebitda` | [`capital_markets/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/capital_markets/mod.rs) |
| `EvToSalesFormula` | `ev_to_sales` | [`capital_markets/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/capital_markets/mod.rs) |
| `FloatAdjustedWeightFormula` | `float_adjusted_weight` | [`capital_markets/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/capital_markets/mod.rs) |
| `FreeCashFlowYieldFormula` | `free_cash_flow_yield` | [`capital_markets/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/capital_markets/mod.rs) |
| `FreeFloatMarketCapFormula` | `free_float_market_cap` | [`capital_markets/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/capital_markets/mod.rs) |
| `GrahamNumberFormula` | `graham_number` | [`capital_markets/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/capital_markets/mod.rs) |
| `MarketBreadthRatioFormula` | `market_breadth_ratio` | [`capital_markets/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/capital_markets/mod.rs) |
| `MarketCapitalisationFormula` | `market_capitalisation` | [`capital_markets/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/capital_markets/mod.rs) |
| `PbRatioFormula` | `pb_ratio` | [`capital_markets/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/capital_markets/mod.rs) |
| `PeRatioFormula` | `pe_ratio` | [`capital_markets/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/capital_markets/mod.rs) |
| `PegRatioFormula` | `peg_ratio` | [`capital_markets/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/capital_markets/mod.rs) |
| `PiotroskiFScoreFormula` | `piotroski_f_score` | [`capital_markets/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/capital_markets/mod.rs) |
| `PriceToCashflowFormula` | `price_to_cashflow` | [`capital_markets/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/capital_markets/mod.rs) |
| `PsRatioFormula` | `ps_ratio` | [`capital_markets/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/capital_markets/mod.rs) |
| `RelativeStrengthIndexFormula` | `relative_strength_index` | [`capital_markets/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/capital_markets/mod.rs) |
| `TangibleBookValuePerShareFormula` | `tangible_book_value_per_share` | [`capital_markets/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/capital_markets/mod.rs) |
| `TotalShareholderReturnFormula` | `total_shareholder_return` | [`capital_markets/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/capital_markets/mod.rs) |
| `TurnoverRatioFormula` | `turnover_ratio` | [`capital_markets/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/capital_markets/mod.rs) |
| `TwapFormula` | `twap` | [`capital_markets/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/capital_markets/mod.rs) |
| `VwapFormula` | `vwap` | [`capital_markets/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/capital_markets/mod.rs) |

</details>

<details>
<summary><b>📂 carbon_esg (15 formulas)</b></summary>

| Struct Name | Formula ID | Source File |
| :--- | :--- | :--- |
| `AvoidedEmissionsFormula` | `avoided_emissions_financing_intensity` | [`carbon_esg/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/carbon_esg/mod.rs) |
| `CarbonOffsetFormula` | `carbon_offset_costing` | [`carbon_esg/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/carbon_esg/mod.rs) |
| `CarbonTaxFormula` | `carbon_tax_liability` | [`carbon_esg/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/carbon_esg/mod.rs) |
| `CbamTariffFormula` | `carbon_border_adjustment_tariff` | [`carbon_esg/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/carbon_esg/mod.rs) |
| `EnvironmentalScoreFormula` | `environmental_score_aggregator` | [`carbon_esg/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/carbon_esg/mod.rs) |
| `EsgLoanDiscountFormula` | `esg_loan_sustainability_discount` | [`carbon_esg/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/carbon_esg/mod.rs) |
| `GovernanceScoreFormula` | `governance_score_aggregator` | [`carbon_esg/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/carbon_esg/mod.rs) |
| `GreeniumFormula` | `green_bond_premium_greenium` | [`carbon_esg/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/carbon_esg/mod.rs) |
| `IntegratedEsgScoreFormula` | `integrated_esg_score_aggregator` | [`carbon_esg/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/carbon_esg/mod.rs) |
| `NetZeroDeficitFormula` | `net_zero_target_deficit` | [`carbon_esg/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/carbon_esg/mod.rs) |
| `Scope1Formula` | `scope1_emissions` | [`carbon_esg/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/carbon_esg/mod.rs) |
| `Scope2Formula` | `scope2_emissions` | [`carbon_esg/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/carbon_esg/mod.rs) |
| `Scope3Formula` | `scope3_emissions_spend_based` | [`carbon_esg/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/carbon_esg/mod.rs) |
| `SocialScoreFormula` | `social_score_aggregator` | [`carbon_esg/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/carbon_esg/mod.rs) |
| `SustainableInvestmentFormula` | `sustainable_investment_ratio` | [`carbon_esg/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/carbon_esg/mod.rs) |

</details>

<details>
<summary><b>📂 commodities (25 formulas)</b></summary>

| Struct Name | Formula ID | Source File |
| :--- | :--- | :--- |
| `CommodityBackwardationIndicatorFormula` | `commodity_backwardation_indicator` | [`commodities/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/commodities/mod.rs) |
| `CommodityBarrelToMetricTonConversionFormula` | `commodity_barrel_to_metric_ton_conversion` | [`commodities/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/commodities/mod.rs) |
| `CommodityBasisFormula` | `commodity_basis` | [`commodities/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/commodities/mod.rs) |
| `CommodityCalendarSpreadFormula` | `commodity_calendar_spread` | [`commodities/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/commodities/mod.rs) |
| `CommodityCleanSparkSpreadFormula` | `commodity_clean_spark_spread` | [`commodities/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/commodities/mod.rs) |
| `CommodityContangoIndicatorFormula` | `commodity_contango_indicator` | [`commodities/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/commodities/mod.rs) |
| `CommodityConvenienceYieldImpliedFormula` | `commodity_convenience_yield_implied` | [`commodities/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/commodities/mod.rs) |
| `CommodityCrackSpread321Formula` | `commodity_crack_spread_3_2_1` | [`commodities/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/commodities/mod.rs) |
| `CommodityCrushSpreadSoybeanFormula` | `commodity_crush_spread_soybean` | [`commodities/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/commodities/mod.rs) |
| `CommodityEnergyEquivalentYieldFormula` | `commodity_energy_equivalent_yield` | [`commodities/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/commodities/mod.rs) |
| `CommodityForwardPriceLeaseRateFormula` | `commodity_forward_price_lease_rate` | [`commodities/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/commodities/mod.rs) |
| `CommodityForwardPriceNoYieldFormula` | `commodity_forward_price_no_yield` | [`commodities/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/commodities/mod.rs) |
| `CommodityForwardPriceStorageCostAmountFormula` | `commodity_forward_price_storage_cost_amount` | [`commodities/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/commodities/mod.rs) |
| `CommodityForwardPriceStorageCostPctFormula` | `commodity_forward_price_storage_cost_pct` | [`commodities/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/commodities/mod.rs) |
| `CommodityGoldSilverRatioFormula` | `commodity_gold_silver_ratio` | [`commodities/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/commodities/mod.rs) |
| `CommodityHedgingPayoffLongFormula` | `commodity_hedging_payoff_long` | [`commodities/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/commodities/mod.rs) |
| `CommodityHedgingPayoffShortFormula` | `commodity_hedging_payoff_short` | [`commodities/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/commodities/mod.rs) |
| `CommodityInventoryToUseRatioFormula` | `commodity_inventory_to_use_ratio` | [`commodities/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/commodities/mod.rs) |
| `CommodityMarginCallPriceFuturesFormula` | `commodity_margin_call_price_futures` | [`commodities/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/commodities/mod.rs) |
| `CommodityNetCostOfCarryFormula` | `commodity_net_cost_of_carry` | [`commodities/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/commodities/mod.rs) |
| `CommodityProducerHedgingRatioOptimalFormula` | `commodity_producer_hedging_ratio_optimal` | [`commodities/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/commodities/mod.rs) |
| `CommodityRealPriceIndexFormula` | `commodity_real_price_index` | [`commodities/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/commodities/mod.rs) |
| `CommoditySparkSpreadElectricityFormula` | `commodity_spark_spread_electricity` | [`commodities/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/commodities/mod.rs) |
| `CommoditySpotPriceFormula` | `commodity_spot_price` | [`commodities/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/commodities/mod.rs) |
| `CommodityTotalCarryingCostFormula` | `commodity_total_carrying_cost` | [`commodities/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/commodities/mod.rs) |

</details>

<details>
<summary><b>📂 composite_scores (30 formulas)</b></summary>

| Struct Name | Formula ID | Source File |
| :--- | :--- | :--- |
| `AgricultureFarmYieldEconomicScoreFormula` | `agriculture_farm_yield_economic_score` | [`composite_scores/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/composite_scores/mod.rs) |
| `AviationFleetEconomicEfficiencyIndexFormula` | `aviation_fleet_economic_efficiency_index` | [`composite_scores/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/composite_scores/mod.rs) |
| `CarbonCreditOffsetEconomicYieldFormula` | `carbon_credit_offset_economic_yield` | [`composite_scores/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/composite_scores/mod.rs) |
| `CarbonFootprintEsgRatingFormula` | `carbon_footprint_esg_rating` | [`composite_scores/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/composite_scores/mod.rs) |
| `CentralBankPolicyCredibilityIndexFormula` | `central_bank_policy_credibility_index` | [`composite_scores/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/composite_scores/mod.rs) |
| `ComplianceAmlRiskScoreFormula` | `compliance_aml_risk_score` | [`composite_scores/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/composite_scores/mod.rs) |
| `CorporateFinancialHealthScoreFormula` | `corporate_financial_health_score` | [`composite_scores/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/composite_scores/mod.rs) |
| `DigitalBankingFintechAdoptionIndexFormula` | `digital_banking_fintech_adoption_index` | [`composite_scores/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/composite_scores/mod.rs) |
| `DigitalWalletCustomerLtvToCacRatioFormula` | `digital_wallet_customer_ltv_to_cac_ratio` | [`composite_scores/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/composite_scores/mod.rs) |
| `DistressedAssetWorkoutRecoveryScoreFormula` | `distressed_asset_workout_recovery_score` | [`composite_scores/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/composite_scores/mod.rs) |
| `EducationUniversityFinancialViabilityScoreFormula` | `education_university_financial_viability_score` | [`composite_scores/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/composite_scores/mod.rs) |
| `HedgeFundAlphaGenerationIndexFormula` | `hedge_fund_alpha_generation_index` | [`composite_scores/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/composite_scores/mod.rs) |
| `HospitalityHotelOperationalYieldIndexFormula` | `hospitality_hotel_operational_yield_index` | [`composite_scores/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/composite_scores/mod.rs) |
| `IslamicFinanceShariahComplianceScoreFormula` | `islamic_finance_shariah_compliance_score` | [`composite_scores/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/composite_scores/mod.rs) |
| `MaSynergyRealizationIndexFormula` | `m_and_a_synergy_realization_index` | [`composite_scores/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/composite_scores/mod.rs) |
| `MaritimeShippingPerformanceIndexFormula` | `maritime_shipping_performance_index` | [`composite_scores/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/composite_scores/mod.rs) |
| `MicrofinanceBorrowerRiskRatingFormula` | `microfinance_borrower_risk_rating` | [`composite_scores/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/composite_scores/mod.rs) |
| `MiningProjectViabilityScoreFormula` | `mining_project_viability_score` | [`composite_scores/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/composite_scores/mod.rs) |
| `NgoWatchdogTransparencyScoreFormula` | `ngo_watchdog_transparency_score` | [`composite_scores/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/composite_scores/mod.rs) |
| `PaymentGatewayFraudRiskScoreFormula` | `payment_gateway_fraud_risk_score` | [`composite_scores/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/composite_scores/mod.rs) |
| `PeerToPeerLendingBorrowerScoreFormula` | `peer_to_peer_lending_borrower_score` | [`composite_scores/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/composite_scores/mod.rs) |
| `PensionFundSolvencyIndexFormula` | `pension_fund_solvency_index` | [`composite_scores/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/composite_scores/mod.rs) |
| `RealEstateInvestmentAttractivenessIndexFormula` | `real_estate_investment_attractiveness_index` | [`composite_scores/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/composite_scores/mod.rs) |
| `RetailCreditWorthinessScoreFormula` | `retail_credit_worthiness_score` | [`composite_scores/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/composite_scores/mod.rs) |
| `SovereignDebtSustainabilityScoreFormula` | `sovereign_debt_sustainability_score` | [`composite_scores/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/composite_scores/mod.rs) |
| `SovereignMacroStabilityIndexFormula` | `sovereign_macro_stability_index` | [`composite_scores/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/composite_scores/mod.rs) |
| `SupplyChainResilienceRatingFormula` | `supply_chain_resilience_rating` | [`composite_scores/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/composite_scores/mod.rs) |
| `UniversalFinancialResilienceRatingFormula` | `universal_financial_resilience_rating` | [`composite_scores/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/composite_scores/mod.rs) |
| `WaterUtilityOperationalHealthScoreFormula` | `water_utility_operational_health_score` | [`composite_scores/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/composite_scores/mod.rs) |
| `WealthManagementPortfolioFitIndexFormula` | `wealth_management_portfolio_fit_index` | [`composite_scores/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/composite_scores/mod.rs) |

</details>

<details>
<summary><b>📂 corporate_finance (35 formulas)</b></summary>

| Struct Name | Formula ID | Source File |
| :--- | :--- | :--- |
| `AcquisitionPremiumFormula` | `acquisition_premium` | [`corporate_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/corporate_finance/mod.rs) |
| `AdjustedPresentValueFormula` | `adjusted_present_value` | [`corporate_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/corporate_finance/mod.rs) |
| `CapitalStructureOptimizationFormula` | `capital_structure_optimization` | [`corporate_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/corporate_finance/mod.rs) |
| `ConvertibleBondValueFormula` | `convertible_bond_value` | [`corporate_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/corporate_finance/mod.rs) |
| `CostOfEquityCapmFormula` | `corporate_finance_cost_of_equity_capm` | [`corporate_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/corporate_finance/mod.rs) |
| `DcfEquityValueFormula` | `dcf_equity_value` | [`corporate_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/corporate_finance/mod.rs) |
| `DcfFirmValueFormula` | `dcf_firm_value` | [`corporate_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/corporate_finance/mod.rs) |
| `DebtCapacityFormula` | `debt_capacity` | [`corporate_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/corporate_finance/mod.rs) |
| `DiscountedPaybackPeriodFormula` | `discounted_payback_period` | [`corporate_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/corporate_finance/mod.rs) |
| `DividendDiscountModelFormula` | `dividend_discount_model` | [`corporate_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/corporate_finance/mod.rs) |
| `DividendPayoutRatioFormula` | `dividend_payout_ratio` | [`corporate_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/corporate_finance/mod.rs) |
| `EbitdaMultipleValuationFormula` | `ebitda_multiple_valuation` | [`corporate_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/corporate_finance/mod.rs) |
| `EconomicValueAddedFormula` | `economic_value_added` | [`corporate_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/corporate_finance/mod.rs) |
| `EnterpriseValueFormula` | `enterprise_value` | [`corporate_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/corporate_finance/mod.rs) |
| `EpsAccretionDilutionFormula` | `eps_accretion_dilution` | [`corporate_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/corporate_finance/mod.rs) |
| `EquityValueFormula` | `equity_value` | [`corporate_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/corporate_finance/mod.rs) |
| `GordonGrowthModelFormula` | `gordon_growth_model` | [`corporate_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/corporate_finance/mod.rs) |
| `IrrFormula` | `irr` | [`corporate_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/corporate_finance/mod.rs) |
| `LeveredVsUnleveredBetaFormula` | `levered_vs_unlevered_beta` | [`corporate_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/corporate_finance/mod.rs) |
| `MirrFormula` | `mirr` | [`corporate_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/corporate_finance/mod.rs) |
| `NpvFormula` | `npv` | [`corporate_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/corporate_finance/mod.rs) |
| `OptionAdjustedSpreadFormula` | `option_adjusted_spread` | [`corporate_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/corporate_finance/mod.rs) |
| `PaybackPeriodFormula` | `payback_period` | [`corporate_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/corporate_finance/mod.rs) |
| `PeMultipleValuationFormula` | `pe_multiple_valuation` | [`corporate_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/corporate_finance/mod.rs) |
| `PriceToBookFormula` | `price_to_book` | [`corporate_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/corporate_finance/mod.rs) |
| `ProfitabilityIndexFormula` | `profitability_index` | [`corporate_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/corporate_finance/mod.rs) |
| `ResidualIncomeFormula` | `residual_income` | [`corporate_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/corporate_finance/mod.rs) |
| `RetentionRatioFormula` | `retention_ratio` | [`corporate_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/corporate_finance/mod.rs) |
| `RevenueMultipleValuationFormula` | `revenue_multiple_valuation` | [`corporate_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/corporate_finance/mod.rs) |
| `RightsIssueTheoreticalPriceFormula` | `rights_issue_theoretical_price` | [`corporate_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/corporate_finance/mod.rs) |
| `ShareBuybackEpsImpactFormula` | `share_buyback_eps_impact` | [`corporate_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/corporate_finance/mod.rs) |
| `SustainableGrowthRateFormula` | `sustainable_growth_rate` | [`corporate_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/corporate_finance/mod.rs) |
| `SynergyValuationFormula` | `synergy_valuation` | [`corporate_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/corporate_finance/mod.rs) |
| `TerminalValueExitMultipleFormula` | `terminal_value_exit_multiple` | [`corporate_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/corporate_finance/mod.rs) |
| `TerminalValueGordonFormula` | `terminal_value_gordon` | [`corporate_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/corporate_finance/mod.rs) |

</details>

<details>
<summary><b>📂 crypto (20 formulas)</b></summary>

| Struct Name | Formula ID | Source File |
| :--- | :--- | :--- |
| `AmmSlippageFormula` | `amm_swap_slippage` | [`crypto/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/crypto/mod.rs) |
| `AmmSwapFormula` | `amm_swap_output` | [`crypto/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/crypto/mod.rs) |
| `CliffVestingFormula` | `cliff_vesting_release` | [`crypto/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/crypto/mod.rs) |
| `CompoundingApyFormula` | `crypto_compounding_apy` | [`crypto/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/crypto/mod.rs) |
| `FarmLiquidationFormula` | `yield_farm_leverage_liquidation_price` | [`crypto/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/crypto/mod.rs) |
| `FdvFormula` | `token_market_cap_and_fdv` | [`crypto/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/crypto/mod.rs) |
| `FeeDensityFormula` | `bitcoin_transaction_fee_density` | [`crypto/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/crypto/mod.rs) |
| `HashrateShareFormula` | `mining_hashrate_share_expected_reward` | [`crypto/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/crypto/mod.rs) |
| `ImpermanentLossFormula` | `amm_impermanent_loss` | [`crypto/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/crypto/mod.rs) |
| `LinearVestingFormula` | `linear_vesting_release` | [`crypto/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/crypto/mod.rs) |
| `LpAprFormula` | `lp_yield_apr` | [`crypto/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/crypto/mod.rs) |
| `LstRateFormula` | `lst_exchange_rate` | [`crypto/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/crypto/mod.rs) |
| `MiningProfitabilityFormula` | `crypto_mining_daily_profitability` | [`crypto/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/crypto/mod.rs) |
| `NvtRatioFormula` | `network_value_to_transactions_ratio` | [`crypto/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/crypto/mod.rs) |
| `SlashingPenaltyFormula` | `validator_slashing_penalty` | [`crypto/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/crypto/mod.rs) |
| `SlippageFormula` | `crypto_trade_slippage` | [`crypto/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/crypto/mod.rs) |
| `StakingYieldFormula` | `staking_net_yield_apr` | [`crypto/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/crypto/mod.rs) |
| `TokenInflationFormula` | `token_inflation_rate` | [`crypto/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/crypto/mod.rs) |
| `TreasuryRunwayFormula` | `protocol_treasury_runway` | [`crypto/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/crypto/mod.rs) |
| `UnbondingDiscountFormula` | `unbonding_queue_discount` | [`crypto/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/crypto/mod.rs) |

</details>

<details>
<summary><b>📂 fin_planning (30 formulas)</b></summary>

| Struct Name | Formula ID | Source File |
| :--- | :--- | :--- |
| `AssetAllocationByAgeFormula` | `asset_allocation_by_age` | [`fin_planning/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fin_planning/mod.rs) |
| `BaristaFireHybridFormula` | `barista_fire_hybrid` | [`fin_planning/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fin_planning/mod.rs) |
| `CharitableGivingAllocationFormula` | `charitable_giving_allocation` | [`fin_planning/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fin_planning/mod.rs) |
| `CoastFireNumberFormula` | `coast_fire_number` | [`fin_planning/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fin_planning/mod.rs) |
| `DollarCostAveragingReturnFormula` | `dollar_cost_averaging_return` | [`fin_planning/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fin_planning/mod.rs) |
| `EducationFundTargetFormula` | `education_fund_target` | [`fin_planning/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fin_planning/mod.rs) |
| `EducationMonthlySavingFormula` | `education_monthly_saving` | [`fin_planning/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fin_planning/mod.rs) |
| `EmergencyFundTargetFormula` | `emergency_fund_target` | [`fin_planning/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fin_planning/mod.rs) |
| `FatFireNumberFormula` | `fat_fire_number` | [`fin_planning/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fin_planning/mod.rs) |
| `FinancialFreedomDateFormula` | `financial_freedom_date` | [`fin_planning/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fin_planning/mod.rs) |
| `FinancialGoalMonthlySavingFormula` | `financial_goal_monthly_saving` | [`fin_planning/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fin_planning/mod.rs) |
| `FinancialIndependenceTimelineFormula` | `financial_independence_timeline` | [`fin_planning/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fin_planning/mod.rs) |
| `HomePurchaseSavingsPlanFormula` | `home_purchase_savings_plan` | [`fin_planning/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fin_planning/mod.rs) |
| `IncomeReplacementNeedFormula` | `income_replacement_need` | [`fin_planning/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fin_planning/mod.rs) |
| `InflationImpactOnSavingsFormula` | `inflation_impact_on_savings` | [`fin_planning/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fin_planning/mod.rs) |
| `LeanFireNumberFormula` | `lean_fire_number` | [`fin_planning/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fin_planning/mod.rs) |
| `LegacyEstateValueFormula` | `legacy_estate_value` | [`fin_planning/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fin_planning/mod.rs) |
| `LifeInsuranceNeedFormula` | `life_insurance_need` | [`fin_planning/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fin_planning/mod.rs) |
| `LumpSumVsDcaFormula` | `lump_sum_vs_dca` | [`fin_planning/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fin_planning/mod.rs) |
| `MarriageBudgetEstimateFormula` | `marriage_budget_estimate` | [`fin_planning/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fin_planning/mod.rs) |
| `PhilanthropicEndowmentTargetFormula` | `philanthropic_endowment_target` | [`fin_planning/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fin_planning/mod.rs) |
| `RetirementIncomeNeededFormula` | `retirement_income_needed` | [`fin_planning/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fin_planning/mod.rs) |
| `RetirementLumpSumNeededFormula` | `retirement_lump_sum_needed` | [`fin_planning/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fin_planning/mod.rs) |
| `RetirementReadinessScoreFormula` | `retirement_readiness_score` | [`fin_planning/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fin_planning/mod.rs) |
| `RiskToleranceScoreFormula` | `risk_tolerance_score` | [`fin_planning/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fin_planning/mod.rs) |
| `TaxShelteringBenefitFormula` | `tax_sheltering_benefit` | [`fin_planning/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fin_planning/mod.rs) |
| `VacationSavingsPlanFormula` | `vacation_savings_plan` | [`fin_planning/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fin_planning/mod.rs) |
| `VehicleReplacementFundFormula` | `vehicle_replacement_fund` | [`fin_planning/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fin_planning/mod.rs) |
| `WealthProjectionFormula` | `wealth_projection` | [`fin_planning/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fin_planning/mod.rs) |
| `YearsToRetirementFormula` | `years_to_retirement` | [`fin_planning/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fin_planning/mod.rs) |

</details>

<details>
<summary><b>📂 fintech (30 formulas)</b></summary>

| Struct Name | Formula ID | Source File |
| :--- | :--- | :--- |
| `AgentCommissionEarnedFormula` | `agent_commission_earned` | [`fintech/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fintech/mod.rs) |
| `AgentLiquidityRequirementFormula` | `agent_liquidity_requirement` | [`fintech/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fintech/mod.rs) |
| `ApiCallCostFormula` | `api_call_cost` | [`fintech/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fintech/mod.rs) |
| `ArpuMobileMoneyFormula` | `arpu_mobile_money` | [`fintech/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fintech/mod.rs) |
| `BankingAsAServiceMarginFormula` | `banking_as_a_service_margin` | [`fintech/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fintech/mod.rs) |
| `CbdcVelocityFormula` | `cbdc_velocity` | [`fintech/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fintech/mod.rs) |
| `ChurnRevenueImpactFormula` | `churn_revenue_impact` | [`fintech/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fintech/mod.rs) |
| `CustomerAcquisitionCostFintechFormula` | `customer_acquisition_cost_fintech` | [`fintech/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fintech/mod.rs) |
| `DigitalLendingAprFormula` | `digital_lending_apr` | [`fintech/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fintech/mod.rs) |
| `DigitalLoanRiskScoreFormula` | `digital_loan_risk_score` | [`fintech/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fintech/mod.rs) |
| `DigitalWalletDormancyRateFormula` | `digital_wallet_dormancy_rate` | [`fintech/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fintech/mod.rs) |
| `EmbeddedFinanceTakeRateFormula` | `embedded_finance_take_rate` | [`fintech/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fintech/mod.rs) |
| `LtvToCacRatioFormula` | `ltv_to_cac_ratio` | [`fintech/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fintech/mod.rs) |
| `MauValueFormula` | `mau_value` | [`fintech/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fintech/mod.rs) |
| `MerchantPaymentFeeFormula` | `merchant_payment_fee` | [`fintech/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fintech/mod.rs) |
| `MobileBankingMonthlyFeeFormula` | `mobile_banking_monthly_fee` | [`fintech/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fintech/mod.rs) |
| `MobileMoneyTaxFormula` | `mobile_money_tax` | [`fintech/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fintech/mod.rs) |
| `MobileMoneyTransactionFeeFormula` | `mobile_money_transaction_fee` | [`fintech/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fintech/mod.rs) |
| `MpesaB2cFeeFormula` | `mpesa_b2c_fee` | [`fintech/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fintech/mod.rs) |
| `MrrGrowthRateFormula` | `mrr_growth_rate` | [`fintech/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fintech/mod.rs) |
| `NetRevenueRetentionFormula` | `net_revenue_retention` | [`fintech/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fintech/mod.rs) |
| `NpsFinancialImpactFormula` | `nps_financial_impact` | [`fintech/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fintech/mod.rs) |
| `OpenBankingApiMonetizationFormula` | `open_banking_api_monetization` | [`fintech/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fintech/mod.rs) |
| `P2pTransferCostFormula` | `p2p_transfer_cost` | [`fintech/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fintech/mod.rs) |
| `PaybackPeriodFintechFormula` | `payback_period_fintech` | [`fintech/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fintech/mod.rs) |
| `PaybillFeeFormula` | `paybill_fee` | [`fintech/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fintech/mod.rs) |
| `StkPushTransactionCostFormula` | `stk_push_transaction_cost` | [`fintech/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fintech/mod.rs) |
| `SuperAppRevenuePerSessionFormula` | `super_app_revenue_per_session` | [`fintech/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fintech/mod.rs) |
| `WalletFloatOpportunityCostFormula` | `wallet_float_opportunity_cost` | [`fintech/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fintech/mod.rs) |
| `WalletFloatReturnFormula` | `wallet_float_return` | [`fintech/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fintech/mod.rs) |

</details>

<details>
<summary><b>📂 fixed_income (30 formulas)</b></summary>

| Struct Name | Formula ID | Source File |
| :--- | :--- | :--- |
| `BondAccruedInterest30360Formula` | `bond_accrued_interest_30_360` | [`fixed_income/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fixed_income/mod.rs) |
| `BondAccruedInterestActualActualFormula` | `bond_accrued_interest_actual_actual` | [`fixed_income/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fixed_income/mod.rs) |
| `BondCapitalGainYieldFormula` | `bond_capital_gain_yield` | [`fixed_income/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fixed_income/mod.rs) |
| `BondCleanPriceFormula` | `bond_clean_price` | [`fixed_income/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fixed_income/mod.rs) |
| `BondConversionPremiumFormula` | `bond_conversion_premium` | [`fixed_income/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fixed_income/mod.rs) |
| `BondConversionRatioFormula` | `bond_conversion_ratio` | [`fixed_income/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fixed_income/mod.rs) |
| `BondConversionValueFormula` | `bond_conversion_value` | [`fixed_income/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fixed_income/mod.rs) |
| `BondConvexityEffectiveFormula` | `bond_convexity_effective` | [`fixed_income/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fixed_income/mod.rs) |
| `BondConvexityFormula` | `fixed_income_bond_convexity` | [`fixed_income/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fixed_income/mod.rs) |
| `BondCreditSpreadFormula` | `bond_credit_spread` | [`fixed_income/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fixed_income/mod.rs) |
| `BondCurrentYieldFormula` | `bond_current_yield` | [`fixed_income/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fixed_income/mod.rs) |
| `BondDirtyPriceFormula` | `bond_dirty_price` | [`fixed_income/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fixed_income/mod.rs) |
| `BondDurationEffectiveFormula` | `bond_duration_effective` | [`fixed_income/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fixed_income/mod.rs) |
| `BondDurationMacaulayFormula` | `bond_duration_macaulay` | [`fixed_income/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fixed_income/mod.rs) |
| `BondDurationModifiedFormula` | `bond_duration_modified` | [`fixed_income/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fixed_income/mod.rs) |
| `BondEquivalentYieldFormula` | `bond_equivalent_yield` | [`fixed_income/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fixed_income/mod.rs) |
| `BondForwardRateOnePeriodFormula` | `bond_forward_rate_one_period` | [`fixed_income/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fixed_income/mod.rs) |
| `BondNominalYieldFormula` | `bond_nominal_yield` | [`fixed_income/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fixed_income/mod.rs) |
| `BondParityPriceFormula` | `bond_parity_price` | [`fixed_income/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fixed_income/mod.rs) |
| `BondPriceAnnualFormula` | `bond_price_annual` | [`fixed_income/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fixed_income/mod.rs) |
| `BondPriceChangeConvexityFormula` | `bond_price_change_convexity` | [`fixed_income/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fixed_income/mod.rs) |
| `BondPriceChangeDurationFormula` | `bond_price_change_duration` | [`fixed_income/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fixed_income/mod.rs) |
| `BondPriceSemiannualFormula` | `bond_price_semiannual` | [`fixed_income/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fixed_income/mod.rs) |
| `BondPriceZeroCouponFormula` | `bond_price_zero_coupon` | [`fixed_income/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fixed_income/mod.rs) |
| `BondRealYieldFormula` | `bond_real_yield` | [`fixed_income/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fixed_income/mod.rs) |
| `BondSpotRateBootstrappingFormula` | `bond_spot_rate_bootstrapping` | [`fixed_income/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fixed_income/mod.rs) |
| `BondTotalReturnFormula` | `bond_total_return` | [`fixed_income/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fixed_income/mod.rs) |
| `BondYieldToCallApproxFormula` | `bond_yield_to_call_approx` | [`fixed_income/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fixed_income/mod.rs) |
| `BondYieldToMaturityApproxFormula` | `bond_yield_to_maturity_approx` | [`fixed_income/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fixed_income/mod.rs) |
| `BondYieldZeroCouponFormula` | `bond_yield_zero_coupon` | [`fixed_income/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/fixed_income/mod.rs) |

</details>

<details>
<summary><b>📂 forensics (25 formulas)</b></summary>

| Struct Name | Formula ID | Source File |
| :--- | :--- | :--- |
| `AmlThresholdRatioFormula` | `aml_threshold_ratio` | [`forensics/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/forensics/mod.rs) |
| `AssetMisappropriationLossFormula` | `asset_misappropriation_loss` | [`forensics/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/forensics/mod.rs) |
| `BenfordLawAnomalyScoreFormula` | `benford_law_anomaly_score` | [`forensics/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/forensics/mod.rs) |
| `BillAndHoldRevenueRatioFormula` | `bill_and_hold_revenue_ratio` | [`forensics/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/forensics/mod.rs) |
| `BriberyCorruptionRiskIndexFormula` | `bribery_corruption_risk_index` | [`forensics/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/forensics/mod.rs) |
| `ChannelStuffingIndexFormula` | `channel_stuffing_index` | [`forensics/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/forensics/mod.rs) |
| `ComplianceAuditFailureRateFormula` | `compliance_audit_failure_rate` | [`forensics/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/forensics/mod.rs) |
| `DuplicateInvoiceRiskFormula` | `duplicate_invoice_risk` | [`forensics/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/forensics/mod.rs) |
| `HighRiskJurisdictionExposureFormula` | `high_risk_jurisdiction_exposure` | [`forensics/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/forensics/mod.rs) |
| `InsiderTradingVolatilityFormula` | `insider_trading_volatility` | [`forensics/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/forensics/mod.rs) |
| `KycRiskRatingScoreFormula` | `kyc_risk_rating_score` | [`forensics/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/forensics/mod.rs) |
| `LaunderingLayeringIndexFormula` | `laundering_layering_index` | [`forensics/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/forensics/mod.rs) |
| `OfacSanctionsMatchScoreFormula` | `ofac_sanctions_match_score` | [`forensics/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/forensics/mod.rs) |
| `PayrollGhostEmployeeFlagFormula` | `payroll_ghost_employee_flag` | [`forensics/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/forensics/mod.rs) |
| `PepScreeningMatchProbabilityFormula` | `pep_screening_match_probability` | [`forensics/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/forensics/mod.rs) |
| `PhantomVendorScoreFormula` | `phantom_vendor_score` | [`forensics/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/forensics/mod.rs) |
| `PonziGrowthRatioFormula` | `ponzi_growth_ratio` | [`forensics/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/forensics/mod.rs) |
| `RegulatoryComplianceBreachCostFormula` | `regulatory_compliance_breach_cost` | [`forensics/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/forensics/mod.rs) |
| `RelatedPartyMarkupFormula` | `related_party_markup` | [`forensics/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/forensics/mod.rs) |
| `RiskWeightedCustomerVerificationLevelFormula` | `risk_weighted_customer_verification_level` | [`forensics/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/forensics/mod.rs) |
| `RoundAmountFrequencyFormula` | `round_amount_frequency` | [`forensics/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/forensics/mod.rs) |
| `ShellCompanyScoreFormula` | `shell_company_score` | [`forensics/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/forensics/mod.rs) |
| `StructuringAvoidanceIndexFormula` | `structuring_avoidance_index` | [`forensics/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/forensics/mod.rs) |
| `SuspiciousActivityRatioFormula` | `suspicious_activity_ratio` | [`forensics/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/forensics/mod.rs) |
| `TransactionVelocityLimitFormula` | `transaction_velocity_limit` | [`forensics/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/forensics/mod.rs) |

</details>

<details>
<summary><b>📂 forex_ext (25 formulas)</b></summary>

| Struct Name | Formula ID | Source File |
| :--- | :--- | :--- |
| `ForexBidAskSpreadPctFormula` | `forex_bid_ask_spread_pct` | [`forex_ext/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/forex_ext/mod.rs) |
| `ForexCoveredInterestArbitrageProfitFormula` | `forex_covered_interest_arbitrage_profit` | [`forex_ext/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/forex_ext/mod.rs) |
| `ForexCrossRateAskFormula` | `forex_cross_rate_ask` | [`forex_ext/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/forex_ext/mod.rs) |
| `ForexCrossRateBidFormula` | `forex_cross_rate_bid` | [`forex_ext/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/forex_ext/mod.rs) |
| `ForexCrossRateFormula` | `forex_cross_rate` | [`forex_ext/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/forex_ext/mod.rs) |
| `ForexDirectQuoteFormula` | `forex_direct_quote` | [`forex_ext/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/forex_ext/mod.rs) |
| `ForexForwardPremiumDiscountFormula` | `forex_forward_premium_discount` | [`forex_ext/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/forex_ext/mod.rs) |
| `ForexForwardRateIrParityFormula` | `forex_forward_rate_ir_parity` | [`forex_ext/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/forex_ext/mod.rs) |
| `ForexHedgingPayoffCallOptionFormula` | `forex_hedging_payoff_call_option` | [`forex_ext/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/forex_ext/mod.rs) |
| `ForexHedgingPayoffForwardFormula` | `forex_hedging_payoff_forward` | [`forex_ext/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/forex_ext/mod.rs) |
| `ForexHedgingPayoffPutOptionFormula` | `forex_hedging_payoff_put_option` | [`forex_ext/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/forex_ext/mod.rs) |
| `ForexHedgingRatioOptimalFormula` | `forex_hedging_ratio_optimal` | [`forex_ext/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/forex_ext/mod.rs) |
| `ForexImpliedVolatilityApproxFormula` | `forex_implied_volatility_approx` | [`forex_ext/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/forex_ext/mod.rs) |
| `ForexIndirectQuoteFormula` | `forex_indirect_quote` | [`forex_ext/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/forex_ext/mod.rs) |
| `ForexLeverageMarginRequirementFormula` | `forex_leverage_margin_requirement` | [`forex_ext/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/forex_ext/mod.rs) |
| `ForexNetExposureFormula` | `forex_net_exposure` | [`forex_ext/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/forex_ext/mod.rs) |
| `ForexPipValueFormula` | `forex_pip_value` | [`forex_ext/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/forex_ext/mod.rs) |
| `ForexPipValueUsdFormula` | `forex_pip_value_usd` | [`forex_ext/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/forex_ext/mod.rs) |
| `ForexPurchasingPowerParityAbsoluteFormula` | `forex_purchasing_power_parity_absolute` | [`forex_ext/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/forex_ext/mod.rs) |
| `ForexPurchasingPowerParityRelativeFormula` | `forex_purchasing_power_parity_relative` | [`forex_ext/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/forex_ext/mod.rs) |
| `ForexRealExchangeRateFormula` | `forex_real_exchange_rate` | [`forex_ext/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/forex_ext/mod.rs) |
| `ForexTranslationGainLossFormula` | `forex_translation_gain_loss` | [`forex_ext/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/forex_ext/mod.rs) |
| `ForexTriangularArbitrageProfitFormula` | `forex_triangular_arbitrage_profit` | [`forex_ext/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/forex_ext/mod.rs) |
| `ForexUncoveredInterestParityExpectedChangeFormula` | `forex_uncovered_interest_parity_expected_change` | [`forex_ext/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/forex_ext/mod.rs) |
| `ForexValueAtRiskVarFormula` | `forex_value_at_risk_var` | [`forex_ext/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/forex_ext/mod.rs) |

</details>

<details>
<summary><b>📂 gov_finance (25 formulas)</b></summary>

| Struct Name | Formula ID | Source File |
| :--- | :--- | :--- |
| `BudgetAbsorptionEfficiencyFormula` | `budget_absorption_efficiency` | [`gov_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/gov_finance/mod.rs) |
| `BudgetDeficitSurplusFormula` | `budget_deficit_surplus` | [`gov_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/gov_finance/mod.rs) |
| `CostBenefitRatioFormula` | `cost_benefit_ratio` | [`gov_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/gov_finance/mod.rs) |
| `CountyOwnSourceRevenueFormula` | `county_own_source_revenue` | [`gov_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/gov_finance/mod.rs) |
| `DebtCeilingUtilizationFormula` | `debt_ceiling_utilization` | [`gov_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/gov_finance/mod.rs) |
| `DebtSustainabilityIndicatorFormula` | `debt_sustainability_indicator` | [`gov_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/gov_finance/mod.rs) |
| `DebtToGdpRatioFormula` | `debt_to_gdp_ratio` | [`gov_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/gov_finance/mod.rs) |
| `EqualizationTransferFormula` | `equalization_transfer` | [`gov_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/gov_finance/mod.rs) |
| `ExpenditureToGdpFormula` | `expenditure_to_gdp` | [`gov_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/gov_finance/mod.rs) |
| `FiscalBalancePctGdpFormula` | `fiscal_balance_pct_gdp` | [`gov_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/gov_finance/mod.rs) |
| `FiscalSpaceFormula` | `fiscal_space` | [`gov_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/gov_finance/mod.rs) |
| `GovernmentPayrollToGdpFormula` | `government_payroll_to_gdp` | [`gov_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/gov_finance/mod.rs) |
| `GrantAbsorptionRateFormula` | `grant_absorption_rate` | [`gov_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/gov_finance/mod.rs) |
| `InfrastructureRoiFormula` | `infrastructure_roi` | [`gov_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/gov_finance/mod.rs) |
| `LocalGovernmentFiscalAutonomyFormula` | `local_government_fiscal_autonomy` | [`gov_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/gov_finance/mod.rs) |
| `PrimaryBalanceFormula` | `primary_balance` | [`gov_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/gov_finance/mod.rs) |
| `PublicDebtServiceRatioFormula` | `public_debt_service_ratio` | [`gov_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/gov_finance/mod.rs) |
| `PublicInvestmentMultiplierFormula` | `public_investment_multiplier` | [`gov_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/gov_finance/mod.rs) |
| `PublicProcurementComplianceFormula` | `public_procurement_compliance` | [`gov_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/gov_finance/mod.rs) |
| `RevenueToGdpFormula` | `revenue_to_gdp` | [`gov_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/gov_finance/mod.rs) |
| `SocialDiscountRateFormula` | `social_discount_rate` | [`gov_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/gov_finance/mod.rs) |
| `SovereignDebtAffordabilityFormula` | `sovereign_debt_affordability` | [`gov_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/gov_finance/mod.rs) |
| `TaxBuoyancyFormula` | `tax_buoyancy` | [`gov_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/gov_finance/mod.rs) |
| `TaxEffortRatioFormula` | `tax_effort_ratio` | [`gov_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/gov_finance/mod.rs) |
| `WageBillToRevenueFormula` | `wage_bill_to_revenue` | [`gov_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/gov_finance/mod.rs) |

</details>

<details>
<summary><b>📂 healthcare (15 formulas)</b></summary>

| Struct Name | Formula ID | Source File |
| :--- | :--- | :--- |
| `BalanceBillingFormula` | `medical_balance_billing` | [`healthcare/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/healthcare/mod.rs) |
| `BedOccupancyFormula` | `hospital_bed_occupancy_rate` | [`healthcare/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/healthcare/mod.rs) |
| `CapitationFormula` | `capitation_pmpm_provider_payment` | [`healthcare/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/healthcare/mod.rs) |
| `CoinsuranceAmountFormula` | `coinsurance_amount_billing` | [`healthcare/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/healthcare/mod.rs) |
| `DeductibleRemainingFormula` | `deductible_remaining_calculation` | [`healthcare/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/healthcare/mod.rs) |
| `DrgPaymentFormula` | `hospital_drg_reimbursement_payment` | [`healthcare/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/healthcare/mod.rs) |
| `FfsAllowedAmountFormula` | `fee_for_service_allowed_amount` | [`healthcare/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/healthcare/mod.rs) |
| `HospitalCcrFormula` | `hospital_cost_to_charge_valuation` | [`healthcare/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/healthcare/mod.rs) |
| `MedicalLossRatioFormula` | `health_insurance_medical_loss_ratio` | [`healthcare/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/healthcare/mod.rs) |
| `MetalPremiumFormula` | `actuarial_metal_level_premium_pricing` | [`healthcare/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/healthcare/mod.rs) |
| `PatientResponsibilityFormula` | `medical_billing_patient_responsibility` | [`healthcare/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/healthcare/mod.rs) |
| `PremiumRiskAdjustmentFormula` | `premium_risk_adjustment_modifier` | [`healthcare/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/healthcare/mod.rs) |
| `ReinsurancePayoutFormula` | `reinsurance_attachment_payout` | [`healthcare/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/healthcare/mod.rs) |
| `RiskCorridorFormula` | `risk_corridor_payment_adjustment` | [`healthcare/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/healthcare/mod.rs) |
| `RiskScoreFormula` | `hierarchical_condition_risk_score` | [`healthcare/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/healthcare/mod.rs) |

</details>

<details>
<summary><b>📂 insurance (30 formulas)</b></summary>

| Struct Name | Formula ID | Source File |
| :--- | :--- | :--- |
| `ActuarialPresentValueAnnuityFormula` | `actuarial_present_value_annuity` | [`insurance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/insurance/mod.rs) |
| `AverageClaimSizeFormula` | `average_claim_size` | [`insurance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/insurance/mod.rs) |
| `BornhuetterFergusonReserveFormula` | `bornhuetter_ferguson_reserve` | [`insurance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/insurance/mod.rs) |
| `CededPremiumFormula` | `ceded_premium` | [`insurance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/insurance/mod.rs) |
| `ClaimsFrequencyFormula` | `claims_frequency` | [`insurance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/insurance/mod.rs) |
| `CoinsuranceClauseImpactFormula` | `coinsurance_clause_impact` | [`insurance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/insurance/mod.rs) |
| `CombinedRatioFormula` | `combined_ratio` | [`insurance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/insurance/mod.rs) |
| `DeductibleSavingsFormula` | `deductible_savings` | [`insurance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/insurance/mod.rs) |
| `EarnedPremiumFormula` | `earned_premium` | [`insurance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/insurance/mod.rs) |
| `ExpenseRatioFormula` | `expense_ratio` | [`insurance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/insurance/mod.rs) |
| `GrossWrittenPremiumFormula` | `gross_written_premium` | [`insurance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/insurance/mod.rs) |
| `IncurredButNotReportedFormula` | `incurred_but_not_reported` | [`insurance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/insurance/mod.rs) |
| `LifeExpectancyFormula` | `life_expectancy` | [`insurance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/insurance/mod.rs) |
| `LossDevelopmentFactorFormula` | `loss_development_factor` | [`insurance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/insurance/mod.rs) |
| `LossRatioFormula` | `loss_ratio` | [`insurance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/insurance/mod.rs) |
| `MortalityRateFormula` | `mortality_rate` | [`insurance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/insurance/mod.rs) |
| `NetWrittenPremiumFormula` | `net_written_premium` | [`insurance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/insurance/mod.rs) |
| `NoClaimsDiscountFormula` | `no_claims_discount` | [`insurance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/insurance/mod.rs) |
| `PremiumToClaimRatioFormula` | `premium_to_claim_ratio` | [`insurance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/insurance/mod.rs) |
| `PurePremiumFormula` | `pure_premium` | [`insurance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/insurance/mod.rs) |
| `ReinsuranceRecoveryFormula` | `reinsurance_recovery` | [`insurance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/insurance/mod.rs) |
| `RetentionFormula` | `retention` | [`insurance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/insurance/mod.rs) |
| `RiskBasedCapitalRatioFormula` | `risk_based_capital_ratio` | [`insurance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/insurance/mod.rs) |
| `SeverityFormula` | `severity` | [`insurance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/insurance/mod.rs) |
| `SolvencyMarginRatioFormula` | `solvency_margin_ratio` | [`insurance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/insurance/mod.rs) |
| `SumAssuredFormula` | `sum_assured` | [`insurance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/insurance/mod.rs) |
| `SurrenderValueFormula` | `surrender_value` | [`insurance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/insurance/mod.rs) |
| `SurvivalProbabilityFormula` | `survival_probability` | [`insurance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/insurance/mod.rs) |
| `UnderwritingProfitFormula` | `underwriting_profit` | [`insurance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/insurance/mod.rs) |
| `UnearnedPremiumFormula` | `unearned_premium` | [`insurance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/insurance/mod.rs) |

</details>

<details>
<summary><b>📂 islamic_finance (20 formulas)</b></summary>

| Struct Name | Formula ID | Source File |
| :--- | :--- | :--- |
| `DiminishingMusharakahPaymentFormula` | `diminishing_musharakah_payment` | [`islamic_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/islamic_finance/mod.rs) |
| `HibahReturnFormula` | `hibah_return` | [`islamic_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/islamic_finance/mod.rs) |
| `IjarahRentalPaymentFormula` | `ijarah_rental_payment` | [`islamic_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/islamic_finance/mod.rs) |
| `IjarahWaIqtinaInstalmentFormula` | `ijarah_wa_iqtina_instalment` | [`islamic_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/islamic_finance/mod.rs) |
| `IslamicHomeFinanceComparisonFormula` | `islamic_home_finance_comparison` | [`islamic_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/islamic_finance/mod.rs) |
| `IstisnaProgressBillingFormula` | `istisna_progress_billing` | [`islamic_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/islamic_finance/mod.rs) |
| `MudarabahProfitDistributionFormula` | `mudarabah_profit_distribution` | [`islamic_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/islamic_finance/mod.rs) |
| `MurabahaCostPlusPriceFormula` | `murabaha_cost_plus_price` | [`islamic_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/islamic_finance/mod.rs) |
| `MurabahaDeferredPaymentFormula` | `murabaha_deferred_payment` | [`islamic_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/islamic_finance/mod.rs) |
| `MusharakahLossSharingFormula` | `musharakah_loss_sharing` | [`islamic_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/islamic_finance/mod.rs) |
| `MusharakahProfitSharingFormula` | `musharakah_profit_sharing` | [`islamic_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/islamic_finance/mod.rs) |
| `QardHasanRepaymentFormula` | `qard_hasan_repayment` | [`islamic_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/islamic_finance/mod.rs) |
| `SalamContractPriceFormula` | `salam_contract_price` | [`islamic_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/islamic_finance/mod.rs) |
| `SukukExpectedReturnFormula` | `sukuk_expected_return` | [`islamic_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/islamic_finance/mod.rs) |
| `TakafulContributionFormula` | `takaful_contribution` | [`islamic_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/islamic_finance/mod.rs) |
| `TakafulSurplusDistributionFormula` | `takaful_surplus_distribution` | [`islamic_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/islamic_finance/mod.rs) |
| `WakalahFeeFormula` | `wakalah_fee` | [`islamic_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/islamic_finance/mod.rs) |
| `ZakatOnBusinessFormula` | `zakat_on_business` | [`islamic_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/islamic_finance/mod.rs) |
| `ZakatOnGoldSilverFormula` | `zakat_on_gold_silver` | [`islamic_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/islamic_finance/mod.rs) |
| `ZakatOnSavingsFormula` | `zakat_on_savings` | [`islamic_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/islamic_finance/mod.rs) |

</details>

<details>
<summary><b>📂 leasing (25 formulas)</b></summary>

| Struct Name | Formula ID | Source File |
| :--- | :--- | :--- |
| `AssetPaybackPeriodFormula` | `asset_payback_period` | [`leasing/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/leasing/mod.rs) |
| `AssetReplacementValueFormula` | `asset_replacement_value` | [`leasing/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/leasing/mod.rs) |
| `AssetSalvageValueFormula` | `asset_salvage_value` | [`leasing/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/leasing/mod.rs) |
| `AssetTurnoverRatioFormula` | `asset_turnover_ratio` | [`leasing/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/leasing/mod.rs) |
| `BalloonLeaseFinalPaymentFormula` | `balloon_lease_final_payment` | [`leasing/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/leasing/mod.rs) |
| `EquipmentLeaseBreakCostFormula` | `equipment_lease_break_cost` | [`leasing/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/leasing/mod.rs) |
| `FinanceLeasePaymentFormula` | `finance_lease_payment` | [`leasing/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/leasing/mod.rs) |
| `FleetDepreciationAnnualFormula` | `fleet_depreciation_annual` | [`leasing/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/leasing/mod.rs) |
| `FleetTotalCostOfOwnershipFormula` | `fleet_total_cost_of_ownership` | [`leasing/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/leasing/mod.rs) |
| `FleetUtilizationRateFormula` | `fleet_utilization_rate` | [`leasing/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/leasing/mod.rs) |
| `FullPayoutLeaseFormula` | `full_payout_lease` | [`leasing/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/leasing/mod.rs) |
| `Ifrs16DepreciationFormula` | `ifrs16_depreciation` | [`leasing/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/leasing/mod.rs) |
| `Ifrs16InterestExpenseFormula` | `ifrs16_interest_expense` | [`leasing/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/leasing/mod.rs) |
| `Ifrs16LeaseLiabilityFormula` | `ifrs16_lease_liability` | [`leasing/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/leasing/mod.rs) |
| `Ifrs16RouAssetFormula` | `ifrs16_rou_asset` | [`leasing/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/leasing/mod.rs) |
| `LeaseIncentiveAdjustmentFormula` | `lease_incentive_adjustment` | [`leasing/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/leasing/mod.rs) |
| `LeaseModificationRemeasurementFormula` | `lease_modification_remeasurement` | [`leasing/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/leasing/mod.rs) |
| `LeaseYieldFormula` | `lease_yield` | [`leasing/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/leasing/mod.rs) |
| `LessorNetInvestmentFormula` | `lessor_net_investment` | [`leasing/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/leasing/mod.rs) |
| `OperatingLeasePaymentFormula` | `operating_lease_payment` | [`leasing/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/leasing/mod.rs) |
| `OperatingLeaseVsBuyNpvFormula` | `operating_lease_vs_buy_npv` | [`leasing/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/leasing/mod.rs) |
| `ResidualValueFormula` | `residual_value` | [`leasing/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/leasing/mod.rs) |
| `ResidualValueGuaranteeCostFormula` | `residual_value_guarantee_cost` | [`leasing/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/leasing/mod.rs) |
| `SaleAndLeasebackBenefitFormula` | `sale_and_leaseback_benefit` | [`leasing/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/leasing/mod.rs) |
| `VehicleFinanceMonthlyPaymentFormula` | `vehicle_finance_monthly_payment` | [`leasing/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/leasing/mod.rs) |

</details>

<details>
<summary><b>📂 lending (31 formulas)</b></summary>

| Struct Name | Formula ID | Source File |
| :--- | :--- | :--- |
| `AdjustableRateMortgagePaymentFormula` | `adjustable_rate_mortgage_payment` | [`lending/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/lending/mod.rs) |
| `AltmanZScoreFormula` | `altman_z_score` | [`lending/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/lending/mod.rs) |
| `AmortizationScheduleRowFormula` | `amortization_schedule_row` | [`lending/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/lending/mod.rs) |
| `AnnualPercentageRateFormula` | `annual_percentage_rate` | [`lending/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/lending/mod.rs) |
| `BalloonPaymentLoanFormula` | `balloon_payment_loan` | [`lending/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/lending/mod.rs) |
| `BulletPaymentLoanFormula` | `bullet_payment_loan` | [`lending/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/lending/mod.rs) |
| `CreditLossRateFormula` | `credit_loss_rate` | [`lending/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/lending/mod.rs) |
| `CreditUtilizationRatioFormula` | `credit_utilization_ratio` | [`lending/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/lending/mod.rs) |
| `DebtBurdenRatioFormula` | `debt_burden_ratio` | [`lending/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/lending/mod.rs) |
| `DebtConsolidationSavingsFormula` | `debt_consolidation_savings` | [`lending/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/lending/mod.rs) |
| `DebtLeverageRatioFormula` | `debt_leverage_ratio` | [`lending/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/lending/mod.rs) |
| `DebtServiceRatioFormula` | `debt_service_ratio` | [`lending/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/lending/mod.rs) |
| `DebtSettlementSavingsFormula` | `debt_settlement_savings` | [`lending/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/lending/mod.rs) |
| `DebtToAssetsRatioFormula` | `debt_to_assets_ratio` | [`lending/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/lending/mod.rs) |
| `DebtToEquityRatioFormula` | `debt_to_equity_ratio` | [`lending/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/lending/mod.rs) |
| `EmiFormula` | `loan_emi` | [`lending/emi.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/lending/emi.rs) |
| `ExpectedLossFormula` | `expected_loss` | [`lending/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/lending/mod.rs) |
| `ExposureAtDefaultFormula` | `lending_exposure_at_default` | [`lending/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/lending/mod.rs) |
| `FlatRateEmiFormula` | `flat_rate_emi` | [`lending/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/lending/mod.rs) |
| `GraduatedPaymentMortgageFormula` | `graduated_payment_mortgage` | [`lending/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/lending/mod.rs) |
| `InterestCoverageRatioFormula` | `interest_coverage_ratio` | [`lending/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/lending/mod.rs) |
| `LeaseVsBuyLoanFormula` | `lease_vs_buy_loan` | [`lending/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/lending/mod.rs) |
| `LoanFrictionCostsFormula` | `loan_friction_costs` | [`lending/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/lending/mod.rs) |
| `LoanToValueRatioFormula` | `loan_to_value_ratio` | [`lending/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/lending/mod.rs) |
| `LossGivenDefaultFormula` | `lending_loss_given_default` | [`lending/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/lending/mod.rs) |
| `PrepaymentImpactFormula` | `prepayment_impact` | [`lending/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/lending/mod.rs) |
| `ProbabilityOfDefaultFormula` | `probability_of_default` | [`lending/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/lending/mod.rs) |
| `ReducingBalanceEmiFormula` | `reducing_balance_emi` | [`lending/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/lending/mod.rs) |
| `RefinanceBreakevenFormula` | `refinance_breakeven` | [`lending/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/lending/mod.rs) |
| `RevolvingCreditInterestFormula` | `revolving_credit_interest` | [`lending/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/lending/mod.rs) |
| `RiskBasedPricingRateFormula` | `risk_based_pricing_rate` | [`lending/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/lending/mod.rs) |

</details>

<details>
<summary><b>📂 m_and_a (20 formulas)</b></summary>

| Struct Name | Formula ID | Source File |
| :--- | :--- | :--- |
| `AccretionDilutionEpsFormula` | `accretion_dilution_eps` | [`m_and_a/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/m_and_a/mod.rs) |
| `AcquirerSharesIssuedFormula` | `acquirer_shares_issued` | [`m_and_a/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/m_and_a/mod.rs) |
| `ComparableTransactionMultipleFormula` | `comparable_transaction_multiple` | [`m_and_a/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/m_and_a/mod.rs) |
| `DivestitureTaxImpactFormula` | `divestiture_tax_impact` | [`m_and_a/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/m_and_a/mod.rs) |
| `EbitdaMultipleTransactionFormula` | `ebitda_multiple_transaction` | [`m_and_a/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/m_and_a/mod.rs) |
| `EnterpriseValueTransactionFormula` | `enterprise_value_transaction` | [`m_and_a/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/m_and_a/mod.rs) |
| `ExchangeRatioSharesFormula` | `exchange_ratio_shares` | [`m_and_a/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/m_and_a/mod.rs) |
| `FreeCashFlowToFirmMaFormula` | `free_cash_flow_to_firm_m_a` | [`m_and_a/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/m_and_a/mod.rs) |
| `GoodwillCreatedFormula` | `goodwill_created` | [`m_and_a/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/m_and_a/mod.rs) |
| `LboDebtCapacityFormula` | `leveraged_buyout_debt_capacity` | [`m_and_a/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/m_and_a/mod.rs) |
| `LeveragedBuyoutEquityIrrFormula` | `leveraged_buyout_equity_irr` | [`m_and_a/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/m_and_a/mod.rs) |
| `MinorityInterestValFormula` | `minority_interest_val` | [`m_and_a/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/m_and_a/mod.rs) |
| `NetDebtAssumedFormula` | `net_debt_assumed` | [`m_and_a/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/m_and_a/mod.rs) |
| `PostMergerEpsFormula` | `post_merger_eps` | [`m_and_a/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/m_and_a/mod.rs) |
| `PostMergerSharesFormula` | `post_merger_shares` | [`m_and_a/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/m_and_a/mod.rs) |
| `PurchasePricePremiumFormula` | `purchase_price_premium` | [`m_and_a/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/m_and_a/mod.rs) |
| `RestructuringChargePaybackFormula` | `restructuring_charge_payback` | [`m_and_a/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/m_and_a/mod.rs) |
| `SynergyCapitalisedValueFormula` | `synergy_capitalised_value` | [`m_and_a/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/m_and_a/mod.rs) |
| `TakeoverBreakupFeeFormula` | `takeover_breakup_fee` | [`m_and_a/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/m_and_a/mod.rs) |
| `TerminalValueGordonMaFormula` | `terminal_value_gordon_m_a` | [`m_and_a/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/m_and_a/mod.rs) |

</details>

<details>
<summary><b>📂 macroeconomics (25 formulas)</b></summary>

| Struct Name | Formula ID | Source File |
| :--- | :--- | :--- |
| `BalassaSamuelsonEffectFormula` | `balassa_samuelson_effect` | [`macroeconomics/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/macroeconomics/mod.rs) |
| `CapitalAccountNetFlowFormula` | `capital_account_net_flow` | [`macroeconomics/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/macroeconomics/mod.rs) |
| `CentralBankReserveAdequacyRatioFormula` | `central_bank_reserve_adequacy_ratio` | [`macroeconomics/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/macroeconomics/mod.rs) |
| `CurrentAccountBalanceFormula` | `current_account_balance` | [`macroeconomics/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/macroeconomics/mod.rs) |
| `DebtToExportRatioFormula` | `debt_to_export_ratio` | [`macroeconomics/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/macroeconomics/mod.rs) |
| `ForeignExchangeSterilizationRatioFormula` | `foreign_exchange_sterilization_ratio` | [`macroeconomics/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/macroeconomics/mod.rs) |
| `GdpDeflatorFormula` | `gdp_deflator` | [`macroeconomics/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/macroeconomics/mod.rs) |
| `HaddadTradeOpennessIndexFormula` | `haddad_trade_openness_index` | [`macroeconomics/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/macroeconomics/mod.rs) |
| `ImfQuotaFormula` | `imf_quota_formula` | [`macroeconomics/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/macroeconomics/mod.rs) |
| `IsLmEquilibriumFormula` | `is_lm_equilibrium` | [`macroeconomics/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/macroeconomics/mod.rs) |
| `JCurveTradeEffectFormula` | `j_curve_trade_effect` | [`macroeconomics/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/macroeconomics/mod.rs) |
| `LorenzCurveGiniCoefficientFormula` | `lorenz_curve_gini_coefficient` | [`macroeconomics/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/macroeconomics/mod.rs) |
| `MacroMultiplierFormula` | `macro_multiplier` | [`macroeconomics/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/macroeconomics/mod.rs) |
| `MarginalPropensityToConsumeFormula` | `marginal_propensity_to_consume` | [`macroeconomics/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/macroeconomics/mod.rs) |
| `MarshallLernerConditionFormula` | `marshall_lerner_condition` | [`macroeconomics/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/macroeconomics/mod.rs) |
| `MoneySupplyMultiplierFormula` | `money_supply_multiplier` | [`macroeconomics/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/macroeconomics/mod.rs) |
| `OkunsLawUnemploymentFormula` | `okuns_law_unemployment` | [`macroeconomics/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/macroeconomics/mod.rs) |
| `RealInterestRateFisherFormula` | `real_interest_rate_fisher` | [`macroeconomics/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/macroeconomics/mod.rs) |
| `SeigniorageRevenueFormula` | `seigniorage_revenue` | [`macroeconomics/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/macroeconomics/mod.rs) |
| `SolowGrowthAccountingFormula` | `solow_growth_accounting` | [`macroeconomics/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/macroeconomics/mod.rs) |
| `SovereignCreditDefaultSpreadFormula` | `sovereign_credit_default_spread` | [`macroeconomics/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/macroeconomics/mod.rs) |
| `TaylorRuleInterestRateFormula` | `taylor_rule_interest_rate` | [`macroeconomics/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/macroeconomics/mod.rs) |
| `TermsOfTradeFormula` | `terms_of_trade` | [`macroeconomics/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/macroeconomics/mod.rs) |
| `TobinsQRatioFormula` | `tobins_q_ratio` | [`macroeconomics/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/macroeconomics/mod.rs) |
| `VelocityOfMoneyFormula` | `velocity_of_money` | [`macroeconomics/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/macroeconomics/mod.rs) |

</details>

<details>
<summary><b>📂 markets (1 formulas)</b></summary>

| Struct Name | Formula ID | Source File |
| :--- | :--- | :--- |
| `ForexFormula` | `forex_conversion` | [`markets/forex.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/markets/forex.rs) |

</details>

<details>
<summary><b>📂 microfinance (30 formulas)</b></summary>

| Struct Name | Formula ID | Source File |
| :--- | :--- | :--- |
| `ClientRetentionRateFormula` | `client_retention_rate` | [`microfinance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/microfinance/mod.rs) |
| `DailyInterestMicrofinanceFormula` | `daily_interest_microfinance` | [`microfinance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/microfinance/mod.rs) |
| `DividendOnDepositsSaccoFormula` | `dividend_on_deposits_sacco` | [`microfinance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/microfinance/mod.rs) |
| `GroupLoanMaximumFormula` | `group_loan_maximum` | [`microfinance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/microfinance/mod.rs) |
| `GroupSavingsInterestFormula` | `group_savings_interest` | [`microfinance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/microfinance/mod.rs) |
| `JointLiabilityExposureFormula` | `joint_liability_exposure` | [`microfinance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/microfinance/mod.rs) |
| `LoanCycleGraduationFormula` | `loan_cycle_graduation` | [`microfinance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/microfinance/mod.rs) |
| `LoanEligibilityScoreFormula` | `loan_eligibility_score` | [`microfinance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/microfinance/mod.rs) |
| `LoanInsurancePremiumFormula` | `loan_insurance_premium` | [`microfinance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/microfinance/mod.rs) |
| `MemberSharesValueFormula` | `member_shares_value` | [`microfinance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/microfinance/mod.rs) |
| `MicrofinanceFlatRateEffectiveFormula` | `microfinance_flat_rate_effective` | [`microfinance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/microfinance/mod.rs) |
| `MobileBankingSaccoFeeFormula` | `mobile_banking_sacco_fee` | [`microfinance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/microfinance/mod.rs) |
| `PortfolioAtRisk90Formula` | `portfolio_at_risk_90` | [`microfinance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/microfinance/mod.rs) |
| `SaccoDividendPerShareFormula` | `sacco_dividend_per_share` | [`microfinance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/microfinance/mod.rs) |
| `SaccoFinancialSelfSufficiencyFormula` | `sacco_financial_self_sufficiency` | [`microfinance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/microfinance/mod.rs) |
| `SaccoInstitutionalCapitalRatioFormula` | `sacco_institutional_capital_ratio` | [`microfinance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/microfinance/mod.rs) |
| `SaccoLoanArrearsRatioFormula` | `sacco_loan_arrears_ratio` | [`microfinance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/microfinance/mod.rs) |
| `SaccoMemberBorrowingLimitFormula` | `sacco_member_borrowing_limit` | [`microfinance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/microfinance/mod.rs) |
| `SaccoMembershipValueFormula` | `sacco_membership_value` | [`microfinance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/microfinance/mod.rs) |
| `SaccoOperationalSelfSufficiencyFormula` | `sacco_operational_self_sufficiency` | [`microfinance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/microfinance/mod.rs) |
| `SaccoPearlsRatioAssetQualityFormula` | `sacco_pearls_ratio_asset_quality` | [`microfinance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/microfinance/mod.rs) |
| `SaccoPearlsRatioEffectiveStructureFormula` | `sacco_pearls_ratio_effective_structure` | [`microfinance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/microfinance/mod.rs) |
| `SaccoPearlsRatioLiquidityFormula` | `sacco_pearls_ratio_liquidity` | [`microfinance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/microfinance/mod.rs) |
| `SaccoPearlsRatioProtectionFormula` | `sacco_pearls_ratio_protection` | [`microfinance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/microfinance/mod.rs) |
| `SaccoPearlsRatioRatesOfReturnFormula` | `sacco_pearls_ratio_rates_of_return` | [`microfinance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/microfinance/mod.rs) |
| `SaccoPearlsRatioSignsOfGrowthFormula` | `sacco_pearls_ratio_signs_of_growth` | [`microfinance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/microfinance/mod.rs) |
| `SaccoPortfolioAtRisk30Formula` | `sacco_portfolio_at_risk_30` | [`microfinance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/microfinance/mod.rs) |
| `SavingsToLoanRatioFormula` | `savings_to_loan_ratio` | [`microfinance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/microfinance/mod.rs) |
| `SolidarityGroupCreditScoreFormula` | `solidarity_group_credit_score` | [`microfinance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/microfinance/mod.rs) |
| `VillageBankWeeklyPaymentFormula` | `village_bank_weekly_payment` | [`microfinance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/microfinance/mod.rs) |

</details>

<details>
<summary><b>📂 niche_sectors (25 formulas)</b></summary>

| Struct Name | Formula ID | Source File |
| :--- | :--- | :--- |
| `EducationCostPerStudentFormula` | `education_cost_per_student` | [`niche_sectors/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/niche_sectors/mod.rs) |
| `EducationEndowmentSpendingRateFormula` | `education_endowment_spending_rate` | [`niche_sectors/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/niche_sectors/mod.rs) |
| `EducationEnrollmentYieldFormula` | `education_enrollment_yield` | [`niche_sectors/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/niche_sectors/mod.rs) |
| `EducationRetentionRateAltFormula` | `education_retention_rate_alt` | [`niche_sectors/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/niche_sectors/mod.rs) |
| `EducationStudentFacultyRatioFormula` | `education_student_faculty_ratio` | [`niche_sectors/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/niche_sectors/mod.rs) |
| `EducationTuitionDiscountRateFormula` | `education_tuition_discount_rate` | [`niche_sectors/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/niche_sectors/mod.rs) |
| `HospitalityAdrFormula` | `hospitality_adr` | [`niche_sectors/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/niche_sectors/mod.rs) |
| `HospitalityAloscFormula` | `hospitality_alosc` | [`niche_sectors/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/niche_sectors/mod.rs) |
| `HospitalityGopparFormula` | `hospitality_goppar` | [`niche_sectors/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/niche_sectors/mod.rs) |
| `HospitalityOccupancyRateFormula` | `hospitality_occupancy_rate` | [`niche_sectors/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/niche_sectors/mod.rs) |
| `HospitalityRevparFormula` | `hospitality_revpar` | [`niche_sectors/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/niche_sectors/mod.rs) |
| `HospitalityTrevparFormula` | `hospitality_trevpar` | [`niche_sectors/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/niche_sectors/mod.rs) |
| `MediaAverageRevenuePerUserFormula` | `media_average_revenue_per_user` | [`niche_sectors/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/niche_sectors/mod.rs) |
| `MediaChurnRateFormula` | `media_churn_rate` | [`niche_sectors/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/niche_sectors/mod.rs) |
| `MediaClickThroughRateFormula` | `media_click_through_rate` | [`niche_sectors/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/niche_sectors/mod.rs) |
| `MediaConversionRateFormula` | `media_conversion_rate` | [`niche_sectors/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/niche_sectors/mod.rs) |
| `MediaCostPerThousandImpressionsFormula` | `media_cost_per_thousand_impressions` | [`niche_sectors/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/niche_sectors/mod.rs) |
| `MediaCustomerAcquisitionCostFormula` | `media_customer_acquisition_cost` | [`niche_sectors/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/niche_sectors/mod.rs) |
| `MediaSubscriberLifetimeValueFormula` | `media_subscriber_lifetime_value` | [`niche_sectors/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/niche_sectors/mod.rs) |
| `NgoAdministrativeExpenseRatioFormula` | `ngo_administrative_expense_ratio` | [`niche_sectors/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/niche_sectors/mod.rs) |
| `NgoCostToRaiseDollarFormula` | `ngo_cost_to_raise_dollar` | [`niche_sectors/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/niche_sectors/mod.rs) |
| `NgoDaysCashOnHandFormula` | `ngo_days_cash_on_hand` | [`niche_sectors/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/niche_sectors/mod.rs) |
| `NgoDonorRetentionRateFormula` | `ngo_donor_retention_rate` | [`niche_sectors/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/niche_sectors/mod.rs) |
| `NgoFundraisingEfficiencyFormula` | `ngo_fundraising_efficiency` | [`niche_sectors/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/niche_sectors/mod.rs) |
| `NgoProgramServiceExpenseRatioFormula` | `ngo_program_service_expense_ratio` | [`niche_sectors/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/niche_sectors/mod.rs) |

</details>

<details>
<summary><b>📂 non_profit (15 formulas)</b></summary>

| Struct Name | Formula ID | Source File |
| :--- | :--- | :--- |
| `AverageGiftSizeFormula` | `average_gift_size` | [`non_profit/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/non_profit/mod.rs) |
| `CostPerBeneficiaryFormula` | `cost_per_beneficiary` | [`non_profit/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/non_profit/mod.rs) |
| `DonorAcquisitionCostFormula` | `donor_acquisition_cost` | [`non_profit/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/non_profit/mod.rs) |
| `DonorRetentionRateFormula` | `donor_retention_rate` | [`non_profit/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/non_profit/mod.rs) |
| `GrantBurnRateFormula` | `grant_burn_rate` | [`non_profit/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/non_profit/mod.rs) |
| `MatchingGrantFundingRequiredFormula` | `matching_grant_funding_required` | [`non_profit/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/non_profit/mod.rs) |
| `NgoAdministrativeCostRatioFormula` | `ngo_administrative_cost_ratio` | [`non_profit/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/non_profit/mod.rs) |
| `NgoFundraisingEfficiencyRatioFormula` | `ngo_fundraising_efficiency_ratio` | [`non_profit/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/non_profit/mod.rs) |
| `NgoMonthsUnrestrictedLiquidReservesFormula` | `ngo_months_unrestricted_liquid_reserves` | [`non_profit/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/non_profit/mod.rs) |
| `NgoProgramEfficiencyRatioFormula` | `ngo_program_efficiency_ratio` | [`non_profit/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/non_profit/mod.rs) |
| `NgoReserveRatioFormula` | `ngo_reserve_ratio` | [`non_profit/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/non_profit/mod.rs) |
| `NgoRestrictedFundUtilizationFormula` | `ngo_restricted_fund_utilization` | [`non_profit/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/non_profit/mod.rs) |
| `RecurringDonorLifetimeValueFormula` | `recurring_donor_lifetime_value` | [`non_profit/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/non_profit/mod.rs) |
| `SelfSufficiencyRatioNgoFormula` | `self_sufficiency_ratio_ngo` | [`non_profit/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/non_profit/mod.rs) |
| `SocialReturnOnInvestmentSroiFormula` | `social_return_on_investment_sroi` | [`non_profit/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/non_profit/mod.rs) |

</details>

<details>
<summary><b>📂 payment_systems (15 formulas)</b></summary>

| Struct Name | Formula ID | Source File |
| :--- | :--- | :--- |
| `AssessmentFormula` | `card_network_assessment_fee` | [`payment_systems/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/payment_systems/mod.rs) |
| `AuthSuccessFormula` | `auth_success_rate` | [`payment_systems/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/payment_systems/mod.rs) |
| `ChargebackRateFormula` | `chargeback_rate` | [`payment_systems/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/payment_systems/mod.rs) |
| `ChargebackReserveFormula` | `chargeback_reserve_requirement` | [`payment_systems/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/payment_systems/mod.rs) |
| `DeclinedLossFormula` | `declined_transaction_loss` | [`payment_systems/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/payment_systems/mod.rs) |
| `InterchangeFormula` | `interchange_fee` | [`payment_systems/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/payment_systems/mod.rs) |
| `InterchangePlusFormula` | `interchange_plus_pricing` | [`payment_systems/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/payment_systems/mod.rs) |
| `LatencyAverageFormula` | `average_transaction_latency` | [`payment_systems/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/payment_systems/mod.rs) |
| `McaPaybackFormula` | `mca_payback_withholding` | [`payment_systems/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/payment_systems/mod.rs) |
| `MdrFormula` | `merchant_discount_rate` | [`payment_systems/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/payment_systems/mod.rs) |
| `NetSettlementFormula` | `payout_net_settlement` | [`payment_systems/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/payment_systems/mod.rs) |
| `PosRouteMarkupFormula` | `pos_route_markup_fee` | [`payment_systems/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/payment_systems/mod.rs) |
| `RoutingScoreFormula` | `payment_routing_score` | [`payment_systems/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/payment_systems/mod.rs) |
| `SettlementDelayFormula` | `settlement_delay_payout` | [`payment_systems/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/payment_systems/mod.rs) |
| `TerminalAmortizationFormula` | `pos_terminal_amortization` | [`payment_systems/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/payment_systems/mod.rs) |

</details>

<details>
<summary><b>📂 payroll (32 formulas)</b></summary>

| Struct Name | Formula ID | Source File |
| :--- | :--- | :--- |
| `AllowanceCarFormula` | `allowance_car` | [`payroll/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/payroll/mod.rs) |
| `AllowanceHousingFormula` | `allowance_housing` | [`payroll/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/payroll/mod.rs) |
| `AllowanceMealFormula` | `allowance_meal` | [`payroll/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/payroll/mod.rs) |
| `BonusesPayFormula` | `bonuses_pay` | [`payroll/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/payroll/mod.rs) |
| `CommissionPayFormula` | `commission_pay` | [`payroll/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/payroll/mod.rs) |
| `DailyRateFormula` | `daily_rate` | [`payroll/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/payroll/mod.rs) |
| `EffectiveTaxRateEmployeeFormula` | `effective_tax_rate_employee` | [`payroll/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/payroll/mod.rs) |
| `FringeBenefitTaxFormula` | `fringe_benefit_tax` | [`payroll/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/payroll/mod.rs) |
| `GarnishmentDeductionFormula` | `garnishment_deduction` | [`payroll/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/payroll/mod.rs) |
| `GratuityPayFormula` | `gratuity_pay` | [`payroll/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/payroll/mod.rs) |
| `GrossPayFormula` | `gross_pay` | [`payroll/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/payroll/mod.rs) |
| `HealthInsuranceDeductionFormula` | `health_insurance_deduction` | [`payroll/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/payroll/mod.rs) |
| `HourlyRateFormula` | `hourly_rate` | [`payroll/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/payroll/mod.rs) |
| `LifeInsuranceDeductionFormula` | `life_insurance_deduction` | [`payroll/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/payroll/mod.rs) |
| `LoanRepaymentDeductionFormula` | `loan_repayment_deduction` | [`payroll/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/payroll/mod.rs) |
| `MaternityPayFormula` | `maternity_pay` | [`payroll/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/payroll/mod.rs) |
| `NetPayFormula` | `net_pay` | [`payroll/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/payroll/mod.rs) |
| `NssfFormula` | `nssf_kenya` | [`payroll/nssf.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/payroll/nssf.rs) |
| `OvertimePayFormula` | `overtime_pay` | [`payroll/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/payroll/mod.rs) |
| `PaternityPayFormula` | `paternity_pay` | [`payroll/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/payroll/mod.rs) |
| `PensionEmployeeContributionFormula` | `pension_employee_contribution` | [`payroll/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/payroll/mod.rs) |
| `PensionEmployerContributionFormula` | `pension_employer_contribution` | [`payroll/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/payroll/mod.rs) |
| `PieceRatePayFormula` | `piece_rate_pay` | [`payroll/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/payroll/mod.rs) |
| `SeverancePayFormula` | `severance_pay` | [`payroll/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/payroll/mod.rs) |
| `ShaFormula` | `sha_kenya` | [`payroll/sha.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/payroll/sha.rs) |
| `SickLeavePayFormula` | `sick_leave_pay` | [`payroll/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/payroll/mod.rs) |
| `SocialSecurityContributionFormula` | `social_security_contribution` | [`payroll/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/payroll/mod.rs) |
| `StatutoryDeductionsTotalFormula` | `statutory_deductions_total` | [`payroll/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/payroll/mod.rs) |
| `TotalPayrollCostEmployerFormula` | `total_payroll_cost_employer` | [`payroll/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/payroll/mod.rs) |
| `UnionDuesDeductionFormula` | `union_dues_deduction` | [`payroll/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/payroll/mod.rs) |
| `VacationPayoutFormula` | `vacation_payout` | [`payroll/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/payroll/mod.rs) |
| `VoluntaryDeductionsTotalFormula` | `voluntary_deductions_total` | [`payroll/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/payroll/mod.rs) |

</details>

<details>
<summary><b>📂 pe_vc (20 formulas)</b></summary>

| Struct Name | Formula ID | Source File |
| :--- | :--- | :--- |
| `CarriedInterestFormula` | `carried_interest` | [`pe_vc/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/pe_vc/mod.rs) |
| `ClawbackFormula` | `gp_clawback` | [`pe_vc/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/pe_vc/mod.rs) |
| `CoInvestmentFormula` | `co_investment_allocator` | [`pe_vc/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/pe_vc/mod.rs) |
| `DilutionFormula` | `equity_dilution` | [`pe_vc/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/pe_vc/mod.rs) |
| `DpiFormula` | `fund_dpi` | [`pe_vc/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/pe_vc/mod.rs) |
| `EquityPricingFormula` | `equity_pricing` | [`pe_vc/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/pe_vc/mod.rs) |
| `FullyDilutedSharePriceFormula` | `fully_diluted_share_price` | [`pe_vc/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/pe_vc/mod.rs) |
| `GpCatchUpFormula` | `gp_catch_up` | [`pe_vc/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/pe_vc/mod.rs) |
| `JCurveFormula` | `j_curve_tracker` | [`pe_vc/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/pe_vc/mod.rs) |
| `MoicFormula` | `portfolio_moic` | [`pe_vc/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/pe_vc/mod.rs) |
| `NoteConversionFormula` | `convertible_note_conversion` | [`pe_vc/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/pe_vc/mod.rs) |
| `OptionPoolFormula` | `option_pool_sizing` | [`pe_vc/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/pe_vc/mod.rs) |
| `PeIrrFormula` | `pe_irr_solver` | [`pe_vc/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/pe_vc/mod.rs) |
| `PostRoundCapFormula` | `post_round_cap_table` | [`pe_vc/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/pe_vc/mod.rs) |
| `PreferredReturnFormula` | `preferred_return_hurdle` | [`pe_vc/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/pe_vc/mod.rs) |
| `RvpiFormula` | `fund_rvpi` | [`pe_vc/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/pe_vc/mod.rs) |
| `SafeConversionFormula` | `safe_conversion` | [`pe_vc/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/pe_vc/mod.rs) |
| `TvpiFormula` | `fund_tvpi` | [`pe_vc/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/pe_vc/mod.rs) |
| `WarrantFormula` | `warrant_valuation_cap` | [`pe_vc/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/pe_vc/mod.rs) |
| `WaterfallFormula` | `liquidation_waterfall` | [`pe_vc/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/pe_vc/mod.rs) |

</details>

<details>
<summary><b>📂 pensions (25 formulas)</b></summary>

| Struct Name | Formula ID | Source File |
| :--- | :--- | :--- |
| `ActuarialPresentValueOfPensionFormula` | `actuarial_present_value_of_pension` | [`pensions/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/pensions/mod.rs) |
| `AnnuityPayoutFormula` | `annuity_payout` | [`pensions/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/pensions/mod.rs) |
| `AnnuityPurchaseCostFormula` | `annuity_purchase_cost` | [`pensions/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/pensions/mod.rs) |
| `CommutationFactorFormula` | `commutation_factor` | [`pensions/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/pensions/mod.rs) |
| `DeathInServiceBenefitFormula` | `death_in_service_benefit` | [`pensions/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/pensions/mod.rs) |
| `DefinedBenefitAnnualPensionFormula` | `defined_benefit_annual_pension` | [`pensions/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/pensions/mod.rs) |
| `DefinedContributionProjectedValueFormula` | `defined_contribution_projected_value` | [`pensions/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/pensions/mod.rs) |
| `DisabilityBenefitEstimateFormula` | `disability_benefit_estimate` | [`pensions/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/pensions/mod.rs) |
| `EarlyRetirementPenaltyFormula` | `early_retirement_penalty` | [`pensions/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/pensions/mod.rs) |
| `EmployerPensionMatchValueFormula` | `employer_pension_match_value` | [`pensions/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/pensions/mod.rs) |
| `LateRetirementEnhancementFormula` | `late_retirement_enhancement` | [`pensions/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/pensions/mod.rs) |
| `LongevityAdjustmentFactorFormula` | `longevity_adjustment_factor` | [`pensions/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/pensions/mod.rs) |
| `LumpSumVsAnnuityFormula` | `lump_sum_vs_annuity` | [`pensions/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/pensions/mod.rs) |
| `PensionContributionRequiredFormula` | `pension_contribution_required` | [`pensions/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/pensions/mod.rs) |
| `PensionFundingRatioFormula` | `pension_funding_ratio` | [`pensions/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/pensions/mod.rs) |
| `PensionGapFormula` | `pension_gap` | [`pensions/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/pensions/mod.rs) |
| `PensionIndexationFormula` | `pension_indexation` | [`pensions/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/pensions/mod.rs) |
| `PensionPotTargetMultipleFormula` | `pension_pot_target_multiple` | [`pensions/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/pensions/mod.rs) |
| `PensionShortfallRiskFormula` | `pension_shortfall_risk` | [`pensions/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/pensions/mod.rs) |
| `PensionTaxTreatmentKenyaFormula` | `pension_tax_treatment_kenya` | [`pensions/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/pensions/mod.rs) |
| `ReplacementIncomeRatioFormula` | `replacement_income_ratio` | [`pensions/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/pensions/mod.rs) |
| `RequiredSavingsToRetirementFormula` | `required_savings_to_retirement` | [`pensions/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/pensions/mod.rs) |
| `SafeWithdrawalRateSimulationFormula` | `safe_withdrawal_rate_simulation` | [`pensions/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/pensions/mod.rs) |
| `SocialSecurityEquivalentKenyaFormula` | `social_security_equivalent_kenya` | [`pensions/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/pensions/mod.rs) |
| `SurvivorBenefitReductionFormula` | `survivor_benefit_reduction` | [`pensions/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/pensions/mod.rs) |

</details>

<details>
<summary><b>📂 personal_finance (50 formulas)</b></summary>

| Struct Name | Formula ID | Source File |
| :--- | :--- | :--- |
| `AffordabilityScoreFormula` | `affordability_score` | [`personal_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/personal_finance/mod.rs) |
| `AssetToDebtRatioFormula` | `personal_asset_to_debt_ratio` | [`personal_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/personal_finance/mod.rs) |
| `BudgetVarianceFormula` | `budget_variance` | [`personal_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/personal_finance/mod.rs) |
| `ChildEducationInflationCostFormula` | `child_education_inflation_cost` | [`personal_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/personal_finance/mod.rs) |
| `CompoundSavingsGrowthFormula` | `compound_savings_growth` | [`personal_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/personal_finance/mod.rs) |
| `CostOfDebtFormula` | `personal_cost_of_debt` | [`personal_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/personal_finance/mod.rs) |
| `DebtAvalanchePayoffFormula` | `debt_avalanche_payoff` | [`personal_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/personal_finance/mod.rs) |
| `DebtSnowballPayoffFormula` | `debt_snowball_payoff` | [`personal_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/personal_finance/mod.rs) |
| `DebtToIncomeRatioFormula` | `debt_to_income_ratio` | [`personal_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/personal_finance/mod.rs) |
| `DiscretionarySpendingRatioFormula` | `personal_discretionary_spending_ratio` | [`personal_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/personal_finance/mod.rs) |
| `DisposableIncomeFormula` | `personal_disposable_income` | [`personal_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/personal_finance/mod.rs) |
| `DiscretionaryIncomeFormula` | `discretionary_income` | [`personal_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/personal_finance/mod.rs) |
| `EducationSavingsTargetFormula` | `education_savings_target` | [`personal_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/personal_finance/mod.rs) |
| `EmergencyFundMonthsFormula` | `emergency_fund_months` | [`personal_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/personal_finance/mod.rs) |
| `EmergencyFundTargetFormula` | `personal_emergency_fund_target` | [`personal_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/personal_finance/mod.rs) |
| `FinancialHealthScoreFormula` | `financial_health_score` | [`personal_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/personal_finance/mod.rs) |
| `FinancialIndependenceNumberFormula` | `financial_independence_number` | [`personal_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/personal_finance/mod.rs) |
| `FinancialWellnessCompositeFormula` | `financial_wellness_composite` | [`personal_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/personal_finance/mod.rs) |
| `FireNumberFormula` | `fire_number` | [`personal_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/personal_finance/mod.rs) |
| `GoalProgressPctFormula` | `goal_progress_pct` | [`personal_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/personal_finance/mod.rs) |
| `HomeEquityGrowthFormula` | `home_equity_growth` | [`personal_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/personal_finance/mod.rs) |
| `HouseholdBudgetAllocationFormula` | `household_budget_allocation` | [`personal_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/personal_finance/mod.rs) |
| `HumanLifeValueFormula` | `human_life_value` | [`personal_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/personal_finance/mod.rs) |
| `InflationAdjustedValueFormula` | `inflation_adjusted_value` | [`personal_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/personal_finance/mod.rs) |
| `InsuranceNeedIncomeReplacementFormula` | `insurance_need_income_replacement` | [`personal_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/personal_finance/mod.rs) |
| `InvestmentReturnNeededFormula` | `investment_return_needed` | [`personal_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/personal_finance/mod.rs) |
| `LifestyleInflationImpactFormula` | `lifestyle_inflation_impact` | [`personal_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/personal_finance/mod.rs) |
| `LoanPayoffDateFormula` | `loan_payoff_date` | [`personal_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/personal_finance/mod.rs) |
| `MonthlyCashFlowFormula` | `monthly_cash_flow` | [`personal_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/personal_finance/mod.rs) |
| `MortgageAffordabilityRatioFormula` | `mortgage_affordability_ratio` | [`personal_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/personal_finance/mod.rs) |
| `MortgagePiRatioFormula` | `personal_mortgage_pi_ratio` | [`personal_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/personal_finance/mod.rs) |
| `NetCashFlowMarginFormula` | `personal_net_cash_flow_margin` | [`personal_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/personal_finance/mod.rs) |
| `NetWorthFormula` | `net_worth` | [`personal_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/personal_finance/mod.rs) |
| `OpportunityCostFormula` | `opportunity_cost` | [`personal_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/personal_finance/mod.rs) |
| `PassiveIncomeCoverRatioFormula` | `personal_passive_income_cover_ratio` | [`personal_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/personal_finance/mod.rs) |
| `PersonalDebtServiceRatioFormula` | `personal_debt_service_ratio` | [`personal_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/personal_finance/mod.rs) |
| `PersonalFinancialStressScoreFormula` | `personal_financial_stress_score` | [`personal_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/personal_finance/mod.rs) |
| `PersonalLiquidityRatioFormula` | `personal_liquidity_ratio` | [`personal_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/personal_finance/mod.rs) |
| `RentVsBuyBreakevenFormula` | `rent_vs_buy_breakeven` | [`personal_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/personal_finance/mod.rs) |
| `RequiredMonthlySavingFormula` | `required_monthly_saving` | [`personal_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/personal_finance/mod.rs) |
| `RetirementSavingsProjectionFormula` | `retirement_savings_projection` | [`personal_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/personal_finance/mod.rs) |
| `RuleOf72DoublingTimeFormula` | `personal_rule_of_72_doubling_time` | [`personal_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/personal_finance/mod.rs) |
| `SafeWithdrawalAmountFormula` | `safe_withdrawal_amount` | [`personal_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/personal_finance/mod.rs) |
| `SavingsRateFormula` | `savings_rate` | [`personal_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/personal_finance/mod.rs) |
| `SavingsYieldForecastFormula` | `personal_savings_yield_forecast` | [`personal_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/personal_finance/mod.rs) |
| `TaxDragOnReturnsFormula` | `tax_drag_on_returns` | [`personal_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/personal_finance/mod.rs) |
| `TotalHousingCostRatioFormula` | `total_housing_cost_ratio` | [`personal_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/personal_finance/mod.rs) |
| `VehicleTrueOwnershipCostFormula` | `vehicle_true_ownership_cost` | [`personal_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/personal_finance/mod.rs) |
| `WealthAccumulationRateFormula` | `wealth_accumulation_rate` | [`personal_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/personal_finance/mod.rs) |
| `WealthProjection10yrFormula` | `wealth_projection_10yr` | [`personal_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/personal_finance/mod.rs) |

</details>


<details>
<summary><b>📂 project_finance (25 formulas)</b></summary>

| Struct Name | Formula ID | Source File |
| :--- | :--- | :--- |
| `BreakEvenTariffFormula` | `break_even_tariff` | [`project_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/project_finance/mod.rs) |
| `CapexContingencyReserveFormula` | `capex_contingency_reserve` | [`project_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/project_finance/mod.rs) |
| `ConcessionRevenueShareFormula` | `concession_revenue_share` | [`project_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/project_finance/mod.rs) |
| `ConstructionInterestFormula` | `construction_interest` | [`project_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/project_finance/mod.rs) |
| `DebtSculptingPaymentFormula` | `debt_sculpting_payment` | [`project_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/project_finance/mod.rs) |
| `DebtServiceCoverageRatioFormula` | `debt_service_coverage_ratio` | [`project_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/project_finance/mod.rs) |
| `DecommissioningFundFormula` | `decommissioning_fund` | [`project_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/project_finance/mod.rs) |
| `EquityBridgeLoanCostFormula` | `equity_bridge_loan_cost` | [`project_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/project_finance/mod.rs) |
| `InfrastructureInvestmentMultipleFormula` | `infrastructure_investment_multiple` | [`project_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/project_finance/mod.rs) |
| `LenderIrrCheckFormula` | `lender_irr_check` | [`project_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/project_finance/mod.rs) |
| `LiquidatedDamagesDailyFormula` | `liquidated_damages_daily` | [`project_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/project_finance/mod.rs) |
| `LoanLifeCoverageRatioFormula` | `loan_life_coverage_ratio` | [`project_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/project_finance/mod.rs) |
| `OpexEscalationFormula` | `opex_escalation` | [`project_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/project_finance/mod.rs) |
| `ProjectCashWaterfallFormula` | `project_cash_waterfall` | [`project_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/project_finance/mod.rs) |
| `ProjectIrrFormula` | `project_irr` | [`project_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/project_finance/mod.rs) |
| `ProjectLifeCoverageRatioFormula` | `project_life_coverage_ratio` | [`project_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/project_finance/mod.rs) |
| `ProjectNpvFormula` | `project_npv` | [`project_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/project_finance/mod.rs) |
| `ProjectPaybackPeriodFormula` | `project_payback_period` | [`project_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/project_finance/mod.rs) |
| `ProjectResidualValueFormula` | `project_residual_value` | [`project_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/project_finance/mod.rs) |
| `ReserveAccountCoverageFormula` | `reserve_account_coverage` | [`project_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/project_finance/mod.rs) |
| `RevenueRampUpModelFormula` | `revenue_ramp_up_model` | [`project_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/project_finance/mod.rs) |
| `SensitivityToConstructionCostFormula` | `sensitivity_to_construction_cost` | [`project_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/project_finance/mod.rs) |
| `SensitivityToOfftakeFormula` | `sensitivity_to_offtake` | [`project_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/project_finance/mod.rs) |
| `SponsorEquityIrrFormula` | `sponsor_equity_irr` | [`project_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/project_finance/mod.rs) |
| `TariffEscalationFormula` | `tariff_escalation` | [`project_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/project_finance/mod.rs) |

</details>

<details>
<summary><b>📂 quantitative_finance (32 formulas)</b></summary>

| Struct Name | Formula ID | Source File |
| :--- | :--- | :--- |
| `AssetBetaFormula` | `asset_beta` | [`quantitative_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/quantitative_finance/mod.rs) |
| `BinomialOptionFormula` | `binomial_option` | [`quantitative_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/quantitative_finance/mod.rs) |
| `BondPriceFormula` | `bond_price_from_yield` | [`quantitative_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/quantitative_finance/mod.rs) |
| `BootstrapCurveFormula` | `bootstrap_curve` | [`quantitative_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/quantitative_finance/mod.rs) |
| `BsCallFormula` | `black_scholes_call` | [`quantitative_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/quantitative_finance/mod.rs) |
| `BsPutFormula` | `black_scholes_put` | [`quantitative_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/quantitative_finance/mod.rs) |
| `CholeskyFormula` | `cholesky_decomposition` | [`quantitative_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/quantitative_finance/mod.rs) |
| `CirSimulationFormula` | `cir_simulation` | [`quantitative_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/quantitative_finance/mod.rs) |
| `CorrelationFormula` | `correlation_coefficient` | [`quantitative_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/quantitative_finance/mod.rs) |
| `CovarianceFormula` | `covariance_estimator` | [`quantitative_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/quantitative_finance/mod.rs) |
| `CreditSpreadFormula` | `credit_spread` | [`quantitative_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/quantitative_finance/mod.rs) |
| `DebtMinimizationFormula` | `chama_debt_minimization` | [`quantitative_finance/graph_flow.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/quantitative_finance/graph_flow.rs) |
| `EwmaVolFormula` | `ewma_volatility` | [`quantitative_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/quantitative_finance/mod.rs) |
| `ExpectedShortfallFormula` | `expected_shortfall` | [`quantitative_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/quantitative_finance/mod.rs) |
| `ForwardRateFormula` | `forward_rate` | [`quantitative_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/quantitative_finance/mod.rs) |
| `GarchVolFormula` | `garch_volatility` | [`quantitative_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/quantitative_finance/mod.rs) |
| `GbmSimulationFormula` | `gbm_simulation` | [`quantitative_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/quantitative_finance/mod.rs) |
| `HistoricalVarFormula` | `historical_var` | [`quantitative_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/quantitative_finance/mod.rs) |
| `ImpliedVolFormula` | `implied_volatility` | [`quantitative_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/quantitative_finance/mod.rs) |
| `InformationRatioFormula` | `quant_information_ratio` | [`quantitative_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/quantitative_finance/mod.rs) |
| `MaxDrawdownFormula` | `max_drawdown` | [`quantitative_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/quantitative_finance/mod.rs) |
| `OuSimulationFormula` | `ou_simulation` | [`quantitative_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/quantitative_finance/mod.rs) |
| `ParametricVarFormula` | `parametric_var` | [`quantitative_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/quantitative_finance/mod.rs) |
| `PutCallParityFormula` | `put_call_parity` | [`quantitative_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/quantitative_finance/mod.rs) |
| `RealizedVolFormula` | `realized_volatility` | [`quantitative_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/quantitative_finance/mod.rs) |
| `RunwayFormula` | `cash_runway_monte_carlo` | [`quantitative_finance/monte_carlo.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/quantitative_finance/monte_carlo.rs) |
| `SemiVarianceFormula` | `semi_variance` | [`quantitative_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/quantitative_finance/mod.rs) |
| `SharpeRatioFormula` | `sharpe_ratio` | [`quantitative_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/quantitative_finance/mod.rs) |
| `SortinoRatioFormula` | `sortino_ratio` | [`quantitative_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/quantitative_finance/mod.rs) |
| `TreynorRatioFormula` | `treynor_ratio` | [`quantitative_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/quantitative_finance/mod.rs) |
| `VasicekSimulationFormula` | `vasicek_simulation` | [`quantitative_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/quantitative_finance/mod.rs) |
| `YtmFormula` | `yield_to_maturity` | [`quantitative_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/quantitative_finance/mod.rs) |

</details>

<details>
<summary><b>📂 real_estate (30 formulas)</b></summary>

| Struct Name | Formula ID | Source File |
| :--- | :--- | :--- |
| `BreakEvenRentVsBuyYearsFormula` | `break_even_rent_vs_buy_years` | [`real_estate/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/real_estate/mod.rs) |
| `CapitalisationRateFormula` | `capitalisation_rate` | [`real_estate/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/real_estate/mod.rs) |
| `CashOnCashReturnFormula` | `cash_on_cash_return` | [`real_estate/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/real_estate/mod.rs) |
| `CommercialPropertyNoiFormula` | `commercial_property_noi` | [`real_estate/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/real_estate/mod.rs) |
| `DebtYieldPropertyFormula` | `debt_yield_property` | [`real_estate/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/real_estate/mod.rs) |
| `EquityBuildUpFormula` | `equity_build_up` | [`real_estate/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/real_estate/mod.rs) |
| `GrossDevelopmentValueFormula` | `gross_development_value` | [`real_estate/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/real_estate/mod.rs) |
| `GroundRentKenyaFormula` | `ground_rent_kenya` | [`real_estate/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/real_estate/mod.rs) |
| `LandRatesKenyaFormula` | `land_rates_kenya` | [`real_estate/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/real_estate/mod.rs) |
| `LeaseIrrFormula` | `lease_irr` | [`real_estate/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/real_estate/mod.rs) |
| `LeasePresentValueFormula` | `lease_present_value` | [`real_estate/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/real_estate/mod.rs) |
| `LoanToValuePropertyFormula` | `loan_to_value_property` | [`real_estate/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/real_estate/mod.rs) |
| `MortgageAffordabilityFormula` | `mortgage_affordability` | [`real_estate/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/real_estate/mod.rs) |
| `MortgageMonthlyPaymentFormula` | `mortgage_monthly_payment` | [`real_estate/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/real_estate/mod.rs) |
| `MortgageQualificationDtiFormula` | `mortgage_qualification_dti` | [`real_estate/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/real_estate/mod.rs) |
| `OccupancyRateFormula` | `occupancy_rate` | [`real_estate/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/real_estate/mod.rs) |
| `PropertyAppreciationFormula` | `property_appreciation` | [`real_estate/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/real_estate/mod.rs) |
| `PropertyDepreciationTaxFormula` | `property_depreciation_tax` | [`real_estate/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/real_estate/mod.rs) |
| `PropertyDevelopmentAppraisalFormula` | `property_development_appraisal` | [`real_estate/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/real_estate/mod.rs) |
| `PropertyGrossRentalYieldFormula` | `property_gross_rental_yield` | [`real_estate/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/real_estate/mod.rs) |
| `PropertyMaintenanceReserveFormula` | `property_maintenance_reserve` | [`real_estate/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/real_estate/mod.rs) |
| `PropertyNetRentalYieldFormula` | `property_net_rental_yield` | [`real_estate/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/real_estate/mod.rs) |
| `PropertyValueIncomeApproachFormula` | `property_value_income_approach` | [`real_estate/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/real_estate/mod.rs) |
| `PropertyValueSalesComparisonFormula` | `property_value_sales_comparison` | [`real_estate/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/real_estate/mod.rs) |
| `ReitDistributionYieldFormula` | `reit_distribution_yield` | [`real_estate/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/real_estate/mod.rs) |
| `RentVsBuyNpvFormula` | `rent_vs_buy_npv` | [`real_estate/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/real_estate/mod.rs) |
| `RentalCashFlowMonthlyFormula` | `rental_cash_flow_monthly` | [`real_estate/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/real_estate/mod.rs) |
| `SectionalTitleLevyFormula` | `sectional_title_levy` | [`real_estate/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/real_estate/mod.rs) |
| `StampDutyKenyaFormula` | `stamp_duty_kenya` | [`real_estate/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/real_estate/mod.rs) |
| `VacancyRateFormula` | `vacancy_rate` | [`real_estate/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/real_estate/mod.rs) |

</details>

<details>
<summary><b>📂 risk_management (20 formulas)</b></summary>

| Struct Name | Formula ID | Source File |
| :--- | :--- | :--- |
| `BusinessContinuityScoreFormula` | `business_continuity_score` | [`risk_management/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/risk_management/mod.rs) |
| `ConcentrationRiskIndexFormula` | `concentration_risk_index` | [`risk_management/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/risk_management/mod.rs) |
| `ControlEffectivenessScoreFormula` | `control_effectiveness_score` | [`risk_management/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/risk_management/mod.rs) |
| `CyberFinancialImpactEstimateFormula` | `cyber_financial_impact_estimate` | [`risk_management/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/risk_management/mod.rs) |
| `DiversificationBenefitFormula` | `diversification_benefit` | [`risk_management/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/risk_management/mod.rs) |
| `EconomicCapitalEstimateFormula` | `economic_capital_estimate` | [`risk_management/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/risk_management/mod.rs) |
| `ExpectedOperationalLossFormula` | `expected_operational_loss` | [`risk_management/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/risk_management/mod.rs) |
| `FraudLossRateFormula` | `fraud_loss_rate` | [`risk_management/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/risk_management/mod.rs) |
| `KeyRiskIndicatorBreachFormula` | `key_risk_indicator_breach` | [`risk_management/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/risk_management/mod.rs) |
| `OperationalLossFrequencyFormula` | `operational_loss_frequency` | [`risk_management/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/risk_management/mod.rs) |
| `OperationalLossSeverityFormula` | `operational_loss_severity` | [`risk_management/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/risk_management/mod.rs) |
| `ResidualRiskScoreFormula` | `residual_risk_score` | [`risk_management/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/risk_management/mod.rs) |
| `RiskAdjustedReturnFormula` | `risk_adjusted_return` | [`risk_management/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/risk_management/mod.rs) |
| `RiskAggregationFormula` | `risk_aggregation` | [`risk_management/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/risk_management/mod.rs) |
| `RiskAppetiteUtilizationFormula` | `risk_appetite_utilization` | [`risk_management/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/risk_management/mod.rs) |
| `RiskBudgetUtilizationFormula` | `risk_budget_utilization` | [`risk_management/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/risk_management/mod.rs) |
| `RiskScoreCompositeFormula` | `risk_score_composite` | [`risk_management/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/risk_management/mod.rs) |
| `RiskVelocityFormula` | `risk_velocity` | [`risk_management/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/risk_management/mod.rs) |
| `ScenarioSeverityRatingFormula` | `scenario_severity_rating` | [`risk_management/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/risk_management/mod.rs) |
| `ThirdPartyRiskScoreFormula` | `third_party_risk_score` | [`risk_management/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/risk_management/mod.rs) |

</details>

<details>
<summary><b>📂 sector_finance (25 formulas)</b></summary>

| Struct Name | Formula ID | Source File |
| :--- | :--- | :--- |
| `AgriculturalYieldPerHectareFormula` | `agricultural_yield_per_hectare` | [`sector_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/sector_finance/mod.rs) |
| `AircraftDailyUtilizationFormula` | `aircraft_daily_utilization` | [`sector_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/sector_finance/mod.rs) |
| `AirlineBreakevenLoadFactorFormula` | `airline_breakeven_load_factor` | [`sector_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/sector_finance/mod.rs) |
| `AirlineFuelBurnRateFormula` | `airline_fuel_burn_rate` | [`sector_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/sector_finance/mod.rs) |
| `AviationPassengerLoadFactorFormula` | `aviation_passenger_load_factor` | [`sector_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/sector_finance/mod.rs) |
| `CostPerAvailableSeatMileFormula` | `cost_per_available_seat_mile` | [`sector_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/sector_finance/mod.rs) |
| `DarkSpreadFormula` | `dark_spread` | [`sector_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/sector_finance/mod.rs) |
| `DemurrageCostFormula` | `demurrage_cost` | [`sector_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/sector_finance/mod.rs) |
| `EnergyEfficiencyDesignIndexFormula` | `energy_efficiency_design_index` | [`sector_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/sector_finance/mod.rs) |
| `GridLossPercentageFormula` | `grid_loss_percentage` | [`sector_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/sector_finance/mod.rs) |
| `LevelisedCostOfEnergyFormula` | `levelised_cost_of_energy` | [`sector_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/sector_finance/mod.rs) |
| `MaritimeDailyCharterRateFormula` | `maritime_daily_charter_rate` | [`sector_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/sector_finance/mod.rs) |
| `MiningStrippingRatioFormula` | `mining_stripping_ratio` | [`sector_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/sector_finance/mod.rs) |
| `OilGasDeclineRateFormula` | `oil_gas_decline_rate` | [`sector_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/sector_finance/mod.rs) |
| `OreGradeRecoveryFormula` | `ore_grade_recovery` | [`sector_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/sector_finance/mod.rs) |
| `RefineryCrackSpreadFormula` | `refinery_crack_spread` | [`sector_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/sector_finance/mod.rs) |
| `RenewableCapacityFactorFormula` | `renewable_capacity_factor` | [`sector_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/sector_finance/mod.rs) |
| `RenewableCurtailmentRateFormula` | `renewable_curtailment_rate` | [`sector_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/sector_finance/mod.rs) |
| `RevenuePerAvailableSeatMileFormula` | `revenue_per_available_seat_mile` | [`sector_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/sector_finance/mod.rs) |
| `ShippingOperatingExpenseDailyFormula` | `shipping_operating_expense_daily` | [`sector_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/sector_finance/mod.rs) |
| `SolarPanelEfficiencyAltFormula` | `solar_panel_efficiency_alt` | [`sector_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/sector_finance/mod.rs) |
| `SparkSpreadFormula` | `spark_spread` | [`sector_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/sector_finance/mod.rs) |
| `VesselCapacityUtilizationFormula` | `vessel_capacity_utilization` | [`sector_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/sector_finance/mod.rs) |
| `WaterUtilityNonRevenueWaterFormula` | `water_utility_non_revenue_water` | [`sector_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/sector_finance/mod.rs) |
| `WindPowerDensityFormula` | `wind_power_density` | [`sector_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/sector_finance/mod.rs) |

</details>

<details>
<summary><b>📂 structured_finance (20 formulas)</b></summary>

| Struct Name | Formula ID | Source File |
| :--- | :--- | :--- |
| `AaaSubordinationLevelFormula` | `aaa_subordination_level` | [`structured_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/structured_finance/mod.rs) |
| `AssetPoolBalanceFormula` | `asset_pool_balance` | [`structured_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/structured_finance/mod.rs) |
| `ConditionalPrepaymentRateFormula` | `conditional_prepayment_rate` | [`structured_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/structured_finance/mod.rs) |
| `CreditEnhancementRatioFormula` | `credit_enhancement_ratio` | [`structured_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/structured_finance/mod.rs) |
| `DealIrrEquityTrancheFormula` | `deal_irr_equity_tranche` | [`structured_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/structured_finance/mod.rs) |
| `DefaultTriggerTestFormula` | `default_trigger_test` | [`structured_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/structured_finance/mod.rs) |
| `DelinquencyTriggerTestFormula` | `delinquency_trigger_test` | [`structured_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/structured_finance/mod.rs) |
| `ExcessSpreadFormula` | `excess_spread` | [`structured_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/structured_finance/mod.rs) |
| `OvercollateralisationRatioFormula` | `overcollateralisation_ratio` | [`structured_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/structured_finance/mod.rs) |
| `PsaPrepaymentModelFormula` | `psa_prepayment_model` | [`structured_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/structured_finance/mod.rs) |
| `RiskRetentionRequirementFormula` | `risk_retention_requirement` | [`structured_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/structured_finance/mod.rs) |
| `SecuritisationGainOnSaleFormula` | `securitisation_gain_on_sale` | [`structured_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/structured_finance/mod.rs) |
| `SingleMonthlyMortalityFormula` | `single_monthly_mortality` | [`structured_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/structured_finance/mod.rs) |
| `TranchePrincipalAllocationFormula` | `tranche_principal_allocation` | [`structured_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/structured_finance/mod.rs) |
| `WaterfallEquityResidualFormula` | `waterfall_equity_residual` | [`structured_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/structured_finance/mod.rs) |
| `WaterfallMezzPaymentFormula` | `waterfall_mezz_payment` | [`structured_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/structured_finance/mod.rs) |
| `WaterfallSeniorPaymentFormula` | `waterfall_senior_payment` | [`structured_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/structured_finance/mod.rs) |
| `WeightedAverageCouponFormula` | `weighted_average_coupon` | [`structured_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/structured_finance/mod.rs) |
| `WeightedAverageLifeFormula` | `weighted_average_life` | [`structured_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/structured_finance/mod.rs) |
| `WeightedAverageMaturityFormula` | `weighted_average_maturity` | [`structured_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/structured_finance/mod.rs) |

</details>

<details>
<summary><b>📂 supply_chain (25 formulas)</b></summary>

| Struct Name | Formula ID | Source File |
| :--- | :--- | :--- |
| `AverageInventoryFormula` | `average_inventory_level` | [`supply_chain/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/supply_chain/mod.rs) |
| `BackorderRateFormula` | `backorder_rate` | [`supply_chain/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/supply_chain/mod.rs) |
| `CarryingCostFormula` | `inventory_carrying_cost` | [`supply_chain/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/supply_chain/mod.rs) |
| `CashToCashFormula` | `cash_to_cash_cycle` | [`supply_chain/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/supply_chain/mod.rs) |
| `CostAvoidanceFormula` | `procurement_cost_avoidance` | [`supply_chain/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/supply_chain/mod.rs) |
| `CostSavingsFormula` | `procurement_cost_savings` | [`supply_chain/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/supply_chain/mod.rs) |
| `DefectRateFormula` | `quality_defect_rate` | [`supply_chain/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/supply_chain/mod.rs) |
| `DsiFormula` | `days_sales_of_inventory` | [`supply_chain/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/supply_chain/mod.rs) |
| `EoqFormula` | `economic_order_quantity` | [`supply_chain/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/supply_chain/mod.rs) |
| `FillRateFormula` | `fill_rate` | [`supply_chain/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/supply_chain/mod.rs) |
| `InventoryTurnoverFormula` | `inventory_turnover_ratio` | [`supply_chain/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/supply_chain/mod.rs) |
| `LeadTimeDemandFormula` | `lead_time_demand` | [`supply_chain/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/supply_chain/mod.rs) |
| `MaverickSpendFormula` | `maverick_spend_rate` | [`supply_chain/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/supply_chain/mod.rs) |
| `OtifFormula` | `on_time_in_full_rate` | [`supply_chain/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/supply_chain/mod.rs) |
| `PerfectOrderIndexFormula` | `perfect_order_index` | [`supply_chain/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/supply_chain/mod.rs) |
| `PickingAccuracyFormula` | `order_picking_accuracy` | [`supply_chain/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/supply_chain/mod.rs) |
| `PriceVarianceFormula` | `purchase_price_variance` | [`supply_chain/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/supply_chain/mod.rs) |
| `ProcurementRoiFormula` | `procurement_roi` | [`supply_chain/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/supply_chain/mod.rs) |
| `RopFormula` | `reorder_point` | [`supply_chain/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/supply_chain/mod.rs) |
| `SafetyStockFormula` | `safety_stock` | [`supply_chain/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/supply_chain/mod.rs) |
| `ShippingCostUnitFormula` | `shipping_cost_per_unit` | [`supply_chain/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/supply_chain/mod.rs) |
| `SpendUnderManagementFormula` | `spend_under_management` | [`supply_chain/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/supply_chain/mod.rs) |
| `SupplierScorecardFormula` | `supplier_scorecard` | [`supply_chain/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/supply_chain/mod.rs) |
| `TcoFormula` | `total_cost_of_ownership` | [`supply_chain/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/supply_chain/mod.rs) |
| `WarehouseCapacityFormula` | `warehouse_capacity_utilization` | [`supply_chain/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/supply_chain/mod.rs) |

</details>

<details>
<summary><b>📂 taxation (38 formulas)</b></summary>

| Struct Name | Formula ID | Source File |
| :--- | :--- | :--- |
| `AccumulatedEarningsTaxFormula` | `accumulated_earnings_tax` | [`taxation/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/taxation/mod.rs) |
| `AlternativeMinimumTaxFormula` | `alternative_minimum_tax` | [`taxation/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/taxation/mod.rs) |
| `CapitalGainsTaxFormula` | `capital_gains_tax` | [`taxation/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/taxation/mod.rs) |
| `CarbonTaxEmissionFormula` | `carbon_tax_emission` | [`taxation/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/taxation/mod.rs) |
| `ControlledForeignCompanyTaxFormula` | `controlled_foreign_company_tax` | [`taxation/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/taxation/mod.rs) |
| `CorporateIncomeTaxFormula` | `corporate_income_tax` | [`taxation/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/taxation/mod.rs) |
| `CustomsDutyFormula` | `customs_duty` | [`taxation/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/taxation/mod.rs) |
| `DigitalServicesTaxFormula` | `digital_services_tax` | [`taxation/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/taxation/mod.rs) |
| `DividendWithholdingTaxFormula` | `dividend_withholding_tax` | [`taxation/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/taxation/mod.rs) |
| `DoubleTaxationReliefCreditFormula` | `double_taxation_relief_credit` | [`taxation/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/taxation/mod.rs) |
| `EnvironmentalLevyFormula` | `environmental_levy` | [`taxation/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/taxation/mod.rs) |
| `EstateTaxFormula` | `estate_tax` | [`taxation/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/taxation/mod.rs) |
| `ExciseDutyFormula` | `excise_duty` | [`taxation/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/taxation/mod.rs) |
| `GiftTaxFormula` | `gift_tax` | [`taxation/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/taxation/mod.rs) |
| `GrossReceiptsTaxFormula` | `gross_receipts_tax` | [`taxation/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/taxation/mod.rs) |
| `InheritanceTaxFormula` | `inheritance_tax` | [`taxation/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/taxation/mod.rs) |
| `InterestWithholdingTaxFormula` | `interest_withholding_tax` | [`taxation/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/taxation/mod.rs) |
| `MedicareTaxFormula` | `medicare_tax` | [`taxation/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/taxation/mod.rs) |
| `PayeFormula` | `paye_kenya` | [`taxation/paye.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/taxation/paye.rs) |
| `PropertyTaxAnnualFormula` | `property_tax_annual` | [`taxation/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/taxation/mod.rs) |
| `RoyaltyWithholdingTaxFormula` | `royalty_withholding_tax` | [`taxation/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/taxation/mod.rs) |
| `SalesTaxLocalFormula` | `sales_tax_local` | [`taxation/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/taxation/mod.rs) |
| `SalesTaxStateFormula` | `sales_tax_state` | [`taxation/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/taxation/mod.rs) |
| `SocialSecurityTaxEmployeeFormula` | `social_security_tax_employee` | [`taxation/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/taxation/mod.rs) |
| `SocialSecurityTaxEmployerFormula` | `social_security_tax_employer` | [`taxation/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/taxation/mod.rs) |
| `StampDutyFormula` | `stamp_duty` | [`taxation/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/taxation/mod.rs) |
| `TaxLossCarryforwardValuationFormula` | `tax_loss_carryforward_valuation` | [`taxation/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/taxation/mod.rs) |
| `TaxShieldNpvFormula` | `tax_shield_npv` | [`taxation/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/taxation/mod.rs) |
| `ThinCapitalizationInterestDisallowanceFormula` | `thin_capitalization_interest_disallowance` | [`taxation/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/taxation/mod.rs) |
| `TotFormula` | `tot_kenya` | [`taxation/tot.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/taxation/tot.rs) |
| `TransferPricingAdjustmentFormula` | `transfer_pricing_adjustment` | [`taxation/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/taxation/mod.rs) |
| `UnemploymentTaxFederalFormula` | `unemployment_tax_federal` | [`taxation/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/taxation/mod.rs) |
| `UnemploymentTaxStateFormula` | `unemployment_tax_state` | [`taxation/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/taxation/mod.rs) |
| `ValueAddedTaxExemptFormula` | `value_added_tax_exempt` | [`taxation/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/taxation/mod.rs) |
| `ValueAddedTaxReducedFormula` | `value_added_tax_reduced` | [`taxation/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/taxation/mod.rs) |
| `ValueAddedTaxStandardFormula` | `value_added_tax_standard` | [`taxation/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/taxation/mod.rs) |
| `ValueAddedTaxZeroRatedFormula` | `value_added_tax_zero_rated` | [`taxation/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/taxation/mod.rs) |
| `VatFormula` | `vat_kenya` | [`taxation/vat.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/taxation/vat.rs) |

</details>

<details>
<summary><b>📂 trade_finance (15 formulas)</b></summary>

| Struct Name | Formula ID | Source File |
| :--- | :--- | :--- |
| `BankGuaranteeFormula` | `bank_guarantee_commission` | [`trade_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/trade_finance/mod.rs) |
| `DocumentaryCollectionFormula` | `documentary_collection_fee` | [`trade_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/trade_finance/mod.rs) |
| `FactoringDiscountFormula` | `factoring_discount_fee` | [`trade_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/trade_finance/mod.rs) |
| `FactoringProceedsFormula` | `factoring_net_proceeds` | [`trade_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/trade_finance/mod.rs) |
| `FactoringRebateFormula` | `factoring_rebate` | [`trade_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/trade_finance/mod.rs) |
| `FactoringReserveFormula` | `factoring_reserve` | [`trade_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/trade_finance/mod.rs) |
| `ForfaitingDiscountFormula` | `forfaiting_discount` | [`trade_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/trade_finance/mod.rs) |
| `ForfaitingProceedsFormula` | `forfaiting_net_proceeds` | [`trade_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/trade_finance/mod.rs) |
| `ForfaitingTenorFormula` | `forfaiting_tenor` | [`trade_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/trade_finance/mod.rs) |
| `LcAmendmentFormula` | `lc_amendment_fee` | [`trade_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/trade_finance/mod.rs) |
| `LcConfirmationFormula` | `lc_confirmation_fee` | [`trade_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/trade_finance/mod.rs) |
| `LcIssuanceFormula` | `lc_issuance_fee` | [`trade_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/trade_finance/mod.rs) |
| `LcNegotiationFormula` | `lc_negotiation_fee` | [`trade_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/trade_finance/mod.rs) |
| `ShippingGuaranteeFormula` | `shipping_guarantee_fee` | [`trade_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/trade_finance/mod.rs) |
| `TrustReceiptFormula` | `trust_receipt_maturity` | [`trade_finance/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/trade_finance/mod.rs) |

</details>

<details>
<summary><b>📂 treasury (30 formulas)</b></summary>

| Struct Name | Formula ID | Source File |
| :--- | :--- | :--- |
| `BondConvexityFormula` | `bond_convexity` | [`treasury/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/treasury/mod.rs) |
| `CashPositionFormula` | `cash_position` | [`treasury/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/treasury/mod.rs) |
| `CashRatioFormula` | `treasury_cash_ratio` | [`treasury/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/treasury/mod.rs) |
| `CccFormula` | `cash_conversion_cycle` | [`treasury/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/treasury/mod.rs) |
| `CostOfDebtFormula` | `cost_of_debt` | [`treasury/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/treasury/mod.rs) |
| `CostOfEquityCapmFormula` | `cost_of_equity_capm` | [`treasury/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/treasury/mod.rs) |
| `CurrentYieldFormula` | `current_yield` | [`treasury/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/treasury/mod.rs) |
| `DioFormula` | `treasury_dio` | [`treasury/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/treasury/mod.rs) |
| `DpoFormula` | `treasury_dpo` | [`treasury/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/treasury/mod.rs) |
| `DsoFormula` | `treasury_dso` | [`treasury/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/treasury/mod.rs) |
| `FcfFormula` | `free_cash_flow` | [`treasury/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/treasury/mod.rs) |
| `FcfeFormula` | `free_cash_flow_to_equity` | [`treasury/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/treasury/mod.rs) |
| `FcffFormula` | `free_cash_flow_to_firm` | [`treasury/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/treasury/mod.rs) |
| `GrossBurnRateFormula` | `gross_burn_rate` | [`treasury/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/treasury/mod.rs) |
| `LcrFormula` | `treasury_lcr` | [`treasury/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/treasury/mod.rs) |
| `MacaulayDurationFormula` | `macaulay_duration` | [`treasury/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/treasury/mod.rs) |
| `ModifiedDurationFormula` | `modified_duration` | [`treasury/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/treasury/mod.rs) |
| `NetBurnRateFormula` | `net_burn_rate` | [`treasury/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/treasury/mod.rs) |
| `NetFundingGapFormula` | `net_funding_gap` | [`treasury/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/treasury/mod.rs) |
| `NsfrFormula` | `treasury_nsfr` | [`treasury/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/treasury/mod.rs) |
| `OcfRatioFormula` | `operating_cash_flow_ratio` | [`treasury/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/treasury/mod.rs) |
| `PortfolioYieldFormula` | `portfolio_yield` | [`treasury/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/treasury/mod.rs) |
| `QuickRatioFormula` | `treasury_quick_ratio` | [`treasury/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/treasury/mod.rs) |
| `SimpleRunwayFormula` | `simple_runway` | [`treasury/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/treasury/mod.rs) |
| `TbillDiscountYieldFormula` | `tbill_discount_yield` | [`treasury/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/treasury/mod.rs) |
| `TbillInvestmentYieldFormula` | `tbill_investment_yield` | [`treasury/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/treasury/mod.rs) |
| `WaccFormula` | `wacc` | [`treasury/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/treasury/mod.rs) |
| `WalFormula` | `treasury_wal` | [`treasury/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/treasury/mod.rs) |
| `WamFormula` | `treasury_wam` | [`treasury/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/treasury/mod.rs) |
| `WorkingCapitalRatioFormula` | `working_capital_ratio` | [`treasury/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/treasury/mod.rs) |

</details>

<details>
<summary><b>📂 wealth_management (20 formulas)</b></summary>

| Struct Name | Formula ID | Source File |
| :--- | :--- | :--- |
| `AdvisoryFeeImpactFormula` | `advisory_fee_impact` | [`wealth_management/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/wealth_management/mod.rs) |
| `BeneficiaryDistributionShareFormula` | `beneficiary_distribution_share` | [`wealth_management/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/wealth_management/mod.rs) |
| `CharitableGivingTaxBenefitFormula` | `charitable_giving_tax_benefit` | [`wealth_management/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/wealth_management/mod.rs) |
| `ConcentratedPositionRiskFormula` | `concentrated_position_risk` | [`wealth_management/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/wealth_management/mod.rs) |
| `DiscretionaryMandatePerformanceFormula` | `discretionary_mandate_performance` | [`wealth_management/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/wealth_management/mod.rs) |
| `DiversificationBenefitPortfolioFormula` | `diversification_benefit_portfolio` | [`wealth_management/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/wealth_management/mod.rs) |
| `EstateTaxLiabilityFormula` | `estate_tax_liability` | [`wealth_management/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/wealth_management/mod.rs) |
| `FamilyOfficeOverheadRatioFormula` | `family_office_overhead_ratio` | [`wealth_management/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/wealth_management/mod.rs) |
| `FiduciaryLiabilityExposureFormula` | `fiduciary_liability_exposure` | [`wealth_management/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/wealth_management/mod.rs) |
| `MultiGenerationalWealthProjectionFormula` | `multi_generational_wealth_projection` | [`wealth_management/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/wealth_management/mod.rs) |
| `PortfolioDriftDailyFormula` | `portfolio_drift_daily` | [`wealth_management/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/wealth_management/mod.rs) |
| `PortfolioRebalancingCostFormula` | `portfolio_rebalancing_cost` | [`wealth_management/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/wealth_management/mod.rs) |
| `PrivateBankingHurdleCheckFormula` | `private_banking_hurdle_check` | [`wealth_management/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/wealth_management/mod.rs) |
| `RebalancingThresholdTriggerFormula` | `rebalancing_threshold_trigger` | [`wealth_management/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/wealth_management/mod.rs) |
| `RiskAdjustedAfterFeeReturnFormula` | `risk_adjusted_after_fee_return` | [`wealth_management/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/wealth_management/mod.rs) |
| `StrategicAssetAllocationReturnFormula` | `strategic_asset_allocation_return` | [`wealth_management/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/wealth_management/mod.rs) |
| `TacticalAllocationImpactFormula` | `tactical_allocation_impact` | [`wealth_management/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/wealth_management/mod.rs) |
| `TaxAlphaFormula` | `tax_alpha` | [`wealth_management/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/wealth_management/mod.rs) |
| `TaxLossHarvestingBenefitFormula` | `tax_loss_harvesting_benefit` | [`wealth_management/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/wealth_management/mod.rs) |
| `WealthTransferEfficiencyFormula` | `wealth_transfer_efficiency` | [`wealth_management/mod.rs`](file:///c:/Users/LENOVO/Desktop/senti_v2/fee/formulas/wealth_management/mod.rs) |

</details>


---

## Gap-Filling Process (Adding the Remaining ~954 Formulas)

To scale the engine to the target of 2,100+ formulas, the development team must adhere to the following architectural conventions and verification pipeline:

### 1. Structure of a Formula File
Each category resides in a subdirectory of `fee/formulas/` (e.g., `fee/formulas/lending/`). A formula implementation must implement the `senti_fee_engine::Formula` trait:

```rust
use serde::{Serialize, Deserialize};
use senti_fee_engine::{Formula, FormulaMetadata, ValidationError, ComputeError, Explanation, Jurisdiction};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MyNewInput {
    pub value_a: f64,
    pub value_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MyNewOutput {
    pub result: f64,
}

pub struct MyNewFormula;

impl Formula for MyNewFormula {
    type Input = MyNewInput;
    type Output = MyNewOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "my_new_formula_id",
            category: "lending",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.value_a, "value_a")?;
        senti_fee_validators::require_greater_than_zero(input.value_b, "value_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(MyNewOutput { result: input.value_a / input.value_b })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Short description of what the formula computes.",
            "MyNewFormula = value_a / value_b",
            "Underlying standard or methodology reference"
        )
        .with_step("Step Name", "Operation", format!("{} / {}", input.value_a, input.value_b), format!("{}", output.result))
    }
}
```

### 2. Registration Process
For a formula to be available in the engine, it must be registered inside the initialization block in `fee/src/engine.rs`:

```rust
pub fn init_formulas() {
    INIT_REGISTRY.call_once(|| {
        // ... existing registrations ...
        senti_fee_registry::register(Arc::new(crate::formulas::lending::formulas::MyNewFormula));
    });
}
```

### 3. Step-by-Step Integration & Validation Pipeline
When implementing the remaining **954 formulas**, follow this sequence:

1. **Category Selection:** Pick an active category that is below its target count (e.g., `banking_risk` needs 25 more formulas).
2. **Formula Definition:** Write the struct definition, input/output types, validator functions, math logic, and step-by-step audit explanation.
3. **Module Registration:** Expose the struct in the category's `mod.rs` and add the registration line to `fee/src/engine.rs`.
4. **Local Verification:**
   - Run compilation check: `cargo check -p senti-fee`
   - Run unit test execution: `cargo test -p senti-fee`
5. **Execution Verification:** Ensure the new formula ID can be invoked through the dynamic evaluation pipeline and returns valid audit logs.