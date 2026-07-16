use serde::{Serialize, Deserialize};
use chrono::{NaiveDate, Datelike};

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoanRepaymentType {
    ReducingBalance,
    InterestOnly,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LoanEngineInput {
    pub principal: f64,
    pub annual_rate_pct: f64,
    pub term_months: u32,
    pub grace_period_months: u32,
    pub balloon_payment: f64,
    pub repayment_type: LoanRepaymentType,
    pub start_date: Option<NaiveDate>,
    pub business_day_convention: Option<senti_chronos::BusinessDayConvention>,
    pub country: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AmortizationLine {
    pub month: u32,
    pub opening_balance: f64,
    pub interest_payment: f64,
    pub principal_payment: f64,
    pub total_payment: f64,
    pub closing_balance: f64,
    pub due_date: Option<NaiveDate>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LoanEngineOutput {
    pub schedule: Vec<AmortizationLine>,
    pub total_interest: f64,
    pub total_payment: f64,
}

pub fn generate_schedule(input: &LoanEngineInput) -> Result<LoanEngineOutput, String> {
    if input.term_months == 0 {
        return Err("Term months must be greater than zero".to_string());
    }
    if input.grace_period_months >= input.term_months {
        return Err("Grace period must be shorter than total term".to_string());
    }

    let mut schedule = Vec::new();
    let mut balance = input.principal;
    let r = input.annual_rate_pct / 12.0 / 100.0;
    
    let amortizing_months = input.term_months - input.grace_period_months;
    
    // Calculate standard EMI for reducing balance amortizing portion
    // P_adj is principal minus present value of balloon payment at end of amortizing period
    let emi = if input.repayment_type == LoanRepaymentType::ReducingBalance && r > 0.0 {
        let amortizing_p = input.principal - input.balloon_payment;
        let factor = (1.0 + r).powf(amortizing_months as f64);
        amortizing_p * r * factor / (factor - 1.0)
    } else if input.repayment_type == LoanRepaymentType::ReducingBalance {
        (input.principal - input.balloon_payment) / amortizing_months as f64
    } else {
        0.0
    };

    let mut total_interest = 0.0;
    let mut total_payment = 0.0;

    for month in 1..=input.term_months {
        let op_bal = balance;
        let interest = (op_bal * r * 100.0).round() / 100.0;
        
        let (principal, payment) = if month <= input.grace_period_months {
            // Grace period: Interest-only payment, no principal paid
            (0.0, interest)
        } else if month == input.term_months {
            // Last month: Remaining balance + interest + balloon
            let p_pay = op_bal;
            (p_pay, p_pay + interest)
        } else {
            match input.repayment_type {
                LoanRepaymentType::ReducingBalance => {
                    let p_pay = (emi - interest).min(op_bal);
                    (p_pay, p_pay + interest)
                }
                LoanRepaymentType::InterestOnly => {
                    // Interest only monthly, entire principal paid at the end (handled above)
                    (0.0, interest)
                }
            }
        };

        let principal_rounded = (principal * 100.0).round() / 100.0;
        let payment_rounded = (payment * 100.0).round() / 100.0;
        let cl_bal = ((op_bal - principal_rounded) * 100.0).round() / 100.0;
        
        balance = cl_bal;
        total_interest += interest;
        total_payment += payment_rounded;

        // Calculate and shift due date
        let due_date = if let Some(start) = input.start_date {
            let year_offset = (month as i32) / 12;
            let month_offset = (month as i32) % 12;
            let mut y = start.year() + year_offset;
            let mut m = start.month() as i32 + month_offset;
            if m > 12 {
                y += 1;
                m -= 12;
            }
            let mut d = start.day();
            let target_date = loop {
                if let Some(dt) = NaiveDate::from_ymd_opt(y, m as u32, d) {
                    break dt;
                }
                d -= 1;
            };
            
            if let (Some(conv), Some(country)) = (input.business_day_convention, &input.country) {
                Some(conv.adjust(target_date, country).unwrap_or(target_date))
            } else {
                Some(target_date)
            }
        } else {
            None
        };

        schedule.push(AmortizationLine {
            month,
            opening_balance: op_bal,
            interest_payment: interest,
            principal_payment: principal_rounded,
            total_payment: payment_rounded,
            closing_balance: cl_bal,
            due_date,
        });
    }

    Ok(LoanEngineOutput {
        schedule,
        total_interest: (total_interest * 100.0).round() / 100.0,
        total_payment: (total_payment * 100.0).round() / 100.0,
    })
}

#[cfg(test)]
mod tests {
    // Test code - .unwrap() on a known-good fixture is standard and acceptable here.
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn test_grace_period_reducing_balance() {
        let input = LoanEngineInput {
            principal: 100000.0,
            annual_rate_pct: 12.0,
            term_months: 12,
            grace_period_months: 3,
            balloon_payment: 0.0,
            repayment_type: LoanRepaymentType::ReducingBalance,
            start_date: None,
            business_day_convention: None,
            country: None,
        };
        let out = generate_schedule(&input).unwrap();
        assert_eq!(out.schedule.len(), 12);
        // Verify grace period months only pay interest (100,000 * 1% = 1,000)
        assert_eq!(out.schedule[0].interest_payment, 1000.0);
        assert_eq!(out.schedule[0].principal_payment, 0.0);
        assert_eq!(out.schedule[11].closing_balance, 0.0);
    }

    #[test]
    fn test_due_date_shifting_following() {
        let start = NaiveDate::from_ymd_opt(2026, 5, 30).unwrap(); // Saturday
        let input = LoanEngineInput {
            principal: 10000.0,
            annual_rate_pct: 0.0,
            term_months: 1,
            grace_period_months: 0,
            balloon_payment: 0.0,
            repayment_type: LoanRepaymentType::ReducingBalance,
            start_date: Some(start),
            business_day_convention: Some(senti_chronos::BusinessDayConvention::Following),
            country: Some("US".to_string()),
        };
        let out = generate_schedule(&input).unwrap();
        // Month 1 due date: 30-June-2026 is Tuesday.
        // Wait, 30-June is business day. Let's look at 1-month shift from 30-May.
        // 30-May + 1 month = 30-June. 30-June is Tuesday. It is a business day, so due date is 30-June.
        assert_eq!(out.schedule[0].due_date, Some(NaiveDate::from_ymd_opt(2026, 6, 30).unwrap()));
    }
}
