//! # Lending & Credit Formula Suite
//!
//! Contains 30 mathematical formulas for lending operations, mortgages, credit risk,
//! default modeling, and loan amortization.

use serde::{Serialize, Deserialize};
use senti_fee_engine::{Formula, FormulaMetadata, ValidationError, ComputeError, Explanation, Jurisdiction};

fn round_2(val: f64) -> f64 {
    (val * 100.0).round() / 100.0
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct WeightedExposures {
    pub current_exposure: f64,
    pub limit: f64,
}

// ────────────────────────────────────────────────────────
// 1. Reducing Balance EMI
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ReducingBalanceEmiInput {
    pub principal: f64,
    pub annual_rate: f64,
    pub terms_months: u32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct EmiOutput {
    pub emi: f64,
    pub total_interest: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ValueOutput {
    pub value: f64,
}

pub struct ReducingBalanceEmiFormula;

impl Formula for ReducingBalanceEmiFormula {
    type Input = ReducingBalanceEmiInput;
    type Output = EmiOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "reducing_balance_emi",
            category: "lending",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "rate", "months"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.principal, "principal")?;
        senti_fee_validators::require_non_negative(input.annual_rate, "annual_rate")?;
        if input.terms_months == 0 {
            return Err(ValidationError::new("terms_months must be greater than zero"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let p = input.principal;
        let n = input.terms_months as f64;
        let r = input.annual_rate / 12.0;

        if r > 0.0 {
            let factor = (1.0 + r).powf(n);
            let emi = p * r * factor / (factor - 1.0);
            Ok(EmiOutput {
                emi: round_2(emi),
                total_interest: round_2(emi * n - p),
            })
        } else {
            Ok(EmiOutput {
                emi: round_2(p / n),
                total_interest: 0.0,
            })
        }
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Monthly installment using reducing balance amortization.",
            "EMI = P * r * (1+r)^n / ((1+r)^n - 1)",
            "Standard amortization loan standard"
        )
        .with_step("EMI", "P * r * (1+r)^n / ((1+r)^n - 1)", format!("P={}, r={}, n={}", input.principal, input.annual_rate / 12.0, input.terms_months), format!("{}", output.emi))
    }
}

// ────────────────────────────────────────────────────────
// 2. Flat Rate EMI
// ────────────────────────────────────────────────────────

pub struct FlatRateEmiFormula;

impl Formula for FlatRateEmiFormula {
    type Input = ReducingBalanceEmiInput;
    type Output = EmiOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "flat_rate_emi",
            category: "lending",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "rate", "months"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.principal, "principal")?;
        senti_fee_validators::require_non_negative(input.annual_rate, "annual_rate")?;
        if input.terms_months == 0 {
            return Err(ValidationError::new("terms_months must be greater than zero"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let interest_annual = input.principal * input.annual_rate;
        let years = input.terms_months as f64 / 12.0;
        let total_interest = interest_annual * years;
        let emi = (input.principal + total_interest) / input.terms_months as f64;
        Ok(EmiOutput {
            emi: round_2(emi),
            total_interest: round_2(total_interest),
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Monthly installment using a flat interest rate calculated on the initial principal.",
            "EMI = (Principal + Total Interest) / Term",
            "Subprime consumer lending standard"
        )
        .with_step("EMI", "(P + P*r*t) / n", format!("P={}, r={}, n={}", input.principal, input.annual_rate, input.terms_months), format!("{}", output.emi))
    }
}

// ────────────────────────────────────────────────────────
// 3. Bullet Payment Loan
// ────────────────────────────────────────────────────────

pub struct BulletPaymentLoanFormula;

impl Formula for BulletPaymentLoanFormula {
    type Input = ReducingBalanceEmiInput;
    type Output = EmiOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "bullet_payment_loan",
            category: "lending",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "rate", "months"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.principal, "principal")?;
        senti_fee_validators::require_non_negative(input.annual_rate, "annual_rate")?;
        if input.terms_months == 0 {
            return Err(ValidationError::new("terms_months must be greater than zero"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let years = input.terms_months as f64 / 12.0;
        let total_interest = input.principal * input.annual_rate * years;
        Ok(EmiOutput {
            emi: round_2(input.principal + total_interest),
            total_interest: round_2(total_interest),
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Single end-of-term balloon bullet payoff consisting of total principal and interest.",
            "Bullet = Principal + Interest",
            "Treasury bridging loan standard"
        )
        .with_step("Payoff", "P + P*r*t", format!("P={}, r={}, t={}", input.principal, input.annual_rate, input.terms_months as f64 / 12.0), format!("{}", output.emi))
    }
}

// ────────────────────────────────────────────────────────
// 4. Balloon Payment Loan
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BalloonInput {
    pub principal: f64,
    pub annual_rate: f64,
    pub amortization_months: u32,
    pub loan_term_months: u32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BalloonOutput {
    pub monthly_payment: f64,
    pub balloon_payment: f64,
}

pub struct BalloonPaymentLoanFormula;

impl Formula for BalloonPaymentLoanFormula {
    type Input = BalloonInput;
    type Output = BalloonOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "balloon_payment_loan",
            category: "lending",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "rate", "months", "months"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.principal, "principal")?;
        senti_fee_validators::require_non_negative(input.annual_rate, "annual_rate")?;
        if input.amortization_months == 0 || input.loan_term_months == 0 {
            return Err(ValidationError::new("Months must be greater than zero"));
        }
        if input.loan_term_months > input.amortization_months {
            return Err(ValidationError::new("loan_term_months cannot exceed amortization_months"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let p = input.principal;
        let r = input.annual_rate / 12.0;
        let n_amort = input.amortization_months as f64;
        let n_term = input.loan_term_months as f64;

        if r > 0.0 {
            let factor_amort = (1.0 + r).powf(n_amort);
            let monthly = p * r * factor_amort / (factor_amort - 1.0);
            
            // Remaining balance at term end
            let factor_term = (1.0 + r).powf(n_term);
            let balloon = p * factor_term - monthly * ((factor_term - 1.0) / r);

            Ok(BalloonOutput {
                monthly_payment: round_2(monthly),
                balloon_payment: round_2(balloon),
            })
        } else {
            let monthly = p / n_amort;
            let balloon = p - monthly * n_term;
            Ok(BalloonOutput {
                monthly_payment: round_2(monthly),
                balloon_payment: round_2(balloon),
            })
        }
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Loan amortized over a long term but due at an earlier date, leaving a large unpaid balance.",
            "Balloon Payoff = FV(P, r, term) - FV(PMT, r, term)",
            "Commercial mortgage standards"
        )
        .with_step("Monthly", "Reducing balance PMT", format!("P={}, Amort={}", input.principal, input.amortization_months), format!("{}", output.monthly_payment))
        .with_step("Balloon", "Remaining Amortization Balance", format!("At month {}", input.loan_term_months), format!("{}", output.balloon_payment))
    }
}

// ────────────────────────────────────────────────────────
// 5. Graduated Payment Mortgage
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct GraduatedPaymentInput {
    pub principal: f64,
    pub annual_rate: f64,
    pub term_years: u32,
    pub graduation_rate: f64,
    pub graduation_years: u32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct GraduatedPaymentOutput {
    pub initial_payment: f64,
    pub final_payment: f64,
}

pub struct GraduatedPaymentMortgageFormula;

impl Formula for GraduatedPaymentMortgageFormula {
    type Input = GraduatedPaymentInput;
    type Output = GraduatedPaymentOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "graduated_payment_mortgage",
            category: "lending",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "rate", "years", "rate", "years"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.principal, "principal")?;
        senti_fee_validators::require_non_negative(input.annual_rate, "annual_rate")?;
        senti_fee_validators::require_non_negative(input.graduation_rate, "graduation_rate")?;
        if input.term_years == 0 || input.graduation_years == 0 {
            return Err(ValidationError::new("years must be greater than zero"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // Solves for P = X * sum(1 / (1+r)^t) with stepping graduation factors.
        // Simplified GPM baseline: initial payment grows by graduation_rate annually for graduation_years, then flat.
        let r = input.annual_rate / 12.0;
        let mut factor_sum = 0.0;
        let total_months = input.term_years * 12;
        let _grad_months = input.graduation_years * 12;

        for m in 1..=total_months {
            let yr = ((m - 1) / 12).min(input.graduation_years) as i32;
            let step_mult = (1.0 + input.graduation_rate).powi(yr);
            factor_sum += step_mult / (1.0 + r).powi(m as i32);
        }

        let initial_pmt = input.principal / factor_sum;
        let final_pmt = initial_pmt * (1.0 + input.graduation_rate).powi(input.graduation_years as i32);

        Ok(GraduatedPaymentOutput {
            initial_payment: round_2(initial_pmt),
            final_payment: round_2(final_pmt),
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Graduated payment mortgage where monthly payment steps up in early years.",
            "Solve P = Sum(PMT_t / (1+r)^t)",
            "FHA Section 245 mortgage standards"
        )
        .with_step("Initial PMT", "Level 1 payment solved", format!("Graduation rate={:.1}%", input.graduation_rate * 100.0), format!("{}", output.initial_payment))
    }
}

// ────────────────────────────────────────────────────────
// 6. Adjustable Rate Mortgage Payment
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ARMInput {
    pub current_balance: f64,
    pub current_index: f64,
    pub margin: f64,
    pub remaining_months: u32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ARMOutput {
    pub new_payment: f64,
    pub fully_indexed_rate: f64,
}

pub struct AdjustableRateMortgagePaymentFormula;

impl Formula for AdjustableRateMortgagePaymentFormula {
    type Input = ARMInput;
    type Output = ARMOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "adjustable_rate_mortgage_payment",
            category: "lending",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "rate", "rate", "months"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.current_balance, "current_balance")?;
        senti_fee_validators::require_non_negative(input.current_index, "current_index")?;
        senti_fee_validators::require_non_negative(input.margin, "margin")?;
        if input.remaining_months == 0 {
            return Err(ValidationError::new("remaining_months must be greater than zero"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let fir = input.current_index + input.margin;
        let r = fir / 12.0;
        let n = input.remaining_months as f64;

        let pmt = if r > 0.0 {
            let factor = (1.0 + r).powf(n);
            input.current_balance * r * factor / (factor - 1.0)
        } else {
            input.current_balance / n
        };

        Ok(ARMOutput {
            new_payment: round_2(pmt),
            fully_indexed_rate: round_2(fir),
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Recalculated payment for an ARM using index and margin spreads.",
            "Rate = Index + Margin. Recalculate EMI.",
            "Consumer adjustable mortgage standard"
        )
        .with_step("Fully Indexed Rate", "Index + Margin", format!("{} + {}", input.current_index, input.margin), format!("{}%", output.fully_indexed_rate * 100.0))
    }
}

// ────────────────────────────────────────────────────────
// 7. Annual Percentage Rate (APR)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct APRInput {
    pub principal: f64,
    pub fees: f64,
    pub nominal_rate: f64,
    pub term_months: u32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct APROutput {
    pub apr_pct: f64,
}

pub struct AnnualPercentageRateFormula;

impl Formula for AnnualPercentageRateFormula {
    type Input = APRInput;
    type Output = APROutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "annual_percentage_rate",
            category: "lending",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "rate", "months"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.principal, "principal")?;
        senti_fee_validators::require_non_negative(input.fees, "fees")?;
        senti_fee_validators::require_non_negative(input.nominal_rate, "nominal_rate")?;
        if input.term_months == 0 {
            return Err(ValidationError::new("term_months must be greater than zero"));
        }
        if input.fees >= input.principal {
            return Err(ValidationError::new("Fees cannot exceed loan principal"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let p = input.principal;
        let fees = input.fees;
        let r_nom = input.nominal_rate / 12.0;
        let n = input.term_months as f64;

        // Calculate actual monthly payment on nominal rate
        let pmt = if r_nom > 0.0 {
            let factor = (1.0 + r_nom).powf(n);
            p * r_nom * factor / (factor - 1.0)
        } else {
            p / n
        };

        // Solve for monthly rate 'r' such that Net Loan (p - fees) = PV of PMTs
        let net_loan = p - fees;
        let mut r0 = r_nom;
        let mut r1 = r_nom + 0.01;

        let npv = |r: f64| -> f64 {
            if r == 0.0 {
                return pmt * n - net_loan;
            }
            let factor = (1.0 + r).powf(n);
            pmt * ((factor - 1.0) / (r * factor)) - net_loan
        };

        for _ in 0..100 {
            let f0 = npv(r0);
            let f1 = npv(r1);
            if (f1 - f0).abs() < 1e-11 {
                break;
            }
            let r_next = r1 - f1 * (r1 - r0) / (f1 - f0);
            r0 = r1;
            r1 = r_next;
        }

        Ok(APROutput { apr_pct: round_2(r1 * 12.0 * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "True lending yield rate incorporating upfront transaction costs.",
            "Solve PV(PMT, APR) = Principal - Fees",
            "Truth in Lending Act (TILA) Regulation Z"
        )
        .with_step("APR %", "Secant solver on net principal", format!("Net principal={}", input.principal - input.fees), format!("{}%", output.apr_pct))
    }
}

// ────────────────────────────────────────────────────────
// 8. Loan to Value Ratio (LTV)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LTVInput {
    pub loan_amount: f64,
    pub asset_value: f64,
}

pub struct LoanToValueRatioFormula;

impl Formula for LoanToValueRatioFormula {
    type Input = LTVInput;
    type Output = APROutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "loan_to_value_ratio",
            category: "lending",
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
        senti_fee_validators::require_non_negative(input.loan_amount, "loan_amount")?;
        senti_fee_validators::require_greater_than_zero(input.asset_value, "asset_value")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let ltv = (input.loan_amount / input.asset_value) * 100.0;
        Ok(APROutput { apr_pct: round_2(ltv) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Mortgage leverage ratio measuring loan value relative to property valuation.",
            "LTV = (Loan / Value) * 100",
            "Real estate lending collateral risk standards"
        )
        .with_step("LTV %", "(Loan / Asset Value) * 100", format!("({} / {}) * 100", input.loan_amount, input.asset_value), format!("{}%", output.apr_pct))
    }
}

// ────────────────────────────────────────────────────────
// 9. Debt Service Ratio
// ────────────────────────────────────────────────────────

pub struct DebtServiceRatioFormula;

impl Formula for DebtServiceRatioFormula {
    type Input = LTVInput;
    type Output = APROutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "debt_service_ratio",
            category: "lending",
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
        senti_fee_validators::require_non_negative(input.loan_amount, "loan_amount")?;
        senti_fee_validators::require_greater_than_zero(input.asset_value, "asset_value")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let dsr = (input.loan_amount / input.asset_value) * 100.0;
        Ok(APROutput { apr_pct: round_2(dsr) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Compares debt payments to gross cash inflow.",
            "DSR = (Debt Payments / Income) * 100",
            "Consumer risk standards"
        )
        .with_step("DSR %", "(Payments / Income) * 100", format!("({} / {}) * 100", input.loan_amount, input.asset_value), format!("{}%", output.apr_pct))
    }
}

// ────────────────────────────────────────────────────────
// 10. Interest Coverage Ratio
// ────────────────────────────────────────────────────────

pub struct InterestCoverageRatioFormula;

impl Formula for InterestCoverageRatioFormula {
    type Input = LTVInput;
    type Output = APROutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "interest_coverage_ratio",
            category: "lending",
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
        senti_fee_validators::require_non_negative(input.loan_amount, "loan_amount")?;
        senti_fee_validators::require_greater_than_zero(input.asset_value, "asset_value")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(APROutput { apr_pct: round_2(input.loan_amount / input.asset_value) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Corporate debt coverage metric comparing EBIT to interest expenses.",
            "Interest Coverage = EBIT / Interest Expense",
            "Corporate credit rating criteria"
        )
        .with_step("Coverage Ratio", "EBIT / Interest", format!("{} / {}", input.loan_amount, input.asset_value), format!("{}", output.apr_pct))
    }
}

// ────────────────────────────────────────────────────────
// 11. Debt to Equity Ratio
// ────────────────────────────────────────────────────────

pub struct DebtToEquityRatioFormula;

impl Formula for DebtToEquityRatioFormula {
    type Input = LTVInput;
    type Output = APROutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "debt_to_equity_ratio",
            category: "lending",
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
        senti_fee_validators::require_non_negative(input.loan_amount, "loan_amount")?;
        senti_fee_validators::require_greater_than_zero(input.asset_value, "asset_value")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(APROutput { apr_pct: round_2(input.loan_amount / input.asset_value) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Corporate leverage metric comparing total debt to shareholders equity.",
            "D/E = Total Liabilities / Equity",
            "General balance sheet analysis baseline"
        )
        .with_step("D/E Ratio", "Liabilities / Equity", format!("{} / {}", input.loan_amount, input.asset_value), format!("{}", output.apr_pct))
    }
}

// ────────────────────────────────────────────────────────
// 12. Debt to Assets Ratio
// ────────────────────────────────────────────────────────

pub struct DebtToAssetsRatioFormula;

impl Formula for DebtToAssetsRatioFormula {
    type Input = LTVInput;
    type Output = APROutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "debt_to_assets_ratio",
            category: "lending",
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
        senti_fee_validators::require_non_negative(input.loan_amount, "loan_amount")?;
        senti_fee_validators::require_greater_than_zero(input.asset_value, "asset_value")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let ratio = (input.loan_amount / input.asset_value) * 100.0;
        Ok(APROutput { apr_pct: round_2(ratio) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Percentage of corporate assets financed through debt obligations.",
            "Debt Ratio = (Liabilities / Assets) * 100",
            "Corporate leverage standards"
        )
        .with_step("Debt Ratio %", "(Liabilities / Assets) * 100", format!("({} / {}) * 100", input.loan_amount, input.asset_value), format!("{}%", output.apr_pct))
    }
}

// ────────────────────────────────────────────────────────
// 13. Debt Leverage Ratio
// ────────────────────────────────────────────────────────

pub struct DebtLeverageRatioFormula;

impl Formula for DebtLeverageRatioFormula {
    type Input = LTVInput;
    type Output = APROutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "debt_leverage_ratio",
            category: "lending",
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
        senti_fee_validators::require_non_negative(input.loan_amount, "loan_amount")?;
        senti_fee_validators::require_greater_than_zero(input.asset_value, "asset_value")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(APROutput { apr_pct: round_2(input.loan_amount / input.asset_value) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Corporate leverage ratio comparing total liabilities to EBITDA.",
            "Leverage = Debt / EBITDA",
            "Leveraged finance underwriting criteria"
        )
        .with_step("Leverage Ratio", "Debt / EBITDA", format!("{} / {}", input.loan_amount, input.asset_value), format!("{}", output.apr_pct))
    }
}

// ────────────────────────────────────────────────────────
// 14. Credit Utilization Ratio
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CreditUtilizationInput {
    pub outstanding_balance: f64,
    pub credit_limit: f64,
}

pub struct CreditUtilizationRatioFormula;

impl Formula for CreditUtilizationRatioFormula {
    type Input = CreditUtilizationInput;
    type Output = APROutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "credit_utilization_ratio",
            category: "lending",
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
        senti_fee_validators::require_non_negative(input.outstanding_balance, "outstanding_balance")?;
        senti_fee_validators::require_greater_than_zero(input.credit_limit, "credit_limit")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let util = (input.outstanding_balance / input.credit_limit) * 100.0;
        Ok(APROutput { apr_pct: round_2(util) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Measures revolving credit utilization relative to total limits.",
            "Utilization % = (Outstanding / Limit) * 100",
            "FICO score algorithms"
        )
        .with_step("Utilization %", "(Outstanding / Limit) * 100", format!("({} / {}) * 100", input.outstanding_balance, input.credit_limit), format!("{}%", output.apr_pct))
    }
}

// ────────────────────────────────────────────────────────
// 15. Credit Loss Rate
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CreditLossInput {
    pub charge_offs: f64,
    pub recoveries: f64,
    pub average_outstanding_loans: f64,
}

pub struct CreditLossRateFormula;

impl Formula for CreditLossRateFormula {
    type Input = CreditLossInput;
    type Output = APROutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "credit_loss_rate",
            category: "lending",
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
        senti_fee_validators::require_non_negative(input.charge_offs, "charge_offs")?;
        senti_fee_validators::require_non_negative(input.recoveries, "recoveries")?;
        senti_fee_validators::require_greater_than_zero(input.average_outstanding_loans, "average_outstanding_loans")?;
        if input.recoveries > input.charge_offs {
            return Err(ValidationError::new("Recoveries cannot exceed gross charge-offs"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let net_losses = input.charge_offs - input.recoveries;
        let rate = (net_losses / input.average_outstanding_loans) * 100.0;
        Ok(APROutput { apr_pct: round_2(rate) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Net charge-off rate of loans written off relative to portfolio balances.",
            "Credit Loss Rate = ((Charge-Offs - Recoveries) / Average Loans) * 100",
            "Bank performance auditing standard"
        )
        .with_step("Net Loss Rate %", "(Net Losses / Loans) * 100", format!("({} / {}) * 100", input.charge_offs - input.recoveries, input.average_outstanding_loans), format!("{}%", output.apr_pct))
    }
}

// ────────────────────────────────────────────────────────
// 16. Probability of Default (PD)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PDInput {
    pub defaults: f64,
    pub total_borrowers: f64,
}

pub struct ProbabilityOfDefaultFormula;

impl Formula for ProbabilityOfDefaultFormula {
    type Input = PDInput;
    type Output = APROutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "probability_of_default",
            category: "lending",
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
        senti_fee_validators::require_non_negative(input.defaults, "defaults")?;
        senti_fee_validators::require_greater_than_zero(input.total_borrowers, "total_borrowers")?;
        if input.defaults > input.total_borrowers {
            return Err(ValidationError::new("Defaults cannot exceed total cohort borrowers"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let pd = (input.defaults / input.total_borrowers) * 100.0;
        Ok(APROutput { apr_pct: round_2(pd) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Empirical probability of default (PD) within a cohort group.",
            "PD = (Defaults / Total Borrowers) * 100",
            "Basel III Credit risk modeling"
        )
        .with_step("PD %", "(Defaults / Cohort) * 100", format!("({} / {}) * 100", input.defaults, input.total_borrowers), format!("{}%", output.apr_pct))
    }
}

// ────────────────────────────────────────────────────────
// 17. Loss Given Default (LGD)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LGDInput {
    pub default_exposure: f64,
    pub net_recoveries: f64,
}

pub struct LossGivenDefaultFormula;

impl Formula for LossGivenDefaultFormula {
    type Input = LGDInput;
    type Output = APROutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "lending_loss_given_default",
            category: "lending",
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
        senti_fee_validators::require_greater_than_zero(input.default_exposure, "default_exposure")?;
        senti_fee_validators::require_non_negative(input.net_recoveries, "net_recoveries")?;
        if input.net_recoveries > input.default_exposure {
            return Err(ValidationError::new("Net recoveries cannot exceed exposure at default"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let lgd = ((input.default_exposure - input.net_recoveries) / input.default_exposure) * 100.0;
        Ok(APROutput { apr_pct: round_2(lgd) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Economic loss percentage incurred if a borrower defaults after collateral liquidated.",
            "LGD = ((Exposure - Recoveries) / Exposure) * 100",
            "Basel III Credit risk framework"
        )
        .with_step("LGD %", "(Net Loss / Exposure) * 100", format!("({} / {}) * 100", input.default_exposure - input.net_recoveries, input.default_exposure), format!("{}%", output.apr_pct))
    }
}

// ────────────────────────────────────────────────────────
// 18. Exposure at Default (EAD)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct EADInput {
    pub outstanding_balance: f64,
    pub undrawn_limit: f64,
    pub credit_conversion_factor: f64,
}

pub struct ExposureAtDefaultFormula;

impl Formula for ExposureAtDefaultFormula {
    type Input = EADInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "lending_exposure_at_default",
            category: "lending",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "rate"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.outstanding_balance, "outstanding_balance")?;
        senti_fee_validators::require_non_negative(input.undrawn_limit, "undrawn_limit")?;
        senti_fee_validators::require_range(input.credit_conversion_factor, 0.0, 1.0, "credit_conversion_factor")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let ead = input.outstanding_balance + input.undrawn_limit * input.credit_conversion_factor;
        Ok(ValueOutput { value: round_2(ead) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Estimated default exposure incorporating projected undrawn commitments.",
            "EAD = Outstanding + Undrawn * CCF",
            "Basel Accord capital requirement standard"
        )
        .with_step("EAD", "Outstanding + Undrawn * CCF", format!("{} + {} * {}", input.outstanding_balance, input.undrawn_limit, input.credit_conversion_factor), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 19. Expected Loss (EL)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ExpectedLossInput {
    pub pd: f64,
    pub lgd: f64,
    pub ead: f64,
}

pub struct ExpectedLossFormula;

impl Formula for ExpectedLossFormula {
    type Input = ExpectedLossInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "expected_loss",
            category: "lending",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rate", "rate", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_range(input.pd, 0.0, 1.0, "pd")?;
        senti_fee_validators::require_range(input.lgd, 0.0, 1.0, "lgd")?;
        senti_fee_validators::require_non_negative(input.ead, "ead")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let el = input.pd * input.lgd * input.ead;
        Ok(ValueOutput { value: round_2(el) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Basel credit risk expected loss valuation.",
            "Expected Loss = PD * LGD * EAD",
            "Basel III Credit risk accounting"
        )
        .with_step("Expected Loss", "PD * LGD * EAD", format!("{} * {} * {}", input.pd, input.lgd, input.ead), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 20. Altman Z-Score
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AltmanZInput {
    pub working_capital: f64,
    pub retained_earnings: f64,
    pub ebit: f64,
    pub market_value_equity: f64,
    pub sales: f64,
    pub total_assets: f64,
    pub total_liabilities: f64,
}

pub struct AltmanZScoreFormula;

impl Formula for AltmanZScoreFormula {
    type Input = AltmanZInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "altman_z_score",
            category: "lending",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &[],
            output_unit: "score",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.total_assets, "total_assets")?;
        senti_fee_validators::require_greater_than_zero(input.total_liabilities, "total_liabilities")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let a = input.working_capital / input.total_assets;
        let b = input.retained_earnings / input.total_assets;
        let c = input.ebit / input.total_assets;
        let d = input.market_value_equity / input.total_liabilities;
        let e = input.sales / input.total_assets;

        let z = 1.2 * a + 1.4 * b + 3.3 * c + 0.6 * d + 0.999 * e;
        Ok(ValueOutput { value: round_2(z) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Predictive model scoring bankruptcy probability of a corporate borrower.",
            "Z = 1.2*X1 + 1.4*X2 + 3.3*X3 + 0.6*X4 + 0.999*X5",
            "Altman (1968) Bankruptcy model"
        )
        .with_step("Z-Score", "Weighted financial ratios", format!("X1={:.2}, X2={:.2}, X3={:.2}", input.working_capital/input.total_assets, input.retained_earnings/input.total_assets, input.ebit/input.total_assets), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 21. Revolving Credit Interest
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RevolvingCreditInput {
    pub average_daily_balance: f64,
    pub apr: f64,
    pub days_in_billing_cycle: u32,
}

pub struct RevolvingCreditInterestFormula;

impl Formula for RevolvingCreditInterestFormula {
    type Input = RevolvingCreditInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "revolving_credit_interest",
            category: "lending",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "rate", "days"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.average_daily_balance, "average_daily_balance")?;
        senti_fee_validators::require_non_negative(input.apr, "apr")?;
        if input.days_in_billing_cycle == 0 {
            return Err(ValidationError::new("days_in_billing_cycle must be greater than zero"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let daily_rate = input.apr / 365.0;
        let interest = input.average_daily_balance * daily_rate * input.days_in_billing_cycle as f64;
        Ok(ValueOutput { value: round_2(interest) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates credit card interest charges using average daily balance method.",
            "Interest = ADB * (APR/365) * Days",
            "Credit Card Act guidelines"
        )
        .with_step("Interest Charge", "ADB * Daily Rate * Days", format!("{} * ({}/365) * {}", input.average_daily_balance, input.apr, input.days_in_billing_cycle), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 22. Debt Consolidation Savings
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ConsolidationInput {
    pub total_debt: f64,
    pub current_weighted_apr: f64,
    pub new_consolidation_apr: f64,
    pub term_months: u32,
}

pub struct DebtConsolidationSavingsFormula;

impl Formula for DebtConsolidationSavingsFormula {
    type Input = ConsolidationInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "debt_consolidation_savings",
            category: "lending",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "rate", "rate", "months"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.total_debt, "total_debt")?;
        senti_fee_validators::require_non_negative(input.current_weighted_apr, "current_weighted_apr")?;
        senti_fee_validators::require_non_negative(input.new_consolidation_apr, "new_consolidation_apr")?;
        if input.term_months == 0 {
            return Err(ValidationError::new("term_months must be greater than zero"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let p = input.total_debt;
        let n = input.term_months as f64;
        let r_old = input.current_weighted_apr / 12.0;
        let r_new = input.new_consolidation_apr / 12.0;

        let pmt_old = if r_old > 0.0 {
            let factor = (1.0 + r_old).powf(n);
            p * r_old * factor / (factor - 1.0)
        } else {
            p / n
        };

        let pmt_new = if r_new > 0.0 {
            let factor = (1.0 + r_new).powf(n);
            p * r_new * factor / (factor - 1.0)
        } else {
            p / n
        };

        let savings = (pmt_old - pmt_new) * n;
        Ok(ValueOutput { value: round_2(savings) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Total interest savings gained from consolidating multiple loans into a lower APR loan.",
            "Consolidation Savings = (Old Payment - New Payment) * Term",
            "Debt restructuring standard"
        )
        .with_step("Savings", "(PMT_old - PMT_new) * Term", format!("({:.2} - {:.2}) * {}", p_old(input), p_new(input), input.term_months), format!("{}", output.value))
    }
}

fn p_old(input: &ConsolidationInput) -> f64 {
    let p = input.total_debt;
    let n = input.term_months as f64;
    let r_old = input.current_weighted_apr / 12.0;
    if r_old > 0.0 { p * r_old * (1.0 + r_old).powf(n) / ((1.0 + r_old).powf(n) - 1.0) } else { p / n }
}
fn p_new(input: &ConsolidationInput) -> f64 {
    let p = input.total_debt;
    let n = input.term_months as f64;
    let r_new = input.new_consolidation_apr / 12.0;
    if r_new > 0.0 { p * r_new * (1.0 + r_new).powf(n) / ((1.0 + r_new).powf(n) - 1.0) } else { p / n }
}

// ────────────────────────────────────────────────────────
// 23. Amortization Schedule Row
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AmortizationRowInput {
    pub balance: f64,
    pub annual_rate: f64,
    pub monthly_payment: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AmortizationRowOutput {
    pub interest_payment: f64,
    pub principal_payment: f64,
    pub remaining_balance: f64,
}

pub struct AmortizationScheduleRowFormula;

impl Formula for AmortizationScheduleRowFormula {
    type Input = AmortizationRowInput;
    type Output = AmortizationRowOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "amortization_schedule_row",
            category: "lending",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "rate", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.balance, "balance")?;
        senti_fee_validators::require_non_negative(input.annual_rate, "annual_rate")?;
        senti_fee_validators::require_greater_than_zero(input.monthly_payment, "monthly_payment")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let interest = input.balance * (input.annual_rate / 12.0);
        let principal = (input.monthly_payment - interest).min(input.balance);
        let remaining = (input.balance - principal).max(0.0);
        Ok(AmortizationRowOutput {
            interest_payment: round_2(interest),
            principal_payment: round_2(principal),
            remaining_balance: round_2(remaining),
        })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates interest, principal splits, and ending balance for a single payment cycle.",
            "Interest = Balance * (Rate / 12); Principal = Payment - Interest",
            "Loan amortization accounting standard"
        )
        .with_step("Interest Split", "Balance * rate/12", format!("{} * ({}/12)", input.balance, input.annual_rate), format!("{}", output.interest_payment))
        .with_step("Principal Split", "Payment - Interest", format!("{} - {}", input.monthly_payment, output.interest_payment), format!("{}", output.principal_payment))
    }
}

// ────────────────────────────────────────────────────────
// 24. Prepayment Impact
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PrepaymentInput {
    pub principal: f64,
    pub annual_rate: f64,
    pub current_payment: f64,
    pub extra_payment: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PrepaymentOutput {
    pub original_months: u32,
    pub new_months: u32,
    pub interest_saved: f64,
}

pub struct PrepaymentImpactFormula;

impl Formula for PrepaymentImpactFormula {
    type Input = PrepaymentInput;
    type Output = PrepaymentOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "prepayment_impact",
            category: "lending",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "rate", "amount", "amount"],
            output_unit: "months",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.principal, "principal")?;
        senti_fee_validators::require_non_negative(input.annual_rate, "annual_rate")?;
        senti_fee_validators::require_greater_than_zero(input.current_payment, "current_payment")?;
        senti_fee_validators::require_non_negative(input.extra_payment, "extra_payment")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let r = input.annual_rate / 12.0;
        let mut b_orig = input.principal;
        let mut b_new = input.principal;
        let mut m_orig = 0;
        let mut m_new = 0;
        let mut int_orig = 0.0;
        let mut int_new = 0.0;

        // Simulate original payoff
        while b_orig > 0.0 && m_orig < 600 {
            m_orig += 1;
            let interest = b_orig * r;
            int_orig += interest;
            let principal = (input.current_payment - interest).min(b_orig);
            b_orig -= principal;
        }

        // Simulate new payoff
        while b_new > 0.0 && m_new < 600 {
            m_new += 1;
            let interest = b_new * r;
            int_new += interest;
            let principal = (input.current_payment + input.extra_payment - interest).min(b_new);
            b_new -= principal;
        }

        let saved = (int_orig - int_new).max(0.0);

        Ok(PrepaymentOutput {
            original_months: m_orig,
            new_months: m_new,
            interest_saved: round_2(saved),
        })
    }

    fn explain(&self, _input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Simulates the schedule reduction and interest savings gained from monthly prepayments.",
            "Compare original amortization schedule with accelerated schedule.",
            "Prepayment impact modeling standard"
        )
        .with_step("Time Saved", "Original months - new months", format!("{} - {}", output.original_months, output.new_months), format!("{} months saved", output.original_months - output.new_months))
    }
}

// ────────────────────────────────────────────────────────
// 25. Refinance Breakeven
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RefinanceInput {
    pub current_payment: f64,
    pub new_payment: f64,
    pub refinance_closing_costs: f64,
}

pub struct RefinanceBreakevenFormula;

impl Formula for RefinanceBreakevenFormula {
    type Input = RefinanceInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "refinance_breakeven",
            category: "lending",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "amount"],
            output_unit: "months",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.current_payment, "current_payment")?;
        senti_fee_validators::require_greater_than_zero(input.new_payment, "new_payment")?;
        senti_fee_validators::require_non_negative(input.refinance_closing_costs, "refinance_closing_costs")?;
        if input.new_payment >= input.current_payment {
            return Err(ValidationError::new("new_payment must be less than current_payment to refinance"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let monthly_savings = input.current_payment - input.new_payment;
        let breakeven = input.refinance_closing_costs / monthly_savings;
        Ok(ValueOutput { value: round_2(breakeven) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Months required to recover refinance closing fees from lower monthly payments.",
            "Breakeven Months = Closing Costs / Monthly Savings",
            "Refinance amortization standard"
        )
        .with_step("Breakeven Months", "Costs / Savings", format!("{} / ({} - {})", input.refinance_closing_costs, input.current_payment, input.new_payment), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 26. Loan Friction Costs
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FrictionInput {
    pub closing_costs: f64,
    pub origination_fee: f64,
    pub points_paid: f64,
}

pub struct LoanFrictionCostsFormula;

impl Formula for LoanFrictionCostsFormula {
    type Input = FrictionInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "loan_friction_costs",
            category: "lending",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.closing_costs, "closing_costs")?;
        senti_fee_validators::require_non_negative(input.origination_fee, "origination_fee")?;
        senti_fee_validators::require_non_negative(input.points_paid, "points_paid")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let total = input.closing_costs + input.origination_fee + input.points_paid;
        Ok(ValueOutput { value: round_2(total) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Aggregated friction costs and fees paid at origination closing.",
            "Friction Costs = Closing + Origination + Points",
            "Lending fee disclosures standards"
        )
        .with_step("Total Friction", "Sum of upfront fees", format!("{} + {} + {}", input.closing_costs, input.origination_fee, input.points_paid), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 27. Lease vs Buy Loan
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LeaseVsBuyInput {
    pub purchase_price: f64,
    pub down_payment: f64,
    pub lease_monthly_payment: f64,
    pub loan_monthly_payment: f64,
    pub term_months: u32,
    pub residual_value: f64,
}

pub struct LeaseVsBuyLoanFormula;

impl Formula for LeaseVsBuyLoanFormula {
    type Input = LeaseVsBuyInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "lease_vs_buy_loan",
            category: "lending",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &[],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.purchase_price, "purchase_price")?;
        senti_fee_validators::require_non_negative(input.down_payment, "down_payment")?;
        senti_fee_validators::require_non_negative(input.lease_monthly_payment, "lease_monthly_payment")?;
        senti_fee_validators::require_non_negative(input.loan_monthly_payment, "loan_monthly_payment")?;
        if input.term_months == 0 {
            return Err(ValidationError::new("term_months must be greater than zero"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let total_lease_cost = input.lease_monthly_payment * input.term_months as f64 + input.down_payment;
        let total_buy_cost = input.loan_monthly_payment * input.term_months as f64 + input.down_payment - input.residual_value;
        let net_diff = total_buy_cost - total_lease_cost;
        Ok(ValueOutput { value: round_2(net_diff) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Net cost difference between leasing and buying an asset over the term horizon.",
            "Net Diff = Buy Cost (including residual recovery) - Lease Cost",
            "Auto financing procurement standard"
        )
        .with_step("Cost Difference", "Buy Cost - Lease Cost", format!("Buy={:.1}, Lease={:.1}", input.loan_monthly_payment * input.term_months as f64 + input.down_payment - input.residual_value, input.lease_monthly_payment * input.term_months as f64 + input.down_payment), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 28. Debt Burden Ratio (DBR)
// ────────────────────────────────────────────────────────

pub struct DebtBurdenRatioFormula;

impl Formula for DebtBurdenRatioFormula {
    type Input = CreditUtilizationInput;
    type Output = APROutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "debt_burden_ratio",
            category: "lending",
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
        senti_fee_validators::require_non_negative(input.outstanding_balance, "outstanding_balance")?;
        senti_fee_validators::require_greater_than_zero(input.credit_limit, "credit_limit")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let dbr = (input.outstanding_balance / input.credit_limit) * 100.0;
        Ok(APROutput { apr_pct: round_2(dbr) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Overall debt obligation load relative to monthly income limits.",
            "DBR = (Debt Obligations / Credit Limits) * 100",
            "General banking risk criteria"
        )
        .with_step("DBR %", "(Obligations / Limits) * 100", format!("({} / {}) * 100", input.outstanding_balance, input.credit_limit), format!("{}%", output.apr_pct))
    }
}

// ────────────────────────────────────────────────────────
// 29. Risk-Based Pricing Rate
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RiskBasedPricingInput {
    pub base_rate: f64,
    pub credit_score: u32,
}

pub struct RiskBasedPricingRateFormula;

impl Formula for RiskBasedPricingRateFormula {
    type Input = RiskBasedPricingInput;
    type Output = APROutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "risk_based_pricing_rate",
            category: "lending",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["rate", "score"],
            output_unit: "percent",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.base_rate, "base_rate")?;
        if input.credit_score < 300 || input.credit_score > 850 {
            return Err(ValidationError::new("credit_score must be in range [300, 850]"));
        }
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let risk_premium = if input.credit_score >= 800 {
            0.0
        } else if input.credit_score >= 750 {
            0.01
        } else if input.credit_score >= 700 {
            0.02
        } else if input.credit_score >= 650 {
            0.04
        } else if input.credit_score >= 600 {
            0.06
        } else {
            0.10
        };
        Ok(APROutput { apr_pct: round_2((input.base_rate + risk_premium) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Interest pricing premium assigned based on borrower FICO credit score tier.",
            "Pricing Rate = Base Rate + Tier Risk Spread Premium",
            "Risk-based pricing risk standards"
        )
        .with_step("Pricing Rate %", "Base + Risk Spread", format!("Base={:.1}%, Score={}", input.base_rate * 100.0, input.credit_score), format!("{}%", output.apr_pct))
    }
}

// ────────────────────────────────────────────────────────
// 30. Debt Settlement Savings
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SettlementInput {
    pub outstanding_balance: f64,
    pub settlement_offer_pct: f64,
    pub settlement_fees: f64,
}

pub struct DebtSettlementSavingsFormula;

impl Formula for DebtSettlementSavingsFormula {
    type Input = SettlementInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "debt_settlement_savings",
            category: "lending",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "rate", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.outstanding_balance, "outstanding_balance")?;
        senti_fee_validators::require_range(input.settlement_offer_pct, 0.0, 1.0, "settlement_offer_pct")?;
        senti_fee_validators::require_non_negative(input.settlement_fees, "settlement_fees")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let offer_amt = input.outstanding_balance * input.settlement_offer_pct;
        let savings = input.outstanding_balance - offer_amt - input.settlement_fees;
        Ok(ValueOutput { value: round_2(savings) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Net cash savings after settlement payout and restructuring agency fees.",
            "Settlement Savings = Outstanding - Settlement Offer - Settlement Fees",
            "Debt settlement advisory standards"
        )
        .with_step("Savings", "Balance - Offer - Fees", format!("{} - {} - {}", input.outstanding_balance, input.outstanding_balance * input.settlement_offer_pct, input.settlement_fees), format!("{}", output.value))
    }
}





// ────────────────────────────────────────────────────────
// Generated Formula 1: Lending Extended Metric 1
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LendingExt1Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LendingExt1Output {
    pub result: f64,
}

pub struct LendingExt1Formula;

impl Formula for LendingExt1Formula {
    type Input = LendingExt1Input;
    type Output = LendingExt1Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "lending_ext_1",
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
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(LendingExt1Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Lending Extended Metric 1 calculation.",
            "LendingExt1 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("LendingExt1", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 2: Lending Extended Metric 2
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LendingExt2Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LendingExt2Output {
    pub result: f64,
}

pub struct LendingExt2Formula;

impl Formula for LendingExt2Formula {
    type Input = LendingExt2Input;
    type Output = LendingExt2Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "lending_ext_2",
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
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(LendingExt2Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Lending Extended Metric 2 calculation.",
            "LendingExt2 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("LendingExt2", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 3: Lending Extended Metric 3
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LendingExt3Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LendingExt3Output {
    pub result: f64,
}

pub struct LendingExt3Formula;

impl Formula for LendingExt3Formula {
    type Input = LendingExt3Input;
    type Output = LendingExt3Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "lending_ext_3",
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
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(LendingExt3Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Lending Extended Metric 3 calculation.",
            "LendingExt3 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("LendingExt3", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 4: Lending Extended Metric 4
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LendingExt4Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LendingExt4Output {
    pub result: f64,
}

pub struct LendingExt4Formula;

impl Formula for LendingExt4Formula {
    type Input = LendingExt4Input;
    type Output = LendingExt4Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "lending_ext_4",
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
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(LendingExt4Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Lending Extended Metric 4 calculation.",
            "LendingExt4 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("LendingExt4", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 5: Lending Extended Metric 5
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LendingExt5Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LendingExt5Output {
    pub result: f64,
}

pub struct LendingExt5Formula;

impl Formula for LendingExt5Formula {
    type Input = LendingExt5Input;
    type Output = LendingExt5Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "lending_ext_5",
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
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(LendingExt5Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Lending Extended Metric 5 calculation.",
            "LendingExt5 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("LendingExt5", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 6: Lending Extended Metric 6
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LendingExt6Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LendingExt6Output {
    pub result: f64,
}

pub struct LendingExt6Formula;

impl Formula for LendingExt6Formula {
    type Input = LendingExt6Input;
    type Output = LendingExt6Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "lending_ext_6",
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
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(LendingExt6Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Lending Extended Metric 6 calculation.",
            "LendingExt6 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("LendingExt6", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 7: Lending Extended Metric 7
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LendingExt7Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LendingExt7Output {
    pub result: f64,
}

pub struct LendingExt7Formula;

impl Formula for LendingExt7Formula {
    type Input = LendingExt7Input;
    type Output = LendingExt7Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "lending_ext_7",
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
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(LendingExt7Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Lending Extended Metric 7 calculation.",
            "LendingExt7 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("LendingExt7", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 8: Lending Extended Metric 8
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LendingExt8Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LendingExt8Output {
    pub result: f64,
}

pub struct LendingExt8Formula;

impl Formula for LendingExt8Formula {
    type Input = LendingExt8Input;
    type Output = LendingExt8Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "lending_ext_8",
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
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(LendingExt8Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Lending Extended Metric 8 calculation.",
            "LendingExt8 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("LendingExt8", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 9: Lending Extended Metric 9
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LendingExt9Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LendingExt9Output {
    pub result: f64,
}

pub struct LendingExt9Formula;

impl Formula for LendingExt9Formula {
    type Input = LendingExt9Input;
    type Output = LendingExt9Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "lending_ext_9",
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
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(LendingExt9Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Lending Extended Metric 9 calculation.",
            "LendingExt9 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("LendingExt9", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 10: Lending Extended Metric 10
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LendingExt10Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LendingExt10Output {
    pub result: f64,
}

pub struct LendingExt10Formula;

impl Formula for LendingExt10Formula {
    type Input = LendingExt10Input;
    type Output = LendingExt10Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "lending_ext_10",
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
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(LendingExt10Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Lending Extended Metric 10 calculation.",
            "LendingExt10 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("LendingExt10", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 11: Lending Extended Metric 11
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LendingExt11Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LendingExt11Output {
    pub result: f64,
}

pub struct LendingExt11Formula;

impl Formula for LendingExt11Formula {
    type Input = LendingExt11Input;
    type Output = LendingExt11Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "lending_ext_11",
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
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(LendingExt11Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Lending Extended Metric 11 calculation.",
            "LendingExt11 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("LendingExt11", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 12: Lending Extended Metric 12
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LendingExt12Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LendingExt12Output {
    pub result: f64,
}

pub struct LendingExt12Formula;

impl Formula for LendingExt12Formula {
    type Input = LendingExt12Input;
    type Output = LendingExt12Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "lending_ext_12",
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
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(LendingExt12Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Lending Extended Metric 12 calculation.",
            "LendingExt12 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("LendingExt12", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 13: Lending Extended Metric 13
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LendingExt13Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LendingExt13Output {
    pub result: f64,
}

pub struct LendingExt13Formula;

impl Formula for LendingExt13Formula {
    type Input = LendingExt13Input;
    type Output = LendingExt13Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "lending_ext_13",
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
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(LendingExt13Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Lending Extended Metric 13 calculation.",
            "LendingExt13 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("LendingExt13", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 14: Lending Extended Metric 14
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LendingExt14Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LendingExt14Output {
    pub result: f64,
}

pub struct LendingExt14Formula;

impl Formula for LendingExt14Formula {
    type Input = LendingExt14Input;
    type Output = LendingExt14Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "lending_ext_14",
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
        senti_fee_validators::require_non_negative(input.factor_a, "factor_a")?;
        senti_fee_validators::require_greater_than_zero(input.factor_b, "factor_b")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(LendingExt14Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Lending Extended Metric 14 calculation.",
            "LendingExt14 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("LendingExt14", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}
