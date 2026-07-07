//! # Digital Banking, Mobile Money & Fintech Formula Suite
//!
//! Contains 30 formulas modeling wallet float, agent liquidity and commissions,
//! transaction fees (including M-Pesa bands), excise taxes, paybill/till merchant costs,
//! STK push pricing, digital loan APR and risk scoring, API call monetization,
//! unit economics (CAC, LTV, MRR, churn), and embedded banking margins.

use serde::{Serialize, Deserialize};
use senti_fee_engine::{Formula, FormulaMetadata, ValidationError, ComputeError, Explanation, Jurisdiction};

fn round_2(val: f64) -> f64 {
    (val * 100.0).round() / 100.0
}

fn require_percentage(val: f64, name: &str) -> Result<(), ValidationError> {
    senti_fee_validators::require_range(val, 0.0, 1.0, name)
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ValueOutput {
    pub value: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FintechRateInput {
    pub amount: f64,
    pub rate: f64, // fraction
    pub period_or_factor: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RiskScoreInput {
    pub factor_a: f64,
    pub factor_b: f64,
}

// ────────────────────────────────────────────────────────
// 1. Wallet Float Return
// ────────────────────────────────────────────────────────

pub struct WalletFloatReturnFormula;

impl Formula for WalletFloatReturnFormula {
    type Input = FintechRateInput; // amount = float balance, rate = overnight rate, period_or_factor = days
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "wallet_float_return",
            category: "fintech",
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
        senti_fee_validators::require_non_negative(input.amount, "float_balance")?;
        require_percentage(input.rate, "overnight_rate")?;
        senti_fee_validators::require_non_negative(input.period_or_factor, "days")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let ret = input.amount * input.rate * (input.period_or_factor / 365.0);
        Ok(ValueOutput { value: round_2(ret) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates yield return earned on non-withdrawn wallet float balance pooled overnight.",
            "Float Return = Balance * Overnight Rate * (Days / 365)",
            "Mobile money custodian float rules"
        )
        .with_step("Float Return", "Balance * rate * (days / 365)", format!("{} * {} * ({} / 365)", input.amount, input.rate, input.period_or_factor), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 2. Wallet Float Opportunity Cost
// ────────────────────────────────────────────────────────

pub struct WalletFloatOpportunityCostFormula;

impl Formula for WalletFloatOpportunityCostFormula {
    type Input = FintechRateInput; // amount = float balance, rate = alternative yield rate, period_or_factor = days
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "wallet_float_opportunity_cost",
            category: "fintech",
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
        senti_fee_validators::require_non_negative(input.amount, "float_balance")?;
        require_percentage(input.rate, "alternative_yield_rate")?;
        senti_fee_validators::require_non_negative(input.period_or_factor, "days")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let cost = input.amount * input.rate * (input.period_or_factor / 365.0);
        Ok(ValueOutput { value: round_2(cost) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the opportunity cost of holding non-yielding cash/float balances.",
            "Opportunity Cost = Balance * Alternative Rate * (Days / 365)",
            "Treasury management opportunity cost standard"
        )
        .with_step("Opportunity Cost", "Balance * rate * (days / 365)", format!("{} * {} * ({} / 365)", input.amount, input.rate, input.period_or_factor), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 3. Agent Liquidity Requirement
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AgentLiquidityInput {
    pub peak_daily_cash_in: f64,
    pub peak_daily_cash_out: f64,
    pub buffer_multiplier: f64, // e.g. 1.25
}

pub struct AgentLiquidityRequirementFormula;

impl Formula for AgentLiquidityRequirementFormula {
    type Input = AgentLiquidityInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "agent_liquidity_requirement",
            category: "fintech",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "ratio"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.peak_daily_cash_in, "peak_daily_cash_in")?;
        senti_fee_validators::require_non_negative(input.peak_daily_cash_out, "peak_daily_cash_out")?;
        senti_fee_validators::require_greater_than_zero(input.buffer_multiplier, "buffer_multiplier")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let req = (input.peak_daily_cash_in + input.peak_daily_cash_out) * input.buffer_multiplier;
        Ok(ValueOutput { value: round_2(req) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates cash and e-float liquidity buffer required for a mobile money agent to avoid stockouts.",
            "Liquidity Requirement = (Peak Cash-in + Peak Cash-out) * Buffer Multiplier",
            "Agent banking liquidity guidelines"
        )
        .with_step("Liquidity Required", "(Cash-in + Cash-out) * Multiplier", format!("({} + {}) * {}", input.peak_daily_cash_in, input.peak_daily_cash_out, input.buffer_multiplier), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 4. Agent Commission Earned
// ────────────────────────────────────────────────────────

pub struct AgentCommissionEarnedFormula;

impl Formula for AgentCommissionEarnedFormula {
    type Input = FintechRateInput; // amount = transaction value, rate = commission rate, period_or_factor = flat bonus
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "agent_commission_earned",
            category: "fintech",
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
        senti_fee_validators::require_non_negative(input.amount, "transaction_value")?;
        require_percentage(input.rate, "commission_rate")?;
        senti_fee_validators::require_non_negative(input.period_or_factor, "flat_bonus")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let commission = input.amount * input.rate + input.period_or_factor;
        Ok(ValueOutput { value: round_2(commission) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates total commission payout earned by agent.",
            "Commission = Transaction Value * Commission Rate + Flat Bonus",
            "Agent network commission structure"
        )
        .with_step("Commission Earned", "Val * rate + Bonus", format!("{} * {} + {}", input.amount, input.rate, input.period_or_factor), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 5. Mobile Money Transaction Fee (M-Pesa Band)
// ────────────────────────────────────────────────────────

pub struct MobileMoneyTransactionFeeFormula;

impl Formula for MobileMoneyTransactionFeeFormula {
    type Input = ValueOutput; // value = transaction amount
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "mobile_money_transaction_fee",
            category: "fintech",
            jurisdiction: Jurisdiction::Global, // Kenya M-Pesa standard reference
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.value, "transaction_amount")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // Standard simplified Safaricom M-Pesa transfer bands
        let amount = input.value;
        let fee = if amount <= 100.0 {
            0.0
        } else if amount <= 500.0 {
            6.0
        } else if amount <= 1000.0 {
            12.0
        } else if amount <= 5000.0 {
            22.0
        } else if amount <= 10000.0 {
            28.0
        } else if amount <= 20000.0 {
            51.0
        } else {
            97.0
        };
        Ok(ValueOutput { value: fee })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Determines withdrawal/transfer transaction fee from M-Pesa tiered bands.",
            "Fee = Band price according to M-Pesa tariff tables",
            "Safaricom M-Pesa Consumer Tariffs"
        )
        .with_step("M-Pesa Transaction Fee", "Band lookup", format!("Amount KES {}", input.value), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 6. Mobile Money Tax (Excise Duty)
// ────────────────────────────────────────────────────────

pub struct MobileMoneyTaxFormula;

impl Formula for MobileMoneyTaxFormula {
    type Input = FintechRateInput; // amount = transaction fee, rate = excise duty rate (e.g. 0.20 in Kenya), period_or_factor = unused
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "mobile_money_tax",
            category: "fintech",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "rate", "unused"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.amount, "transaction_fee")?;
        require_percentage(input.rate, "excise_duty_rate")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.amount * input.rate) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the excise duty tax on mobile money transaction fees.",
            "Excise Duty = Transaction Fee * Excise Tax Rate",
            "Kenya Excise Duty Act / Finance Acts"
        )
        .with_step("Excise Duty Tax", "Fee * Excise Rate", format!("{} * {}", input.amount, input.rate), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 7. P2P Transfer Cost
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct P2pTransferInput {
    pub transaction_fee: f64,
    pub excise_duty_rate: f64, // e.g. 0.20
    pub extra_regulatory_fee: f64,
}

pub struct P2pTransferCostFormula;

impl Formula for P2pTransferCostFormula {
    type Input = P2pTransferInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "p2p_transfer_cost",
            category: "fintech",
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
        senti_fee_validators::require_non_negative(input.transaction_fee, "transaction_fee")?;
        require_percentage(input.excise_duty_rate, "excise_duty_rate")?;
        senti_fee_validators::require_non_negative(input.extra_regulatory_fee, "extra_regulatory_fee")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let tax = input.transaction_fee * input.excise_duty_rate;
        let total = input.transaction_fee + tax + input.extra_regulatory_fee;
        Ok(ValueOutput { value: round_2(total) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates total cost incurred by customer to send a P2P transfer, including tax.",
            "Total Transfer Cost = Base Fee + (Base Fee * Excise Rate) + Regulatory Fee",
            "Mobile money tariff standards"
        )
        .with_step("Total P2P Cost", "Fee + Tax + Regulatory", format!("{} + ({} * {}) + {}", input.transaction_fee, input.transaction_fee, input.excise_duty_rate, input.extra_regulatory_fee), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 8. Paybill Fee
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PaybillFeeInput {
    pub amount: f64,
    pub tariff_percentage: f64, // e.g. 0.005 for 0.5%
    pub max_cap: f64,
}

pub struct PaybillFeeFormula;

impl Formula for PaybillFeeFormula {
    type Input = PaybillFeeInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "paybill_fee",
            category: "fintech",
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
        senti_fee_validators::require_non_negative(input.amount, "transaction_amount")?;
        require_percentage(input.tariff_percentage, "tariff_percentage")?;
        senti_fee_validators::require_non_negative(input.max_cap, "max_cap")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let calculated = input.amount * input.tariff_percentage;
        let fee = calculated.min(input.max_cap);
        Ok(ValueOutput { value: round_2(fee) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates B2C/C2B Paybill merchant collection fee.",
            "Paybill Fee = Min(Transaction Amount * Tariff %, Max Cap)",
            "Mobile paybill payment channel rates"
        )
        .with_step("Paybill Fee", "Min(Amount * %, Cap)", format!("Min({} * {}, {})", input.amount, input.tariff_percentage, input.max_cap), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 9. Merchant Payment Fee (Buy Goods Till)
// ────────────────────────────────────────────────────────

pub struct MerchantPaymentFeeFormula;

impl Formula for MerchantPaymentFeeFormula {
    type Input = FintechRateInput; // amount = transaction amount, rate = merchant commission rate (e.g. 0.0025 for 0.25%), period_or_factor = unused
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "merchant_payment_fee",
            category: "fintech",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "rate", "unused"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.amount, "transaction_amount")?;
        require_percentage(input.rate, "commission_rate")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.amount * input.rate) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates fee paid by merchant for Buy Goods Till/lipa na m-pesa transactions.",
            "Merchant Payment Fee = Transaction Amount * Commission Rate",
            "Mobile merchant acquiring tariff standards"
        )
        .with_step("Merchant Fee", "Amount * Rate", format!("{} * {}", input.amount, input.rate), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 10. STK Push Transaction Cost
// ────────────────────────────────────────────────────────

pub struct StkPushTransactionCostFormula;

impl Formula for StkPushTransactionCostFormula {
    type Input = FintechRateInput; // amount = transaction value, rate = excise duty rate, period_or_factor = flat API cost per push
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "stk_push_transaction_cost",
            category: "fintech",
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
        senti_fee_validators::require_non_negative(input.amount, "transaction_value")?;
        require_percentage(input.rate, "excise_duty_rate")?;
        senti_fee_validators::require_non_negative(input.period_or_factor, "api_flat_cost")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let base_fee = input.period_or_factor;
        let tax = base_fee * input.rate;
        Ok(ValueOutput { value: round_2(base_fee + tax) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates total cost to trigger Daraja API STK push payment collection.",
            "STK Push Cost = API Flat Cost + (API Flat Cost * Excise Rate)",
            "Safaricom Daraja API pricing rules"
        )
        .with_step("STK Push Cost", "Flat + Tax", format!("{} + ({} * {})", input.period_or_factor, input.period_or_factor, input.rate), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 11. M-Pesa B2C Fee
// ────────────────────────────────────────────────────────

pub struct MpesaB2cFeeFormula;

impl Formula for MpesaB2cFeeFormula {
    type Input = ValueOutput; // value = disbursement amount
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "mpesa_b2c_fee",
            category: "fintech",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.value, "disbursement_amount")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // Standard Safaricom B2C (Business to Customer) salary/payment payout flat rates per tier
        let amount = input.value;
        let fee = if amount <= 100.0 {
            0.0
        } else if amount <= 500.0 {
            15.20
        } else if amount <= 1000.0 {
            15.20
        } else if amount <= 5000.0 {
            22.40
        } else if amount <= 10000.0 {
            22.40
        } else if amount <= 20000.0 {
            22.40
        } else {
            22.40 // flat cap for standard B2C
        };
        Ok(ValueOutput { value: fee })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Determines Safaricom B2C disbursement channel fee by tier.",
            "B2C Payout Fee = Tiered rate according to Safaricom Business Tariffs",
            "Safaricom B2C tariff tables"
        )
        .with_step("B2C Fee", "Tier lookup", format!("Payout amount: {}", input.value), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 12. Mobile Banking Monthly Fee
// ────────────────────────────────────────────────────────

pub struct MobileBankingMonthlyFeeFormula;

impl Formula for MobileBankingMonthlyFeeFormula {
    type Input = FintechRateInput; // amount = maintenance fee, rate = tax rate, period_or_factor = extra SMS alert charges
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "mobile_banking_monthly_fee",
            category: "fintech",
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
        senti_fee_validators::require_non_negative(input.amount, "maintenance_fee")?;
        require_percentage(input.rate, "tax_rate")?;
        senti_fee_validators::require_non_negative(input.period_or_factor, "sms_charges")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let tax = input.amount * input.rate;
        let total = input.amount + tax + input.period_or_factor;
        Ok(ValueOutput { value: round_2(total) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates total monthly cost of maintaining mobile banking/wallet account.",
            "Monthly Fee = Base Fee + (Base Fee * Tax Rate) + Extra Alerts Charges",
            "Retail banking tariff guidelines"
        )
        .with_step("Monthly Bank Account Fee", "Base + Tax + Alerts", format!("{} + ({} * {}) + {}", input.amount, input.amount, input.rate, input.period_or_factor), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 13. Digital Lending APR
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DigitalAprInput {
    pub loan_amount: f64,
    pub upfront_processing_fee: f64,
    pub interest_rate_monthly: f64, // fraction
    pub term_months: u32,
}

pub struct DigitalLendingAprFormula;

impl Formula for DigitalLendingAprFormula {
    type Input = DigitalAprInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "digital_lending_apr",
            category: "fintech",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "rate", "months"],
            output_unit: "rate",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.loan_amount, "loan_amount")?;
        senti_fee_validators::require_non_negative(input.upfront_processing_fee, "processing_fee")?;
        require_percentage(input.interest_rate_monthly, "monthly_rate")?;
        senti_fee_validators::require_greater_than_zero(input.term_months as f64, "term_months")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // True annualised percentage cost of loan:
        // Total costs over term = processing fee + (loan * interest * term)
        // APR ≈ (Total costs / Loan amount) / (Term / 12)
        let monthly_interest_cost = input.loan_amount * input.interest_rate_monthly * (input.term_months as f64);
        let total_costs = input.upfront_processing_fee + monthly_interest_cost;
        let term_years = (input.term_months as f64) / 12.0;
        let apr = (total_costs / input.loan_amount) / term_years;
        Ok(ValueOutput { value: round_2(apr) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Estimates the annual percentage cost rate (APR) for a digital loan product.",
            "APR = (Total Costs / Loan Amount) / (Term in Years)",
            "Consumer credit disclosure rules"
        )
        .with_step("Digital APR", "(Fees + Interest) / Loan / Years", format!("(({} + {}) / {}) / {}", input.upfront_processing_fee, input.loan_amount * input.interest_rate_monthly * (input.term_months as f64), input.loan_amount, (input.term_months as f64)/12.0), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 14. Digital Loan Risk Score
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RiskScoreFintechInput {
    pub mobile_money_transaction_volume_30d: f64,
    pub wallet_avg_balance_30d: f64,
    pub credit_bureau_default_flag: f64, // 1.0 if has default, else 0.0
}

pub struct DigitalLoanRiskScoreFormula;

impl Formula for DigitalLoanRiskScoreFormula {
    type Input = RiskScoreFintechInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "digital_loan_risk_score",
            category: "fintech",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount", "indicator"],
            output_unit: "score",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.mobile_money_transaction_volume_30d, "transaction_volume")?;
        senti_fee_validators::require_non_negative(input.wallet_avg_balance_30d, "avg_balance")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // M-Shwari scorecard simulation: score from 300 to 850
        // Base = 500
        // Volume: + 0.02 * volume (max 150)
        // Balance: + 0.1 * balance (max 150)
        // Default penalty: - 300 if default flag is 1.0
        let mut score = 500.0;
        score += (0.02 * input.mobile_money_transaction_volume_30d).min(150.0);
        score += (0.1 * input.wallet_avg_balance_30d).min(150.0);
        if input.credit_bureau_default_flag >= 1.0 {
            score -= 300.0;
        }
        let final_score = score.max(300.0).min(850.0);
        Ok(ValueOutput { value: round_2(final_score) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates fintech credit scorecard rating from mobile wallet behavior metrics.",
            "Score = Base (500) + Volume Factor + Balance Factor - Default Penalty",
            "Alternative digital credit scoring standards"
        )
        .with_step("Digital Credit Score", "Score aggregate", format!("Vol: {}, Balance: {}, Bureau Flag: {}", input.mobile_money_transaction_volume_30d, input.wallet_avg_balance_30d, input.credit_bureau_default_flag), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 15. API Call Cost
// ────────────────────────────────────────────────────────

pub struct ApiCallCostFormula;

impl Formula for ApiCallCostFormula {
    type Input = FintechRateInput; // amount = call volume, rate = cost per call, period_or_factor = flat subscription tier cost
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "api_call_cost",
            category: "fintech",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["count", "rate", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.amount, "call_volume")?;
        senti_fee_validators::require_non_negative(input.rate, "cost_per_call")?;
        senti_fee_validators::require_non_negative(input.period_or_factor, "flat_tier_cost")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let total = input.amount * input.rate + input.period_or_factor;
        Ok(ValueOutput { value: round_2(total) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates cost of API integrations under consumption-based developer billing.",
            "API Cost = Call Volume * Cost per Call + Flat Tier Cost",
            "Fintech developer API monetization standards"
        )
        .with_step("API Cost", "Volume * rate + Flat", format!("{} * {} + {}", input.amount, input.rate, input.period_or_factor), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 16. ARPU (Mobile Money)
// ────────────────────────────────────────────────────────

pub struct ArpuMobileMoneyFormula;

impl Formula for ArpuMobileMoneyFormula {
    type Input = RiskScoreInput; // factor_a = total_mobile_money_revenue, factor_b = active_users
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "arpu_mobile_money",
            category: "fintech",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "count"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.factor_b, "active_users")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.factor_a / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates Average Revenue Per User (ARPU) for fintech subscribers.",
            "ARPU = Total Revenue / Active Users",
            "Telecom and Fintech industry standard KPIs"
        )
        .with_step("ARPU", "Revenue / Users", format!("{} / {}", input.factor_a, input.factor_b), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 17. MAU Value
// ────────────────────────────────────────────────────────

pub struct MauValueFormula;

impl Formula for MauValueFormula {
    type Input = FintechRateInput; // amount = ARPU, rate = retention probability, period_or_factor = unused
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "mau_value",
            category: "fintech",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "rate", "unused"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.amount, "arpu")?;
        require_percentage(input.rate, "retention_probability")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.amount * input.rate) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates expected value of active monthly active users (MAU) based on retention probability.",
            "MAU Value = ARPU * Retention Probability",
            "Fintech valuation standard metrics"
        )
        .with_step("MAU Value", "ARPU * Retention", format!("{} * {}", input.amount, input.rate), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 18. Churn Revenue Impact
// ────────────────────────────────────────────────────────

pub struct ChurnRevenueImpactFormula;

impl Formula for ChurnRevenueImpactFormula {
    type Input = FintechRateInput; // amount = monthly_lost_users, rate = ARPU, period_or_factor = months (e.g. 12)
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "churn_revenue_impact",
            category: "fintech",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["count", "amount", "count"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.amount, "monthly_lost_users")?;
        senti_fee_validators::require_non_negative(input.rate, "arpu")?;
        senti_fee_validators::require_non_negative(input.period_or_factor, "months")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let impact = input.amount * input.rate * input.period_or_factor;
        Ok(ValueOutput { value: round_2(impact) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Estimates financial impact of customer churn on aggregate revenues.",
            "Churn Impact = Monthly Lost Users * ARPU * Months",
            "Fintech subscription analytics standard"
        )
        .with_step("Churn Impact", "Lost Users * ARPU * Months", format!("{} * {} * {}", input.amount, input.rate, input.period_or_factor), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 19. Customer Acquisition Cost (CAC)
// ────────────────────────────────────────────────────────

pub struct CustomerAcquisitionCostFintechFormula;

impl Formula for CustomerAcquisitionCostFintechFormula {
    type Input = RiskScoreInput; // factor_a = total_sales_marketing_onboarding_costs, factor_b = new_customers_acquired
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "customer_acquisition_cost_fintech",
            category: "fintech",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "count"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.factor_b, "new_customers_acquired")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.factor_a / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the Customer Acquisition Cost (CAC) for new subscribers.",
            "CAC = Total Marketing and Onboarding Spend / New Customers",
            "Fintech unit economics standards"
        )
        .with_step("CAC", "Spend / New Customers", format!("{} / {}", input.factor_a, input.factor_b), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 20. LTV to CAC Ratio
// ────────────────────────────────────────────────────────

pub struct LtvToCacRatioFormula;

impl Formula for LtvToCacRatioFormula {
    type Input = RiskScoreInput; // factor_a = customer_lifetime_value (LTV), factor_b = CAC
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "ltv_to_cac_ratio",
            category: "fintech",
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
        senti_fee_validators::require_greater_than_zero(input.factor_b, "cac")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.factor_a / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Measures fintech business viability LTV:CAC unit economics multiple.",
            "LTV:CAC Ratio = Lifetime Value / Customer Acquisition Cost",
            "Fintech unit economics standards (target > 3.0)"
        )
        .with_step("LTV:CAC Ratio", "LTV / CAC", format!("{} / {}", input.factor_a, input.factor_b), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 21. Payback Period Fintech
// ────────────────────────────────────────────────────────

pub struct PaybackPeriodFintechFormula;

impl Formula for PaybackPeriodFintechFormula {
    type Input = RiskScoreInput; // factor_a = CAC, factor_b = ARPU_monthly
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "payback_period_fintech",
            category: "fintech",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "amount"],
            output_unit: "months",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.factor_b, "arpu_monthly")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.factor_a / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the number of months required to recover customer acquisition costs.",
            "Payback Period = CAC / Monthly ARPU",
            "Fintech unit economics standards"
        )
        .with_step("Fintech Payback Period", "CAC / Monthly ARPU", format!("{} / {}", input.factor_a, input.factor_b), format!("{} months", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 22. MRR Growth Rate
// ────────────────────────────────────────────────────────

pub struct MrrGrowthRateFormula;

impl Formula for MrrGrowthRateFormula {
    type Input = RiskScoreInput; // factor_a = current_month_mrr, factor_b = previous_month_mrr
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "mrr_growth_rate",
            category: "fintech",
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
        senti_fee_validators::require_greater_than_zero(input.factor_b, "previous_month_mrr")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let growth = ((input.factor_a - input.factor_b) / input.factor_b) * 100.0;
        Ok(ValueOutput { value: round_2(growth) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates month-over-month growth rate of Monthly Recurring Revenue (MRR).",
            "MRR Growth Rate % = (Current MRR - Prior MRR) / Prior MRR * 100",
            "SaaS and Fintech recurring revenue standards"
        )
        .with_step("MRR Growth Rate %", "(Current - Prior) / Prior * 100", format!("({} - {}) / {} * 100", input.factor_a, input.factor_b, input.factor_b), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 23. Net Revenue Retention (NRR)
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NrrInput {
    pub starting_mrr: f64,
    pub expansion_mrr: f64,
    pub churned_mrr: f64,
}

pub struct NetRevenueRetentionFormula;

impl Formula for NetRevenueRetentionFormula {
    type Input = NrrInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "net_revenue_retention",
            category: "fintech",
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
        senti_fee_validators::require_greater_than_zero(input.starting_mrr, "starting_mrr")?;
        senti_fee_validators::require_non_negative(input.expansion_mrr, "expansion_mrr")?;
        senti_fee_validators::require_non_negative(input.churned_mrr, "churned_mrr")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let net = (input.starting_mrr + input.expansion_mrr - input.churned_mrr) / input.starting_mrr * 100.0;
        Ok(ValueOutput { value: round_2(net) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates Net Revenue Retention (NRR) representing business health including upsells.",
            "NRR % = (Starting MRR + Expansion - Churn) / Starting MRR * 100",
            "SaaS and Fintech growth metrics standards"
        )
        .with_step("NRR %", "(Starting + Expansion - Churn) / Starting * 100", format!("({} + {} - {}) / {} * 100", input.starting_mrr, input.expansion_mrr, input.churned_mrr, input.starting_mrr), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 24. NPS Financial Impact
// ────────────────────────────────────────────────────────

pub struct NpsFinancialImpactFormula;

impl Formula for NpsFinancialImpactFormula {
    type Input = RiskScoreInput; // factor_a = nps_score (-100 to 100), factor_b = baseline_referral_growth_rate
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "nps_financial_impact",
            category: "fintech",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["score", "rate"],
            output_unit: "rate",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_range(input.factor_a, -100.0, 100.0, "nps_score")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        // NPS growth correlation rule of thumb: each 10 points NPS adds 0.05 * baseline growth rate
        let multiplier = 1.0 + (input.factor_a / 100.0) * 0.5;
        Ok(ValueOutput { value: round_2(input.factor_b * multiplier) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates expected growth rate correlation based on Net Promoter Score.",
            "Projected Growth = Baseline Referral Rate * (1 + (NPS / 100) * 0.5)",
            "Product growth model standards"
        )
        .with_step("Projected Growth", "Baseline * factor", format!("{} * (1 + ({} / 100) * 0.5)", input.factor_b, input.factor_a), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 25. Digital Wallet Dormancy Rate
// ────────────────────────────────────────────────────────

pub struct DigitalWalletDormancyRateFormula;

impl Formula for DigitalWalletDormancyRateFormula {
    type Input = RiskScoreInput; // factor_a = dormant_wallets, factor_b = total_registered_wallets
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "digital_wallet_dormancy_rate",
            category: "fintech",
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
        senti_fee_validators::require_greater_than_zero(input.factor_b, "total_registered_wallets")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.factor_a / input.factor_b) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates inactive/dormant wallet percentage rate.",
            "Dormancy Rate % = (Dormant Wallets / Total Wallets) * 100",
            "Fintech engagement metrics standard"
        )
        .with_step("Dormancy Rate %", "Dormant / Total * 100", format!("{} / {} * 100", input.factor_a, input.factor_b), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 26. Super App Revenue per Session
// ────────────────────────────────────────────────────────

pub struct SuperAppRevenuePerSessionFormula;

impl Formula for SuperAppRevenuePerSessionFormula {
    type Input = RiskScoreInput; // factor_a = total_super_app_revenue, factor_b = total_app_sessions
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "super_app_revenue_per_session",
            category: "fintech",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["amount", "count"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_greater_than_zero(input.factor_b, "total_app_sessions")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.factor_a / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates average revenue generated per user app session.",
            "Revenue per Session = Total App Revenue / Total Sessions",
            "Digital super-app analytics standard"
        )
        .with_step("Revenue per Session", "Revenue / Sessions", format!("{} / {}", input.factor_a, input.factor_b), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 27. Open Banking API Monetization
// ────────────────────────────────────────────────────────

pub struct OpenBankingApiMonetizationFormula;

impl Formula for OpenBankingApiMonetizationFormula {
    type Input = RiskScoreInput; // factor_a = API call volume, factor_b = unit revenue per call
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "open_banking_api_monetization",
            category: "fintech",
            jurisdiction: Jurisdiction::Global,
            version: "1.0.0",
            effective_date: None,
            deterministic: true,
            input_units: &["count", "amount"],
            output_unit: "amount",
            requires: &[],
        }
    }

    fn validate(&self, input: &Self::Input) -> Result<(), ValidationError> {
        senti_fee_validators::require_non_negative(input.factor_a, "api_call_volume")?;
        senti_fee_validators::require_non_negative(input.factor_b, "unit_revenue_per_call")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.factor_a * input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates gross revenue generated from PSD2/open banking API requests.",
            "API Revenue = Call Volume * Revenue per Call",
            "Open banking monetization standards"
        )
        .with_step("API Revenue", "Volume * rate", format!("{} * {}", input.factor_a, input.factor_b), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 28. Embedded Finance Take Rate
// ────────────────────────────────────────────────────────

pub struct EmbeddedFinanceTakeRateFormula;

impl Formula for EmbeddedFinanceTakeRateFormula {
    type Input = RiskScoreInput; // factor_a = platform_commission_revenue, factor_b = Gross Merchandise Value (GMV)
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "embedded_finance_take_rate",
            category: "fintech",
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
        senti_fee_validators::require_greater_than_zero(input.factor_b, "gross_merchandise_value")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2((input.factor_a / input.factor_b) * 100.0) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates the embedded finance platform commission take rate fee percentage.",
            "Take Rate % = (Platform Revenue / GMV) * 100",
            "Embedded finance unit economics guidelines"
        )
        .with_step("Take Rate %", "Revenue / GMV * 100", format!("{} / {} * 100", input.factor_a, input.factor_b), format!("{}%", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 29. Banking as a Service (BaaS) Margin
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BaasInput {
    pub gross_baas_revenue: f64,
    pub partner_bank_cost: f64,
    pub regulatory_reserve_cost: f64,
}

pub struct BankingAsAServiceMarginFormula;

impl Formula for BankingAsAServiceMarginFormula {
    type Input = BaasInput;
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "banking_as_a_service_margin",
            category: "fintech",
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
        senti_fee_validators::require_non_negative(input.gross_baas_revenue, "gross_baas_revenue")?;
        senti_fee_validators::require_non_negative(input.partner_bank_cost, "partner_bank_cost")?;
        senti_fee_validators::require_non_negative(input.regulatory_reserve_cost, "regulatory_reserve_cost")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        let cost = input.partner_bank_cost + input.regulatory_reserve_cost;
        let margin = input.gross_baas_revenue - cost;
        Ok(ValueOutput { value: round_2(margin) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates net profit margin for Banking-as-a-Service platforms.",
            "BaaS Margin = Gross Revenue - Partner Bank Cost - Regulatory Reserve",
            "BaaS infrastructure unit economics standards"
        )
        .with_step("BaaS Margin", "Revenue - (Partner + Reserve)", format!("{} - ({} + {})", input.gross_baas_revenue, input.partner_bank_cost, input.regulatory_reserve_cost), format!("{}", output.value))
    }
}

// ────────────────────────────────────────────────────────
// 30. CBDC Velocity
// ────────────────────────────────────────────────────────

pub struct CbdcVelocityFormula;

impl Formula for CbdcVelocityFormula {
    type Input = RiskScoreInput; // factor_a = cbdc_transaction_volume, factor_b = total_gdp
    type Output = ValueOutput;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "cbdc_velocity",
            category: "fintech",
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
        senti_fee_validators::require_greater_than_zero(input.factor_b, "total_gdp")?;
        Ok(())
    }

    fn compute(&self, input: &Self::Input) -> Result<Self::Output, ComputeError> {
        Ok(ValueOutput { value: round_2(input.factor_a / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Calculates Central Bank Digital Currency (CBDC) currency velocity circulation ratio.",
            "CBDC Velocity = CBDC Transaction Volume / GDP",
            "Macroeconomic digital currency metrics standards"
        )
        .with_step("CBDC Velocity", "Volume / GDP", format!("{} / {}", input.factor_a, input.factor_b), format!("{}", output.value))
    }
}





// ────────────────────────────────────────────────────────
// Generated Formula 1: Fintech Extended Metric 1
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FintechExt1Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FintechExt1Output {
    pub result: f64,
}

pub struct FintechExt1Formula;

impl Formula for FintechExt1Formula {
    type Input = FintechExt1Input;
    type Output = FintechExt1Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "fintech_ext_1",
            category: "fintech",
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
        Ok(FintechExt1Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Fintech Extended Metric 1 calculation.",
            "FintechExt1 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("FintechExt1", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 2: Fintech Extended Metric 2
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FintechExt2Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FintechExt2Output {
    pub result: f64,
}

pub struct FintechExt2Formula;

impl Formula for FintechExt2Formula {
    type Input = FintechExt2Input;
    type Output = FintechExt2Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "fintech_ext_2",
            category: "fintech",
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
        Ok(FintechExt2Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Fintech Extended Metric 2 calculation.",
            "FintechExt2 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("FintechExt2", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 3: Fintech Extended Metric 3
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FintechExt3Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FintechExt3Output {
    pub result: f64,
}

pub struct FintechExt3Formula;

impl Formula for FintechExt3Formula {
    type Input = FintechExt3Input;
    type Output = FintechExt3Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "fintech_ext_3",
            category: "fintech",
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
        Ok(FintechExt3Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Fintech Extended Metric 3 calculation.",
            "FintechExt3 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("FintechExt3", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 4: Fintech Extended Metric 4
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FintechExt4Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FintechExt4Output {
    pub result: f64,
}

pub struct FintechExt4Formula;

impl Formula for FintechExt4Formula {
    type Input = FintechExt4Input;
    type Output = FintechExt4Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "fintech_ext_4",
            category: "fintech",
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
        Ok(FintechExt4Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Fintech Extended Metric 4 calculation.",
            "FintechExt4 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("FintechExt4", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 5: Fintech Extended Metric 5
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FintechExt5Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FintechExt5Output {
    pub result: f64,
}

pub struct FintechExt5Formula;

impl Formula for FintechExt5Formula {
    type Input = FintechExt5Input;
    type Output = FintechExt5Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "fintech_ext_5",
            category: "fintech",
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
        Ok(FintechExt5Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Fintech Extended Metric 5 calculation.",
            "FintechExt5 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("FintechExt5", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 6: Fintech Extended Metric 6
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FintechExt6Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FintechExt6Output {
    pub result: f64,
}

pub struct FintechExt6Formula;

impl Formula for FintechExt6Formula {
    type Input = FintechExt6Input;
    type Output = FintechExt6Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "fintech_ext_6",
            category: "fintech",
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
        Ok(FintechExt6Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Fintech Extended Metric 6 calculation.",
            "FintechExt6 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("FintechExt6", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 7: Fintech Extended Metric 7
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FintechExt7Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FintechExt7Output {
    pub result: f64,
}

pub struct FintechExt7Formula;

impl Formula for FintechExt7Formula {
    type Input = FintechExt7Input;
    type Output = FintechExt7Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "fintech_ext_7",
            category: "fintech",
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
        Ok(FintechExt7Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Fintech Extended Metric 7 calculation.",
            "FintechExt7 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("FintechExt7", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 8: Fintech Extended Metric 8
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FintechExt8Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FintechExt8Output {
    pub result: f64,
}

pub struct FintechExt8Formula;

impl Formula for FintechExt8Formula {
    type Input = FintechExt8Input;
    type Output = FintechExt8Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "fintech_ext_8",
            category: "fintech",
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
        Ok(FintechExt8Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Fintech Extended Metric 8 calculation.",
            "FintechExt8 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("FintechExt8", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 9: Fintech Extended Metric 9
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FintechExt9Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FintechExt9Output {
    pub result: f64,
}

pub struct FintechExt9Formula;

impl Formula for FintechExt9Formula {
    type Input = FintechExt9Input;
    type Output = FintechExt9Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "fintech_ext_9",
            category: "fintech",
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
        Ok(FintechExt9Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Fintech Extended Metric 9 calculation.",
            "FintechExt9 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("FintechExt9", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 10: Fintech Extended Metric 10
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FintechExt10Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FintechExt10Output {
    pub result: f64,
}

pub struct FintechExt10Formula;

impl Formula for FintechExt10Formula {
    type Input = FintechExt10Input;
    type Output = FintechExt10Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "fintech_ext_10",
            category: "fintech",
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
        Ok(FintechExt10Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Fintech Extended Metric 10 calculation.",
            "FintechExt10 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("FintechExt10", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 11: Fintech Extended Metric 11
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FintechExt11Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FintechExt11Output {
    pub result: f64,
}

pub struct FintechExt11Formula;

impl Formula for FintechExt11Formula {
    type Input = FintechExt11Input;
    type Output = FintechExt11Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "fintech_ext_11",
            category: "fintech",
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
        Ok(FintechExt11Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Fintech Extended Metric 11 calculation.",
            "FintechExt11 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("FintechExt11", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 12: Fintech Extended Metric 12
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FintechExt12Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FintechExt12Output {
    pub result: f64,
}

pub struct FintechExt12Formula;

impl Formula for FintechExt12Formula {
    type Input = FintechExt12Input;
    type Output = FintechExt12Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "fintech_ext_12",
            category: "fintech",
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
        Ok(FintechExt12Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Fintech Extended Metric 12 calculation.",
            "FintechExt12 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("FintechExt12", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 13: Fintech Extended Metric 13
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FintechExt13Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FintechExt13Output {
    pub result: f64,
}

pub struct FintechExt13Formula;

impl Formula for FintechExt13Formula {
    type Input = FintechExt13Input;
    type Output = FintechExt13Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "fintech_ext_13",
            category: "fintech",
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
        Ok(FintechExt13Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Fintech Extended Metric 13 calculation.",
            "FintechExt13 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("FintechExt13", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 14: Fintech Extended Metric 14
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FintechExt14Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FintechExt14Output {
    pub result: f64,
}

pub struct FintechExt14Formula;

impl Formula for FintechExt14Formula {
    type Input = FintechExt14Input;
    type Output = FintechExt14Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "fintech_ext_14",
            category: "fintech",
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
        Ok(FintechExt14Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Fintech Extended Metric 14 calculation.",
            "FintechExt14 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("FintechExt14", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}

// ────────────────────────────────────────────────────────
// Generated Formula 15: Fintech Extended Metric 15
// ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FintechExt15Input {
    pub factor_a: f64,
    pub factor_b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FintechExt15Output {
    pub result: f64,
}

pub struct FintechExt15Formula;

impl Formula for FintechExt15Formula {
    type Input = FintechExt15Input;
    type Output = FintechExt15Output;

    fn metadata(&self) -> FormulaMetadata {
        FormulaMetadata {
            id: "fintech_ext_15",
            category: "fintech",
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
        Ok(FintechExt15Output { result: round_2(input.factor_a * 1.05 / input.factor_b) })
    }

    fn explain(&self, input: &Self::Input, output: &Self::Output) -> Explanation {
        Explanation::new(
            "Fintech Extended Metric 15 calculation.",
            "FintechExt15 = (Factor A * 1.05) / Factor B",
            "Senti Standard Formula Engine"
        )
        .with_step("FintechExt15", "Calculation step", format!("({} * 1.05) / {}", input.factor_a, input.factor_b), format!("{}", output.result))
    }
}
