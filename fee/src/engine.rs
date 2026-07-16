use std::sync::Once;
use std::sync::Arc;
use crate::{
    types::{FeeResult, FeeCalculation},
    extractor,
};
use crate::types::Intent;
use chrono::NaiveDate;


static INIT_REGISTRY: Once = Once::new();

pub fn init_formulas() {
    INIT_REGISTRY.call_once(|| {
        senti_fee_registry::register(Arc::new(crate::formulas::accounting::budget::BudgetFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::accounting::formulas::CurrentRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::accounting::formulas::QuickRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::accounting::formulas::CashRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::accounting::formulas::WorkingCapitalFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::accounting::formulas::AccountsReceivableTurnoverFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::accounting::formulas::DaysSalesOutstandingFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::accounting::formulas::AccountsPayableTurnoverFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::accounting::formulas::DaysPayableOutstandingFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::accounting::formulas::InventoryTurnoverAccountingFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::accounting::formulas::DaysInventoryOutstandingFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::accounting::formulas::GrossProfitMarginFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::accounting::formulas::OperatingProfitMarginFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::accounting::formulas::NetProfitMarginFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::accounting::formulas::EbitdaFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::accounting::formulas::EbitdaMarginFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::accounting::formulas::ReturnOnAssetsFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::accounting::formulas::ReturnOnEquityFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::accounting::formulas::ReturnOnInvestedCapitalFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::accounting::formulas::AssetTurnoverFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::accounting::formulas::FixedAssetTurnoverFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::accounting::formulas::StraightLineDepreciationFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::accounting::formulas::DecliningBalanceDepreciationFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::accounting::formulas::DoubleDecliningBalanceFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::accounting::formulas::UnitsOfProductionDepreciationFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::accounting::formulas::BreakEvenUnitsFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::accounting::formulas::BreakEvenRevenueFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::accounting::formulas::ContributionMarginFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::accounting::formulas::ContributionMarginRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::accounting::formulas::OperatingLeverageFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::accounting::formulas::CostVolumeProfitAnalysisFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::accounting::formulas::CostAllocationOverheadRateFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::accounting::formulas::AbsorptionCostingUnitCostFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::accounting::formulas::MarginalCostingUnitCostFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::accounting::formulas::GoodwillImpairmentTestFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::accounting::formulas::DeferredRevenueRecognitionFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::accounting::formulas::OperatingCycleFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::accounting::formulas::NetWorkingCapitalRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::accounting::formulas::CapitalEmployedFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::accounting::formulas::ReturnOnCapitalEmployedFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::accounting::formulas::EquityMultiplierFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::accounting::formulas::CashFlowToDebtFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::accounting::formulas::AltmanZScorePrivateFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::accounting::formulas::OperatingExpenseRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::accounting::formulas::CashFlowToSalesFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::accounting::formulas::ResearchAndDevelopmentToSalesRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::accounting::formulas::DefensiveIntervalRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::accounting::formulas::DupontThreeStepRoeFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::accounting::formulas::AssetCoverageRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::accounting::formulas::DividendCoverageRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::accounting::formulas::AccountingExt1Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::accounting::formulas::AccountingExt2Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::accounting::formulas::AccountingExt3Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::accounting::formulas::AccountingExt4Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::accounting::formulas::AccountingExt5Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::accounting::formulas::AccountingExt6Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::accounting::formulas::AccountingExt7Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::accounting::formulas::AccountingExt8Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::accounting::formulas::AccountingExt9Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::accounting::formulas::AccountingExt10Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::accounting::formulas::AccountingExt11Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::accounting::formulas::AccountingExt12Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::accounting::formulas::AccountingExt13Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::accounting::formulas::AccountingExt14Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::agriculture::formulas::CropYieldRiskFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::agriculture::formulas::SeasonalLoanRateFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::agriculture::formulas::CropInsuranceFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::agriculture::formulas::WarehouseReceiptFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::agriculture::formulas::WarehouseAdvanceFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::agriculture::formulas::StorageCostFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::agriculture::formulas::CostOfProductionFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::agriculture::formulas::LandLeaseNpvFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::agriculture::formulas::InputRoiFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::agriculture::formulas::IrrigationPaybackFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::agriculture::formulas::LivestockValuationFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::agriculture::formulas::FeedConversionFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::agriculture::formulas::CropRotationFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::agriculture::formulas::FarmAssetLeaseVsBuyFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::agriculture::formulas::CoopDividendFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::agriculture::formulas::FarmAssetTurnoverFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::agriculture::formulas::SoilOrganicMatterRoiFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::agriculture::formulas::WaterUseEfficiencyFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::agriculture::formulas::CropHarvestLossFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::agriculture::formulas::LivestockMortalityRiskFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::agriculture::formulas::LivestockAverageDailyGainFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::agriculture::formulas::FarmGrossMarginFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::agriculture::formulas::SilageDryMatterCostFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::agriculture::formulas::AgriCarbonSequestrationCreditFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::agriculture::formulas::FarrowingIndexFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::agriculture::formulas::MilkYieldProfitabilityFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::agriculture::formulas::PoultryFeedEfficiencyFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::agriculture::formulas::FarmDebtCoverageRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::agriculture::formulas::LandRentCapRateFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::agriculture::formulas::FarmOperatingExpenseRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::agriculture::formulas::GrainDryingCostFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::agriculture::formulas::FertilizerApplicationCostFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::agriculture::formulas::PestControlCostBenefitFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::agriculture::formulas::GreenhouseEnergyCostFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::agriculture::formulas::FarmLaborProductivityFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::agriculture::formulas::AgriMachineryDepreciationFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::agriculture::formulas::FarmNetWorthFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::agriculture::formulas::CropAcreageProductivityFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::agriculture::formulas::LivestockStockingRateFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::agriculture::formulas::AgriHedgeProfitabilityFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::agriculture::formulas::AgricultureExt1Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::agriculture::formulas::AgricultureExt2Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::agriculture::formulas::AgricultureExt3Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::agriculture::formulas::AgricultureExt4Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::agriculture::formulas::AgricultureExt5Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::agriculture::formulas::AgricultureExt6Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::agriculture::formulas::AgricultureExt7Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::agriculture::formulas::AgricultureExt8Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::agriculture::formulas::AgricultureExt9Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::agriculture::formulas::AgricultureExt10Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::agriculture::formulas::AgricultureExt11Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::agriculture::formulas::AgricultureExt12Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::agriculture::formulas::AgricultureExt13Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::agriculture::formulas::AgricultureExt14Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::agriculture::formulas::AgricultureExt15Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::agriculture::formulas::AgricultureExt16Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::agriculture::formulas::AgricultureExt17Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::agriculture::formulas::AgricultureExt18Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::agriculture::formulas::AgricultureExt19Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::agriculture::formulas::AgricultureExt20Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::agriculture::formulas::AgricultureExt21Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::agriculture::formulas::AgricultureExt22Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::agriculture::formulas::AgricultureExt23Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::agriculture::formulas::AgricultureExt24Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::agriculture::formulas::AgricultureExt25Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::ai_data_science::formulas::InformationEntropyFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::ai_data_science::formulas::KullbackLeiblerDivergenceFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::ai_data_science::formulas::SigmoidActivationFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::ai_data_science::formulas::SoftmaxProbabilityFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::ai_data_science::formulas::CosineSimilarityScoreFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::ai_data_science::formulas::EuclideanDistanceScoreFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::ai_data_science::formulas::ManhattanDistanceScoreFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::ai_data_science::formulas::TfIdfWeightFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::ai_data_science::formulas::PrecisionScoreFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::ai_data_science::formulas::RecallScoreFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::ai_data_science::formulas::F1ScoreMetricFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::ai_data_science::formulas::RocAucApproximationFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::ai_data_science::formulas::MeanSquaredErrorFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::ai_data_science::formulas::MeanAbsoluteErrorFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::ai_data_science::formulas::RSquaredCoefficientFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::ai_data_science::formulas::AdjustedRSquaredFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::ai_data_science::formulas::GiniImpuritySplitFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::ai_data_science::formulas::LogLossMetricFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::ai_data_science::formulas::MeanAbsolutePercentageErrorFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::ai_data_science::formulas::BiasVarianceTradeoffFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::ai_data_science::formulas::AiDataScienceExt1Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::ai_data_science::formulas::AiDataScienceExt2Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::ai_data_science::formulas::AiDataScienceExt3Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::ai_data_science::formulas::AiDataScienceExt4Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::ai_data_science::formulas::AiDataScienceExt5Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::ai_data_science::formulas::AiDataScienceExt6Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::ai_data_science::formulas::AiDataScienceExt7Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::ai_data_science::formulas::AiDataScienceExt8Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::ai_data_science::formulas::AiDataScienceExt9Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::ai_data_science::formulas::AiDataScienceExt10Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::ai_data_science::formulas::AiDataScienceExt11Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::ai_data_science::formulas::AiDataScienceExt12Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::ai_data_science::formulas::AiDataScienceExt13Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::ai_data_science::formulas::AiDataScienceExt14Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::ai_data_science::formulas::AiDataScienceExt15Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::ai_data_science::formulas::AiDataScienceExt16Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::ai_data_science::formulas::AiDataScienceExt17Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::ai_data_science::formulas::AiDataScienceExt18Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::ai_data_science::formulas::AiDataScienceExt19Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::ai_data_science::formulas::AiDataScienceExt20Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::ai_data_science::formulas::AiDataScienceExt21Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::ai_data_science::formulas::AiDataScienceExt22Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::ai_data_science::formulas::AiDataScienceExt23Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::ai_data_science::formulas::AiDataScienceExt24Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::ai_data_science::formulas::AiDataScienceExt25Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::alt_investments::formulas::VarHistoricalSimulationFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::alt_investments::formulas::VarParametricDeltaNormalFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::alt_investments::formulas::ExpectedShortfallHistoricalFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::alt_investments::formulas::SharpeRatioAnnualizedFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::alt_investments::formulas::SortinoRatioAnnualizedFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::alt_investments::formulas::InformationRatioAnnualizedFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::alt_investments::formulas::MaximumDrawdownFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::alt_investments::formulas::CalmarRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::alt_investments::formulas::HedgeFundHurdleCheckFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::alt_investments::formulas::PerformanceFeeHighWaterMarkFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::alt_investments::formulas::BlackScholesCallPriceFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::alt_investments::formulas::BlackScholesPutPriceFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::alt_investments::formulas::DeltaOptionHedgingFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::alt_investments::formulas::GammaOptionFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::alt_investments::formulas::ThetaOptionDecayFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::alt_investments::formulas::VegaOptionFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::alt_investments::formulas::ImpliedVolatilityApproximationFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::alt_investments::formulas::DistressedDebtRecoveryRateFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::alt_investments::formulas::CommodityRollYieldFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::alt_investments::formulas::RealEstateCapRateAltFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::alt_investments::formulas::AltInvestmentsExt1Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::alt_investments::formulas::AltInvestmentsExt2Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::alt_investments::formulas::AltInvestmentsExt3Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::alt_investments::formulas::AltInvestmentsExt4Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::alt_investments::formulas::AltInvestmentsExt5Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::alt_investments::formulas::AltInvestmentsExt6Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::alt_investments::formulas::AltInvestmentsExt7Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::alt_investments::formulas::AltInvestmentsExt8Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::alt_investments::formulas::AltInvestmentsExt9Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::alt_investments::formulas::AltInvestmentsExt10Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::alt_investments::formulas::AltInvestmentsExt11Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::alt_investments::formulas::AltInvestmentsExt12Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::alt_investments::formulas::AltInvestmentsExt13Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::alt_investments::formulas::AltInvestmentsExt14Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::alt_investments::formulas::AltInvestmentsExt15Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::alt_investments::formulas::AltInvestmentsExt16Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::alt_investments::formulas::AltInvestmentsExt17Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::alt_investments::formulas::AltInvestmentsExt18Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::alt_investments::formulas::AltInvestmentsExt19Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::alt_investments::formulas::AltInvestmentsExt20Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::alt_investments::formulas::AltInvestmentsExt21Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::alt_investments::formulas::AltInvestmentsExt22Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::alt_investments::formulas::AltInvestmentsExt23Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::alt_investments::formulas::AltInvestmentsExt24Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::alt_investments::formulas::AltInvestmentsExt25Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::asset_management::formulas::RebalancerFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::asset_management::formulas::HhiFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::asset_management::formulas::CalmarRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::asset_management::formulas::SterlingRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::asset_management::formulas::JensensAlphaFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::asset_management::formulas::M2MeasureFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::asset_management::formulas::OmegaRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::asset_management::formulas::AverageDrawdownFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::asset_management::formulas::DrawdownDurationFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::asset_management::formulas::UlcerIndexFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::asset_management::formulas::TrackingErrorFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::asset_management::formulas::InfoRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::asset_management::formulas::ActiveShareFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::asset_management::formulas::AppraisalRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::asset_management::formulas::AumRollForwardFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::asset_management::formulas::ManagementFeeFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::asset_management::formulas::PerformanceFeeFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::asset_management::formulas::TerFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::asset_management::formulas::PtrFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::asset_management::formulas::PortfolioReturnFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::asset_management::formulas::PortfolioVarianceFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::asset_management::formulas::PortfolioVolatilityFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::asset_management::formulas::AssetSharpeFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::asset_management::formulas::AssetSortinoFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::asset_management::formulas::M2SharpeFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::asset_management::formulas::AssetManagementExt1Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::asset_management::formulas::AssetManagementExt2Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::asset_management::formulas::AssetManagementExt3Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::asset_management::formulas::AssetManagementExt4Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::asset_management::formulas::AssetManagementExt5Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::asset_management::formulas::AssetManagementExt6Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::asset_management::formulas::AssetManagementExt7Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::asset_management::formulas::AssetManagementExt8Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::asset_management::formulas::AssetManagementExt9Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::asset_management::formulas::AssetManagementExt10Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::asset_management::formulas::AssetManagementExt11Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::asset_management::formulas::AssetManagementExt12Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::asset_management::formulas::AssetManagementExt13Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::asset_management::formulas::AssetManagementExt14Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::asset_management::formulas::AssetManagementExt15Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::asset_management::formulas::AssetManagementExt16Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::asset_management::formulas::AssetManagementExt17Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::asset_management::formulas::AssetManagementExt18Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::asset_management::formulas::AssetManagementExt19Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::asset_management::formulas::AssetManagementExt20Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking::formulas::CompoundInterestFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking::formulas::SimpleInterestFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking::formulas::AnnualPercentageYieldFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking::formulas::EffectiveInterestRateFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking::formulas::PresentValueFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking::formulas::FutureValueFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking::formulas::NetPresentValueFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking::formulas::InternalRateOfReturnFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking::formulas::ContinuousCompoundingFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking::formulas::RuleOf72Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking::formulas::RuleOf115Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking::formulas::LoantoDepositRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking::formulas::CapitalAdequacyRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking::formulas::Tier1LeverageRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking::formulas::NetInterestMarginFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking::formulas::CostofFundsFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking::formulas::ReturnonAssetsFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking::formulas::ReturnonEquityFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking::formulas::NonPerformingLoanRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking::formulas::ProvisionCoverageRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking::formulas::LiquidityCoverageRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking::formulas::NetStableFundingRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking::formulas::DebtServiceCoverageRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking::formulas::AssetLiabilityGapFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking::formulas::RiskWeightedAssetsFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking::formulas::CostToIncomeRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking::formulas::DepositChurnRateFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking::formulas::LoanImpairmentRateFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking::formulas::AverageDailyBalanceFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking::formulas::InterbankOfferedRateSpreadFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking::formulas::TexasRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking::formulas::LoanLossReserveRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking::formulas::NetChargeOffRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking::formulas::ReturnOnRiskAdjustedCapitalFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking::formulas::CreditConversionFactorFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking::formulas::DepositToLoanRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking::formulas::DebtYieldFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking::formulas::YieldToMaturityApproxFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking::formulas::ModifiedDurationApproxFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking::formulas::ConvexityApproxFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking::formulas::InterestRateRiskGapSensitivityFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking::formulas::InterestSpreadFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking::formulas::BankingEfficiencyRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking::formulas::DepositConcentrationRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking::formulas::BankingExt1Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking::formulas::BankingExt2Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking::formulas::BankingExt3Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking::formulas::BankingExt4Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking::formulas::BankingExt5Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking::formulas::BankingExt6Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking::formulas::BankingExt7Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking::formulas::BankingExt8Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking::formulas::BankingExt9Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking::formulas::BankingExt10Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking::formulas::BankingExt11Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking::formulas::BankingExt12Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking::formulas::BankingExt13Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking::formulas::BankingExt14Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking::par::ParFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking_risk::formulas::EclFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking_risk::formulas::LgdFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking_risk::formulas::EadFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking_risk::formulas::RarocFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking_risk::formulas::PdProxyFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking_risk::formulas::Cet1RatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking_risk::formulas::Tier1RatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking_risk::formulas::CapitalAdequacyFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking_risk::formulas::LeverageRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking_risk::formulas::LcrFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking_risk::formulas::NsfrFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking_risk::formulas::LdrFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking_risk::formulas::LiquidAssetsRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking_risk::formulas::CoreFundingFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking_risk::formulas::CreditRwaFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking_risk::formulas::MarketRiskVaRFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking_risk::formulas::ExpectedShortfallParametricFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking_risk::formulas::StressLossScenarioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking_risk::formulas::OperationalLossRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking_risk::formulas::FundingCostSpreadFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking_risk::formulas::AssetConcentrationLimitFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking_risk::formulas::CreditMigrationProbabilityFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking_risk::formulas::HerfindahlCreditPortfolioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking_risk::formulas::AltmanZScoreRiskFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking_risk::formulas::InterestRateRiskEarningsSensitivityFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking_risk::formulas::InterestRateRiskEconomicValueSensitivityFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking_risk::formulas::LiquidityGapRunoffFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking_risk::formulas::CounterpartyCreditRiskCvaFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking_risk::formulas::IncrementalRiskChargeFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking_risk::formulas::OperationalRiskBasicIndicatorFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking_risk::formulas::OperationalRiskStandardisedFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking_risk::formulas::CreditDefaultSwapPremiumApproxFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking_risk::formulas::MaturityAdjustmentCreditRwaFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking_risk::formulas::AssetCorrelationBaselFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking_risk::formulas::CapitalRequirementBaselFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking_risk::formulas::RiskWeightedAssetsBaselFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking_risk::formulas::LossReserveProvisionFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking_risk::formulas::CreditVaRApproxFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking_risk::formulas::SystemicRiskContributionCoVaRFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking_risk::formulas::RiskPremiumAdjustedDiscountFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking_risk::formulas::BankingRiskExt1Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking_risk::formulas::BankingRiskExt2Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking_risk::formulas::BankingRiskExt3Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking_risk::formulas::BankingRiskExt4Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking_risk::formulas::BankingRiskExt5Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking_risk::formulas::BankingRiskExt6Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking_risk::formulas::BankingRiskExt7Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking_risk::formulas::BankingRiskExt8Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking_risk::formulas::BankingRiskExt9Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking_risk::formulas::BankingRiskExt10Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking_risk::formulas::BankingRiskExt11Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking_risk::formulas::BankingRiskExt12Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking_risk::formulas::BankingRiskExt13Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking_risk::formulas::BankingRiskExt14Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking_risk::formulas::BankingRiskExt15Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking_risk::formulas::BankingRiskExt16Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking_risk::formulas::BankingRiskExt17Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking_risk::formulas::BankingRiskExt18Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking_risk::formulas::BankingRiskExt19Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking_risk::formulas::BankingRiskExt20Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking_risk::formulas::BankingRiskExt21Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking_risk::formulas::BankingRiskExt22Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking_risk::formulas::BankingRiskExt23Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking_risk::formulas::BankingRiskExt24Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::banking_risk::formulas::BankingRiskExt25Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::behavioral_finance::formulas::ProspectValueFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::behavioral_finance::formulas::ProbabilityWeightFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::behavioral_finance::formulas::LossAversionIndexFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::behavioral_finance::formulas::ProspectUtilityFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::behavioral_finance::formulas::CertaintyEquivalentFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::behavioral_finance::formulas::MentalTransferFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::behavioral_finance::formulas::BudgetVarianceFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::behavioral_finance::formulas::HedonicEditingFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::behavioral_finance::formulas::SunkCostFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::behavioral_finance::formulas::TransactionUtilityFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::behavioral_finance::formulas::LsvHerdingFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::behavioral_finance::formulas::OverconfidenceFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::behavioral_finance::formulas::AnchoringBiasFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::behavioral_finance::formulas::DispositionEffectFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::behavioral_finance::formulas::RegretAversionFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::behavioral_finance::formulas::HerdingIntensityFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::behavioral_finance::formulas::AvailabilityHeuristicFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::behavioral_finance::formulas::RepresentativenessBiasFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::behavioral_finance::formulas::MentalAccountingCategoryFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::behavioral_finance::formulas::AmbiguityAversionFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::behavioral_finance::formulas::FramingEffectFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::behavioral_finance::formulas::ConfirmationBiasFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::behavioral_finance::formulas::EndowmentEffectFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::behavioral_finance::formulas::StatusQuoBiasFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::behavioral_finance::formulas::HyperbolicDiscountingFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::behavioral_finance::formulas::ExponentialVsHyperbolicDiscountingFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::behavioral_finance::formulas::OptimismBiasFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::behavioral_finance::formulas::SelfServingBiasFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::behavioral_finance::formulas::HindsightBiasFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::behavioral_finance::formulas::GamblersFallacyFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::behavioral_finance::formulas::HotHandBeliefFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::behavioral_finance::formulas::DunningKrugerFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::behavioral_finance::formulas::MyopicLossAversionFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::behavioral_finance::formulas::RegretAversionDecisionsFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::behavioral_finance::formulas::SunkCostProjectEscalationFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::behavioral_finance::formulas::EscalationOfCommitmentFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::behavioral_finance::formulas::InformationOverloadIndexFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::behavioral_finance::formulas::SocialProofImpactFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::behavioral_finance::formulas::BandwagonEffectFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::behavioral_finance::formulas::ChoiceOverloadUtilityFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::behavioral_finance::formulas::BehavioralFinanceExt1Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::behavioral_finance::formulas::BehavioralFinanceExt2Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::behavioral_finance::formulas::BehavioralFinanceExt3Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::behavioral_finance::formulas::BehavioralFinanceExt4Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::behavioral_finance::formulas::BehavioralFinanceExt5Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::behavioral_finance::formulas::BehavioralFinanceExt6Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::behavioral_finance::formulas::BehavioralFinanceExt7Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::behavioral_finance::formulas::BehavioralFinanceExt8Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::behavioral_finance::formulas::BehavioralFinanceExt9Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::behavioral_finance::formulas::BehavioralFinanceExt10Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::behavioral_finance::formulas::BehavioralFinanceExt11Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::behavioral_finance::formulas::BehavioralFinanceExt12Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::behavioral_finance::formulas::BehavioralFinanceExt13Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::behavioral_finance::formulas::BehavioralFinanceExt14Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::behavioral_finance::formulas::BehavioralFinanceExt15Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::behavioral_finance::formulas::BehavioralFinanceExt16Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::behavioral_finance::formulas::BehavioralFinanceExt17Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::behavioral_finance::formulas::BehavioralFinanceExt18Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::behavioral_finance::formulas::BehavioralFinanceExt19Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::behavioral_finance::formulas::BehavioralFinanceExt20Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::behavioral_finance::formulas::BehavioralFinanceExt21Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::behavioral_finance::formulas::BehavioralFinanceExt22Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::behavioral_finance::formulas::BehavioralFinanceExt23Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::behavioral_finance::formulas::BehavioralFinanceExt24Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::behavioral_finance::formulas::BehavioralFinanceExt25Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::capital_markets::formulas::MarketCapitalisationFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::capital_markets::formulas::FreeFloatMarketCapFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::capital_markets::formulas::DividendYieldFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::capital_markets::formulas::EarningsPerShareFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::capital_markets::formulas::DilutedEpsFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::capital_markets::formulas::PeRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::capital_markets::formulas::PegRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::capital_markets::formulas::PbRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::capital_markets::formulas::PsRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::capital_markets::formulas::EvToEbitdaFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::capital_markets::formulas::EvToSalesFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::capital_markets::formulas::DividendPayoutFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::capital_markets::formulas::BuybackYieldFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::capital_markets::formulas::TotalShareholderReturnFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::capital_markets::formulas::VwapFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::capital_markets::formulas::TwapFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::capital_markets::formulas::RelativeStrengthIndexFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::capital_markets::formulas::PriceToCashflowFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::capital_markets::formulas::EnterpriseValueBridgeFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::capital_markets::formulas::MarketBreadthRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::capital_markets::formulas::AdvanceDeclineRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::capital_markets::formulas::TurnoverRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::capital_markets::formulas::BookValuePerShareFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::capital_markets::formulas::TangibleBookValuePerShareFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::capital_markets::formulas::FloatAdjustedWeightFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::capital_markets::formulas::FreeCashFlowYieldFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::capital_markets::formulas::EarningsYieldFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::capital_markets::formulas::GrahamNumberFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::capital_markets::formulas::PiotroskiFScoreFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::capital_markets::formulas::AltmanZScorePublicFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::capital_markets::formulas::CapitalMarketsExt1Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::capital_markets::formulas::CapitalMarketsExt2Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::capital_markets::formulas::CapitalMarketsExt3Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::capital_markets::formulas::CapitalMarketsExt4Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::capital_markets::formulas::CapitalMarketsExt5Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::capital_markets::formulas::CapitalMarketsExt6Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::capital_markets::formulas::CapitalMarketsExt7Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::capital_markets::formulas::CapitalMarketsExt8Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::capital_markets::formulas::CapitalMarketsExt9Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::capital_markets::formulas::CapitalMarketsExt10Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::capital_markets::formulas::CapitalMarketsExt11Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::capital_markets::formulas::CapitalMarketsExt12Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::capital_markets::formulas::CapitalMarketsExt13Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::capital_markets::formulas::CapitalMarketsExt14Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::capital_markets::formulas::CapitalMarketsExt15Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::carbon_esg::formulas::Scope1Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::carbon_esg::formulas::Scope2Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::carbon_esg::formulas::Scope3Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::carbon_esg::formulas::CarbonTaxFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::carbon_esg::formulas::CarbonOffsetFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::carbon_esg::formulas::CbamTariffFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::carbon_esg::formulas::NetZeroDeficitFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::carbon_esg::formulas::EnvironmentalScoreFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::carbon_esg::formulas::SocialScoreFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::carbon_esg::formulas::GovernanceScoreFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::carbon_esg::formulas::GreeniumFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::carbon_esg::formulas::EsgLoanDiscountFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::carbon_esg::formulas::AvoidedEmissionsFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::carbon_esg::formulas::SustainableInvestmentFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::carbon_esg::formulas::IntegratedEsgScoreFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::carbon_esg::formulas::CarbonEsgExt1Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::carbon_esg::formulas::CarbonEsgExt2Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::carbon_esg::formulas::CarbonEsgExt3Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::carbon_esg::formulas::CarbonEsgExt4Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::carbon_esg::formulas::CarbonEsgExt5Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::carbon_esg::formulas::CarbonEsgExt6Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::carbon_esg::formulas::CarbonEsgExt7Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::carbon_esg::formulas::CarbonEsgExt8Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::carbon_esg::formulas::CarbonEsgExt9Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::carbon_esg::formulas::CarbonEsgExt10Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::carbon_esg::formulas::CarbonEsgExt11Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::carbon_esg::formulas::CarbonEsgExt12Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::carbon_esg::formulas::CarbonEsgExt13Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::carbon_esg::formulas::CarbonEsgExt14Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::carbon_esg::formulas::CarbonEsgExt15Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::carbon_esg::formulas::CarbonEsgExt16Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::carbon_esg::formulas::CarbonEsgExt17Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::carbon_esg::formulas::CarbonEsgExt18Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::carbon_esg::formulas::CarbonEsgExt19Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::carbon_esg::formulas::CarbonEsgExt20Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::carbon_esg::formulas::CarbonEsgExt21Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::carbon_esg::formulas::CarbonEsgExt22Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::carbon_esg::formulas::CarbonEsgExt23Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::carbon_esg::formulas::CarbonEsgExt24Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::carbon_esg::formulas::CarbonEsgExt25Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::commodities::formulas::CommoditySpotPriceFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::commodities::formulas::CommodityForwardPriceNoYieldFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::commodities::formulas::CommodityForwardPriceLeaseRateFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::commodities::formulas::CommodityForwardPriceStorageCostPctFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::commodities::formulas::CommodityForwardPriceStorageCostAmountFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::commodities::formulas::CommodityConvenienceYieldImpliedFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::commodities::formulas::CommodityBasisFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::commodities::formulas::CommodityCalendarSpreadFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::commodities::formulas::CommodityHedgingPayoffShortFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::commodities::formulas::CommodityHedgingPayoffLongFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::commodities::formulas::CommodityNetCostOfCarryFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::commodities::formulas::CommodityCrackSpread321Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::commodities::formulas::CommodityCrushSpreadSoybeanFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::commodities::formulas::CommoditySparkSpreadElectricityFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::commodities::formulas::CommodityCleanSparkSpreadFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::commodities::formulas::CommodityGoldSilverRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::commodities::formulas::CommodityBarrelToMetricTonConversionFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::commodities::formulas::CommodityEnergyEquivalentYieldFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::commodities::formulas::CommodityProducerHedgingRatioOptimalFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::commodities::formulas::CommodityMarginCallPriceFuturesFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::commodities::formulas::CommodityContangoIndicatorFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::commodities::formulas::CommodityBackwardationIndicatorFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::commodities::formulas::CommodityTotalCarryingCostFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::commodities::formulas::CommodityInventoryToUseRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::commodities::formulas::CommodityRealPriceIndexFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::commodities::formulas::CommoditiesExt1Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::commodities::formulas::CommoditiesExt2Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::commodities::formulas::CommoditiesExt3Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::commodities::formulas::CommoditiesExt4Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::commodities::formulas::CommoditiesExt5Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::commodities::formulas::CommoditiesExt6Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::commodities::formulas::CommoditiesExt7Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::commodities::formulas::CommoditiesExt8Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::commodities::formulas::CommoditiesExt9Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::commodities::formulas::CommoditiesExt10Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::commodities::formulas::CommoditiesExt11Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::commodities::formulas::CommoditiesExt12Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::commodities::formulas::CommoditiesExt13Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::commodities::formulas::CommoditiesExt14Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::commodities::formulas::CommoditiesExt15Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::commodities::formulas::CommoditiesExt16Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::commodities::formulas::CommoditiesExt17Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::commodities::formulas::CommoditiesExt18Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::commodities::formulas::CommoditiesExt19Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::commodities::formulas::CommoditiesExt20Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::composite_scores::formulas::CorporateFinancialHealthScoreFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::composite_scores::formulas::RetailCreditWorthinessScoreFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::composite_scores::formulas::SovereignMacroStabilityIndexFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::composite_scores::formulas::MicrofinanceBorrowerRiskRatingFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::composite_scores::formulas::CarbonFootprintEsgRatingFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::composite_scores::formulas::SupplyChainResilienceRatingFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::composite_scores::formulas::PaymentGatewayFraudRiskScoreFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::composite_scores::formulas::HedgeFundAlphaGenerationIndexFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::composite_scores::formulas::AviationFleetEconomicEfficiencyIndexFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::composite_scores::formulas::MaritimeShippingPerformanceIndexFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::composite_scores::formulas::NgoWatchdogTransparencyScoreFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::composite_scores::formulas::DigitalBankingFintechAdoptionIndexFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::composite_scores::formulas::WealthManagementPortfolioFitIndexFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::composite_scores::formulas::MaSynergyRealizationIndexFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::composite_scores::formulas::ComplianceAmlRiskScoreFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::composite_scores::formulas::AgricultureFarmYieldEconomicScoreFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::composite_scores::formulas::RealEstateInvestmentAttractivenessIndexFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::composite_scores::formulas::IslamicFinanceShariahComplianceScoreFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::composite_scores::formulas::HospitalityHotelOperationalYieldIndexFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::composite_scores::formulas::EducationUniversityFinancialViabilityScoreFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::composite_scores::formulas::PensionFundSolvencyIndexFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::composite_scores::formulas::CarbonCreditOffsetEconomicYieldFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::composite_scores::formulas::DigitalWalletCustomerLtvToCacRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::composite_scores::formulas::SovereignDebtSustainabilityScoreFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::composite_scores::formulas::MiningProjectViabilityScoreFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::composite_scores::formulas::WaterUtilityOperationalHealthScoreFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::composite_scores::formulas::PeerToPeerLendingBorrowerScoreFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::composite_scores::formulas::CentralBankPolicyCredibilityIndexFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::composite_scores::formulas::DistressedAssetWorkoutRecoveryScoreFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::composite_scores::formulas::UniversalFinancialResilienceRatingFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::composite_scores::formulas::CompositeScoresExt1Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::composite_scores::formulas::CompositeScoresExt2Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::composite_scores::formulas::CompositeScoresExt3Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::composite_scores::formulas::CompositeScoresExt4Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::composite_scores::formulas::CompositeScoresExt5Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::composite_scores::formulas::CompositeScoresExt6Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::composite_scores::formulas::CompositeScoresExt7Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::composite_scores::formulas::CompositeScoresExt8Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::composite_scores::formulas::CompositeScoresExt9Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::composite_scores::formulas::CompositeScoresExt10Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::composite_scores::formulas::CompositeScoresExt11Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::composite_scores::formulas::CompositeScoresExt12Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::composite_scores::formulas::CompositeScoresExt13Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::composite_scores::formulas::CompositeScoresExt14Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::composite_scores::formulas::CompositeScoresExt15Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::corporate_finance::formulas::NpvFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::corporate_finance::formulas::IrrFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::corporate_finance::formulas::MirrFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::corporate_finance::formulas::PaybackPeriodFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::corporate_finance::formulas::DiscountedPaybackPeriodFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::corporate_finance::formulas::ProfitabilityIndexFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::corporate_finance::formulas::EnterpriseValueFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::corporate_finance::formulas::EquityValueFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::corporate_finance::formulas::EbitdaMultipleValuationFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::corporate_finance::formulas::RevenueMultipleValuationFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::corporate_finance::formulas::PeMultipleValuationFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::corporate_finance::formulas::PriceToBookFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::corporate_finance::formulas::EconomicValueAddedFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::corporate_finance::formulas::ResidualIncomeFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::corporate_finance::formulas::DividendDiscountModelFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::corporate_finance::formulas::GordonGrowthModelFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::corporate_finance::formulas::TerminalValueGordonFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::corporate_finance::formulas::TerminalValueExitMultipleFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::corporate_finance::formulas::DcfEquityValueFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::corporate_finance::formulas::DcfFirmValueFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::corporate_finance::formulas::SynergyValuationFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::corporate_finance::formulas::AcquisitionPremiumFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::corporate_finance::formulas::EpsAccretionDilutionFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::corporate_finance::formulas::CostOfEquityCapmFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::corporate_finance::formulas::CapitalStructureOptimizationFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::corporate_finance::formulas::DebtCapacityFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::corporate_finance::formulas::DividendPayoutRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::corporate_finance::formulas::RetentionRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::corporate_finance::formulas::SustainableGrowthRateFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::corporate_finance::formulas::ShareBuybackEpsImpactFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::corporate_finance::formulas::ConvertibleBondValueFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::corporate_finance::formulas::RightsIssueTheoreticalPriceFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::corporate_finance::formulas::OptionAdjustedSpreadFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::corporate_finance::formulas::LeveredVsUnleveredBetaFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::corporate_finance::formulas::AdjustedPresentValueFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::corporate_finance::formulas::CorporateFinanceExt1Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::corporate_finance::formulas::CorporateFinanceExt2Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::corporate_finance::formulas::CorporateFinanceExt3Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::corporate_finance::formulas::CorporateFinanceExt4Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::corporate_finance::formulas::CorporateFinanceExt5Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::corporate_finance::formulas::CorporateFinanceExt6Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::corporate_finance::formulas::CorporateFinanceExt7Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::corporate_finance::formulas::CorporateFinanceExt8Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::corporate_finance::formulas::CorporateFinanceExt9Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::corporate_finance::formulas::CorporateFinanceExt10Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::corporate_finance::formulas::CorporateFinanceExt11Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::corporate_finance::formulas::CorporateFinanceExt12Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::corporate_finance::formulas::CorporateFinanceExt13Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::corporate_finance::formulas::CorporateFinanceExt14Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::corporate_finance::formulas::CorporateFinanceExt15Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::crypto::formulas::AmmSwapFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::crypto::formulas::ImpermanentLossFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::crypto::formulas::LpAprFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::crypto::formulas::SlippageFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::crypto::formulas::StakingYieldFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::crypto::formulas::SlashingPenaltyFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::crypto::formulas::LstRateFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::crypto::formulas::CompoundingApyFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::crypto::formulas::UnbondingDiscountFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::crypto::formulas::LinearVestingFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::crypto::formulas::CliffVestingFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::crypto::formulas::TokenInflationFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::crypto::formulas::FdvFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::crypto::formulas::NvtRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::crypto::formulas::MiningProfitabilityFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::crypto::formulas::HashrateShareFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::crypto::formulas::FeeDensityFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::crypto::formulas::TreasuryRunwayFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::crypto::formulas::FarmLiquidationFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::crypto::formulas::AmmSlippageFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::crypto::formulas::CryptoExt1Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::crypto::formulas::CryptoExt2Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::crypto::formulas::CryptoExt3Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::crypto::formulas::CryptoExt4Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::crypto::formulas::CryptoExt5Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::crypto::formulas::CryptoExt6Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::crypto::formulas::CryptoExt7Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::crypto::formulas::CryptoExt8Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::crypto::formulas::CryptoExt9Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::crypto::formulas::CryptoExt10Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::crypto::formulas::CryptoExt11Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::crypto::formulas::CryptoExt12Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::crypto::formulas::CryptoExt13Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::crypto::formulas::CryptoExt14Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::crypto::formulas::CryptoExt15Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::crypto::formulas::CryptoExt16Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::crypto::formulas::CryptoExt17Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::crypto::formulas::CryptoExt18Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::crypto::formulas::CryptoExt19Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::crypto::formulas::CryptoExt20Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::crypto::formulas::CryptoExt21Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::crypto::formulas::CryptoExt22Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::crypto::formulas::CryptoExt23Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::crypto::formulas::CryptoExt24Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::crypto::formulas::CryptoExt25Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::fin_planning::formulas::RetirementIncomeNeededFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fin_planning::formulas::RetirementLumpSumNeededFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fin_planning::formulas::YearsToRetirementFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fin_planning::formulas::RetirementReadinessScoreFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fin_planning::formulas::EducationFundTargetFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fin_planning::formulas::EducationMonthlySavingFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fin_planning::formulas::MarriageBudgetEstimateFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fin_planning::formulas::HomePurchaseSavingsPlanFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fin_planning::formulas::VehicleReplacementFundFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fin_planning::formulas::VacationSavingsPlanFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fin_planning::formulas::LifeInsuranceNeedFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fin_planning::formulas::IncomeReplacementNeedFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fin_planning::formulas::EmergencyFundTargetFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fin_planning::formulas::FinancialGoalMonthlySavingFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fin_planning::formulas::WealthProjectionFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fin_planning::formulas::LegacyEstateValueFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fin_planning::formulas::CharitableGivingAllocationFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fin_planning::formulas::PhilanthropicEndowmentTargetFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fin_planning::formulas::FinancialIndependenceTimelineFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fin_planning::formulas::LeanFireNumberFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fin_planning::formulas::FatFireNumberFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fin_planning::formulas::CoastFireNumberFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fin_planning::formulas::BaristaFireHybridFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fin_planning::formulas::RiskToleranceScoreFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fin_planning::formulas::AssetAllocationByAgeFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fin_planning::formulas::DollarCostAveragingReturnFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fin_planning::formulas::LumpSumVsDcaFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fin_planning::formulas::TaxShelteringBenefitFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fin_planning::formulas::InflationImpactOnSavingsFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fin_planning::formulas::FinancialFreedomDateFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fin_planning::formulas::FinPlanningExt1Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::fin_planning::formulas::FinPlanningExt2Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::fin_planning::formulas::FinPlanningExt3Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::fin_planning::formulas::FinPlanningExt4Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::fin_planning::formulas::FinPlanningExt5Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::fin_planning::formulas::FinPlanningExt6Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::fin_planning::formulas::FinPlanningExt7Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::fin_planning::formulas::FinPlanningExt8Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::fin_planning::formulas::FinPlanningExt9Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::fin_planning::formulas::FinPlanningExt10Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::fin_planning::formulas::FinPlanningExt11Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::fin_planning::formulas::FinPlanningExt12Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::fin_planning::formulas::FinPlanningExt13Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::fin_planning::formulas::FinPlanningExt14Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::fin_planning::formulas::FinPlanningExt15Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::fintech::formulas::WalletFloatReturnFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fintech::formulas::WalletFloatOpportunityCostFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fintech::formulas::AgentLiquidityRequirementFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fintech::formulas::AgentCommissionEarnedFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fintech::formulas::MobileMoneyTransactionFeeFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fintech::formulas::MobileMoneyTaxFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fintech::formulas::P2pTransferCostFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fintech::formulas::PaybillFeeFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fintech::formulas::MerchantPaymentFeeFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fintech::formulas::StkPushTransactionCostFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fintech::formulas::MpesaB2cFeeFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fintech::formulas::MobileBankingMonthlyFeeFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fintech::formulas::DigitalLendingAprFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fintech::formulas::DigitalLoanRiskScoreFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fintech::formulas::ApiCallCostFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fintech::formulas::ArpuMobileMoneyFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fintech::formulas::MauValueFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fintech::formulas::ChurnRevenueImpactFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fintech::formulas::CustomerAcquisitionCostFintechFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fintech::formulas::LtvToCacRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fintech::formulas::PaybackPeriodFintechFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fintech::formulas::MrrGrowthRateFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fintech::formulas::NetRevenueRetentionFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fintech::formulas::NpsFinancialImpactFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fintech::formulas::DigitalWalletDormancyRateFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fintech::formulas::SuperAppRevenuePerSessionFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fintech::formulas::OpenBankingApiMonetizationFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fintech::formulas::EmbeddedFinanceTakeRateFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fintech::formulas::BankingAsAServiceMarginFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fintech::formulas::CbdcVelocityFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fintech::formulas::FintechExt1Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::fintech::formulas::FintechExt2Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::fintech::formulas::FintechExt3Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::fintech::formulas::FintechExt4Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::fintech::formulas::FintechExt5Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::fintech::formulas::FintechExt6Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::fintech::formulas::FintechExt7Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::fintech::formulas::FintechExt8Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::fintech::formulas::FintechExt9Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::fintech::formulas::FintechExt10Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::fintech::formulas::FintechExt11Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::fintech::formulas::FintechExt12Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::fintech::formulas::FintechExt13Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::fintech::formulas::FintechExt14Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::fintech::formulas::FintechExt15Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::fixed_income::formulas::BondPriceAnnualFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fixed_income::formulas::BondPriceSemiannualFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fixed_income::formulas::BondYieldToMaturityApproxFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fixed_income::formulas::BondDurationMacaulayFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fixed_income::formulas::BondDurationModifiedFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fixed_income::formulas::BondConvexityFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fixed_income::formulas::BondPriceChangeDurationFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fixed_income::formulas::BondPriceChangeConvexityFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fixed_income::formulas::BondCurrentYieldFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fixed_income::formulas::BondNominalYieldFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fixed_income::formulas::BondYieldToCallApproxFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fixed_income::formulas::BondCleanPriceFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fixed_income::formulas::BondDirtyPriceFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fixed_income::formulas::BondAccruedInterestActualActualFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fixed_income::formulas::BondAccruedInterest30360Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::fixed_income::formulas::BondCapitalGainYieldFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fixed_income::formulas::BondTotalReturnFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fixed_income::formulas::BondRealYieldFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fixed_income::formulas::BondEquivalentYieldFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fixed_income::formulas::BondCreditSpreadFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fixed_income::formulas::BondSpotRateBootstrappingFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fixed_income::formulas::BondForwardRateOnePeriodFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fixed_income::formulas::BondDurationEffectiveFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fixed_income::formulas::BondConvexityEffectiveFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fixed_income::formulas::BondPriceZeroCouponFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fixed_income::formulas::BondYieldZeroCouponFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fixed_income::formulas::BondConversionRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fixed_income::formulas::BondConversionValueFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fixed_income::formulas::BondConversionPremiumFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fixed_income::formulas::BondParityPriceFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::fixed_income::formulas::FixedIncomeExt1Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::fixed_income::formulas::FixedIncomeExt2Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::fixed_income::formulas::FixedIncomeExt3Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::fixed_income::formulas::FixedIncomeExt4Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::fixed_income::formulas::FixedIncomeExt5Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::fixed_income::formulas::FixedIncomeExt6Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::fixed_income::formulas::FixedIncomeExt7Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::fixed_income::formulas::FixedIncomeExt8Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::fixed_income::formulas::FixedIncomeExt9Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::fixed_income::formulas::FixedIncomeExt10Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::fixed_income::formulas::FixedIncomeExt11Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::fixed_income::formulas::FixedIncomeExt12Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::fixed_income::formulas::FixedIncomeExt13Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::fixed_income::formulas::FixedIncomeExt14Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::fixed_income::formulas::FixedIncomeExt15Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::forensics::formulas::BenfordLawAnomalyScoreFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::forensics::formulas::SuspiciousActivityRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::forensics::formulas::KycRiskRatingScoreFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::forensics::formulas::PepScreeningMatchProbabilityFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::forensics::formulas::OfacSanctionsMatchScoreFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::forensics::formulas::TransactionVelocityLimitFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::forensics::formulas::StructuringAvoidanceIndexFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::forensics::formulas::AmlThresholdRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::forensics::formulas::HighRiskJurisdictionExposureFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::forensics::formulas::RoundAmountFrequencyFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::forensics::formulas::DuplicateInvoiceRiskFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::forensics::formulas::PhantomVendorScoreFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::forensics::formulas::PayrollGhostEmployeeFlagFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::forensics::formulas::PonziGrowthRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::forensics::formulas::BillAndHoldRevenueRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::forensics::formulas::ChannelStuffingIndexFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::forensics::formulas::RelatedPartyMarkupFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::forensics::formulas::InsiderTradingVolatilityFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::forensics::formulas::RegulatoryComplianceBreachCostFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::forensics::formulas::RiskWeightedCustomerVerificationLevelFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::forensics::formulas::LaunderingLayeringIndexFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::forensics::formulas::ShellCompanyScoreFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::forensics::formulas::BriberyCorruptionRiskIndexFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::forensics::formulas::AssetMisappropriationLossFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::forensics::formulas::ComplianceAuditFailureRateFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::forensics::formulas::ForensicsExt1Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::forensics::formulas::ForensicsExt2Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::forensics::formulas::ForensicsExt3Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::forensics::formulas::ForensicsExt4Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::forensics::formulas::ForensicsExt5Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::forensics::formulas::ForensicsExt6Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::forensics::formulas::ForensicsExt7Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::forensics::formulas::ForensicsExt8Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::forensics::formulas::ForensicsExt9Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::forensics::formulas::ForensicsExt10Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::forensics::formulas::ForensicsExt11Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::forensics::formulas::ForensicsExt12Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::forensics::formulas::ForensicsExt13Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::forensics::formulas::ForensicsExt14Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::forensics::formulas::ForensicsExt15Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::forensics::formulas::ForensicsExt16Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::forensics::formulas::ForensicsExt17Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::forensics::formulas::ForensicsExt18Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::forensics::formulas::ForensicsExt19Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::forensics::formulas::ForensicsExt20Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::forex_ext::formulas::ForexDirectQuoteFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::forex_ext::formulas::ForexIndirectQuoteFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::forex_ext::formulas::ForexCrossRateFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::forex_ext::formulas::ForexForwardRateIrParityFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::forex_ext::formulas::ForexForwardPremiumDiscountFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::forex_ext::formulas::ForexBidAskSpreadPctFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::forex_ext::formulas::ForexCrossRateBidFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::forex_ext::formulas::ForexCrossRateAskFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::forex_ext::formulas::ForexPurchasingPowerParityAbsoluteFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::forex_ext::formulas::ForexPurchasingPowerParityRelativeFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::forex_ext::formulas::ForexRealExchangeRateFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::forex_ext::formulas::ForexHedgingPayoffForwardFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::forex_ext::formulas::ForexHedgingPayoffCallOptionFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::forex_ext::formulas::ForexHedgingPayoffPutOptionFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::forex_ext::formulas::ForexValueAtRiskVarFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::forex_ext::formulas::ForexPipValueFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::forex_ext::formulas::ForexPipValueUsdFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::forex_ext::formulas::ForexLeverageMarginRequirementFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::forex_ext::formulas::ForexHedgingRatioOptimalFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::forex_ext::formulas::ForexTriangularArbitrageProfitFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::forex_ext::formulas::ForexImpliedVolatilityApproxFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::forex_ext::formulas::ForexCoveredInterestArbitrageProfitFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::forex_ext::formulas::ForexUncoveredInterestParityExpectedChangeFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::forex_ext::formulas::ForexNetExposureFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::forex_ext::formulas::ForexTranslationGainLossFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::forex_ext::formulas::ForexExtExt1Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::forex_ext::formulas::ForexExtExt2Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::forex_ext::formulas::ForexExtExt3Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::forex_ext::formulas::ForexExtExt4Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::forex_ext::formulas::ForexExtExt5Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::forex_ext::formulas::ForexExtExt6Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::forex_ext::formulas::ForexExtExt7Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::forex_ext::formulas::ForexExtExt8Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::forex_ext::formulas::ForexExtExt9Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::forex_ext::formulas::ForexExtExt10Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::forex_ext::formulas::ForexExtExt11Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::forex_ext::formulas::ForexExtExt12Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::forex_ext::formulas::ForexExtExt13Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::forex_ext::formulas::ForexExtExt14Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::forex_ext::formulas::ForexExtExt15Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::forex_ext::formulas::ForexExtExt16Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::forex_ext::formulas::ForexExtExt17Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::forex_ext::formulas::ForexExtExt18Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::forex_ext::formulas::ForexExtExt19Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::forex_ext::formulas::ForexExtExt20Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::gov_finance::formulas::BudgetDeficitSurplusFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::gov_finance::formulas::FiscalBalancePctGdpFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::gov_finance::formulas::PrimaryBalanceFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::gov_finance::formulas::DebtToGdpRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::gov_finance::formulas::RevenueToGdpFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::gov_finance::formulas::ExpenditureToGdpFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::gov_finance::formulas::TaxBuoyancyFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::gov_finance::formulas::TaxEffortRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::gov_finance::formulas::PublicDebtServiceRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::gov_finance::formulas::DebtSustainabilityIndicatorFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::gov_finance::formulas::SovereignDebtAffordabilityFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::gov_finance::formulas::InfrastructureRoiFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::gov_finance::formulas::CostBenefitRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::gov_finance::formulas::SocialDiscountRateFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::gov_finance::formulas::GrantAbsorptionRateFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::gov_finance::formulas::FiscalSpaceFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::gov_finance::formulas::EqualizationTransferFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::gov_finance::formulas::BudgetAbsorptionEfficiencyFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::gov_finance::formulas::WageBillToRevenueFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::gov_finance::formulas::PublicInvestmentMultiplierFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::gov_finance::formulas::DebtCeilingUtilizationFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::gov_finance::formulas::CountyOwnSourceRevenueFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::gov_finance::formulas::LocalGovernmentFiscalAutonomyFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::gov_finance::formulas::PublicProcurementComplianceFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::gov_finance::formulas::GovernmentPayrollToGdpFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::gov_finance::formulas::GovFinanceExt1Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::gov_finance::formulas::GovFinanceExt2Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::gov_finance::formulas::GovFinanceExt3Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::gov_finance::formulas::GovFinanceExt4Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::gov_finance::formulas::GovFinanceExt5Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::gov_finance::formulas::GovFinanceExt6Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::gov_finance::formulas::GovFinanceExt7Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::gov_finance::formulas::GovFinanceExt8Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::gov_finance::formulas::GovFinanceExt9Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::gov_finance::formulas::GovFinanceExt10Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::gov_finance::formulas::GovFinanceExt11Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::gov_finance::formulas::GovFinanceExt12Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::gov_finance::formulas::GovFinanceExt13Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::gov_finance::formulas::GovFinanceExt14Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::gov_finance::formulas::GovFinanceExt15Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::gov_finance::formulas::GovFinanceExt16Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::gov_finance::formulas::GovFinanceExt17Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::gov_finance::formulas::GovFinanceExt18Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::gov_finance::formulas::GovFinanceExt19Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::gov_finance::formulas::GovFinanceExt20Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::healthcare::formulas::DrgPaymentFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::healthcare::formulas::CapitationFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::healthcare::formulas::PatientResponsibilityFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::healthcare::formulas::HospitalCcrFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::healthcare::formulas::BedOccupancyFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::healthcare::formulas::FfsAllowedAmountFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::healthcare::formulas::MedicalLossRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::healthcare::formulas::PremiumRiskAdjustmentFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::healthcare::formulas::ReinsurancePayoutFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::healthcare::formulas::RiskCorridorFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::healthcare::formulas::RiskScoreFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::healthcare::formulas::CoinsuranceAmountFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::healthcare::formulas::DeductibleRemainingFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::healthcare::formulas::BalanceBillingFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::healthcare::formulas::MetalPremiumFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::healthcare::formulas::HealthcareExt1Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::healthcare::formulas::HealthcareExt2Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::healthcare::formulas::HealthcareExt3Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::healthcare::formulas::HealthcareExt4Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::healthcare::formulas::HealthcareExt5Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::healthcare::formulas::HealthcareExt6Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::healthcare::formulas::HealthcareExt7Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::healthcare::formulas::HealthcareExt8Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::healthcare::formulas::HealthcareExt9Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::healthcare::formulas::HealthcareExt10Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::healthcare::formulas::HealthcareExt11Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::healthcare::formulas::HealthcareExt12Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::healthcare::formulas::HealthcareExt13Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::healthcare::formulas::HealthcareExt14Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::healthcare::formulas::HealthcareExt15Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::healthcare::formulas::HealthcareExt16Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::healthcare::formulas::HealthcareExt17Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::healthcare::formulas::HealthcareExt18Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::healthcare::formulas::HealthcareExt19Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::healthcare::formulas::HealthcareExt20Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::healthcare::formulas::HealthcareExt21Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::healthcare::formulas::HealthcareExt22Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::healthcare::formulas::HealthcareExt23Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::healthcare::formulas::HealthcareExt24Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::healthcare::formulas::HealthcareExt25Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::insurance::formulas::PurePremiumFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::insurance::formulas::GrossWrittenPremiumFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::insurance::formulas::NetWrittenPremiumFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::insurance::formulas::EarnedPremiumFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::insurance::formulas::UnearnedPremiumFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::insurance::formulas::LossRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::insurance::formulas::ExpenseRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::insurance::formulas::CombinedRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::insurance::formulas::UnderwritingProfitFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::insurance::formulas::ClaimsFrequencyFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::insurance::formulas::AverageClaimSizeFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::insurance::formulas::SeverityFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::insurance::formulas::IncurredButNotReportedFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::insurance::formulas::LossDevelopmentFactorFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::insurance::formulas::BornhuetterFergusonReserveFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::insurance::formulas::ReinsuranceRecoveryFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::insurance::formulas::RetentionFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::insurance::formulas::CededPremiumFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::insurance::formulas::SolvencyMarginRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::insurance::formulas::RiskBasedCapitalRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::insurance::formulas::DeductibleSavingsFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::insurance::formulas::CoinsuranceClauseImpactFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::insurance::formulas::NoClaimsDiscountFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::insurance::formulas::SurrenderValueFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::insurance::formulas::SumAssuredFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::insurance::formulas::MortalityRateFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::insurance::formulas::SurvivalProbabilityFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::insurance::formulas::LifeExpectancyFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::insurance::formulas::PremiumToClaimRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::insurance::formulas::ActuarialPresentValueAnnuityFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::insurance::formulas::InsuranceExt1Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::insurance::formulas::InsuranceExt2Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::insurance::formulas::InsuranceExt3Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::insurance::formulas::InsuranceExt4Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::insurance::formulas::InsuranceExt5Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::insurance::formulas::InsuranceExt6Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::insurance::formulas::InsuranceExt7Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::insurance::formulas::InsuranceExt8Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::insurance::formulas::InsuranceExt9Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::insurance::formulas::InsuranceExt10Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::insurance::formulas::InsuranceExt11Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::insurance::formulas::InsuranceExt12Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::insurance::formulas::InsuranceExt13Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::insurance::formulas::InsuranceExt14Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::insurance::formulas::InsuranceExt15Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::islamic_finance::formulas::MurabahaCostPlusPriceFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::islamic_finance::formulas::MurabahaDeferredPaymentFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::islamic_finance::formulas::MusharakahProfitSharingFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::islamic_finance::formulas::MusharakahLossSharingFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::islamic_finance::formulas::MudarabahProfitDistributionFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::islamic_finance::formulas::IjarahRentalPaymentFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::islamic_finance::formulas::IjarahWaIqtinaInstalmentFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::islamic_finance::formulas::SalamContractPriceFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::islamic_finance::formulas::IstisnaProgressBillingFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::islamic_finance::formulas::SukukExpectedReturnFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::islamic_finance::formulas::TakafulContributionFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::islamic_finance::formulas::TakafulSurplusDistributionFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::islamic_finance::formulas::ZakatOnBusinessFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::islamic_finance::formulas::ZakatOnGoldSilverFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::islamic_finance::formulas::ZakatOnSavingsFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::islamic_finance::formulas::DiminishingMusharakahPaymentFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::islamic_finance::formulas::WakalahFeeFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::islamic_finance::formulas::HibahReturnFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::islamic_finance::formulas::QardHasanRepaymentFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::islamic_finance::formulas::IslamicHomeFinanceComparisonFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::islamic_finance::formulas::IslamicFinanceExt1Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::islamic_finance::formulas::IslamicFinanceExt2Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::islamic_finance::formulas::IslamicFinanceExt3Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::islamic_finance::formulas::IslamicFinanceExt4Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::islamic_finance::formulas::IslamicFinanceExt5Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::islamic_finance::formulas::IslamicFinanceExt6Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::islamic_finance::formulas::IslamicFinanceExt7Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::islamic_finance::formulas::IslamicFinanceExt8Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::islamic_finance::formulas::IslamicFinanceExt9Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::islamic_finance::formulas::IslamicFinanceExt10Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::islamic_finance::formulas::IslamicFinanceExt11Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::islamic_finance::formulas::IslamicFinanceExt12Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::islamic_finance::formulas::IslamicFinanceExt13Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::islamic_finance::formulas::IslamicFinanceExt14Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::islamic_finance::formulas::IslamicFinanceExt15Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::islamic_finance::formulas::IslamicFinanceExt16Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::islamic_finance::formulas::IslamicFinanceExt17Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::islamic_finance::formulas::IslamicFinanceExt18Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::islamic_finance::formulas::IslamicFinanceExt19Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::islamic_finance::formulas::IslamicFinanceExt20Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::islamic_finance::formulas::IslamicFinanceExt21Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::islamic_finance::formulas::IslamicFinanceExt22Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::islamic_finance::formulas::IslamicFinanceExt23Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::islamic_finance::formulas::IslamicFinanceExt24Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::islamic_finance::formulas::IslamicFinanceExt25Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::leasing::formulas::FinanceLeasePaymentFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::leasing::formulas::OperatingLeasePaymentFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::leasing::formulas::Ifrs16LeaseLiabilityFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::leasing::formulas::Ifrs16RouAssetFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::leasing::formulas::Ifrs16DepreciationFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::leasing::formulas::Ifrs16InterestExpenseFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::leasing::formulas::ResidualValueFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::leasing::formulas::ResidualValueGuaranteeCostFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::leasing::formulas::BalloonLeaseFinalPaymentFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::leasing::formulas::EquipmentLeaseBreakCostFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::leasing::formulas::FullPayoutLeaseFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::leasing::formulas::OperatingLeaseVsBuyNpvFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::leasing::formulas::LeaseModificationRemeasurementFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::leasing::formulas::LeaseIncentiveAdjustmentFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::leasing::formulas::FleetTotalCostOfOwnershipFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::leasing::formulas::FleetDepreciationAnnualFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::leasing::formulas::FleetUtilizationRateFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::leasing::formulas::AssetReplacementValueFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::leasing::formulas::AssetSalvageValueFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::leasing::formulas::AssetPaybackPeriodFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::leasing::formulas::LeaseYieldFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::leasing::formulas::LessorNetInvestmentFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::leasing::formulas::SaleAndLeasebackBenefitFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::leasing::formulas::VehicleFinanceMonthlyPaymentFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::leasing::formulas::AssetTurnoverRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::leasing::formulas::LeasingExt1Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::leasing::formulas::LeasingExt2Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::leasing::formulas::LeasingExt3Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::leasing::formulas::LeasingExt4Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::leasing::formulas::LeasingExt5Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::leasing::formulas::LeasingExt6Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::leasing::formulas::LeasingExt7Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::leasing::formulas::LeasingExt8Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::leasing::formulas::LeasingExt9Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::leasing::formulas::LeasingExt10Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::leasing::formulas::LeasingExt11Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::leasing::formulas::LeasingExt12Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::leasing::formulas::LeasingExt13Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::leasing::formulas::LeasingExt14Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::leasing::formulas::LeasingExt15Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::leasing::formulas::LeasingExt16Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::leasing::formulas::LeasingExt17Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::leasing::formulas::LeasingExt18Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::leasing::formulas::LeasingExt19Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::leasing::formulas::LeasingExt20Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::lending::emi::EmiFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::lending::formulas::ReducingBalanceEmiFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::lending::formulas::FlatRateEmiFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::lending::formulas::BulletPaymentLoanFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::lending::formulas::BalloonPaymentLoanFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::lending::formulas::GraduatedPaymentMortgageFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::lending::formulas::AdjustableRateMortgagePaymentFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::lending::formulas::AnnualPercentageRateFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::lending::formulas::LoanToValueRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::lending::formulas::DebtServiceRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::lending::formulas::InterestCoverageRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::lending::formulas::DebtToEquityRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::lending::formulas::DebtToAssetsRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::lending::formulas::DebtLeverageRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::lending::formulas::CreditUtilizationRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::lending::formulas::CreditLossRateFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::lending::formulas::ProbabilityOfDefaultFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::lending::formulas::LossGivenDefaultFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::lending::formulas::ExposureAtDefaultFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::lending::formulas::ExpectedLossFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::lending::formulas::AltmanZScoreFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::lending::formulas::RevolvingCreditInterestFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::lending::formulas::DebtConsolidationSavingsFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::lending::formulas::AmortizationScheduleRowFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::lending::formulas::PrepaymentImpactFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::lending::formulas::RefinanceBreakevenFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::lending::formulas::LoanFrictionCostsFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::lending::formulas::LeaseVsBuyLoanFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::lending::formulas::DebtBurdenRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::lending::formulas::RiskBasedPricingRateFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::lending::formulas::DebtSettlementSavingsFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::lending::formulas::LendingExt1Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::lending::formulas::LendingExt2Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::lending::formulas::LendingExt3Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::lending::formulas::LendingExt4Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::lending::formulas::LendingExt5Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::lending::formulas::LendingExt6Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::lending::formulas::LendingExt7Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::lending::formulas::LendingExt8Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::lending::formulas::LendingExt9Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::lending::formulas::LendingExt10Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::lending::formulas::LendingExt11Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::lending::formulas::LendingExt12Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::lending::formulas::LendingExt13Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::lending::formulas::LendingExt14Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::m_and_a::formulas::PostMergerEpsFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::m_and_a::formulas::ExchangeRatioSharesFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::m_and_a::formulas::AcquirerSharesIssuedFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::m_and_a::formulas::PostMergerSharesFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::m_and_a::formulas::PurchasePricePremiumFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::m_and_a::formulas::EnterpriseValueTransactionFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::m_and_a::formulas::GoodwillCreatedFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::m_and_a::formulas::AccretionDilutionEpsFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::m_and_a::formulas::SynergyCapitalisedValueFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::m_and_a::formulas::TakeoverBreakupFeeFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::m_and_a::formulas::EbitdaMultipleTransactionFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::m_and_a::formulas::ComparableTransactionMultipleFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::m_and_a::formulas::FreeCashFlowToFirmMaFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::m_and_a::formulas::TerminalValueGordonMaFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::m_and_a::formulas::LboDebtCapacityFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::m_and_a::formulas::LeveragedBuyoutEquityIrrFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::m_and_a::formulas::NetDebtAssumedFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::m_and_a::formulas::RestructuringChargePaybackFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::m_and_a::formulas::DivestitureTaxImpactFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::m_and_a::formulas::MinorityInterestValFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::m_and_a::formulas::MAndAExt1Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::m_and_a::formulas::MAndAExt2Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::m_and_a::formulas::MAndAExt3Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::m_and_a::formulas::MAndAExt4Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::m_and_a::formulas::MAndAExt5Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::m_and_a::formulas::MAndAExt6Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::m_and_a::formulas::MAndAExt7Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::m_and_a::formulas::MAndAExt8Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::m_and_a::formulas::MAndAExt9Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::m_and_a::formulas::MAndAExt10Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::m_and_a::formulas::MAndAExt11Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::m_and_a::formulas::MAndAExt12Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::m_and_a::formulas::MAndAExt13Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::m_and_a::formulas::MAndAExt14Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::m_and_a::formulas::MAndAExt15Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::m_and_a::formulas::MAndAExt16Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::m_and_a::formulas::MAndAExt17Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::m_and_a::formulas::MAndAExt18Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::m_and_a::formulas::MAndAExt19Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::m_and_a::formulas::MAndAExt20Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::m_and_a::formulas::MAndAExt21Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::m_and_a::formulas::MAndAExt22Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::m_and_a::formulas::MAndAExt23Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::m_and_a::formulas::MAndAExt24Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::m_and_a::formulas::MAndAExt25Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::macroeconomics::formulas::MoneySupplyMultiplierFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::macroeconomics::formulas::TaylorRuleInterestRateFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::macroeconomics::formulas::BalassaSamuelsonEffectFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::macroeconomics::formulas::ImfQuotaFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::macroeconomics::formulas::GdpDeflatorFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::macroeconomics::formulas::RealInterestRateFisherFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::macroeconomics::formulas::VelocityOfMoneyFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::macroeconomics::formulas::MarginalPropensityToConsumeFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::macroeconomics::formulas::MacroMultiplierFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::macroeconomics::formulas::SolowGrowthAccountingFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::macroeconomics::formulas::OkunsLawUnemploymentFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::macroeconomics::formulas::LorenzCurveGiniCoefficientFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::macroeconomics::formulas::TermsOfTradeFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::macroeconomics::formulas::MarshallLernerConditionFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::macroeconomics::formulas::HaddadTradeOpennessIndexFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::macroeconomics::formulas::ForeignExchangeSterilizationRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::macroeconomics::formulas::CentralBankReserveAdequacyRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::macroeconomics::formulas::DebtToExportRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::macroeconomics::formulas::IsLmEquilibriumFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::macroeconomics::formulas::TobinsQRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::macroeconomics::formulas::SovereignCreditDefaultSpreadFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::macroeconomics::formulas::CurrentAccountBalanceFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::macroeconomics::formulas::CapitalAccountNetFlowFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::macroeconomics::formulas::JCurveTradeEffectFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::macroeconomics::formulas::SeigniorageRevenueFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::macroeconomics::formulas::MacroeconomicsExt1Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::macroeconomics::formulas::MacroeconomicsExt2Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::macroeconomics::formulas::MacroeconomicsExt3Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::macroeconomics::formulas::MacroeconomicsExt4Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::macroeconomics::formulas::MacroeconomicsExt5Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::macroeconomics::formulas::MacroeconomicsExt6Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::macroeconomics::formulas::MacroeconomicsExt7Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::macroeconomics::formulas::MacroeconomicsExt8Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::macroeconomics::formulas::MacroeconomicsExt9Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::macroeconomics::formulas::MacroeconomicsExt10Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::macroeconomics::formulas::MacroeconomicsExt11Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::macroeconomics::formulas::MacroeconomicsExt12Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::macroeconomics::formulas::MacroeconomicsExt13Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::macroeconomics::formulas::MacroeconomicsExt14Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::macroeconomics::formulas::MacroeconomicsExt15Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::macroeconomics::formulas::MacroeconomicsExt16Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::macroeconomics::formulas::MacroeconomicsExt17Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::macroeconomics::formulas::MacroeconomicsExt18Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::macroeconomics::formulas::MacroeconomicsExt19Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::macroeconomics::formulas::MacroeconomicsExt20Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::markets::forex::ForexFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::markets::formulas::MarketsExt1Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::markets::formulas::MarketsExt2Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::markets::formulas::MarketsExt3Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::markets::formulas::MarketsExt4Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::markets::formulas::MarketsExt5Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::markets::formulas::MarketsExt6Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::markets::formulas::MarketsExt7Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::markets::formulas::MarketsExt8Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::markets::formulas::MarketsExt9Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::markets::formulas::MarketsExt10Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::markets::formulas::MarketsExt11Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::markets::formulas::MarketsExt12Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::markets::formulas::MarketsExt13Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::markets::formulas::MarketsExt14Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::markets::formulas::MarketsExt15Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::markets::formulas::MarketsExt16Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::markets::formulas::MarketsExt17Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::markets::formulas::MarketsExt18Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::markets::formulas::MarketsExt19Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::markets::formulas::MarketsExt20Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::markets::formulas::MarketsExt21Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::markets::formulas::MarketsExt22Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::markets::formulas::MarketsExt23Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::markets::formulas::MarketsExt24Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::markets::formulas::MarketsExt25Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::markets::formulas::MarketsExt26Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::markets::formulas::MarketsExt27Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::markets::formulas::MarketsExt28Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::markets::formulas::MarketsExt29Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::markets::formulas::MarketsExt30Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::markets::formulas::MarketsExt31Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::markets::formulas::MarketsExt32Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::markets::formulas::MarketsExt33Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::markets::formulas::MarketsExt34Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::markets::formulas::MarketsExt35Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::markets::formulas::MarketsExt36Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::markets::formulas::MarketsExt37Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::markets::formulas::MarketsExt38Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::markets::formulas::MarketsExt39Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::microfinance::formulas::GroupLoanMaximumFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::microfinance::formulas::JointLiabilityExposureFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::microfinance::formulas::SaccoDividendPerShareFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::microfinance::formulas::MemberSharesValueFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::microfinance::formulas::SaccoMemberBorrowingLimitFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::microfinance::formulas::SavingsToLoanRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::microfinance::formulas::LoanEligibilityScoreFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::microfinance::formulas::SaccoPearlsRatioProtectionFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::microfinance::formulas::SaccoPearlsRatioEffectiveStructureFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::microfinance::formulas::SaccoPearlsRatioAssetQualityFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::microfinance::formulas::SaccoPearlsRatioRatesOfReturnFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::microfinance::formulas::SaccoPearlsRatioLiquidityFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::microfinance::formulas::SaccoPearlsRatioSignsOfGrowthFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::microfinance::formulas::SaccoInstitutionalCapitalRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::microfinance::formulas::SaccoLoanArrearsRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::microfinance::formulas::SaccoOperationalSelfSufficiencyFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::microfinance::formulas::SaccoFinancialSelfSufficiencyFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::microfinance::formulas::VillageBankWeeklyPaymentFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::microfinance::formulas::MicrofinanceFlatRateEffectiveFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::microfinance::formulas::SolidarityGroupCreditScoreFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::microfinance::formulas::ClientRetentionRateFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::microfinance::formulas::SaccoPortfolioAtRisk30Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::microfinance::formulas::PortfolioAtRisk90Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::microfinance::formulas::LoanCycleGraduationFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::microfinance::formulas::DailyInterestMicrofinanceFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::microfinance::formulas::LoanInsurancePremiumFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::microfinance::formulas::GroupSavingsInterestFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::microfinance::formulas::DividendOnDepositsSaccoFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::microfinance::formulas::SaccoMembershipValueFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::microfinance::formulas::MobileBankingSaccoFeeFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::microfinance::formulas::MicrofinanceExt1Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::microfinance::formulas::MicrofinanceExt2Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::microfinance::formulas::MicrofinanceExt3Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::microfinance::formulas::MicrofinanceExt4Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::microfinance::formulas::MicrofinanceExt5Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::microfinance::formulas::MicrofinanceExt6Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::microfinance::formulas::MicrofinanceExt7Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::microfinance::formulas::MicrofinanceExt8Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::microfinance::formulas::MicrofinanceExt9Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::microfinance::formulas::MicrofinanceExt10Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::microfinance::formulas::MicrofinanceExt11Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::microfinance::formulas::MicrofinanceExt12Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::microfinance::formulas::MicrofinanceExt13Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::microfinance::formulas::MicrofinanceExt14Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::microfinance::formulas::MicrofinanceExt15Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::niche_sectors::formulas::HospitalityRevparFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::niche_sectors::formulas::HospitalityAdrFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::niche_sectors::formulas::HospitalityOccupancyRateFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::niche_sectors::formulas::HospitalityGopparFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::niche_sectors::formulas::HospitalityTrevparFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::niche_sectors::formulas::HospitalityAloscFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::niche_sectors::formulas::EducationTuitionDiscountRateFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::niche_sectors::formulas::EducationCostPerStudentFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::niche_sectors::formulas::EducationEnrollmentYieldFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::niche_sectors::formulas::EducationRetentionRateAltFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::niche_sectors::formulas::EducationStudentFacultyRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::niche_sectors::formulas::EducationEndowmentSpendingRateFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::niche_sectors::formulas::NgoFundraisingEfficiencyFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::niche_sectors::formulas::NgoProgramServiceExpenseRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::niche_sectors::formulas::NgoAdministrativeExpenseRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::niche_sectors::formulas::NgoDonorRetentionRateFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::niche_sectors::formulas::NgoCostToRaiseDollarFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::niche_sectors::formulas::NgoDaysCashOnHandFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::niche_sectors::formulas::MediaCustomerAcquisitionCostFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::niche_sectors::formulas::MediaChurnRateFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::niche_sectors::formulas::MediaSubscriberLifetimeValueFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::niche_sectors::formulas::MediaAverageRevenuePerUserFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::niche_sectors::formulas::MediaCostPerThousandImpressionsFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::niche_sectors::formulas::MediaClickThroughRateFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::niche_sectors::formulas::MediaConversionRateFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::niche_sectors::formulas::NicheSectorsExt1Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::niche_sectors::formulas::NicheSectorsExt2Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::niche_sectors::formulas::NicheSectorsExt3Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::niche_sectors::formulas::NicheSectorsExt4Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::niche_sectors::formulas::NicheSectorsExt5Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::niche_sectors::formulas::NicheSectorsExt6Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::niche_sectors::formulas::NicheSectorsExt7Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::niche_sectors::formulas::NicheSectorsExt8Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::niche_sectors::formulas::NicheSectorsExt9Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::niche_sectors::formulas::NicheSectorsExt10Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::niche_sectors::formulas::NicheSectorsExt11Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::niche_sectors::formulas::NicheSectorsExt12Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::niche_sectors::formulas::NicheSectorsExt13Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::niche_sectors::formulas::NicheSectorsExt14Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::niche_sectors::formulas::NicheSectorsExt15Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::niche_sectors::formulas::NicheSectorsExt16Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::niche_sectors::formulas::NicheSectorsExt17Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::niche_sectors::formulas::NicheSectorsExt18Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::niche_sectors::formulas::NicheSectorsExt19Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::niche_sectors::formulas::NicheSectorsExt20Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::non_profit::formulas::NgoProgramEfficiencyRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::non_profit::formulas::NgoFundraisingEfficiencyRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::non_profit::formulas::NgoAdministrativeCostRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::non_profit::formulas::DonorRetentionRateFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::non_profit::formulas::DonorAcquisitionCostFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::non_profit::formulas::NgoMonthsUnrestrictedLiquidReservesFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::non_profit::formulas::GrantBurnRateFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::non_profit::formulas::SocialReturnOnInvestmentSroiFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::non_profit::formulas::CostPerBeneficiaryFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::non_profit::formulas::SelfSufficiencyRatioNgoFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::non_profit::formulas::AverageGiftSizeFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::non_profit::formulas::RecurringDonorLifetimeValueFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::non_profit::formulas::NgoReserveRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::non_profit::formulas::MatchingGrantFundingRequiredFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::non_profit::formulas::NgoRestrictedFundUtilizationFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::non_profit::formulas::NonProfitExt1Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::non_profit::formulas::NonProfitExt2Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::non_profit::formulas::NonProfitExt3Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::non_profit::formulas::NonProfitExt4Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::non_profit::formulas::NonProfitExt5Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::non_profit::formulas::NonProfitExt6Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::non_profit::formulas::NonProfitExt7Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::non_profit::formulas::NonProfitExt8Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::non_profit::formulas::NonProfitExt9Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::non_profit::formulas::NonProfitExt10Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::non_profit::formulas::NonProfitExt11Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::non_profit::formulas::NonProfitExt12Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::non_profit::formulas::NonProfitExt13Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::non_profit::formulas::NonProfitExt14Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::non_profit::formulas::NonProfitExt15Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::non_profit::formulas::NonProfitExt16Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::non_profit::formulas::NonProfitExt17Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::non_profit::formulas::NonProfitExt18Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::non_profit::formulas::NonProfitExt19Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::non_profit::formulas::NonProfitExt20Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::non_profit::formulas::NonProfitExt21Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::non_profit::formulas::NonProfitExt22Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::non_profit::formulas::NonProfitExt23Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::non_profit::formulas::NonProfitExt24Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::non_profit::formulas::NonProfitExt25Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::payment_systems::formulas::InterchangeFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::payment_systems::formulas::AssessmentFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::payment_systems::formulas::InterchangePlusFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::payment_systems::formulas::MdrFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::payment_systems::formulas::RoutingScoreFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::payment_systems::formulas::AuthSuccessFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::payment_systems::formulas::LatencyAverageFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::payment_systems::formulas::DeclinedLossFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::payment_systems::formulas::SettlementDelayFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::payment_systems::formulas::ChargebackRateFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::payment_systems::formulas::ChargebackReserveFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::payment_systems::formulas::NetSettlementFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::payment_systems::formulas::TerminalAmortizationFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::payment_systems::formulas::PosRouteMarkupFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::payment_systems::formulas::McaPaybackFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::payment_systems::formulas::PaymentSystemsExt1Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::payment_systems::formulas::PaymentSystemsExt2Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::payment_systems::formulas::PaymentSystemsExt3Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::payment_systems::formulas::PaymentSystemsExt4Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::payment_systems::formulas::PaymentSystemsExt5Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::payment_systems::formulas::PaymentSystemsExt6Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::payment_systems::formulas::PaymentSystemsExt7Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::payment_systems::formulas::PaymentSystemsExt8Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::payment_systems::formulas::PaymentSystemsExt9Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::payment_systems::formulas::PaymentSystemsExt10Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::payment_systems::formulas::PaymentSystemsExt11Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::payment_systems::formulas::PaymentSystemsExt12Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::payment_systems::formulas::PaymentSystemsExt13Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::payment_systems::formulas::PaymentSystemsExt14Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::payment_systems::formulas::PaymentSystemsExt15Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::payment_systems::formulas::PaymentSystemsExt16Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::payment_systems::formulas::PaymentSystemsExt17Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::payment_systems::formulas::PaymentSystemsExt18Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::payment_systems::formulas::PaymentSystemsExt19Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::payment_systems::formulas::PaymentSystemsExt20Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::payment_systems::formulas::PaymentSystemsExt21Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::payment_systems::formulas::PaymentSystemsExt22Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::payment_systems::formulas::PaymentSystemsExt23Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::payment_systems::formulas::PaymentSystemsExt24Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::payment_systems::formulas::PaymentSystemsExt25Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::payment_systems::formulas::PaymentSystemsExt26Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::payment_systems::formulas::PaymentSystemsExt27Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::payment_systems::formulas::PaymentSystemsExt28Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::payment_systems::formulas::PaymentSystemsExt29Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::payment_systems::formulas::PaymentSystemsExt30Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::payroll::formulas::GrossPayFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::payroll::formulas::NetPayFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::payroll::formulas::OvertimePayFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::payroll::formulas::HourlyRateFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::payroll::formulas::DailyRateFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::payroll::formulas::PieceRatePayFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::payroll::formulas::CommissionPayFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::payroll::formulas::BonusesPayFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::payroll::formulas::AllowanceCarFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::payroll::formulas::AllowanceHousingFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::payroll::formulas::AllowanceMealFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::payroll::formulas::PensionEmployeeContributionFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::payroll::formulas::PensionEmployerContributionFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::payroll::formulas::SocialSecurityContributionFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::payroll::formulas::HealthInsuranceDeductionFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::payroll::formulas::LifeInsuranceDeductionFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::payroll::formulas::GarnishmentDeductionFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::payroll::formulas::LoanRepaymentDeductionFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::payroll::formulas::UnionDuesDeductionFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::payroll::formulas::FringeBenefitTaxFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::payroll::formulas::SeverancePayFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::payroll::formulas::GratuityPayFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::payroll::formulas::VacationPayoutFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::payroll::formulas::SickLeavePayFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::payroll::formulas::MaternityPayFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::payroll::formulas::PaternityPayFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::payroll::formulas::StatutoryDeductionsTotalFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::payroll::formulas::VoluntaryDeductionsTotalFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::payroll::formulas::TotalPayrollCostEmployerFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::payroll::formulas::EffectiveTaxRateEmployeeFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::payroll::formulas::PayrollExt1Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::payroll::formulas::PayrollExt2Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::payroll::formulas::PayrollExt3Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::payroll::formulas::PayrollExt4Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::payroll::formulas::PayrollExt5Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::payroll::formulas::PayrollExt6Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::payroll::formulas::PayrollExt7Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::payroll::formulas::PayrollExt8Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::payroll::formulas::PayrollExt9Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::payroll::formulas::PayrollExt10Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::payroll::formulas::PayrollExt11Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::payroll::formulas::PayrollExt12Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::payroll::formulas::PayrollExt13Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::payroll::nssf::NssfFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::payroll::sha::ShaFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::pe_vc::formulas::EquityPricingFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::pe_vc::formulas::DilutionFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::pe_vc::formulas::OptionPoolFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::pe_vc::formulas::NoteConversionFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::pe_vc::formulas::SafeConversionFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::pe_vc::formulas::MoicFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::pe_vc::formulas::DpiFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::pe_vc::formulas::RvpiFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::pe_vc::formulas::TvpiFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::pe_vc::formulas::JCurveFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::pe_vc::formulas::CarriedInterestFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::pe_vc::formulas::GpCatchUpFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::pe_vc::formulas::WaterfallFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::pe_vc::formulas::CoInvestmentFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::pe_vc::formulas::WarrantFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::pe_vc::formulas::PeIrrFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::pe_vc::formulas::FullyDilutedSharePriceFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::pe_vc::formulas::PostRoundCapFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::pe_vc::formulas::ClawbackFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::pe_vc::formulas::PreferredReturnFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::pe_vc::formulas::PeVcExt1Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::pe_vc::formulas::PeVcExt2Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::pe_vc::formulas::PeVcExt3Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::pe_vc::formulas::PeVcExt4Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::pe_vc::formulas::PeVcExt5Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::pe_vc::formulas::PeVcExt6Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::pe_vc::formulas::PeVcExt7Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::pe_vc::formulas::PeVcExt8Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::pe_vc::formulas::PeVcExt9Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::pe_vc::formulas::PeVcExt10Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::pe_vc::formulas::PeVcExt11Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::pe_vc::formulas::PeVcExt12Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::pe_vc::formulas::PeVcExt13Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::pe_vc::formulas::PeVcExt14Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::pe_vc::formulas::PeVcExt15Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::pe_vc::formulas::PeVcExt16Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::pe_vc::formulas::PeVcExt17Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::pe_vc::formulas::PeVcExt18Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::pe_vc::formulas::PeVcExt19Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::pe_vc::formulas::PeVcExt20Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::pe_vc::formulas::PeVcExt21Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::pe_vc::formulas::PeVcExt22Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::pe_vc::formulas::PeVcExt23Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::pe_vc::formulas::PeVcExt24Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::pe_vc::formulas::PeVcExt25Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::pensions::formulas::DefinedBenefitAnnualPensionFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::pensions::formulas::DefinedContributionProjectedValueFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::pensions::formulas::PensionFundingRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::pensions::formulas::ActuarialPresentValueOfPensionFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::pensions::formulas::ReplacementIncomeRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::pensions::formulas::AnnuityPayoutFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::pensions::formulas::AnnuityPurchaseCostFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::pensions::formulas::PensionContributionRequiredFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::pensions::formulas::LongevityAdjustmentFactorFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::pensions::formulas::SurvivorBenefitReductionFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::pensions::formulas::LumpSumVsAnnuityFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::pensions::formulas::PensionIndexationFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::pensions::formulas::CommutationFactorFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::pensions::formulas::PensionGapFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::pensions::formulas::SafeWithdrawalRateSimulationFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::pensions::formulas::RequiredSavingsToRetirementFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::pensions::formulas::SocialSecurityEquivalentKenyaFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::pensions::formulas::PensionTaxTreatmentKenyaFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::pensions::formulas::DisabilityBenefitEstimateFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::pensions::formulas::DeathInServiceBenefitFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::pensions::formulas::PensionShortfallRiskFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::pensions::formulas::EmployerPensionMatchValueFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::pensions::formulas::EarlyRetirementPenaltyFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::pensions::formulas::LateRetirementEnhancementFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::pensions::formulas::PensionPotTargetMultipleFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::pensions::formulas::PensionsExt1Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::pensions::formulas::PensionsExt2Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::pensions::formulas::PensionsExt3Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::pensions::formulas::PensionsExt4Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::pensions::formulas::PensionsExt5Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::pensions::formulas::PensionsExt6Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::pensions::formulas::PensionsExt7Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::pensions::formulas::PensionsExt8Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::pensions::formulas::PensionsExt9Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::pensions::formulas::PensionsExt10Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::pensions::formulas::PensionsExt11Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::pensions::formulas::PensionsExt12Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::pensions::formulas::PensionsExt13Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::pensions::formulas::PensionsExt14Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::pensions::formulas::PensionsExt15Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::pensions::formulas::PensionsExt16Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::pensions::formulas::PensionsExt17Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::pensions::formulas::PensionsExt18Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::pensions::formulas::PensionsExt19Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::pensions::formulas::PensionsExt20Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::personal_finance::formulas::NetWorthFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::personal_finance::formulas::MonthlyCashFlowFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::personal_finance::formulas::SavingsRateFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::personal_finance::formulas::EmergencyFundMonthsFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::personal_finance::formulas::DebtToIncomeRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::personal_finance::formulas::FinancialIndependenceNumberFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::personal_finance::formulas::FireNumberFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::personal_finance::formulas::RetirementSavingsProjectionFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::personal_finance::formulas::InflationAdjustedValueFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::personal_finance::formulas::EducationSavingsTargetFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::personal_finance::formulas::BudgetVarianceFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::personal_finance::formulas::AffordabilityScoreFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::personal_finance::formulas::FinancialHealthScoreFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::personal_finance::formulas::GoalProgressPctFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::personal_finance::formulas::CompoundSavingsGrowthFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::personal_finance::formulas::LoanPayoffDateFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::personal_finance::formulas::OpportunityCostFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::personal_finance::formulas::WealthAccumulationRateFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::personal_finance::formulas::HouseholdBudgetAllocationFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::personal_finance::formulas::DiscretionaryIncomeFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::personal_finance::formulas::LifestyleInflationImpactFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::personal_finance::formulas::InsuranceNeedIncomeReplacementFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::personal_finance::formulas::HumanLifeValueFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::personal_finance::formulas::MortgageAffordabilityRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::personal_finance::formulas::TotalHousingCostRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::personal_finance::formulas::InvestmentReturnNeededFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::personal_finance::formulas::TaxDragOnReturnsFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::personal_finance::formulas::CostOfDebtFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::personal_finance::formulas::DebtAvalanchePayoffFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::personal_finance::formulas::DebtSnowballPayoffFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::personal_finance::formulas::ChildEducationInflationCostFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::personal_finance::formulas::VehicleTrueOwnershipCostFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::personal_finance::formulas::RentVsBuyBreakevenFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::personal_finance::formulas::HomeEquityGrowthFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::personal_finance::formulas::PersonalFinancialStressScoreFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::personal_finance::formulas::FinancialWellnessCompositeFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::personal_finance::formulas::WealthProjection10yrFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::personal_finance::formulas::SafeWithdrawalAmountFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::personal_finance::formulas::RequiredMonthlySavingFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::personal_finance::formulas::PersonalLiquidityRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::personal_finance::formulas::DisposableIncomeFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::personal_finance::formulas::DiscretionarySpendingRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::personal_finance::formulas::PersonalDebtServiceRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::personal_finance::formulas::EmergencyFundTargetFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::personal_finance::formulas::SavingsYieldForecastFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::personal_finance::formulas::NetCashFlowMarginFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::personal_finance::formulas::RuleOf72DoublingTimeFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::personal_finance::formulas::AssetToDebtRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::personal_finance::formulas::MortgagePiRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::personal_finance::formulas::PassiveIncomeCoverRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::project_finance::formulas::ProjectNpvFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::project_finance::formulas::ProjectIrrFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::project_finance::formulas::ProjectPaybackPeriodFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::project_finance::formulas::DebtServiceCoverageRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::project_finance::formulas::LoanLifeCoverageRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::project_finance::formulas::ProjectLifeCoverageRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::project_finance::formulas::ReserveAccountCoverageFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::project_finance::formulas::ConstructionInterestFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::project_finance::formulas::DebtSculptingPaymentFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::project_finance::formulas::EquityBridgeLoanCostFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::project_finance::formulas::RevenueRampUpModelFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::project_finance::formulas::SensitivityToOfftakeFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::project_finance::formulas::SensitivityToConstructionCostFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::project_finance::formulas::BreakEvenTariffFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::project_finance::formulas::ProjectCashWaterfallFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::project_finance::formulas::CapexContingencyReserveFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::project_finance::formulas::OpexEscalationFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::project_finance::formulas::TariffEscalationFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::project_finance::formulas::LiquidatedDamagesDailyFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::project_finance::formulas::DecommissioningFundFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::project_finance::formulas::SponsorEquityIrrFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::project_finance::formulas::LenderIrrCheckFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::project_finance::formulas::InfrastructureInvestmentMultipleFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::project_finance::formulas::ConcessionRevenueShareFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::project_finance::formulas::ProjectResidualValueFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::project_finance::formulas::ProjectFinanceExt1Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::project_finance::formulas::ProjectFinanceExt2Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::project_finance::formulas::ProjectFinanceExt3Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::project_finance::formulas::ProjectFinanceExt4Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::project_finance::formulas::ProjectFinanceExt5Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::project_finance::formulas::ProjectFinanceExt6Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::project_finance::formulas::ProjectFinanceExt7Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::project_finance::formulas::ProjectFinanceExt8Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::project_finance::formulas::ProjectFinanceExt9Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::project_finance::formulas::ProjectFinanceExt10Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::project_finance::formulas::ProjectFinanceExt11Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::project_finance::formulas::ProjectFinanceExt12Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::project_finance::formulas::ProjectFinanceExt13Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::project_finance::formulas::ProjectFinanceExt14Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::project_finance::formulas::ProjectFinanceExt15Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::project_finance::formulas::ProjectFinanceExt16Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::project_finance::formulas::ProjectFinanceExt17Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::project_finance::formulas::ProjectFinanceExt18Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::project_finance::formulas::ProjectFinanceExt19Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::project_finance::formulas::ProjectFinanceExt20Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::quantitative_finance::graph_flow::DebtMinimizationFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::quantitative_finance::formulas::BsCallFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::quantitative_finance::formulas::BsPutFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::quantitative_finance::formulas::ImpliedVolFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::quantitative_finance::formulas::PutCallParityFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::quantitative_finance::formulas::BinomialOptionFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::quantitative_finance::formulas::ParametricVarFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::quantitative_finance::formulas::HistoricalVarFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::quantitative_finance::formulas::ExpectedShortfallFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::quantitative_finance::formulas::SharpeRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::quantitative_finance::formulas::SortinoRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::quantitative_finance::formulas::TreynorRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::quantitative_finance::formulas::InformationRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::quantitative_finance::formulas::AssetBetaFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::quantitative_finance::formulas::CovarianceFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::quantitative_finance::formulas::CorrelationFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::quantitative_finance::formulas::SemiVarianceFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::quantitative_finance::formulas::MaxDrawdownFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::quantitative_finance::formulas::RealizedVolFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::quantitative_finance::formulas::EwmaVolFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::quantitative_finance::formulas::GarchVolFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::quantitative_finance::formulas::ForwardRateFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::quantitative_finance::formulas::YtmFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::quantitative_finance::formulas::BondPriceFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::quantitative_finance::formulas::CreditSpreadFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::quantitative_finance::formulas::GbmSimulationFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::quantitative_finance::formulas::VasicekSimulationFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::quantitative_finance::formulas::CirSimulationFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::quantitative_finance::formulas::OuSimulationFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::quantitative_finance::formulas::CholeskyFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::quantitative_finance::formulas::BootstrapCurveFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::quantitative_finance::formulas::QuantitativeFinanceExt1Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::quantitative_finance::formulas::QuantitativeFinanceExt2Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::quantitative_finance::formulas::QuantitativeFinanceExt3Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::quantitative_finance::formulas::QuantitativeFinanceExt4Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::quantitative_finance::formulas::QuantitativeFinanceExt5Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::quantitative_finance::formulas::QuantitativeFinanceExt6Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::quantitative_finance::formulas::QuantitativeFinanceExt7Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::quantitative_finance::formulas::QuantitativeFinanceExt8Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::quantitative_finance::formulas::QuantitativeFinanceExt9Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::quantitative_finance::formulas::QuantitativeFinanceExt10Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::quantitative_finance::formulas::QuantitativeFinanceExt11Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::quantitative_finance::formulas::QuantitativeFinanceExt12Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::quantitative_finance::formulas::QuantitativeFinanceExt13Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::quantitative_finance::monte_carlo::RunwayFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::real_estate::formulas::PropertyGrossRentalYieldFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::real_estate::formulas::PropertyNetRentalYieldFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::real_estate::formulas::CapitalisationRateFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::real_estate::formulas::CashOnCashReturnFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::real_estate::formulas::LoanToValuePropertyFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::real_estate::formulas::DebtYieldPropertyFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::real_estate::formulas::OccupancyRateFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::real_estate::formulas::VacancyRateFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::real_estate::formulas::PropertyValueIncomeApproachFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::real_estate::formulas::PropertyValueSalesComparisonFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::real_estate::formulas::PropertyAppreciationFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::real_estate::formulas::PropertyDepreciationTaxFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::real_estate::formulas::RentalCashFlowMonthlyFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::real_estate::formulas::MortgageAffordabilityFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::real_estate::formulas::MortgageQualificationDtiFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::real_estate::formulas::MortgageMonthlyPaymentFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::real_estate::formulas::EquityBuildUpFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::real_estate::formulas::RentVsBuyNpvFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::real_estate::formulas::BreakEvenRentVsBuyYearsFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::real_estate::formulas::ReitDistributionYieldFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::real_estate::formulas::CommercialPropertyNoiFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::real_estate::formulas::LeasePresentValueFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::real_estate::formulas::LeaseIrrFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::real_estate::formulas::PropertyMaintenanceReserveFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::real_estate::formulas::StampDutyKenyaFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::real_estate::formulas::LandRatesKenyaFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::real_estate::formulas::SectionalTitleLevyFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::real_estate::formulas::GroundRentKenyaFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::real_estate::formulas::PropertyDevelopmentAppraisalFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::real_estate::formulas::GrossDevelopmentValueFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::real_estate::formulas::RealEstateExt1Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::real_estate::formulas::RealEstateExt2Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::real_estate::formulas::RealEstateExt3Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::real_estate::formulas::RealEstateExt4Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::real_estate::formulas::RealEstateExt5Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::real_estate::formulas::RealEstateExt6Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::real_estate::formulas::RealEstateExt7Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::real_estate::formulas::RealEstateExt8Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::real_estate::formulas::RealEstateExt9Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::real_estate::formulas::RealEstateExt10Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::real_estate::formulas::RealEstateExt11Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::real_estate::formulas::RealEstateExt12Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::real_estate::formulas::RealEstateExt13Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::real_estate::formulas::RealEstateExt14Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::real_estate::formulas::RealEstateExt15Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::risk_management::formulas::RiskScoreCompositeFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::risk_management::formulas::ResidualRiskScoreFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::risk_management::formulas::RiskAdjustedReturnFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::risk_management::formulas::KeyRiskIndicatorBreachFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::risk_management::formulas::RiskAppetiteUtilizationFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::risk_management::formulas::ControlEffectivenessScoreFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::risk_management::formulas::RiskVelocityFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::risk_management::formulas::RiskAggregationFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::risk_management::formulas::EconomicCapitalEstimateFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::risk_management::formulas::ThirdPartyRiskScoreFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::risk_management::formulas::ConcentrationRiskIndexFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::risk_management::formulas::OperationalLossFrequencyFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::risk_management::formulas::OperationalLossSeverityFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::risk_management::formulas::ExpectedOperationalLossFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::risk_management::formulas::FraudLossRateFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::risk_management::formulas::CyberFinancialImpactEstimateFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::risk_management::formulas::BusinessContinuityScoreFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::risk_management::formulas::ScenarioSeverityRatingFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::risk_management::formulas::DiversificationBenefitFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::risk_management::formulas::RiskBudgetUtilizationFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::risk_management::formulas::RiskManagementExt1Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::risk_management::formulas::RiskManagementExt2Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::risk_management::formulas::RiskManagementExt3Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::risk_management::formulas::RiskManagementExt4Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::risk_management::formulas::RiskManagementExt5Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::risk_management::formulas::RiskManagementExt6Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::risk_management::formulas::RiskManagementExt7Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::risk_management::formulas::RiskManagementExt8Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::risk_management::formulas::RiskManagementExt9Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::risk_management::formulas::RiskManagementExt10Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::risk_management::formulas::RiskManagementExt11Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::risk_management::formulas::RiskManagementExt12Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::risk_management::formulas::RiskManagementExt13Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::risk_management::formulas::RiskManagementExt14Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::risk_management::formulas::RiskManagementExt15Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::risk_management::formulas::RiskManagementExt16Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::risk_management::formulas::RiskManagementExt17Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::risk_management::formulas::RiskManagementExt18Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::risk_management::formulas::RiskManagementExt19Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::risk_management::formulas::RiskManagementExt20Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::risk_management::formulas::RiskManagementExt21Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::risk_management::formulas::RiskManagementExt22Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::risk_management::formulas::RiskManagementExt23Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::risk_management::formulas::RiskManagementExt24Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::risk_management::formulas::RiskManagementExt25Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::sector_finance::formulas::LevelisedCostOfEnergyFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::sector_finance::formulas::SparkSpreadFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::sector_finance::formulas::DarkSpreadFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::sector_finance::formulas::RefineryCrackSpreadFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::sector_finance::formulas::RenewableCapacityFactorFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::sector_finance::formulas::WindPowerDensityFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::sector_finance::formulas::SolarPanelEfficiencyAltFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::sector_finance::formulas::OilGasDeclineRateFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::sector_finance::formulas::AviationPassengerLoadFactorFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::sector_finance::formulas::AirlineBreakevenLoadFactorFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::sector_finance::formulas::RevenuePerAvailableSeatMileFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::sector_finance::formulas::CostPerAvailableSeatMileFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::sector_finance::formulas::AirlineFuelBurnRateFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::sector_finance::formulas::AircraftDailyUtilizationFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::sector_finance::formulas::MaritimeDailyCharterRateFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::sector_finance::formulas::ShippingOperatingExpenseDailyFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::sector_finance::formulas::EnergyEfficiencyDesignIndexFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::sector_finance::formulas::VesselCapacityUtilizationFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::sector_finance::formulas::DemurrageCostFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::sector_finance::formulas::RenewableCurtailmentRateFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::sector_finance::formulas::GridLossPercentageFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::sector_finance::formulas::MiningStrippingRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::sector_finance::formulas::OreGradeRecoveryFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::sector_finance::formulas::AgriculturalYieldPerHectareFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::sector_finance::formulas::WaterUtilityNonRevenueWaterFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::sector_finance::formulas::SectorFinanceExt1Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::sector_finance::formulas::SectorFinanceExt2Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::sector_finance::formulas::SectorFinanceExt3Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::sector_finance::formulas::SectorFinanceExt4Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::sector_finance::formulas::SectorFinanceExt5Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::sector_finance::formulas::SectorFinanceExt6Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::sector_finance::formulas::SectorFinanceExt7Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::sector_finance::formulas::SectorFinanceExt8Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::sector_finance::formulas::SectorFinanceExt9Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::sector_finance::formulas::SectorFinanceExt10Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::sector_finance::formulas::SectorFinanceExt11Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::sector_finance::formulas::SectorFinanceExt12Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::sector_finance::formulas::SectorFinanceExt13Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::sector_finance::formulas::SectorFinanceExt14Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::sector_finance::formulas::SectorFinanceExt15Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::sector_finance::formulas::SectorFinanceExt16Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::sector_finance::formulas::SectorFinanceExt17Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::sector_finance::formulas::SectorFinanceExt18Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::sector_finance::formulas::SectorFinanceExt19Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::sector_finance::formulas::SectorFinanceExt20Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::structured_finance::formulas::AssetPoolBalanceFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::structured_finance::formulas::WeightedAverageCouponFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::structured_finance::formulas::WeightedAverageMaturityFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::structured_finance::formulas::WeightedAverageLifeFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::structured_finance::formulas::OvercollateralisationRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::structured_finance::formulas::ExcessSpreadFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::structured_finance::formulas::ConditionalPrepaymentRateFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::structured_finance::formulas::SingleMonthlyMortalityFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::structured_finance::formulas::PsaPrepaymentModelFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::structured_finance::formulas::TranchePrincipalAllocationFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::structured_finance::formulas::WaterfallSeniorPaymentFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::structured_finance::formulas::WaterfallMezzPaymentFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::structured_finance::formulas::WaterfallEquityResidualFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::structured_finance::formulas::DefaultTriggerTestFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::structured_finance::formulas::DelinquencyTriggerTestFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::structured_finance::formulas::CreditEnhancementRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::structured_finance::formulas::AaaSubordinationLevelFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::structured_finance::formulas::DealIrrEquityTrancheFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::structured_finance::formulas::SecuritisationGainOnSaleFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::structured_finance::formulas::RiskRetentionRequirementFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::structured_finance::formulas::StructuredFinanceExt1Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::structured_finance::formulas::StructuredFinanceExt2Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::structured_finance::formulas::StructuredFinanceExt3Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::structured_finance::formulas::StructuredFinanceExt4Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::structured_finance::formulas::StructuredFinanceExt5Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::structured_finance::formulas::StructuredFinanceExt6Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::structured_finance::formulas::StructuredFinanceExt7Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::structured_finance::formulas::StructuredFinanceExt8Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::structured_finance::formulas::StructuredFinanceExt9Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::structured_finance::formulas::StructuredFinanceExt10Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::structured_finance::formulas::StructuredFinanceExt11Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::structured_finance::formulas::StructuredFinanceExt12Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::structured_finance::formulas::StructuredFinanceExt13Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::structured_finance::formulas::StructuredFinanceExt14Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::structured_finance::formulas::StructuredFinanceExt15Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::structured_finance::formulas::StructuredFinanceExt16Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::structured_finance::formulas::StructuredFinanceExt17Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::structured_finance::formulas::StructuredFinanceExt18Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::structured_finance::formulas::StructuredFinanceExt19Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::structured_finance::formulas::StructuredFinanceExt20Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::structured_finance::formulas::StructuredFinanceExt21Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::structured_finance::formulas::StructuredFinanceExt22Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::structured_finance::formulas::StructuredFinanceExt23Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::structured_finance::formulas::StructuredFinanceExt24Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::structured_finance::formulas::StructuredFinanceExt25Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::supply_chain::formulas::EoqFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::supply_chain::formulas::SafetyStockFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::supply_chain::formulas::RopFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::supply_chain::formulas::AverageInventoryFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::supply_chain::formulas::CarryingCostFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::supply_chain::formulas::InventoryTurnoverFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::supply_chain::formulas::DsiFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::supply_chain::formulas::FillRateFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::supply_chain::formulas::BackorderRateFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::supply_chain::formulas::CashToCashFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::supply_chain::formulas::TcoFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::supply_chain::formulas::SupplierScorecardFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::supply_chain::formulas::DefectRateFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::supply_chain::formulas::OtifFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::supply_chain::formulas::PriceVarianceFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::supply_chain::formulas::CostSavingsFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::supply_chain::formulas::CostAvoidanceFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::supply_chain::formulas::SpendUnderManagementFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::supply_chain::formulas::MaverickSpendFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::supply_chain::formulas::ProcurementRoiFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::supply_chain::formulas::WarehouseCapacityFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::supply_chain::formulas::PickingAccuracyFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::supply_chain::formulas::ShippingCostUnitFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::supply_chain::formulas::LeadTimeDemandFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::supply_chain::formulas::PerfectOrderIndexFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::supply_chain::formulas::SupplyChainExt1Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::supply_chain::formulas::SupplyChainExt2Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::supply_chain::formulas::SupplyChainExt3Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::supply_chain::formulas::SupplyChainExt4Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::supply_chain::formulas::SupplyChainExt5Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::supply_chain::formulas::SupplyChainExt6Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::supply_chain::formulas::SupplyChainExt7Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::supply_chain::formulas::SupplyChainExt8Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::supply_chain::formulas::SupplyChainExt9Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::supply_chain::formulas::SupplyChainExt10Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::supply_chain::formulas::SupplyChainExt11Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::supply_chain::formulas::SupplyChainExt12Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::supply_chain::formulas::SupplyChainExt13Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::supply_chain::formulas::SupplyChainExt14Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::supply_chain::formulas::SupplyChainExt15Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::supply_chain::formulas::SupplyChainExt16Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::supply_chain::formulas::SupplyChainExt17Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::supply_chain::formulas::SupplyChainExt18Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::supply_chain::formulas::SupplyChainExt19Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::supply_chain::formulas::SupplyChainExt20Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::taxation::formulas::CorporateIncomeTaxFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::taxation::formulas::CapitalGainsTaxFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::taxation::formulas::DividendWithholdingTaxFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::taxation::formulas::InterestWithholdingTaxFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::taxation::formulas::RoyaltyWithholdingTaxFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::taxation::formulas::StampDutyFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::taxation::formulas::CustomsDutyFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::taxation::formulas::ExciseDutyFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::taxation::formulas::PropertyTaxAnnualFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::taxation::formulas::GiftTaxFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::taxation::formulas::EstateTaxFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::taxation::formulas::InheritanceTaxFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::taxation::formulas::ValueAddedTaxStandardFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::taxation::formulas::ValueAddedTaxReducedFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::taxation::formulas::ValueAddedTaxZeroRatedFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::taxation::formulas::ValueAddedTaxExemptFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::taxation::formulas::SalesTaxStateFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::taxation::formulas::SalesTaxLocalFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::taxation::formulas::GrossReceiptsTaxFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::taxation::formulas::DigitalServicesTaxFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::taxation::formulas::CarbonTaxEmissionFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::taxation::formulas::EnvironmentalLevyFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::taxation::formulas::SocialSecurityTaxEmployerFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::taxation::formulas::SocialSecurityTaxEmployeeFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::taxation::formulas::MedicareTaxFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::taxation::formulas::UnemploymentTaxFederalFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::taxation::formulas::UnemploymentTaxStateFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::taxation::formulas::DoubleTaxationReliefCreditFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::taxation::formulas::TransferPricingAdjustmentFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::taxation::formulas::ThinCapitalizationInterestDisallowanceFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::taxation::formulas::ControlledForeignCompanyTaxFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::taxation::formulas::AccumulatedEarningsTaxFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::taxation::formulas::AlternativeMinimumTaxFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::taxation::formulas::TaxShieldNpvFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::taxation::formulas::TaxLossCarryforwardValuationFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::taxation::formulas::TaxationExt1Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::taxation::formulas::TaxationExt2Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::taxation::formulas::TaxationExt3Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::taxation::formulas::TaxationExt4Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::taxation::formulas::TaxationExt5Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::taxation::formulas::TaxationExt6Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::taxation::formulas::TaxationExt7Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::taxation::formulas::TaxationExt8Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::taxation::formulas::TaxationExt9Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::taxation::formulas::TaxationExt10Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::taxation::formulas::TaxationExt11Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::taxation::formulas::TaxationExt12Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::taxation::paye::PayeFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::taxation::tot::TotFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::taxation::vat::VatFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::trade_finance::formulas::LcIssuanceFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::trade_finance::formulas::LcAmendmentFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::trade_finance::formulas::LcConfirmationFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::trade_finance::formulas::LcNegotiationFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::trade_finance::formulas::FactoringDiscountFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::trade_finance::formulas::FactoringReserveFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::trade_finance::formulas::FactoringProceedsFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::trade_finance::formulas::FactoringRebateFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::trade_finance::formulas::ForfaitingDiscountFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::trade_finance::formulas::ForfaitingTenorFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::trade_finance::formulas::ForfaitingProceedsFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::trade_finance::formulas::ShippingGuaranteeFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::trade_finance::formulas::BankGuaranteeFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::trade_finance::formulas::TrustReceiptFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::trade_finance::formulas::DocumentaryCollectionFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::trade_finance::formulas::TradeFinanceExt1Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::trade_finance::formulas::TradeFinanceExt2Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::trade_finance::formulas::TradeFinanceExt3Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::trade_finance::formulas::TradeFinanceExt4Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::trade_finance::formulas::TradeFinanceExt5Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::trade_finance::formulas::TradeFinanceExt6Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::trade_finance::formulas::TradeFinanceExt7Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::trade_finance::formulas::TradeFinanceExt8Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::trade_finance::formulas::TradeFinanceExt9Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::trade_finance::formulas::TradeFinanceExt10Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::trade_finance::formulas::TradeFinanceExt11Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::trade_finance::formulas::TradeFinanceExt12Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::trade_finance::formulas::TradeFinanceExt13Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::trade_finance::formulas::TradeFinanceExt14Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::trade_finance::formulas::TradeFinanceExt15Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::trade_finance::formulas::TradeFinanceExt16Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::trade_finance::formulas::TradeFinanceExt17Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::trade_finance::formulas::TradeFinanceExt18Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::trade_finance::formulas::TradeFinanceExt19Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::trade_finance::formulas::TradeFinanceExt20Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::trade_finance::formulas::TradeFinanceExt21Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::trade_finance::formulas::TradeFinanceExt22Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::trade_finance::formulas::TradeFinanceExt23Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::trade_finance::formulas::TradeFinanceExt24Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::trade_finance::formulas::TradeFinanceExt25Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::trade_finance::formulas::TradeFinanceExt26Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::trade_finance::formulas::TradeFinanceExt27Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::trade_finance::formulas::TradeFinanceExt28Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::trade_finance::formulas::TradeFinanceExt29Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::trade_finance::formulas::TradeFinanceExt30Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::treasury::formulas::CashPositionFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::treasury::formulas::NetFundingGapFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::treasury::formulas::DsoFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::treasury::formulas::DpoFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::treasury::formulas::DioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::treasury::formulas::CccFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::treasury::formulas::WorkingCapitalRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::treasury::formulas::QuickRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::treasury::formulas::CashRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::treasury::formulas::OcfRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::treasury::formulas::FcfFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::treasury::formulas::FcfeFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::treasury::formulas::FcffFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::treasury::formulas::GrossBurnRateFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::treasury::formulas::NetBurnRateFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::treasury::formulas::SimpleRunwayFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::treasury::formulas::WaccFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::treasury::formulas::CostOfDebtFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::treasury::formulas::CostOfEquityCapmFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::treasury::formulas::WamFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::treasury::formulas::WalFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::treasury::formulas::MacaulayDurationFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::treasury::formulas::ModifiedDurationFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::treasury::formulas::BondConvexityFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::treasury::formulas::TbillDiscountYieldFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::treasury::formulas::TbillInvestmentYieldFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::treasury::formulas::CurrentYieldFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::treasury::formulas::PortfolioYieldFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::treasury::formulas::LcrFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::treasury::formulas::NsfrFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::treasury::formulas::TreasuryExt1Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::treasury::formulas::TreasuryExt2Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::treasury::formulas::TreasuryExt3Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::treasury::formulas::TreasuryExt4Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::treasury::formulas::TreasuryExt5Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::treasury::formulas::TreasuryExt6Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::treasury::formulas::TreasuryExt7Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::treasury::formulas::TreasuryExt8Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::treasury::formulas::TreasuryExt9Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::treasury::formulas::TreasuryExt10Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::treasury::formulas::TreasuryExt11Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::treasury::formulas::TreasuryExt12Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::treasury::formulas::TreasuryExt13Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::treasury::formulas::TreasuryExt14Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::treasury::formulas::TreasuryExt15Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::wealth_management::formulas::StrategicAssetAllocationReturnFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::wealth_management::formulas::TacticalAllocationImpactFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::wealth_management::formulas::PortfolioRebalancingCostFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::wealth_management::formulas::RebalancingThresholdTriggerFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::wealth_management::formulas::AdvisoryFeeImpactFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::wealth_management::formulas::TaxLossHarvestingBenefitFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::wealth_management::formulas::TaxAlphaFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::wealth_management::formulas::EstateTaxLiabilityFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::wealth_management::formulas::WealthTransferEfficiencyFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::wealth_management::formulas::CharitableGivingTaxBenefitFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::wealth_management::formulas::ConcentratedPositionRiskFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::wealth_management::formulas::DiversificationBenefitPortfolioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::wealth_management::formulas::PrivateBankingHurdleCheckFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::wealth_management::formulas::PortfolioDriftDailyFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::wealth_management::formulas::DiscretionaryMandatePerformanceFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::wealth_management::formulas::RiskAdjustedAfterFeeReturnFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::wealth_management::formulas::FamilyOfficeOverheadRatioFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::wealth_management::formulas::FiduciaryLiabilityExposureFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::wealth_management::formulas::MultiGenerationalWealthProjectionFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::wealth_management::formulas::BeneficiaryDistributionShareFormula));
        senti_fee_registry::register(Arc::new(crate::formulas::wealth_management::formulas::WealthManagementExt1Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::wealth_management::formulas::WealthManagementExt2Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::wealth_management::formulas::WealthManagementExt3Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::wealth_management::formulas::WealthManagementExt4Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::wealth_management::formulas::WealthManagementExt5Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::wealth_management::formulas::WealthManagementExt6Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::wealth_management::formulas::WealthManagementExt7Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::wealth_management::formulas::WealthManagementExt8Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::wealth_management::formulas::WealthManagementExt9Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::wealth_management::formulas::WealthManagementExt10Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::wealth_management::formulas::WealthManagementExt11Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::wealth_management::formulas::WealthManagementExt12Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::wealth_management::formulas::WealthManagementExt13Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::wealth_management::formulas::WealthManagementExt14Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::wealth_management::formulas::WealthManagementExt15Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::wealth_management::formulas::WealthManagementExt16Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::wealth_management::formulas::WealthManagementExt17Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::wealth_management::formulas::WealthManagementExt18Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::wealth_management::formulas::WealthManagementExt19Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::wealth_management::formulas::WealthManagementExt20Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::wealth_management::formulas::WealthManagementExt21Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::wealth_management::formulas::WealthManagementExt22Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::wealth_management::formulas::WealthManagementExt23Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::wealth_management::formulas::WealthManagementExt24Formula));
        senti_fee_registry::register(Arc::new(crate::formulas::wealth_management::formulas::WealthManagementExt25Formula));
    });
}


pub fn execute(query: &str, intent: &Intent, rate_version: u32) -> FeeResult {
    init_formulas();
    let inputs = extractor::extract(query);

    match intent {
        Intent::CheckTaxPaye => execute_paye(query, &inputs, rate_version),
        Intent::CheckTaxTot  => execute_tot(&inputs, rate_version),
        Intent::CheckTaxVat  => execute_vat(&inputs, rate_version),
        Intent::CheckTaxNssf => execute_nssf(&inputs, rate_version),
        Intent::CheckTaxSha  => execute_sha(&inputs, rate_version),
        Intent::CheckTaxHousingLevy => execute_housing(&inputs, rate_version),
        Intent::CalculateLoanEmi    => execute_emi(&inputs, rate_version),
        Intent::BuildBudget         => execute_budget(&inputs, rate_version),
        Intent::CalculatePar        => execute_par(&inputs, rate_version),
        Intent::CashRunway          => execute_runway(&inputs, rate_version),
        _ => FeeResult::incomplete(&intent.as_str()),
    }
}

/// Look up a registered formula by id, converting a missing registration
/// into a user-facing `FeeResult` instead of panicking. A missing formula
/// here indicates a genuine platform bug (renamed/removed from the
/// registry) rather than a problem with the user's input — so it is
/// reported via `FeeResult::internal_error`, distinct from `needs_data`.
fn lookup_formula(formula_id: &str, intent: &str) -> Result<Arc<dyn senti_fee_engine::AnyFormula>, FeeResult> {
    senti_fee_registry::get(formula_id).ok_or_else(|| {
        FeeResult::internal_error(intent, &format!("formula '{}' is not registered", formula_id))
    })
}

/// Compute an already-looked-up formula, converting a compute-time failure
/// into a user-facing `FeeResult` instead of panicking. See `lookup_formula`
/// for why this is `internal_error` rather than `needs_data`.
fn compute_formula(
    formula: &dyn senti_fee_engine::AnyFormula,
    formula_id: &str,
    intent: &str,
    input_val: &serde_json::Value,
) -> Result<serde_json::Value, FeeResult> {
    formula.compute_json(input_val).map_err(|e| {
        FeeResult::internal_error(intent, &format!("computation failed for '{}': {:?}", formula_id, e))
    })
}

/// Extract a required f64 field from a formula's JSON compute output. A
/// missing or mistyped field here means the formula's output schema drifted
/// from what this handler expects — a platform bug, logged via `eprintln!`
/// (this crate does not depend on `tracing`) rather than panicking, since a
/// single missing display field shouldn't crash the whole request.
fn out_f64(out: &serde_json::Value, field: &str, formula_id: &str) -> f64 {
    match out.get(field).and_then(|v| v.as_f64()) {
        Some(v) => v,
        None => {
            eprintln!(
                "fee::engine: formula '{}' output missing/invalid f64 field '{}'",
                formula_id, field
            );
            0.0
        }
    }
}

/// String counterpart of `out_f64`; see its doc comment for the rationale.
fn out_str(out: &serde_json::Value, field: &str, formula_id: &str) -> String {
    match out.get(field).and_then(|v| v.as_str()) {
        Some(v) => v.to_string(),
        None => {
            eprintln!(
                "fee::engine: formula '{}' output missing/invalid string field '{}'",
                formula_id, field
            );
            String::new()
        }
    }
}

fn execute_paye(_query: &str, inputs: &extractor::QueryInputs, rate_version: u32) -> FeeResult {
    let gross: f64 = match inputs.income.or_else(|| inputs.amounts.first().copied()) {
        Some(v) => v,
        None => return FeeResult::needs_data(
            "CheckTaxPaye",
            "I need your gross monthly salary to calculate PAYE. Example: 'Calculate PAYE for KES 50,000'",
        ),
    };

    let input_val = serde_json::json!({
        "gross_salary": gross,
        "effective_date": serde_json::Value::Null
    });

    let formula = match lookup_formula("paye_kenya", "CheckTaxPaye") {
        Ok(f) => f,
        Err(e) => return e,
    };

    if let Err(e) = formula.validate_json(&input_val) {
        return FeeResult::needs_data("CheckTaxPaye", &e.to_string());
    }

    let out = match compute_formula(formula.as_ref(), "paye_kenya", "CheckTaxPaye", &input_val) {
        Ok(v) => v,
        Err(e) => return e,
    };
    let p = out_f64(&out, "gross_salary", "paye_kenya");
    let paye = out_f64(&out, "paye", "paye_kenya");
    let nssf = out_f64(&out, "nssf", "paye_kenya");
    let sha = out_f64(&out, "sha", "paye_kenya");
    let hl = out_f64(&out, "housing_levy", "paye_kenya");
    let tot_ded = out_f64(&out, "total_deductions", "paye_kenya");
    let net = out_f64(&out, "take_home", "paye_kenya");

    let answer = format!(
        "PAYE Calculation — KES {:.0} gross salary\n\
         {}\n  Gross salary:      KES {:>12.2}\n\n  Deductions:\n\
         Custom progressive PAYE: KES {:>12.2}\n\
         NSSF:            KES {:>12.2}\n\
         SHA (2.75%):     KES {:>12.2}\n\
         Housing Levy:    KES {:>12.2}\n\
         ------------------------------------\n\
         Total:           KES {:>12.2}\n\n\
         Take-home pay:     KES {:>12.2}",
        p, "─".repeat(45), p, paye, nssf, sha, hl, tot_ded, net
    );

    FeeResult {
        intent: "CheckTaxPaye".to_string(),
        is_complete: true,
        answer: Some(answer),
        calculations: vec![
            FeeCalculation { label: "Gross salary".to_string(), value: p, unit: "KES".to_string() },
            FeeCalculation { label: "PAYE".to_string(), value: paye, unit: "KES".to_string() },
            FeeCalculation { label: "NSSF (employee)".to_string(), value: nssf, unit: "KES".to_string() },
            FeeCalculation { label: "SHA".to_string(), value: sha, unit: "KES".to_string() },
            FeeCalculation { label: "Housing Levy".to_string(), value: hl, unit: "KES".to_string() },
            FeeCalculation { label: "Total deductions".to_string(), value: tot_ded, unit: "KES".to_string() },
            FeeCalculation { label: "Take-home pay".to_string(), value: net, unit: "KES".to_string() },
        ],
        formula_used: "paye_kenya".to_string(),
        rate_version,
    }
}

fn execute_tot(inputs: &extractor::QueryInputs, rate_version: u32) -> FeeResult {
    let revenue: f64 = match inputs.income.or_else(|| inputs.amounts.first().copied()) {
        Some(v) => v,
        None => return FeeResult::needs_data(
            "CheckTaxTot",
            "I need your monthly gross sales to calculate TOT. Example: 'My revenue is KES 182,400. Calculate TOT.'",
        ),
    };

    let formula = match lookup_formula("tot_kenya", "CheckTaxTot") {
        Ok(f) => f,
        Err(e) => return e,
    };
    let input_val = serde_json::json!({
        "revenue": revenue,
        "effective_date": serde_json::Value::Null
    });

    if let Err(e) = formula.validate_json(&input_val) {
        return FeeResult::needs_data("CheckTaxTot", &e.to_string());
    }

    let out = match compute_formula(formula.as_ref(), "tot_kenya", "CheckTaxTot", &input_val) {
        Ok(v) => v,
        Err(e) => return e,
    };
    let tot = out_f64(&out, "tot", "tot_kenya");

    let answer = format!(
        "Turnover Tax (TOT) — KES {:.2} gross turnover\n\
         Rate: 3.0%\n\
         TOT Payable: KES {:.2}",
        revenue, tot
    );

    FeeResult {
        intent: "CheckTaxTot".to_string(),
        is_complete: true,
        answer: Some(answer),
        calculations: vec![
            FeeCalculation { label: "Revenue".to_string(), value: revenue, unit: "KES".to_string() },
            FeeCalculation { label: "TOT (3%)".to_string(), value: tot, unit: "KES".to_string() },
        ],
        formula_used: "tot_kenya".to_string(),
        rate_version,
    }
}

fn execute_emi(inputs: &extractor::QueryInputs, rate_version: u32) -> FeeResult {
    let principal: f64 = match inputs.amounts.first().copied() {
        Some(v) => v,
        None => return FeeResult::needs_data(
            "CalculateLoanEmi",
            "I need the loan amount, interest rate, and tenure. Example: 'EMI for KES 500,000 at 14% for 36 months'",
        ),
    };

    let rate: f64 = match inputs.percentage {
        Some(v) => v,
        None => return FeeResult::needs_data(
            "CalculateLoanEmi",
            "I need the annual interest rate. Example: 'at 14%'",
        ),
    };

    let months: u32 = match inputs.months {
        Some(v) => v,
        None => return FeeResult::needs_data(
            "CalculateLoanEmi",
            "I need the loan tenure. Example: 'for 36 months' or 'for 3 years'",
        ),
    };

    let formula = match lookup_formula("loan_emi", "CalculateLoanEmi") {
        Ok(f) => f,
        Err(e) => return e,
    };
    let input_val = serde_json::json!({
        "principal": principal,
        "annual_rate_pct": rate,
        "term_months": months
    });

    if let Err(e) = formula.validate_json(&input_val) {
        return FeeResult::needs_data("CalculateLoanEmi", &e.to_string());
    }

    let out = match compute_formula(formula.as_ref(), "loan_emi", "CalculateLoanEmi", &input_val) {
        Ok(v) => v,
        Err(e) => return e,
    };
    let emi = out_f64(&out, "monthly_payment", "loan_emi");
    let total_payment = out_f64(&out, "total_repayment", "loan_emi");
    let total_interest = out_f64(&out, "total_interest", "loan_emi");

    let answer = format!(
        "Reducing Balance Loan EMI\n\
         Principal: KES {:.2} at {:.2}% for {} months\n\
         Monthly installment: KES {:.2}\n\
         Total repayment:     KES {:.2}\n\
         Total interest paid: KES {:.2}",
        principal, rate, months, emi, total_payment, total_interest
    );

    FeeResult {
        intent: "CalculateLoanEmi".to_string(),
        is_complete: true,
        answer: Some(answer),
        calculations: vec![
            FeeCalculation { label: "Monthly EMI".to_string(), value: emi, unit: "KES".to_string() },
            FeeCalculation { label: "Total payment".to_string(), value: total_payment, unit: "KES".to_string() },
            FeeCalculation { label: "Total interest".to_string(), value: total_interest, unit: "KES".to_string() },
        ],
        formula_used: "loan_emi".to_string(),
        rate_version,
    }
}

fn execute_budget(inputs: &extractor::QueryInputs, rate_version: u32) -> FeeResult {
    let income: f64 = match inputs.income.or_else(|| inputs.amounts.first().copied()) {
        Some(v) => v,
        None => return FeeResult::needs_data(
            "BuildBudget",
            "I need your monthly income. Example: 'I earn KES 50,000. Rent 15,000, food 8,000.'",
        ),
    };

    if inputs.expenses.is_empty() {
        return FeeResult::needs_data(
            "BuildBudget",
            "I need your expense amounts. Example: 'Rent 15,000, food 8,000, transport 5,000'",
        );
    }

    let formula = match lookup_formula("monthly_budget", "BuildBudget") {
        Ok(f) => f,
        Err(e) => return e,
    };
    let input_val = serde_json::json!({
        "income": income,
        "expenses": inputs.expenses
    });

    if let Err(e) = formula.validate_json(&input_val) {
        return FeeResult::needs_data("BuildBudget", &e.to_string());
    }

    let out = match compute_formula(formula.as_ref(), "monthly_budget", "BuildBudget", &input_val) {
        Ok(v) => v,
        Err(e) => return e,
    };
    let total_expenses = out_f64(&out, "total_expenses", "monthly_budget");
    let remaining = out_f64(&out, "remaining", "monthly_budget");

    let mut answer_lines = vec![
        "Monthly Budget Summary".to_string(),
        "------------------------------------".to_string(),
        format!("  Income:          KES {:>12.2}", income),
        format!("  Total expenses:  KES {:>12.2}", total_expenses),
        format!("  Remaining:       KES {:>12.2}", remaining),
    ];

    if let Some(arr) = out["validation_notes"].as_array() {
        for note in arr {
            // `validation_notes` entries are always strings by construction (see
            // BudgetOutput::validation_notes); skip silently if that ever changes
            // rather than panicking on a purely cosmetic warning line.
            if let Some(s) = note.as_str() {
                answer_lines.push(format!("  ⚠ {}", s));
            }
        }
    }

    FeeResult {
        intent: "BuildBudget".to_string(),
        is_complete: true,
        answer: Some(answer_lines.join("\n")),
        calculations: vec![
            FeeCalculation { label: "Income".to_string(), value: income, unit: "KES".to_string() },
            FeeCalculation { label: "Total expenses".to_string(), value: total_expenses, unit: "KES".to_string() },
            FeeCalculation { label: "Remaining".to_string(), value: remaining, unit: "KES".to_string() },
        ],
        formula_used: "monthly_budget".to_string(),
        rate_version,
    }
}

fn execute_par(inputs: &extractor::QueryInputs, rate_version: u32) -> FeeResult {
    if inputs.amounts.len() < 2 {
        return FeeResult::needs_data(
            "CalculatePar",
            "I need two amounts: overdue loans and total portfolio. Example: 'Overdue loans KES 850,000, total portfolio KES 10,000,000'",
        );
    }

    let overdue: f64 = inputs.amounts[0];
    let total: f64 = inputs.amounts[1];

    let formula = match lookup_formula("par_ratio", "CalculatePar") {
        Ok(f) => f,
        Err(e) => return e,
    };
    let input_val = serde_json::json!({
        "overdue_balance": overdue,
        "total_portfolio": total,
        "effective_date": serde_json::Value::Null
    });

    if let Err(e) = formula.validate_json(&input_val) {
        return FeeResult::needs_data("CalculatePar", &e.to_string());
    }

    let out = match compute_formula(formula.as_ref(), "par_ratio", "CalculatePar", &input_val) {
        Ok(v) => v,
        Err(e) => return e,
    };
    let par = out_f64(&out, "par_pct", "par_ratio");
    let limit = out_f64(&out, "sasra_limit", "par_ratio");
    let message = out_str(&out, "message", "par_ratio");

    FeeResult {
        intent: "CalculatePar".to_string(),
        is_complete: true,
        answer: Some(message),
        calculations: vec![
            FeeCalculation { label: "PAR".to_string(), value: par, unit: "%".to_string() },
            FeeCalculation { label: "SASRA limit".to_string(), value: limit, unit: "%".to_string() },
        ],
        formula_used: "par_ratio".to_string(),
        rate_version,
    }
}

fn execute_runway(inputs: &extractor::QueryInputs, rate_version: u32) -> FeeResult {
    if inputs.amounts.len() < 2 {
        return FeeResult::needs_data(
            "CashRunway",
            "I need cash balance and monthly burn rate. Example: 'Cash KES 120,000, burn KES 45,000 per month'",
        );
    }

    let cash: f64 = inputs.amounts[0];
    let burn: f64 = inputs.amounts[1];

    let formula = match lookup_formula("cash_runway_monte_carlo", "CashRunway") {
        Ok(f) => f,
        Err(e) => return e,
    };
    let input_val = serde_json::json!({
        "initial_cash": cash,
        "monthly_burn": burn,
        "simulations": serde_json::Value::Null
    });

    if let Err(e) = formula.validate_json(&input_val) {
        return FeeResult::needs_data("CashRunway", &e.to_string());
    }

    let out = match compute_formula(formula.as_ref(), "cash_runway_monte_carlo", "CashRunway", &input_val) {
        Ok(v) => v,
        Err(e) => return e,
    };
    let p10 = out_f64(&out, "p10_months", "cash_runway_monte_carlo");
    let p50 = out_f64(&out, "p50_months", "cash_runway_monte_carlo");
    let p90 = out_f64(&out, "p90_months", "cash_runway_monte_carlo");
    let advisory = out_str(&out, "advisory", "cash_runway_monte_carlo");

    let answer = format!(
        "Cash Runway (1,000 simulations)\n\
         Cash balance:    KES {:.2}\n\
         Monthly burn:    KES {:.2}\n\
         Runway P10:      {:.1} months\n\
         Runway P50:      {:.1} months\n\
         Runway P90:      {:.1} months\n\n\
         {}",
        cash, burn, p10, p50, p90, advisory
    );

    FeeResult {
        intent: "CashRunway".to_string(),
        is_complete: true,
        answer: Some(answer),
        calculations: vec![
            FeeCalculation { label: "P50 runway".to_string(), value: p50, unit: "months".to_string() },
        ],
        formula_used: "cash_runway_monte_carlo".to_string(),
        rate_version,
    }
}

fn execute_vat(inputs: &extractor::QueryInputs, rate_version: u32) -> FeeResult {
    let amount: f64 = match inputs.amounts.first().copied() {
        Some(v) => v,
        None => return FeeResult::needs_data("CheckTaxVat", "I need the sale amount for VAT calculation."),
    };

    let formula = match lookup_formula("vat_kenya", "CheckTaxVat") {
        Ok(f) => f,
        Err(e) => return e,
    };
    let input_val = serde_json::json!({
        "amount": amount,
        "effective_date": serde_json::Value::Null
    });

    if let Err(e) = formula.validate_json(&input_val) {
        return FeeResult::needs_data("CheckTaxVat", &e.to_string());
    }

    let out = match compute_formula(formula.as_ref(), "vat_kenya", "CheckTaxVat", &input_val) {
        Ok(v) => v,
        Err(e) => return e,
    };
    let vat = out_f64(&out, "vat", "vat_kenya");
    let total = out_f64(&out, "total", "vat_kenya");

    let answer = format!(
        "VAT Calculation\n\
         Exclusive:   KES {:.2}\n\
         VAT (16%):   KES {:.2}\n\
         Inclusive:   KES {:.2}",
        amount, vat, total
    );

    FeeResult {
        intent: "CheckTaxVat".to_string(),
        is_complete: true,
        answer: Some(answer),
        calculations: vec![
            FeeCalculation { label: "VAT".to_string(), value: vat, unit: "KES".to_string() },
        ],
        formula_used: "vat_kenya".to_string(),
        rate_version,
    }
}

fn execute_nssf(inputs: &extractor::QueryInputs, rate_version: u32) -> FeeResult {
    let gross: f64 = match inputs.income.or_else(|| inputs.amounts.first().copied()) {
        Some(v) => v,
        None => return FeeResult::needs_data("CheckTaxNssf", "I need the gross salary for NSSF calculation."),
    };

    let formula = match lookup_formula("nssf_kenya", "CheckTaxNssf") {
        Ok(f) => f,
        Err(e) => return e,
    };
    let input_val = serde_json::json!({
        "gross_salary": gross,
        "effective_date": serde_json::Value::Null
    });

    if let Err(e) = formula.validate_json(&input_val) {
        return FeeResult::needs_data("CheckTaxNssf", &e.to_string());
    }

    let out = match compute_formula(formula.as_ref(), "nssf_kenya", "CheckTaxNssf", &input_val) {
        Ok(v) => v,
        Err(e) => return e,
    };
    let nssf = out_f64(&out, "nssf", "nssf_kenya");

    let answer = format!(
        "NSSF Contribution — KES {:.2} gross\n\
         Employee Contribution:   KES {:.2}\n\
         Employer matches:        KES {:.2}",
        gross, nssf, nssf
    );

    FeeResult {
        intent: "CheckTaxNssf".to_string(),
        is_complete: true,
        answer: Some(answer),
        calculations: vec![
            FeeCalculation { label: "Employee NSSF".to_string(), value: nssf, unit: "KES".to_string() },
        ],
        formula_used: "nssf_kenya".to_string(),
        rate_version,
    }
}

fn execute_sha(inputs: &extractor::QueryInputs, rate_version: u32) -> FeeResult {
    let gross: f64 = match inputs.income.or_else(|| inputs.amounts.first().copied()) {
        Some(v) => v,
        None => return FeeResult::needs_data("CheckTaxSha", "I need the gross salary for SHA calculation."),
    };

    let formula = match lookup_formula("sha_kenya", "CheckTaxSha") {
        Ok(f) => f,
        Err(e) => return e,
    };
    let input_val = serde_json::json!({
        "gross_salary": gross,
        "effective_date": serde_json::Value::Null
    });

    if let Err(e) = formula.validate_json(&input_val) {
        return FeeResult::needs_data("CheckTaxSha", &e.to_string());
    }

    let out = match compute_formula(formula.as_ref(), "sha_kenya", "CheckTaxSha", &input_val) {
        Ok(v) => v,
        Err(e) => return e,
    };
    let sha = out_f64(&out, "sha", "sha_kenya");

    let answer = format!(
        "SHA Contribution\n\
         Gross: KES {:.2}\n\
         SHA (2.75%): KES {:.2}",
        gross, sha
    );

    FeeResult {
        intent: "CheckTaxSha".to_string(),
        is_complete: true,
        answer: Some(answer),
        calculations: vec![
            FeeCalculation { label: "SHA".to_string(), value: sha, unit: "KES".to_string() },
        ],
        formula_used: "sha_kenya".to_string(),
        rate_version,
    }
}

fn execute_housing(inputs: &extractor::QueryInputs, rate_version: u32) -> FeeResult {
    let gross: f64 = match inputs.income.or_else(|| inputs.amounts.first().copied()) {
        Some(v) => v,
        None => return FeeResult::needs_data("CheckTaxHousingLevy", "I need the gross salary for Housing Levy calculation."),
    };

    // Safe: 2025-01-01 is a hardcoded, always-valid calendar date.
    let date = NaiveDate::from_ymd_opt(2025, 1, 1).expect("2025-01-01 is a valid calendar date");
    let rules = match senti_fee_jurisdiction::get_rules(senti_fee_engine::Jurisdiction::Kenya, date) {
        Ok(r) => r,
        Err(e) => return FeeResult::internal_error("CheckTaxHousingLevy", &format!("{:?}", e)),
    };
    let levy = (gross * rules.housing_levy_rate * 100.0).round() / 100.0;

    let answer = format!(
        "Housing Levy — KES {:.2} gross\n\
         Rate: 1.5%\n\
         Employee: KES {:.2}\n\
         Employer matches: KES {:.2}",
        gross, levy, levy
    );

    FeeResult {
        intent: "CheckTaxHousingLevy".to_string(),
        is_complete: true,
        answer: Some(answer),
        calculations: vec![
            FeeCalculation { label: "Housing Levy".to_string(), value: levy, unit: "KES".to_string() },
        ],
        formula_used: "housing_levy_ke_2023".to_string(),
        rate_version,
    }
}