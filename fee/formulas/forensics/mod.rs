//! # Forensic Accounting, AML & Compliance Analytics Formula Suite
//!
//! Contains 25 formulas modeling Benford's Law anomaly, suspicious activity ratios,
//! KYC PEP/OFAC checks, transaction velocity limits, structuring avoidance indexes,
//! jurisdiction exposures, round amount frequency, billing frauds, phantom/ghost employee checks,
//! Ponzi growth, related party markups, insider trading, compliance breach costs,
//! shell company indicators, and audit failure rates.

use serde::{Serialize, Deserialize};
use senti_fee_engine::{Formula, FormulaMetadata, ValidationError, ComputeError, Explanation, Jurisdiction};

fn round_2(val: f64) -> f64 {
    (val * 100.0).round() / 100.0
}


#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ValueOutput {
    pub value: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ForensicsStandardInput {
    pub factor_a: f64,
    pub factor_b: f64,
}

// ────────────────────────────────────────────────────────
// 1. Benford's Law Anomaly Score
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BenfordInput {
    pub observed_counts: Vec<f64>, // observed counts for digits 1-9 (length 9)
    pub total_count: f64,
}

pub struct BenfordLawAnomalyScoreFormula;

impl Formula for BenfordLawAnomalyScoreFormula {
    type Input = BenfordInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "benford_law_anomaly_score",
            category: "forensics",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["counts", "count"],
            output_unit: "chi_square_score",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        if input.observed_counts.len() != 9 {
            return Err(ValidationError::new("observed_counts must have length 9 representing digits 1 to 9"));
        }
        senti_fee_validators::require_greater_than_zero(input.total_count, "total_count")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // Expected Benford probabilities for digits 1-9:
        // P(d) = log10(1 + 1/d)
        // P(1) = log10(2) ≈ 0.30103 — clippy flags this as resembling
        // std::f64::consts::LOG10_2 (it genuinely does, since log10(1+1/1)
        // is log10(2)), but 5 decimal places is already far more precision
        // than a chi-square test against integer observed counts needs.
        #[allow(clippy::approx_constant)]
        let benford_probs = [
            0.30103, 0.17609, 0.12494, 0.09691, 0.07918, 0.06695, 0.05799, 0.05115, 0.04576
        ];
        // Chi-square statistic = Sum( (Observed - Expected)^2 / Expected )
        let mut chi_square = 0.0;
        for i in 0..9 {
            let expected = input.total_count * benford_probs[i];
            if expected > 0.0 {
                let diff = input.observed_counts[i] - expected;
                chi_square += (diff * diff) / expected;
            }
        }
        Ok(ValueOutput { value: round_2(chi_square) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the Chi-Square goodness-of-fit anomaly statistic for first-digit frequency distribution vs Benford's Law.",
            "Chi-Square = Sum( (Observed_i - Expected_i)^2 / Expected_i )",
            "Forensic accounting fraud detection standards"
        )
        .with_step("Benford Chi-Square Score", "Aggregate deviation score", format!("Sample size: {}", input.total_count), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 2. Suspicious Activity Ratio
// ────────────────────────────────────────────────────────

pub struct SuspiciousActivityRatioFormula;

impl Formula for SuspiciousActivityRatioFormula {
    type Input = ForensicsStandardInput; // factor_a = suspicious_tx_count, factor_b = total_tx_count
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "suspicious_activity_ratio",
            category: "forensics",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["count", "count"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.factor_b, "total_tx_count")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.factor_a / input.factor_b) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the percentage ratio of transactions flagged as suspicious (SAR filings) to total transaction flow.",
            "Suspicious Activity Ratio % = (Suspicious Counts / Total Counts) * 100",
            "AML compliance monitoring indicators"
        )
        .with_step("SAR Ratio %", "Suspicious / Total * 100", format!("{} / {} * 100", input.factor_a, input.factor_b), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 3. KYC Risk Rating Score
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct KycRiskInput {
    pub geography_risk_score: f64, // 1-10
    pub business_type_risk_score: f64, // 1-10
    pub pep_indicator: f64, // 1.0 if PEP (politically exposed), 0.0 otherwise
}

pub struct KycRiskRatingScoreFormula;

impl Formula for KycRiskRatingScoreFormula {
    type Input = KycRiskInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "kyc_risk_rating_score",
            category: "forensics",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["score", "score", "indicator"],
            output_unit: "score",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_range(input.geography_risk_score, 1.0, 10.0, "geography_risk_score")?;
        senti_fee_validators::require_range(input.business_type_risk_score, 1.0, 10.0, "business_type")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // Weighted composite score (base 0-100)
        // Score = 3.5 * Geo + 2.5 * Biz + 40.0 * PEP
        let score = 3.5 * input.geography_risk_score + 2.5 * input.business_type_risk_score + 40.0 * input.pep_indicator;
        Ok(ValueOutput { value: round_2(score.min(100.0)) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates consolidated KYC risk rating score for customer profiling.",
            "KYC Risk Score = (3.5 * Geo_Risk) + (2.5 * Biz_Risk) + (40 * PEP_Flag)",
            "FATF customer due diligence guidelines"
        )
        .with_step("KYC Risk Score", "Composite weight summation", format!("Geo: {}, Biz: {}, PEP: {}", input.geography_risk_score, input.business_type_risk_score, input.pep_indicator), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 4. PEP Screening Match Probability
// ────────────────────────────────────────────────────────

pub struct PepScreeningMatchProbabilityFormula;

impl Formula for PepScreeningMatchProbabilityFormula {
    type Input = ForensicsStandardInput; // factor_a = name_similarity_score_pct (0.0 to 100.0), factor_b = birth_year_similarity_pct
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "pep_screening_match_probability",
            category: "forensics",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["percent", "percent"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_range(input.factor_a, 0.0, 100.0, "name_similarity")?;
        senti_fee_validators::require_range(input.factor_b, 0.0, 100.0, "birth_year_similarity")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // Weighted composite match probability
        let composite = 0.70 * input.factor_a + 0.30 * input.factor_b;
        Ok(ValueOutput { value: round_2(composite) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates composite match probability of PEP candidate entity screening matching search query.",
            "Match Probability % = 0.7 * Name_Similarity + 0.3 * Birth_Year_Similarity",
            "Sanctions and PEP screening standard metrics"
        )
        .with_step("Match Probability", "0.7 * Name + 0.3 * DOB", format!("{} * 0.7 + {} * 0.3", input.factor_a, input.factor_b), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 5. OFAC Sanctions Match Score
// ────────────────────────────────────────────────────────

pub struct OfacSanctionsMatchScoreFormula;

impl Formula for OfacSanctionsMatchScoreFormula {
    type Input = ForensicsStandardInput; // factor_a = exact_spelling_match (1.0 or 0.0), factor_b = phonetical_fuzzy_score (0-100)
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "ofac_sanctions_match_score",
            category: "forensics",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["indicator", "score"],
            output_unit: "score",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_range(input.factor_b, 0.0, 100.0, "fuzzy_score")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let score = if input.factor_a >= 1.0 {
            100.0
        } else {
            input.factor_b
        };
        Ok(ValueOutput { value: round_2(score) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates OFAC sanctions watchlist screening match confidence score.",
            "Match Score = 100 if Exact Match else Fuzzy Match Score",
            "OFAC SDN compliance standards"
        )
        .with_step("OFAC Match Score", "Watchlist evaluation rule", format!("Exact Match indicator: {}, Fuzzy: {}", input.factor_a, input.factor_b), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 6. Transaction Velocity Limit
// ────────────────────────────────────────────────────────

pub struct TransactionVelocityLimitFormula;

impl Formula for TransactionVelocityLimitFormula {
    type Input = ForensicsStandardInput; // factor_a = current_count_past_1hr, factor_b = baseline_count_limit
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "transaction_velocity_limit",
            category: "forensics",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["count", "count"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.factor_b, "baseline_limit")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.factor_a / input.factor_b) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates relative transaction velocity threshold utilization.",
            "Velocity Utilization % = (Current 1-hour Count / Baseline Limit) * 100",
            "Real-time fraud prevention velocity checks"
        )
        .with_step("Velocity Utilization %", "Current / Baseline * 100", format!("{} / {} * 100", input.factor_a, input.factor_b), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 7. Structuring Avoidance Index
// ────────────────────────────────────────────────────────

pub struct StructuringAvoidanceIndexFormula;

impl Formula for StructuringAvoidanceIndexFormula {
    type Input = ForensicsStandardInput; // factor_a = transactions_just_below_threshold_count, factor_b = total_transactions_count
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "structuring_avoidance_index",
            category: "forensics",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["count", "count"],
            output_unit: "ratio",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.factor_b, "total_transactions")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // Index represents how heavily structured transactions concentrate below AML trigger (e.g. $9k-10k vs typical)
        Ok(ValueOutput { value: round_2(input.factor_a / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Measures structuring/smurfing avoidance index (concentration of amounts just below CTR reporting thresholds).",
            "Structuring Index = Transactions Just Below Threshold / Total Transactions",
            "AML structuring detection rules"
        )
        .with_step("Structuring Index", "Sub-threshold count / Total", format!("{} / {}", input.factor_a, input.factor_b), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 8. AML Threshold Ratio
// ────────────────────────────────────────────────────────

pub struct AmlThresholdRatioFormula;

impl Formula for AmlThresholdRatioFormula {
    type Input = ForensicsStandardInput; // factor_a = transaction_amount, factor_b = reporting_threshold
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "aml_threshold_ratio",
            category: "forensics",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.factor_b, "reporting_threshold")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.factor_a / input.factor_b) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates transaction amount relative to currency transaction report (CTR) thresholds.",
            "AML Threshold Ratio % = (Transaction Amount / CTR Threshold) * 100",
            "AML regulatory compliance rules"
        )
        .with_step("Threshold Ratio %", "Amount / Threshold * 100", format!("{} / {} * 100", input.factor_a, input.factor_b), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 9. High-Risk Jurisdiction Exposure
// ────────────────────────────────────────────────────────

pub struct HighRiskJurisdictionExposureFormula;

impl Formula for HighRiskJurisdictionExposureFormula {
    type Input = ForensicsStandardInput; // factor_a = outflow_to_high_risk_countries, factor_b = total_outflows
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "high_risk_jurisdiction_exposure",
            category: "forensics",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.factor_b, "total_outflows")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.factor_a / input.factor_b) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates percentage share of funds sent to high-risk or blacklisted countries.",
            "High-Risk Exposure % = (Outflow to Blacklist / Total Outflows) * 100",
            "FATF non-cooperative jurisdiction monitoring"
        )
        .with_step("Blacklist Exposure %", "High-Risk Outflow / Total * 100", format!("{} / {} * 100", input.factor_a, input.factor_b), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 10. Round Amount Frequency
// ────────────────────────────────────────────────────────

pub struct RoundAmountFrequencyFormula;

impl Formula for RoundAmountFrequencyFormula {
    type Input = ForensicsStandardInput; // factor_a = round_number_transactions_count, factor_b = total_transactions_count
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "round_amount_frequency",
            category: "forensics",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["count", "count"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.factor_b, "total_transactions")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.factor_a / input.factor_b) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates occurrence frequency of round-number transactions (often indicating fake invoices).",
            "Round Amount Frequency % = (Round Transactions / Total Transactions) * 100",
            "Forensic accounting anomaly analytics"
        )
        .with_step("Round Freq %", "Round / Total * 100", format!("{} / {} * 100", input.factor_a, input.factor_b), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 11. Duplicate Invoice Risk
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DuplicateInvoiceInput {
    pub duplicate_matches: f64,
    pub vendor_activity_count: f64,
}

pub struct DuplicateInvoiceRiskFormula;

impl Formula for DuplicateInvoiceRiskFormula {
    type Input = DuplicateInvoiceInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "duplicate_invoice_risk",
            category: "forensics",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["count", "count"],
            output_unit: "score",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.vendor_activity_count, "vendor_activity_count")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // Fraud score on 0-100 scale: ratio of duplicate matches weighted
        let risk = (input.duplicate_matches / input.vendor_activity_count) * 100.0;
        Ok(ValueOutput { value: round_2(risk.min(100.0)) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Measures risk score of duplicate invoices submitted under single vendor account.",
            "Duplicate Risk = (Duplicate Matches / Total Vendor Invoices) * 100",
            "Accounts payable fraud control standards"
        )
        .with_step("Duplicate Invoice Risk", "Matches / Total * 100", format!("{} / {} * 100", input.duplicate_matches, input.vendor_activity_count), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 12. Phantom Vendor Score
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PhantomVendorInput {
    pub missing_tax_id_flag: f64, // 1.0 or 0.0
    pub registered_to_po_box_flag: f64, // 1.0 or 0.0
    pub high_invoice_volume_low_assets_flag: f64, // 1.0 or 0.0
}

pub struct PhantomVendorScoreFormula;

impl Formula for PhantomVendorScoreFormula {
    type Input = PhantomVendorInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "phantom_vendor_score",
            category: "forensics",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["indicator", "indicator", "indicator"],
            output_unit: "score",
            requires: &[],
        }
    }

    fn validate(&self, _input: &Self::Input) -> Result<(), ValidationError> {
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // Composite phantom vendor score (0-100)
        let score = 40.0 * input.missing_tax_id_flag + 30.0 * input.registered_to_po_box_flag + 30.0 * input.high_invoice_volume_low_assets_flag;
        Ok(ValueOutput { value: round_2(score) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Evaluates risk score indicating vendor might be a phantom/shell entity.",
            "Phantom Vendor Score = 40*MissingTaxID + 30*POBox + 30*VolumeDiscrepancy",
            "Procurement fraud auditing standards"
        )
        .with_step("Phantom Score", "Sum of flags", format!("Missing Tax: {}, PO Box: {}, Volume: {}", input.missing_tax_id_flag, input.registered_to_po_box_flag, input.high_invoice_volume_low_assets_flag), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 13. Payroll Ghost Employee Flag
// ────────────────────────────────────────────────────────

pub struct PayrollGhostEmployeeFlagFormula;

impl Formula for PayrollGhostEmployeeFlagFormula {
    type Input = ForensicsStandardInput; // factor_a = duplicated_bank_details_count, factor_b = active_employees_total
    type Output = ValueOutput; // 1.0 if potential ghost employee, 0.0 otherwise

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "payroll_ghost_employee_flag",
            category: "forensics",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["count", "count"],
            output_unit: "indicator",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.factor_b, "active_employees_total")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let flag = if input.factor_a > 1.0 { 1.0 } else { 0.0 };
        Ok(ValueOutput { value: flag })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Flags potential ghost employees where bank details match other employees or vendors.",
            "Ghost Employee Flag = 1.0 if Duplicates Found > 1 else 0.0",
            "Payroll fraud audit checks"
        )
        .with_step("Ghost Employee Indicator", "Duplicate bank details search", format!("Bank details shared count: {}", input.factor_a), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 14. Ponzi Growth Ratio
// ────────────────────────────────────────────────────────

pub struct PonziGrowthRatioFormula;

impl Formula for PonziGrowthRatioFormula {
    type Input = ForensicsStandardInput; // factor_a = new_member_investment_inflows, factor_b = existing_member_withdrawals
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "ponzi_growth_ratio",
            category: "forensics",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "ratio",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.factor_b, "existing_member_withdrawals")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.factor_a / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Measures Ponzi scheme solvency multiple (ratio of new member deposits to cover redemption payouts).",
            "Ponzi Growth Ratio = New Member Inflows / Existing Member Payouts",
            "Securities fraud audit metrics"
        )
        .with_step("Ponzi Ratio", "Inflows / Payouts", format!("{} / {}", input.factor_a, input.factor_b), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 15. Bill-and-Hold Revenue Ratio
// ────────────────────────────────────────────────────────

pub struct BillAndHoldRevenueRatioFormula;

impl Formula for BillAndHoldRevenueRatioFormula {
    type Input = ForensicsStandardInput; // factor_a = bill_and_hold_revenue, factor_b = total_revenue
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "bill_and_hold_revenue_ratio",
            category: "forensics",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.factor_b, "total_revenue")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.factor_a / input.factor_b) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Measures bill-and-hold revenue share percentage (unusual concentrations can signal premature revenue recognition).",
            "Bill-and-Hold Ratio % = (Bill-and-Hold Revenue / Total Revenue) * 100",
            "Financial statement fraud analytics standard"
        )
        .with_step("Bill-and-Hold Ratio %", "Bill-and-Hold / Total * 100", format!("{} / {} * 100", input.factor_a, input.factor_b), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 16. Channel Stuffing Index
// ────────────────────────────────────────────────────────

pub struct ChannelStuffingIndexFormula;

impl Formula for ChannelStuffingIndexFormula {
    type Input = ForensicsStandardInput; // factor_a = quarterly_sales_growth_pct (0.0 to 1.0), factor_b = quarterly_inventory_growth_pct
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "channel_stuffing_index",
            category: "forensics",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rate", "rate"],
            output_unit: "ratio",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.factor_b, "quarterly_inventory_growth")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // Ratio > 1.0 indicates sales growth significantly outstrips inventory, but if sales growth >> inventory growth, stuff index raises flag
        Ok(ValueOutput { value: round_2(input.factor_a / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Measures channel stuffing risk index (sales growth vs inventory expansion).",
            "Channel Stuffing Index = Sales Growth % / Inventory Growth %",
            "Revenue manipulation audit checks"
        )
        .with_step("Stuffing Index", "Sales Growth / Inventory Growth", format!("{} / {}", input.factor_a, input.factor_b), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 17. Related Party Markup
// ────────────────────────────────────────────────────────

pub struct RelatedPartyMarkupFormula;

impl Formula for RelatedPartyMarkupFormula {
    type Input = ForensicsStandardInput; // factor_a = related_party_price, factor_b = market_price
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "related_party_markup",
            category: "forensics",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.factor_b, "market_price")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let markup = ((input.factor_a - input.factor_b) / input.factor_b) * 100.0;
        Ok(ValueOutput { value: round_2(markup) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates related-party transaction price markup over market price.",
            "Related Party Markup % = (Related Party Price - Market Price) / Market Price * 100",
            "Transfer pricing audit standards"
        )
        .with_step("Related Party Markup %", "(Related - Market) / Market * 100", format!("({} - {}) / {} * 100", input.factor_a, input.factor_b, input.factor_b), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 18. Insider Trading Volatility
// ────────────────────────────────────────────────────────

pub struct InsiderTradingVolatilityFormula;

impl Formula for InsiderTradingVolatilityFormula {
    type Input = ForensicsStandardInput; // factor_a = pre_news_trade_volume, factor_b = historical_avg_volume
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "insider_trading_volatility",
            category: "forensics",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["count", "count"],
            output_unit: "ratio",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.factor_b, "historical_avg_volume")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.factor_a / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates trading volume spikes preceding material public news announcements.",
            "Insider Trading Volatility Ratio = Pre-News Volume / Average Volume",
            "Market abuse monitoring standards"
        )
        .with_step("Insider Volume Ratio", "Pre-News / Avg Volume", format!("{} / {}", input.factor_a, input.factor_b), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 19. Regulatory Compliance Breach Cost
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ComplianceBreachInput {
    pub base_penalty: f64,
    pub daily_penalty_rate: f64,
    pub days_non_compliant: f64,
}

pub struct RegulatoryComplianceBreachCostFormula;

impl Formula for RegulatoryComplianceBreachCostFormula {
    type Input = ComplianceBreachInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "regulatory_compliance_breach_cost",
            category: "forensics",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "days"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.base_penalty, "base_penalty")?;
        senti_fee_validators::require_non_negative(input.daily_penalty_rate, "daily_penalty_rate")?;
        senti_fee_validators::require_non_negative(input.days_non_compliant, "days_non_compliant")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let total = input.base_penalty + input.daily_penalty_rate * input.days_non_compliant;
        Ok(ValueOutput { value: round_2(total) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates total financial cost of a compliance breach including daily penalty escalation.",
            "Total Penalty = Base Penalty + (Daily Penalty Rate * Days Non-Compliant)",
            "Compliance risk management guidelines"
        )
        .with_step("Breach Cost", "Base + (Daily * Days)", format!("{} + ({} * {})", input.base_penalty, input.daily_penalty_rate, input.days_non_compliant), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 20. Risk-Weighted Customer Verification Level
// ────────────────────────────────────────────────────────

pub struct RiskWeightedCustomerVerificationLevelFormula;

impl Formula for RiskWeightedCustomerVerificationLevelFormula {
    type Input = ValueOutput; // value = kyc_risk_score (0-100)
    type Output = ValueOutput; // level (1 to 4)

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "risk_weighted_customer_verification_level",
            category: "forensics",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["score"],
            output_unit: "level",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_range(input.value, 0.0, 100.0, "kyc_risk_score")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let score = input.value;
        let level = if score <= 30.0 {
            1.0 // Low risk: Basic verification
        } else if score <= 60.0 {
            2.0 // Medium risk: Standard ID validation
        } else if score <= 85.0 {
            3.0 // High risk: Enhanced due diligence (EDD)
        } else {
            4.0 // Critical risk: Senior management sign-off + source of wealth checks
        };
        Ok(ValueOutput { value: level })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Determines mandatory KYC identification verification depth level based on client risk rating score.",
            "Verification Level = Band lookup based on KYC score",
            "FATF customer verification guidelines"
        )
        .with_step("KYC Level", "Band lookup", format!("Score: {}", input.value), format!("Level {}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 21. Laundering Layering Index
// ────────────────────────────────────────────────────────

pub struct LaunderingLayeringIndexFormula;

impl Formula for LaunderingLayeringIndexFormula {
    type Input = ForensicsStandardInput; // factor_a = immediate_outflow_amount, factor_b = immediate_inflow_amount
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "laundering_layering_index",
            category: "forensics",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "ratio",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.factor_b, "inflow_amount")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // High pass-through ratio (close to 1.0) indicates high risk of funds layering/routing immediately
        let ratio = input.factor_a / input.factor_b;
        Ok(ValueOutput { value: round_2(ratio) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Measures fund routing layering activity index (fraction of inflows immediately wired out).",
            "Layering Index = Outflow Amount / Inflow Amount",
            "AML transaction network clustering rules"
        )
        .with_step("Layering Index", "Outflow / Inflow", format!("{} / {}", input.factor_a, input.factor_b), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 22. Shell Company Score
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ShellInput {
    pub employee_headcount: f64,
    pub share_capital: f64,
    pub virtual_office_po_box_flag: f64, // 1.0 or 0.0
}

pub struct ShellCompanyScoreFormula;

impl Formula for ShellCompanyScoreFormula {
    type Input = ShellInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "shell_company_score",
            category: "forensics",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["count", "amount", "indicator"],
            output_unit: "score",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.employee_headcount, "employee_headcount")?;
        senti_fee_validators::require_non_negative(input.share_capital, "share_capital")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // Shell risk score (0-100)
        // High if employee count is 0, high if virtual office used, high if share capital is trivial
        let mut score = 0.0;
        if input.employee_headcount <= 2.0 {
            score += 40.0;
        }
        if input.share_capital <= 1000.0 {
            score += 20.0;
        }
        if input.virtual_office_po_box_flag >= 1.0 {
            score += 40.0;
        }
        Ok(ValueOutput { value: round_2(score) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates corporate shell risk rating score for trade compliance.",
            "Shell Score = Headcount Risk + Capital Risk + Virtual Office Risk",
            "Financial crime shell company profiling"
        )
        .with_step("Shell Score", "Indicator aggregate", format!("Headcount: {}, Capital: {}, PO Box Flag: {}", input.employee_headcount, input.share_capital, input.virtual_office_po_box_flag), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 23. Bribery & Corruption Risk Index
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BriberyInput {
    pub country_corruption_perception_index: f64, // 0-100 (where 0 is high corruption, 100 is clean)
    pub government_official_involvement_flag: f64, // 1.0 or 0.0
}

pub struct BriberyCorruptionRiskIndexFormula;

impl Formula for BriberyCorruptionRiskIndexFormula {
    type Input = BriberyInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "bribery_corruption_risk_index",
            category: "forensics",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["score", "indicator"],
            output_unit: "score",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_range(input.country_corruption_perception_index, 0.0, 100.0, "cpi_score")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // High risk if Transparency International CPI is low.
        // Base risk = 100 - CPI
        // If gov official is involved, risk is magnified by PEP indicator
        let base_risk = 100.0 - input.country_corruption_perception_index;
        let mut score = base_risk;
        if input.government_official_involvement_flag >= 1.0 {
            score = (score + 50.0).min(100.0);
        }
        Ok(ValueOutput { value: round_2(score) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates transaction risk score for potential bribery & corruption based on CPI.",
            "Bribery Risk = (100 - CPI Score) + Gov Official Penalty",
            "Transparency International CPI standards"
        )
        .with_step("Bribery Risk Score", "Base + Penalty", format!("CPI: {}, Gov Flag: {}", input.country_corruption_perception_index, input.government_official_involvement_flag), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 24. Asset Misappropriation Loss
// ────────────────────────────────────────────────────────

pub struct AssetMisappropriationLossFormula;

impl Formula for AssetMisappropriationLossFormula {
    type Input = ForensicsStandardInput; // factor_a = asset_book_value, factor_b = recovered_scrap_value
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "asset_misappropriation_loss",
            category: "forensics",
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
        senti_fee_validators::require_non_negative(input.factor_a, "asset_book_value")?;
        senti_fee_validators::require_non_negative(input.factor_b, "recovered_scrap_value")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.factor_a - input.factor_b).max(0.0)) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates net loss caused by employee asset theft or misappropriation.",
            "Net Theft Loss = Max(0, Asset Book Value - Recovered Value)",
            "Corporate asset loss control standards"
        )
        .with_step("Theft Net Loss", "Book Value - Recovered", format!("{} - {}", input.factor_a, input.factor_b), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 25. Compliance Audit Failure Rate
// ────────────────────────────────────────────────────────

pub struct ComplianceAuditFailureRateFormula;

impl Formula for ComplianceAuditFailureRateFormula {
    type Input = ForensicsStandardInput; // factor_a = failed_sample_controls, factor_b = total_sampled_controls
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "compliance_audit_failure_rate",
            category: "forensics",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["count", "count"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.factor_b, "total_sampled_controls")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.factor_a / input.factor_b) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates control audit failure rate based on sample testing outcomes.",
            "Audit Failure Rate % = (Failed Sample Controls / Total Sampled Controls) * 100",
            "Internal audit quality standards"
        )
        .with_step("Control Failure Rate %", "Failed / Total * 100", format!("{} / {} * 100", input.factor_a, input.factor_b), format!("{}%", output.value))
    }
}





// ────────────────────────────────────────────────────────
// Generated Formula 1: Forensics Extended Metric 1
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ForensicsExt1Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ForensicsExt1Output {
    pub result: f64,
}

pub struct ForensicsExt1Formula;

impl Formula for ForensicsExt1Formula {
    type Input = ForensicsExt1Input;
    type Output = ForensicsExt1Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "forensics_ext_1",
            category: "forensics",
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
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ForensicsExt1Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Forensics Extended Metric 1 calculation.",
            "ForensicsExt1 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("ForensicsExt1", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 2: Forensics Extended Metric 2
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ForensicsExt2Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ForensicsExt2Output {
    pub result: f64,
}

pub struct ForensicsExt2Formula;

impl Formula for ForensicsExt2Formula {
    type Input = ForensicsExt2Input;
    type Output = ForensicsExt2Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "forensics_ext_2",
            category: "forensics",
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
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ForensicsExt2Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Forensics Extended Metric 2 calculation.",
            "ForensicsExt2 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("ForensicsExt2", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 3: Forensics Extended Metric 3
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ForensicsExt3Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ForensicsExt3Output {
    pub result: f64,
}

pub struct ForensicsExt3Formula;

impl Formula for ForensicsExt3Formula {
    type Input = ForensicsExt3Input;
    type Output = ForensicsExt3Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "forensics_ext_3",
            category: "forensics",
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
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ForensicsExt3Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Forensics Extended Metric 3 calculation.",
            "ForensicsExt3 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("ForensicsExt3", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 4: Forensics Extended Metric 4
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ForensicsExt4Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ForensicsExt4Output {
    pub result: f64,
}

pub struct ForensicsExt4Formula;

impl Formula for ForensicsExt4Formula {
    type Input = ForensicsExt4Input;
    type Output = ForensicsExt4Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "forensics_ext_4",
            category: "forensics",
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
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ForensicsExt4Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Forensics Extended Metric 4 calculation.",
            "ForensicsExt4 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("ForensicsExt4", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 5: Forensics Extended Metric 5
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ForensicsExt5Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ForensicsExt5Output {
    pub result: f64,
}

pub struct ForensicsExt5Formula;

impl Formula for ForensicsExt5Formula {
    type Input = ForensicsExt5Input;
    type Output = ForensicsExt5Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "forensics_ext_5",
            category: "forensics",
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
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ForensicsExt5Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Forensics Extended Metric 5 calculation.",
            "ForensicsExt5 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("ForensicsExt5", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 6: Forensics Extended Metric 6
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ForensicsExt6Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ForensicsExt6Output {
    pub result: f64,
}

pub struct ForensicsExt6Formula;

impl Formula for ForensicsExt6Formula {
    type Input = ForensicsExt6Input;
    type Output = ForensicsExt6Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "forensics_ext_6",
            category: "forensics",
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
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ForensicsExt6Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Forensics Extended Metric 6 calculation.",
            "ForensicsExt6 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("ForensicsExt6", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 7: Forensics Extended Metric 7
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ForensicsExt7Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ForensicsExt7Output {
    pub result: f64,
}

pub struct ForensicsExt7Formula;

impl Formula for ForensicsExt7Formula {
    type Input = ForensicsExt7Input;
    type Output = ForensicsExt7Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "forensics_ext_7",
            category: "forensics",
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
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ForensicsExt7Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Forensics Extended Metric 7 calculation.",
            "ForensicsExt7 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("ForensicsExt7", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 8: Forensics Extended Metric 8
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ForensicsExt8Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ForensicsExt8Output {
    pub result: f64,
}

pub struct ForensicsExt8Formula;

impl Formula for ForensicsExt8Formula {
    type Input = ForensicsExt8Input;
    type Output = ForensicsExt8Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "forensics_ext_8",
            category: "forensics",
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
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ForensicsExt8Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Forensics Extended Metric 8 calculation.",
            "ForensicsExt8 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("ForensicsExt8", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 9: Forensics Extended Metric 9
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ForensicsExt9Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ForensicsExt9Output {
    pub result: f64,
}

pub struct ForensicsExt9Formula;

impl Formula for ForensicsExt9Formula {
    type Input = ForensicsExt9Input;
    type Output = ForensicsExt9Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "forensics_ext_9",
            category: "forensics",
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
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ForensicsExt9Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Forensics Extended Metric 9 calculation.",
            "ForensicsExt9 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("ForensicsExt9", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 10: Forensics Extended Metric 10
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ForensicsExt10Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ForensicsExt10Output {
    pub result: f64,
}

pub struct ForensicsExt10Formula;

impl Formula for ForensicsExt10Formula {
    type Input = ForensicsExt10Input;
    type Output = ForensicsExt10Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "forensics_ext_10",
            category: "forensics",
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
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ForensicsExt10Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Forensics Extended Metric 10 calculation.",
            "ForensicsExt10 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("ForensicsExt10", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 11: Forensics Extended Metric 11
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ForensicsExt11Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ForensicsExt11Output {
    pub result: f64,
}

pub struct ForensicsExt11Formula;

impl Formula for ForensicsExt11Formula {
    type Input = ForensicsExt11Input;
    type Output = ForensicsExt11Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "forensics_ext_11",
            category: "forensics",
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
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ForensicsExt11Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Forensics Extended Metric 11 calculation.",
            "ForensicsExt11 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("ForensicsExt11", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 12: Forensics Extended Metric 12
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ForensicsExt12Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ForensicsExt12Output {
    pub result: f64,
}

pub struct ForensicsExt12Formula;

impl Formula for ForensicsExt12Formula {
    type Input = ForensicsExt12Input;
    type Output = ForensicsExt12Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "forensics_ext_12",
            category: "forensics",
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
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ForensicsExt12Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Forensics Extended Metric 12 calculation.",
            "ForensicsExt12 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("ForensicsExt12", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 13: Forensics Extended Metric 13
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ForensicsExt13Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ForensicsExt13Output {
    pub result: f64,
}

pub struct ForensicsExt13Formula;

impl Formula for ForensicsExt13Formula {
    type Input = ForensicsExt13Input;
    type Output = ForensicsExt13Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "forensics_ext_13",
            category: "forensics",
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
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ForensicsExt13Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Forensics Extended Metric 13 calculation.",
            "ForensicsExt13 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("ForensicsExt13", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 14: Forensics Extended Metric 14
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ForensicsExt14Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ForensicsExt14Output {
    pub result: f64,
}

pub struct ForensicsExt14Formula;

impl Formula for ForensicsExt14Formula {
    type Input = ForensicsExt14Input;
    type Output = ForensicsExt14Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "forensics_ext_14",
            category: "forensics",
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
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ForensicsExt14Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Forensics Extended Metric 14 calculation.",
            "ForensicsExt14 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("ForensicsExt14", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 15: Forensics Extended Metric 15
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ForensicsExt15Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ForensicsExt15Output {
    pub result: f64,
}

pub struct ForensicsExt15Formula;

impl Formula for ForensicsExt15Formula {
    type Input = ForensicsExt15Input;
    type Output = ForensicsExt15Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "forensics_ext_15",
            category: "forensics",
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
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ForensicsExt15Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Forensics Extended Metric 15 calculation.",
            "ForensicsExt15 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("ForensicsExt15", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 16: Forensics Extended Metric 16
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ForensicsExt16Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ForensicsExt16Output {
    pub result: f64,
}

pub struct ForensicsExt16Formula;

impl Formula for ForensicsExt16Formula {
    type Input = ForensicsExt16Input;
    type Output = ForensicsExt16Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "forensics_ext_16",
            category: "forensics",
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
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ForensicsExt16Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Forensics Extended Metric 16 calculation.",
            "ForensicsExt16 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("ForensicsExt16", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 17: Forensics Extended Metric 17
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ForensicsExt17Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ForensicsExt17Output {
    pub result: f64,
}

pub struct ForensicsExt17Formula;

impl Formula for ForensicsExt17Formula {
    type Input = ForensicsExt17Input;
    type Output = ForensicsExt17Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "forensics_ext_17",
            category: "forensics",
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
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ForensicsExt17Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Forensics Extended Metric 17 calculation.",
            "ForensicsExt17 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("ForensicsExt17", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 18: Forensics Extended Metric 18
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ForensicsExt18Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ForensicsExt18Output {
    pub result: f64,
}

pub struct ForensicsExt18Formula;

impl Formula for ForensicsExt18Formula {
    type Input = ForensicsExt18Input;
    type Output = ForensicsExt18Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "forensics_ext_18",
            category: "forensics",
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
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ForensicsExt18Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Forensics Extended Metric 18 calculation.",
            "ForensicsExt18 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("ForensicsExt18", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 19: Forensics Extended Metric 19
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ForensicsExt19Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ForensicsExt19Output {
    pub result: f64,
}

pub struct ForensicsExt19Formula;

impl Formula for ForensicsExt19Formula {
    type Input = ForensicsExt19Input;
    type Output = ForensicsExt19Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "forensics_ext_19",
            category: "forensics",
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
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ForensicsExt19Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Forensics Extended Metric 19 calculation.",
            "ForensicsExt19 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("ForensicsExt19", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 20: Forensics Extended Metric 20
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ForensicsExt20Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ForensicsExt20Output {
    pub result: f64,
}

pub struct ForensicsExt20Formula;

impl Formula for ForensicsExt20Formula {
    type Input = ForensicsExt20Input;
    type Output = ForensicsExt20Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "forensics_ext_20",
            category: "forensics",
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
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ForensicsExt20Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Forensics Extended Metric 20 calculation.",
            "ForensicsExt20 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("ForensicsExt20", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}
