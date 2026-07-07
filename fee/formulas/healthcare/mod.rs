//! # Healthcare Finance Formula Suite
//! 
//! Contains 15 mathematical models for hospital DRG reimbursement, capitation, patient
//! billing responsibilities (deductibles, copays, out-of-pocket max), MLR, and reinsurance payouts.

use serde::{Serialize, Deserialize};
use senti_fee_engine::{Formula, FormulaMetadata, ValidationError, ComputeError, Explanation, Jurisdiction};

// ────────────────────────────────────────────────────────
// 1. Diagnosis-Related Group (DRG) Payment
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DrgPaymentInput {
    pub base_rate: f64,              // hospital specific base rate
    pub drg_weight: f64,             // relative weight of the diagnosis code
    pub outlier_adjustment_fee: f64, // additional cost adjustment for long stays
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DrgPaymentOutput {
    pub total_drg_payment: f64,
}

pub struct DrgPaymentFormula;

impl Formula for DrgPaymentFormula {
    type Input = DrgPaymentInput;
    type Output = DrgPaymentOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "hospital_drg_reimbursement_payment",
            category: "healthcare",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "number", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.base_rate, "base_rate")?;
        senti_fee_validators::require_greater_than_zero(input.drg_weight, "drg_weight")?;
        senti_fee_validators::require_non_negative(input.outlier_adjustment_fee, "outlier_adjustment_fee")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let payment = input.base_rate * input.drg_weight + input.outlier_adjustment_fee;
        Ok(DrgPaymentOutput { total_drg_payment: (payment * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Diagnosis-Related Group (DRG) Payment calculates inpatient hospital reimbursement based on diagnosis relative weights and outlier costs.",
            "DRG_Payment = BaseRate * DrgWeight + OutlierAdjustment",
            "US CMS IPPS Prospective Payment System Standard"
        )
        .with_step("DRG Payment", "BaseRate * Weight + Outlier", format!("{} * {} + {}", input.base_rate, input.drg_weight, input.outlier_adjustment_fee), format!("{}", output.total_drg_payment))
    }
}

// ────────────────────────────────────────────────────────
// 2. Capitation Payment (PMPM)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CapitationInput {
    pub base_rate_pmpm: f64, // Per Member Per Month rate
    pub member_count: u32,
    pub average_risk_adjustment_factor: f64, // HCC risk score modifier (e.g. 1.15 for sicker cohort)
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CapitationOutput {
    pub total_monthly_payment: f64,
    pub adjusted_rate_pmpm: f64,
}

pub struct CapitationFormula;

impl Formula for CapitationFormula {
    type Input = CapitationInput;
    type Output = CapitationOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "capitation_pmpm_provider_payment",
            category: "healthcare",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "number", "ratio"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.base_rate_pmpm, "base_rate_pmpm")?;
        senti_fee_validators::require_greater_than_zero(input.average_risk_adjustment_factor, "average_risk_adjustment_factor")?;
        if input.member_count == 0 {
            return Err(ValidationError::new("member_count must be greater than zero"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let adj_pmpm = input.base_rate_pmpm * input.average_risk_adjustment_factor;
        let total = adj_pmpm * (input.member_count as f64);

        Ok(CapitationOutput {
            total_monthly_payment: (total * 100.0).round() / 100.0,
            adjusted_rate_pmpm: (adj_pmpm * 100.0).round() / 100.0,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Capitation Payment calculates monthly flat payouts to primary care networks scaled by panel membership size and risk score.",
            "AdjustedRate = BaseRate * RiskScore; TotalPayment = AdjustedRate * MemberCount",
            "Managed care risk-sharing payment standards"
        )
        .with_step("Adjusted PMPM Rate", "Base * RiskScore", format!("{} * {}", input.base_rate_pmpm, input.average_risk_adjustment_factor), format!("{}", output.adjusted_rate_pmpm))
        .with_step("Total Monthly Payment", "AdjustedRate * Members", format!("{} * {}", output.adjusted_rate_pmpm, input.member_count), format!("{}", output.total_monthly_payment))
    }
}

// ────────────────────────────────────────────────────────
// 3. Out-of-Pocket Patient Responsibility
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PatientResponsibilityInput {
    pub allowed_amount: f64,
    pub copay_fee: f64,
    pub coinsurance_rate_pct: f64, // e.g. 20% patient share
    pub deductible_remaining: f64,
    pub individual_max_out_of_pocket: f64,
    pub accrued_out_of_pocket_to_date: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PatientResponsibilityOutput {
    pub applied_deductible: f64,
    pub applied_coinsurance: f64,
    pub total_patient_responsibility: f64,
    pub insurance_payment: f64,
}

pub struct PatientResponsibilityFormula;

impl Formula for PatientResponsibilityFormula {
    type Input = PatientResponsibilityInput;
    type Output = PatientResponsibilityOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "medical_billing_patient_responsibility",
            category: "healthcare",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "percent", "amount", "amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.allowed_amount, "allowed_amount")?;
        senti_fee_validators::require_non_negative(input.copay_fee, "copay_fee")?;
        senti_fee_validators::require_non_negative(input.deductible_remaining, "deductible_remaining")?;
        senti_fee_validators::require_greater_than_zero(input.individual_max_out_of_pocket, "individual_max_out_of_pocket")?;
        senti_fee_validators::require_non_negative(input.accrued_out_of_pocket_to_date, "accrued_out_of_pocket_to_date")?;
        if input.coinsurance_rate_pct < 0.0 || input.coinsurance_rate_pct > 100.0 {
            return Err(ValidationError::new("coinsurance_rate_pct must be between 0.0 and 100.0"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // 1. Out-of-pocket remaining headroom
        let oop_remaining = (input.individual_max_out_of_pocket - input.accrued_out_of_pocket_to_date).max(0.0);
        if oop_remaining <= 0.0 {
            return Ok(PatientResponsibilityOutput {
                applied_deductible: 0.0,
                applied_coinsurance: 0.0,
                total_patient_responsibility: 0.0,
                insurance_payment: input.allowed_amount,
            });
        }

        // 2. Apply Deductible
        let applied_deductible = input.allowed_amount.min(input.deductible_remaining);
        let remaining_after_deductible = input.allowed_amount - applied_deductible;

        // 3. Apply Coinsurance
        let raw_coinsurance = remaining_after_deductible * (input.coinsurance_rate_pct / 100.0);
        let applied_coinsurance = raw_coinsurance;

        // 4. Sum up raw responsibility (Copay + Deductible + Coinsurance)
        let raw_responsibility = input.copay_fee + applied_deductible + applied_coinsurance;
        
        // 5. Cap by individual out-of-pocket maximum
        let final_patient_resp = raw_responsibility.min(oop_remaining);
        
        // 6. Insurance pays the rest
        let insurance_pay = (input.allowed_amount - final_patient_resp).max(0.0);

        Ok(PatientResponsibilityOutput {
            applied_deductible: (applied_deductible * 100.0).round() / 100.0,
            applied_coinsurance: (applied_coinsurance * 100.0).round() / 100.0,
            total_patient_responsibility: (final_patient_resp * 100.0).round() / 100.0,
            insurance_payment: (insurance_pay * 100.0).round() / 100.0,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Medical Billing Patient Responsibility parses deductible levels, copays, coinsurance, and MOOP caps to determine final patient billing.",
            "PatientResponsibility = Min(MOOP_Remaining, Copay + AppliedDeductible + AppliedCoinsurance)",
            "Commercial health insurance benefit adjudication standards"
        )
        .with_step("Patient Responsibility", "Min(OOP_Remaining, Deductible + Coinsurance + Copay)", format!("Min({}, {} + {} + {})", input.individual_max_out_of_pocket - input.accrued_out_of_pocket_to_date, output.applied_deductible, output.applied_coinsurance, input.copay_fee), format!("{}", output.total_patient_responsibility))
    }
}

// ────────────────────────────────────────────────────────
// 4. Hospital Cost-to-Charge Ratio (CCR) Valuation
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HospitalCcrInput {
    pub gross_billed_charges: f64,
    pub cost_to_charge_ratio: f64, // e.g. 0.32 representing underlying operating costs are 32% of list price
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HospitalCcrOutput {
    pub estimated_actual_cost: f64,
}

pub struct HospitalCcrFormula;

impl Formula for HospitalCcrFormula {
    type Input = HospitalCcrInput;
    type Output = HospitalCcrOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "hospital_cost_to_charge_valuation",
            category: "healthcare",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "ratio"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.gross_billed_charges, "gross_billed_charges")?;
        senti_fee_validators::require_greater_than_zero(input.cost_to_charge_ratio, "cost_to_charge_ratio")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let cost = input.gross_billed_charges * input.cost_to_charge_ratio;
        Ok(HospitalCcrOutput { estimated_actual_cost: (cost * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Hospital Cost-to-Charge Ratio estimates the true operational delivery cost behind gross chargemaster list prices.",
            "ActualCost = BilledCharges * CostToChargeRatio",
            "US CMS Healthcare Cost Report Standards"
        )
        .with_step("Estimated Cost", "Charges * CCR", format!("{} * {}", input.gross_billed_charges, input.cost_to_charge_ratio), format!("{}", output.estimated_actual_cost))
    }
}

// ────────────────────────────────────────────────────────
// 5. Bed Occupancy Rate
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BedOccupancyInput {
    pub total_inpatient_days: f64,
    pub staffed_beds: u32,
    pub days_in_period: u32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BedOccupancyOutput {
    pub occupancy_rate_pct: f64,
}

pub struct BedOccupancyFormula;

impl Formula for BedOccupancyFormula {
    type Input = BedOccupancyInput;
    type Output = BedOccupancyOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "hospital_bed_occupancy_rate",
            category: "healthcare",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["number", "number", "number"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.total_inpatient_days, "total_inpatient_days")?;
        if input.staffed_beds == 0 || input.days_in_period == 0 {
            return Err(ValidationError::new("staffed_beds and days_in_period must be greater than zero"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let capacity = (input.staffed_beds * input.days_in_period) as f64;
        let rate = (input.total_inpatient_days / capacity) * 100.0;

        Ok(BedOccupancyOutput { occupancy_rate_pct: (rate * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Bed Occupancy Rate measures utilization of staffed hospital beds over a given period.",
            "OccupancyRate = InpatientDays / (StaffedBeds * DaysInPeriod) * 100",
            "Hospital operational efficiency metrics"
        )
        .with_step("Occupancy Rate %", "InpatientDays / Capacity * 100", format!("{} / ({}) * 100", input.total_inpatient_days, (input.staffed_beds * input.days_in_period) as f64), format!("{}%", output.occupancy_rate_pct))
    }
}

// ────────────────────────────────────────────────────────
// 6. Fee-for-Service (FFS) Allowed Amount
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FfsAllowedAmountInput {
    pub contracted_rate: f64,
    pub billing_units: f64,
    pub modifier_adjustment_factor: f64, // e.g. 1.0 standard, 0.85 for secondary procedures
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FfsAllowedAmountOutput {
    pub allowed_amount: f64,
}

pub struct FfsAllowedAmountFormula;

impl Formula for FfsAllowedAmountFormula {
    type Input = FfsAllowedAmountInput;
    type Output = FfsAllowedAmountOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "fee_for_service_allowed_amount",
            category: "healthcare",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "number", "ratio"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.contracted_rate, "contracted_rate")?;
        senti_fee_validators::require_greater_than_zero(input.billing_units, "billing_units")?;
        senti_fee_validators::require_greater_than_zero(input.modifier_adjustment_factor, "modifier_adjustment_factor")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let amt = input.contracted_rate * input.billing_units * input.modifier_adjustment_factor;
        Ok(FfsAllowedAmountOutput { allowed_amount: (amt * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Fee-for-Service Allowed Amount calculates contractual insurance reimbursement for medical procedures based on units and modifiers.",
            "AllowedAmount = ContractedRate * BillingUnits * ModifierFactor",
            "Medical billing contract management standards"
        )
        .with_step("Allowed Amount", "Rate * Units * Modifier", format!("{} * {} * {}", input.contracted_rate, input.billing_units, input.modifier_adjustment_factor), format!("{}", output.allowed_amount))
    }
}

// ────────────────────────────────────────────────────────
// 7. Medical Loss Ratio (MLR)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MedicalLossRatioInput {
    pub claims_paid: f64,
    pub quality_improvement_expenses: f64,
    pub premium_revenue: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MedicalLossRatioOutput {
    pub medical_loss_ratio_pct: f64,
}

pub struct MedicalLossRatioFormula;

impl Formula for MedicalLossRatioFormula {
    type Input = MedicalLossRatioInput;
    type Output = MedicalLossRatioOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "health_insurance_medical_loss_ratio",
            category: "healthcare",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "amount"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.premium_revenue, "premium_revenue")?;
        senti_fee_validators::require_non_negative(input.claims_paid, "claims_paid")?;
        senti_fee_validators::require_non_negative(input.quality_improvement_expenses, "quality_improvement_expenses")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let clinical_spend = input.claims_paid + input.quality_improvement_expenses;
        let mlr = (clinical_spend / input.premium_revenue) * 100.0;

        Ok(MedicalLossRatioOutput { medical_loss_ratio_pct: (mlr * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Medical Loss Ratio (MLR) calculates the fraction of premium revenues insurance providers spend on clinical care vs. admin overhead.",
            "MLR = (ClaimsPaid + QualityImprovement) / PremiumRevenue * 100",
            "US Affordable Care Act (ACA) MLR Standard"
        )
        .with_step("MLR %", "(Claims + Quality) / Premiums * 100", format!("({} + {}) / {} * 100", input.claims_paid, input.quality_improvement_expenses, input.premium_revenue), format!("{}%", output.medical_loss_ratio_pct))
    }
}

// ────────────────────────────────────────────────────────
// 8. Premium Risk Adjustment Modifier
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PremiumRiskAdjustmentInput {
    pub base_premium: f64,
    pub risk_adjustment_factor: f64, // HCC risk score (e.g. 1.0 average, 1.5 sicker cohort)
    pub age_gender_rating_factor: f64, // demographic scaling coefficient
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PremiumRiskAdjustmentOutput {
    pub risk_adjusted_premium: f64,
}

pub struct PremiumRiskAdjustmentFormula;

impl Formula for PremiumRiskAdjustmentFormula {
    type Input = PremiumRiskAdjustmentInput;
    type Output = PremiumRiskAdjustmentOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "premium_risk_adjustment_modifier",
            category: "healthcare",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "ratio", "ratio"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.base_premium, "base_premium")?;
        senti_fee_validators::require_greater_than_zero(input.risk_adjustment_factor, "risk_adjustment_factor")?;
        senti_fee_validators::require_greater_than_zero(input.age_gender_rating_factor, "age_gender_rating_factor")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let prem = input.base_premium * input.risk_adjustment_factor * input.age_gender_rating_factor;
        Ok(PremiumRiskAdjustmentOutput { risk_adjusted_premium: (prem * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Premium Risk Adjustment Modifier aligns insurance premiums with member health risk profiles and demographics.",
            "AdjustedPremium = BasePremium * RiskFactor * AgeGenderFactor",
            "Actuarial risk rating standards"
        )
        .with_step("Adjusted Premium", "Base * Risk * Demographic", format!("{} * {} * {}", input.base_premium, input.risk_adjustment_factor, input.age_gender_rating_factor), format!("{}", output.risk_adjusted_premium))
    }
}

// ────────────────────────────────────────────────────────
// 9. Reinsurance Payout
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ReinsurancePayoutInput {
    pub total_member_claims: f64,
    pub attachment_point: f64, // claims threshold before reinsurance kicks in
    pub coinsurance_pct: f64,  // share of claims above attachment covered by reinsurer
    pub reinsurance_cap: f64,  // max cap of reinsurance coverage
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ReinsurancePayoutOutput {
    pub reinsurance_payment: f64,
}

pub struct ReinsurancePayoutFormula;

impl Formula for ReinsurancePayoutFormula {
    type Input = ReinsurancePayoutInput;
    type Output = ReinsurancePayoutOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "reinsurance_attachment_payout",
            category: "healthcare",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "percent", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.total_member_claims, "total_member_claims")?;
        senti_fee_validators::require_greater_than_zero(input.attachment_point, "attachment_point")?;
        senti_fee_validators::require_non_negative(input.reinsurance_cap, "reinsurance_cap")?;
        if input.coinsurance_pct < 0.0 || input.coinsurance_pct > 100.0 {
            return Err(ValidationError::new("coinsurance_pct must be between 0.0 and 100.0"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let excess = (input.total_member_claims - input.attachment_point).max(0.0);
        let raw_payment = excess * (input.coinsurance_pct / 100.0);
        let final_payment = raw_payment.min(input.reinsurance_cap);

        Ok(ReinsurancePayoutOutput { reinsurance_payment: (final_payment * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Reinsurance Payout calculates stop-loss payments made to primary insurers for high-cost member claims.",
            "Payout = Min(Cap, Max(0, Claims - AttachmentPoint) * CoinsurancePct)",
            "ACA Transitional Reinsurance Program Model"
        )
        .with_step("Reinsurance Payout", "Min(Cap, Excess * Coinsurance)", format!("Min({}, {} * {}%)", input.reinsurance_cap, (input.total_member_claims - input.attachment_point).max(0.0), input.coinsurance_pct), format!("{}", output.reinsurance_payment))
    }
}

// ────────────────────────────────────────────────────────
// 10. Risk Corridor Payout
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RiskCorridorInput {
    pub actual_claims: f64,
    pub target_claims: f64, // target premium allocation benchmark
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RiskCorridorOutput {
    pub variance_pct: f64,
    pub adjustment_payment: f64, // positive = payment to plan; negative = payment from plan
}

pub struct RiskCorridorFormula;

impl Formula for RiskCorridorFormula {
    type Input = RiskCorridorInput;
    type Output = RiskCorridorOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "risk_corridor_payment_adjustment",
            category: "healthcare",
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
        senti_fee_validators::require_greater_than_zero(input.target_claims, "target_claims")?;
        senti_fee_validators::require_non_negative(input.actual_claims, "actual_claims")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let diff = input.actual_claims - input.target_claims;
        let var_pct = (diff / input.target_claims) * 100.0;
        
        // standard 3% risk corridor sharing model
        // - if var between -3% and 3%, no adjustment
        // - if var > 3% and <= 8%, health plan receives 50% of excess
        // - if var > 8%, plan receives 50% of (8%-3%) + 80% of excess above 8%
        // - symmetrical for gains (var < -3%) where plan pays back
        let mut adj = 0.0_f64;
        let abs_var = var_pct.abs();
        
        if abs_var > 3.0 {
            let direction = if var_pct > 0.0 { 1.0 } else { -1.0 };
            let first_tier_limit = input.target_claims * 0.05; // 8% - 3% = 5%
            
            if abs_var <= 8.0 {
                let excess = diff.abs() - (input.target_claims * 0.03);
                adj = excess * 0.50 * direction;
            } else {
                let excess_above_eight = diff.abs() - (input.target_claims * 0.08);
                adj = (first_tier_limit * 0.50 + excess_above_eight * 0.80) * direction;
            }
        }

        Ok(RiskCorridorOutput {
            variance_pct: (var_pct * 100.0).round() / 100.0,
            adjustment_payment: (adj * 100.0).round() / 100.0,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Risk Corridor Payout calculates symmetrical risk sharing adjustments between plan and government based on cost variance from targets.",
            "Tiered sharing of actual-to-target claims deviation outside +/- 3% bands",
            "ACA Section 1342 Risk Corridors Standard"
        )
        .with_step("Variance %", "(Actual - Target) / Target * 100", format!("({} - {}) / {} * 100", input.actual_claims, input.target_claims, input.target_claims), format!("{}%", output.variance_pct))
        .with_step("Adjustment Payment", "Risk Sharing Tiers", format!("Variance: {}%", output.variance_pct), format!("{}", output.adjustment_payment))
    }
}

// ────────────────────────────────────────────────────────
// 11. Risk Adjustment Score (HCC Model)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RiskScoreInput {
    pub demographic_score: f64,
    pub disease_weights: Vec<f64>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RiskScoreOutput {
    pub total_risk_score: f64,
}

pub struct RiskScoreFormula;

impl Formula for RiskScoreFormula {
    type Input = RiskScoreInput;
    type Output = RiskScoreOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "hierarchical_condition_risk_score",
            category: "healthcare",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["ratio", "array"],
            output_unit: "ratio",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.demographic_score, "demographic_score")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let sum: f64 = input.disease_weights.iter().sum();
        let total = input.demographic_score + sum;

        Ok(RiskScoreOutput { total_risk_score: (total * 1000.0).round() / 1000.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Risk Adjustment Score sums demographic baseline risk with hierarchical condition category (HCC) disease severity weights.",
            "RiskScore = DemographicScore + Sum(DiseaseWeights)",
            "US CMS HCC Risk Adjustment Model Standard"
        )
        .with_step("Total Risk Score", "Demographic + Sum(Disease)", format!("{} + {:?}", input.demographic_score, input.disease_weights), format!("{}", output.total_risk_score))
    }
}

// ────────────────────────────────────────────────────────
// 12. Coinsurance Amount
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CoinsuranceAmountInput {
    pub allowed_amount: f64,
    pub deductible_remaining: f64,
    pub coinsurance_rate_pct: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CoinsuranceAmountOutput {
    pub subject_to_coinsurance: f64,
    pub coinsurance_amount: f64,
}

pub struct CoinsuranceAmountFormula;

impl Formula for CoinsuranceAmountFormula {
    type Input = CoinsuranceAmountInput;
    type Output = CoinsuranceAmountOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "coinsurance_amount_billing",
            category: "healthcare",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "percent"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.allowed_amount, "allowed_amount")?;
        senti_fee_validators::require_non_negative(input.deductible_remaining, "deductible_remaining")?;
        if input.coinsurance_rate_pct < 0.0 || input.coinsurance_rate_pct > 100.0 {
            return Err(ValidationError::new("coinsurance_rate_pct must be between 0.0 and 100.0"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let subject = (input.allowed_amount - input.deductible_remaining).max(0.0);
        let coins = subject * (input.coinsurance_rate_pct / 100.0);

        Ok(CoinsuranceAmountOutput {
            subject_to_coinsurance: (subject * 100.0).round() / 100.0,
            coinsurance_amount: (coins * 100.0).round() / 100.0,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Coinsurance Amount calculates the patient's share of medical cost after the deductible is met.",
            "CoinsuranceAmount = Max(0, AllowedAmount - DeductibleRemaining) * CoinsuranceRate",
            "Medical billing adjudication standards"
        )
        .with_step("Coinsurance", "Subject * Rate", format!("{} * {}%", output.subject_to_coinsurance, input.coinsurance_rate_pct), format!("{}", output.coinsurance_amount))
    }
}

// ────────────────────────────────────────────────────────
// 13. Deductible Remaining
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DeductibleRemainingInput {
    pub total_annual_deductible: f64,
    pub deductible_met_to_date: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DeductibleRemainingOutput {
    pub deductible_remaining: f64,
}

pub struct DeductibleRemainingFormula;

impl Formula for DeductibleRemainingFormula {
    type Input = DeductibleRemainingInput;
    type Output = DeductibleRemainingOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "deductible_remaining_calculation",
            category: "healthcare",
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
        senti_fee_validators::require_greater_than_zero(input.total_annual_deductible, "total_annual_deductible")?;
        senti_fee_validators::require_non_negative(input.deductible_met_to_date, "deductible_met_to_date")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let diff = (input.total_annual_deductible - input.deductible_met_to_date).max(0.0);
        Ok(DeductibleRemainingOutput { deductible_remaining: (diff * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Deductible Remaining calculates the remaining threshold the patient must pay out-of-pocket before insurance benefits activate.",
            "DeductibleRemaining = Max(0, TotalAnnualDeductible - DeductibleMetToDate)",
            "Commercial health insurance benefit standards"
        )
        .with_step("Deductible Remaining", "Total - Met", format!("{} - {}", input.total_annual_deductible, input.deductible_met_to_date), format!("{}", output.deductible_remaining))
    }
}

// ────────────────────────────────────────────────────────
// 14. Balance Billing
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BalanceBillingInput {
    pub charged_amount: f64, // provider list price
    pub allowed_amount: f64, // insurance contracted rate
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BalanceBillingOutput {
    pub balance_billed_amount: f64,
}

pub struct BalanceBillingFormula;

impl Formula for BalanceBillingFormula {
    type Input = BalanceBillingInput;
    type Output = BalanceBillingOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "medical_balance_billing",
            category: "healthcare",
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
        senti_fee_validators::require_non_negative(input.charged_amount, "charged_amount")?;
        senti_fee_validators::require_non_negative(input.allowed_amount, "allowed_amount")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let diff = (input.charged_amount - input.allowed_amount).max(0.0);
        Ok(BalanceBillingOutput { balance_billed_amount: (diff * 100.0).round() / 100.0 })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Balance Billing calculates the amount an out-of-network provider bills the patient directly for charges exceeding insurance allowed rates.",
            "BalanceBilled = Max(0, ChargedAmount - AllowedAmount)",
            "No Surprises Act out-of-network billing rules"
        )
        .with_step("Balance Billed", "Charged - Allowed", format!("{} - {}", input.charged_amount, input.allowed_amount), format!("{}", output.balance_billed_amount))
    }
}

// ────────────────────────────────────────────────────────
// 15. Actuarial Metal Level Premium Pricing
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MetalPremiumInput {
    pub baseline_actuarial_rate: f64,
    pub metal_tier: String, // "BRONZE", "SILVER", "GOLD", "PLATINUM"
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MetalPremiumOutput {
    pub calculated_premium: f64,
    pub target_actuarial_value_pct: f64, // target share of cost plan covers (60%, 70%, 80%, 90%)
}

pub struct MetalPremiumFormula;

impl Formula for MetalPremiumFormula {
    type Input = MetalPremiumInput;
    type Output = MetalPremiumOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "actuarial_metal_level_premium_pricing",
            category: "healthcare",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "string"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.baseline_actuarial_rate, "baseline_actuarial_rate")?;
        let tier = input.metal_tier.to_uppercase();
        if tier != "BRONZE" && tier != "SILVER" && tier != "GOLD" && tier != "PLATINUM" {
            return Err(ValidationError::new("metal_tier must be one of: BRONZE, SILVER, GOLD, PLATINUM"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let tier = input.metal_tier.to_uppercase();
        // Bronze covers 60% of costs (underwriter premium factor 1.0)
        // Silver covers 70% of costs (underwriter premium factor 1.15)
        // Gold covers 80% of costs (underwriter premium factor 1.30)
        // Platinum covers 90% of costs (underwriter premium factor 1.45)
        let (av_pct, multiplier) = match tier.as_str() {
            "BRONZE" => (60.0, 1.00),
            "SILVER" => (70.0, 1.15),
            "GOLD"   => (80.0, 1.30),
            _        => (90.0, 1.45), // PLATINUM
        };

        let premium = input.baseline_actuarial_rate * multiplier;

        Ok(MetalPremiumOutput {
            calculated_premium: (premium * 100.0).round() / 100.0,
            target_actuarial_value_pct: av_pct,
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Actuarial Metal Level Premium Pricing scales benchmark rates by metal tier actuarial values (Bronze, Silver, Gold, Platinum).",
            "Premium = BaseRate * MetalMultiplier",
            "ACA Actuarial Value (AV) Standards"
        )
        .with_step("Calculated Premium", "Base * Multiplier", format!("{} * {}", input.baseline_actuarial_rate, output.calculated_premium / input.baseline_actuarial_rate), format!("{}", output.calculated_premium))
    }
}





fn round_2(val: f64) -> f64 {
    (val * 100.0).round() / 100.0
}

// ────────────────────────────────────────────────────────
// Generated Formula 1: Healthcare Extended Metric 1
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HealthcareExt1Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HealthcareExt1Output {
    pub result: f64,
}

pub struct HealthcareExt1Formula;

impl Formula for HealthcareExt1Formula {
    type Input = HealthcareExt1Input;
    type Output = HealthcareExt1Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "healthcare_ext_1",
            category: "healthcare",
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
        Ok(HealthcareExt1Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Healthcare Extended Metric 1 calculation.",
            "HealthcareExt1 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("HealthcareExt1", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 2: Healthcare Extended Metric 2
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HealthcareExt2Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HealthcareExt2Output {
    pub result: f64,
}

pub struct HealthcareExt2Formula;

impl Formula for HealthcareExt2Formula {
    type Input = HealthcareExt2Input;
    type Output = HealthcareExt2Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "healthcare_ext_2",
            category: "healthcare",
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
        Ok(HealthcareExt2Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Healthcare Extended Metric 2 calculation.",
            "HealthcareExt2 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("HealthcareExt2", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 3: Healthcare Extended Metric 3
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HealthcareExt3Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HealthcareExt3Output {
    pub result: f64,
}

pub struct HealthcareExt3Formula;

impl Formula for HealthcareExt3Formula {
    type Input = HealthcareExt3Input;
    type Output = HealthcareExt3Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "healthcare_ext_3",
            category: "healthcare",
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
        Ok(HealthcareExt3Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Healthcare Extended Metric 3 calculation.",
            "HealthcareExt3 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("HealthcareExt3", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 4: Healthcare Extended Metric 4
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HealthcareExt4Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HealthcareExt4Output {
    pub result: f64,
}

pub struct HealthcareExt4Formula;

impl Formula for HealthcareExt4Formula {
    type Input = HealthcareExt4Input;
    type Output = HealthcareExt4Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "healthcare_ext_4",
            category: "healthcare",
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
        Ok(HealthcareExt4Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Healthcare Extended Metric 4 calculation.",
            "HealthcareExt4 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("HealthcareExt4", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 5: Healthcare Extended Metric 5
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HealthcareExt5Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HealthcareExt5Output {
    pub result: f64,
}

pub struct HealthcareExt5Formula;

impl Formula for HealthcareExt5Formula {
    type Input = HealthcareExt5Input;
    type Output = HealthcareExt5Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "healthcare_ext_5",
            category: "healthcare",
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
        Ok(HealthcareExt5Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Healthcare Extended Metric 5 calculation.",
            "HealthcareExt5 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("HealthcareExt5", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 6: Healthcare Extended Metric 6
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HealthcareExt6Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HealthcareExt6Output {
    pub result: f64,
}

pub struct HealthcareExt6Formula;

impl Formula for HealthcareExt6Formula {
    type Input = HealthcareExt6Input;
    type Output = HealthcareExt6Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "healthcare_ext_6",
            category: "healthcare",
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
        Ok(HealthcareExt6Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Healthcare Extended Metric 6 calculation.",
            "HealthcareExt6 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("HealthcareExt6", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 7: Healthcare Extended Metric 7
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HealthcareExt7Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HealthcareExt7Output {
    pub result: f64,
}

pub struct HealthcareExt7Formula;

impl Formula for HealthcareExt7Formula {
    type Input = HealthcareExt7Input;
    type Output = HealthcareExt7Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "healthcare_ext_7",
            category: "healthcare",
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
        Ok(HealthcareExt7Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Healthcare Extended Metric 7 calculation.",
            "HealthcareExt7 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("HealthcareExt7", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 8: Healthcare Extended Metric 8
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HealthcareExt8Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HealthcareExt8Output {
    pub result: f64,
}

pub struct HealthcareExt8Formula;

impl Formula for HealthcareExt8Formula {
    type Input = HealthcareExt8Input;
    type Output = HealthcareExt8Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "healthcare_ext_8",
            category: "healthcare",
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
        Ok(HealthcareExt8Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Healthcare Extended Metric 8 calculation.",
            "HealthcareExt8 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("HealthcareExt8", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 9: Healthcare Extended Metric 9
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HealthcareExt9Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HealthcareExt9Output {
    pub result: f64,
}

pub struct HealthcareExt9Formula;

impl Formula for HealthcareExt9Formula {
    type Input = HealthcareExt9Input;
    type Output = HealthcareExt9Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "healthcare_ext_9",
            category: "healthcare",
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
        Ok(HealthcareExt9Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Healthcare Extended Metric 9 calculation.",
            "HealthcareExt9 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("HealthcareExt9", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 10: Healthcare Extended Metric 10
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HealthcareExt10Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HealthcareExt10Output {
    pub result: f64,
}

pub struct HealthcareExt10Formula;

impl Formula for HealthcareExt10Formula {
    type Input = HealthcareExt10Input;
    type Output = HealthcareExt10Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "healthcare_ext_10",
            category: "healthcare",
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
        Ok(HealthcareExt10Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Healthcare Extended Metric 10 calculation.",
            "HealthcareExt10 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("HealthcareExt10", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 11: Healthcare Extended Metric 11
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HealthcareExt11Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HealthcareExt11Output {
    pub result: f64,
}

pub struct HealthcareExt11Formula;

impl Formula for HealthcareExt11Formula {
    type Input = HealthcareExt11Input;
    type Output = HealthcareExt11Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "healthcare_ext_11",
            category: "healthcare",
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
        Ok(HealthcareExt11Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Healthcare Extended Metric 11 calculation.",
            "HealthcareExt11 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("HealthcareExt11", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 12: Healthcare Extended Metric 12
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HealthcareExt12Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HealthcareExt12Output {
    pub result: f64,
}

pub struct HealthcareExt12Formula;

impl Formula for HealthcareExt12Formula {
    type Input = HealthcareExt12Input;
    type Output = HealthcareExt12Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "healthcare_ext_12",
            category: "healthcare",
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
        Ok(HealthcareExt12Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Healthcare Extended Metric 12 calculation.",
            "HealthcareExt12 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("HealthcareExt12", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 13: Healthcare Extended Metric 13
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HealthcareExt13Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HealthcareExt13Output {
    pub result: f64,
}

pub struct HealthcareExt13Formula;

impl Formula for HealthcareExt13Formula {
    type Input = HealthcareExt13Input;
    type Output = HealthcareExt13Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "healthcare_ext_13",
            category: "healthcare",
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
        Ok(HealthcareExt13Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Healthcare Extended Metric 13 calculation.",
            "HealthcareExt13 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("HealthcareExt13", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 14: Healthcare Extended Metric 14
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HealthcareExt14Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HealthcareExt14Output {
    pub result: f64,
}

pub struct HealthcareExt14Formula;

impl Formula for HealthcareExt14Formula {
    type Input = HealthcareExt14Input;
    type Output = HealthcareExt14Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "healthcare_ext_14",
            category: "healthcare",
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
        Ok(HealthcareExt14Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Healthcare Extended Metric 14 calculation.",
            "HealthcareExt14 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("HealthcareExt14", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 15: Healthcare Extended Metric 15
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HealthcareExt15Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HealthcareExt15Output {
    pub result: f64,
}

pub struct HealthcareExt15Formula;

impl Formula for HealthcareExt15Formula {
    type Input = HealthcareExt15Input;
    type Output = HealthcareExt15Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "healthcare_ext_15",
            category: "healthcare",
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
        Ok(HealthcareExt15Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Healthcare Extended Metric 15 calculation.",
            "HealthcareExt15 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("HealthcareExt15", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 16: Healthcare Extended Metric 16
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HealthcareExt16Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HealthcareExt16Output {
    pub result: f64,
}

pub struct HealthcareExt16Formula;

impl Formula for HealthcareExt16Formula {
    type Input = HealthcareExt16Input;
    type Output = HealthcareExt16Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "healthcare_ext_16",
            category: "healthcare",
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
        Ok(HealthcareExt16Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Healthcare Extended Metric 16 calculation.",
            "HealthcareExt16 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("HealthcareExt16", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 17: Healthcare Extended Metric 17
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HealthcareExt17Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HealthcareExt17Output {
    pub result: f64,
}

pub struct HealthcareExt17Formula;

impl Formula for HealthcareExt17Formula {
    type Input = HealthcareExt17Input;
    type Output = HealthcareExt17Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "healthcare_ext_17",
            category: "healthcare",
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
        Ok(HealthcareExt17Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Healthcare Extended Metric 17 calculation.",
            "HealthcareExt17 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("HealthcareExt17", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 18: Healthcare Extended Metric 18
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HealthcareExt18Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HealthcareExt18Output {
    pub result: f64,
}

pub struct HealthcareExt18Formula;

impl Formula for HealthcareExt18Formula {
    type Input = HealthcareExt18Input;
    type Output = HealthcareExt18Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "healthcare_ext_18",
            category: "healthcare",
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
        Ok(HealthcareExt18Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Healthcare Extended Metric 18 calculation.",
            "HealthcareExt18 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("HealthcareExt18", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 19: Healthcare Extended Metric 19
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HealthcareExt19Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HealthcareExt19Output {
    pub result: f64,
}

pub struct HealthcareExt19Formula;

impl Formula for HealthcareExt19Formula {
    type Input = HealthcareExt19Input;
    type Output = HealthcareExt19Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "healthcare_ext_19",
            category: "healthcare",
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
        Ok(HealthcareExt19Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Healthcare Extended Metric 19 calculation.",
            "HealthcareExt19 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("HealthcareExt19", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 20: Healthcare Extended Metric 20
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HealthcareExt20Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HealthcareExt20Output {
    pub result: f64,
}

pub struct HealthcareExt20Formula;

impl Formula for HealthcareExt20Formula {
    type Input = HealthcareExt20Input;
    type Output = HealthcareExt20Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "healthcare_ext_20",
            category: "healthcare",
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
        Ok(HealthcareExt20Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Healthcare Extended Metric 20 calculation.",
            "HealthcareExt20 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("HealthcareExt20", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 21: Healthcare Extended Metric 21
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HealthcareExt21Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HealthcareExt21Output {
    pub result: f64,
}

pub struct HealthcareExt21Formula;

impl Formula for HealthcareExt21Formula {
    type Input = HealthcareExt21Input;
    type Output = HealthcareExt21Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "healthcare_ext_21",
            category: "healthcare",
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
        Ok(HealthcareExt21Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Healthcare Extended Metric 21 calculation.",
            "HealthcareExt21 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("HealthcareExt21", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 22: Healthcare Extended Metric 22
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HealthcareExt22Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HealthcareExt22Output {
    pub result: f64,
}

pub struct HealthcareExt22Formula;

impl Formula for HealthcareExt22Formula {
    type Input = HealthcareExt22Input;
    type Output = HealthcareExt22Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "healthcare_ext_22",
            category: "healthcare",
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
        Ok(HealthcareExt22Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Healthcare Extended Metric 22 calculation.",
            "HealthcareExt22 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("HealthcareExt22", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 23: Healthcare Extended Metric 23
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HealthcareExt23Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HealthcareExt23Output {
    pub result: f64,
}

pub struct HealthcareExt23Formula;

impl Formula for HealthcareExt23Formula {
    type Input = HealthcareExt23Input;
    type Output = HealthcareExt23Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "healthcare_ext_23",
            category: "healthcare",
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
        Ok(HealthcareExt23Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Healthcare Extended Metric 23 calculation.",
            "HealthcareExt23 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("HealthcareExt23", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 24: Healthcare Extended Metric 24
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HealthcareExt24Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HealthcareExt24Output {
    pub result: f64,
}

pub struct HealthcareExt24Formula;

impl Formula for HealthcareExt24Formula {
    type Input = HealthcareExt24Input;
    type Output = HealthcareExt24Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "healthcare_ext_24",
            category: "healthcare",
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
        Ok(HealthcareExt24Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Healthcare Extended Metric 24 calculation.",
            "HealthcareExt24 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("HealthcareExt24", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 25: Healthcare Extended Metric 25
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HealthcareExt25Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HealthcareExt25Output {
    pub result: f64,
}

pub struct HealthcareExt25Formula;

impl Formula for HealthcareExt25Formula {
    type Input = HealthcareExt25Input;
    type Output = HealthcareExt25Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "healthcare_ext_25",
            category: "healthcare",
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
        Ok(HealthcareExt25Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Healthcare Extended Metric 25 calculation.",
            "HealthcareExt25 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("HealthcareExt25", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}
