use crate::fee::{
    types::FeeResult,
    rates,
    extractor,
    paye, emi, tot, budget, par, vat, sha, nssf, forex,
    monte_carlo,
};
use crate::types::Intent;

pub fn execute(query: &str, intent: &Intent, rate_version: u32) -> FeeResult {
    let rate_set = rates::get(rate_version);
    let inputs   = extractor::extract(query);

    match intent {
        Intent::CheckTaxPaye => execute_paye(query, &inputs, rate_set, rate_version),
        Intent::CheckTaxTot  => execute_tot(&inputs, rate_set, rate_version),
        Intent::CheckTaxVat  => execute_vat(&inputs, rate_set, rate_version),
        Intent::CheckTaxNssf => execute_nssf(&inputs, rate_set, rate_version),
        Intent::CheckTaxSha  => execute_sha(&inputs, rate_set, rate_version),
        Intent::CheckTaxHousingLevy => execute_housing(&inputs, rate_set, rate_version),
        Intent::CalculateLoanEmi    => execute_emi(&inputs, rate_version),
        Intent::BuildBudget         => execute_budget(query, &inputs, rate_version),
        Intent::CalculatePar        => execute_par(&inputs, rate_set, rate_version),
        Intent::CashRunway          => execute_runway(&inputs, rate_version),
        _ => FeeResult::incomplete(&intent.as_str()),
    }
}

fn execute_paye(
    _query:      &str,
    inputs:      &extractor::QueryInputs,
    rate_set:    &rates::RateSet,
    rate_version: u32,
) -> FeeResult {
    let gross = match inputs.income.or_else(|| inputs.amounts.first().copied()) {
        Some(v) => v,
        None    => return FeeResult::needs_data(
            "CheckTaxPaye",
            "I need your gross monthly salary to calculate PAYE. \
             Example: 'Calculate PAYE for KES 50,000'",
        ),
    };

    // Handle FX if needed
    let gross_kes = if let Some(cur) = &inputs.currency {
        let fx_rates = forex::default_rates();
        let conv     = forex::to_kes(gross, cur, &fx_rates);
        conv.kes_amount
    } else {
        gross
    };

    let result    = paye::calculate(gross_kes, rate_set);
    let answer    = paye::format_result(&result);

    FeeResult {
        intent:       "CheckTaxPaye".to_string(),
        is_complete:  true,
        answer:       Some(answer),
        calculations: vec![
            crate::fee::types::FeeCalculation { label: "Gross salary".to_string(), value: gross_kes, unit: "KES".to_string() },
            crate::fee::types::FeeCalculation { label: "PAYE".to_string(), value: result.paye, unit: "KES".to_string() },
            crate::fee::types::FeeCalculation { label: "NSSF (employee)".to_string(), value: result.nssf, unit: "KES".to_string() },
            crate::fee::types::FeeCalculation { label: "SHA".to_string(), value: result.sha, unit: "KES".to_string() },
            crate::fee::types::FeeCalculation { label: "Housing Levy".to_string(), value: result.housing_levy, unit: "KES".to_string() },
            crate::fee::types::FeeCalculation { label: "Total deductions".to_string(), value: result.total_deductions, unit: "KES".to_string() },
            crate::fee::types::FeeCalculation { label: "Take-home pay".to_string(), value: result.take_home, unit: "KES".to_string() },
        ],
        formula_used: "progressive_paye_ke_2025".to_string(),
        rate_version,
    }
}

fn execute_tot(inputs: &extractor::QueryInputs, rate_set: &rates::RateSet, rate_version: u32) -> FeeResult {
    let revenue = match inputs.income.or_else(|| inputs.amounts.first().copied()) {
        Some(v) => v,
        None    => return FeeResult::needs_data(
            "CheckTaxTot",
            "I need your monthly gross sales to calculate TOT. \
             Example: 'My revenue is KES 182,400. Calculate TOT.'",
        ),
    };

    let result = tot::calculate(revenue, rate_set.tot_rate);
    FeeResult {
        intent: "CheckTaxTot".to_string(), is_complete: true,
        answer: Some(tot::format_result(&result)),
        calculations: vec![
            crate::fee::types::FeeCalculation { label: "Revenue".to_string(), value: revenue, unit: "KES".to_string() },
            crate::fee::types::FeeCalculation { label: "TOT (3%)".to_string(), value: result.tot, unit: "KES".to_string() },
        ],
        formula_used: "tot_kenya_3pct".to_string(), rate_version,
    }
}

fn execute_emi(inputs: &extractor::QueryInputs, rate_version: u32) -> FeeResult {
    let principal = match inputs.amounts.first().copied() {
        Some(v) => v,
        None    => return FeeResult::needs_data(
            "CalculateLoanEmi",
            "I need the loan amount, interest rate, and tenure. \
             Example: 'EMI for KES 500,000 at 14% for 36 months'",
        ),
    };

    let rate = match inputs.percentage {
        Some(v) => v,
        None    => return FeeResult::needs_data(
            "CalculateLoanEmi",
            "I need the annual interest rate. Example: 'at 14%'",
        ),
    };

    let months = match inputs.months {
        Some(v) => v,
        None    => return FeeResult::needs_data(
            "CalculateLoanEmi",
            "I need the loan tenure. Example: 'for 36 months' or 'for 3 years'",
        ),
    };

    let result = emi::calculate(principal, rate, months);
    FeeResult {
        intent: "CalculateLoanEmi".to_string(), is_complete: true,
        answer: Some(emi::format_result(&result)),
        calculations: vec![
            crate::fee::types::FeeCalculation { label: "Monthly EMI".to_string(), value: result.emi, unit: "KES".to_string() },
            crate::fee::types::FeeCalculation { label: "Total payment".to_string(), value: result.total_payment, unit: "KES".to_string() },
            crate::fee::types::FeeCalculation { label: "Total interest".to_string(), value: result.total_interest, unit: "KES".to_string() },
        ],
        formula_used: "reducing_balance_emi".to_string(), rate_version,
    }
}

fn execute_budget(_query: &str, inputs: &extractor::QueryInputs, rate_version: u32) -> FeeResult {
    let income = match inputs.income.or_else(|| inputs.amounts.first().copied()) {
        Some(v) => v,
        None    => return FeeResult::needs_data(
            "BuildBudget",
            "I need your monthly income. \
             Example: 'I earn KES 50,000. Rent 15,000, food 8,000.'",
        ),
    };

    if inputs.expenses.is_empty() {
        return FeeResult::needs_data(
            "BuildBudget",
            "I need your expense amounts. \
             Example: 'Rent 15,000, food 8,000, transport 5,000'",
        );
    }

    let result = budget::calculate(income, inputs.expenses.clone());
    FeeResult {
        intent: "BuildBudget".to_string(), is_complete: true,
        answer: Some(budget::format_result(&result)),
        calculations: vec![
            crate::fee::types::FeeCalculation { label: "Income".to_string(), value: income, unit: "KES".to_string() },
            crate::fee::types::FeeCalculation { label: "Total expenses".to_string(), value: result.total_expenses, unit: "KES".to_string() },
            crate::fee::types::FeeCalculation { label: "Remaining".to_string(), value: result.remaining, unit: "KES".to_string() },
        ],
        formula_used: "budget_builder".to_string(), rate_version,
    }
}

fn execute_par(inputs: &extractor::QueryInputs, rate_set: &rates::RateSet, rate_version: u32) -> FeeResult {
    if inputs.amounts.len() < 2 {
        return FeeResult::needs_data(
            "CalculatePar",
            "I need two amounts: overdue loans and total portfolio. \
             Example: 'Overdue loans KES 850,000, total portfolio KES 10,000,000'",
        );
    }

    let overdue = inputs.amounts[0];
    let total   = inputs.amounts[1];
    let result  = par::calculate(overdue, total, rate_set.par_30_limit);

    FeeResult {
        intent: "CalculatePar".to_string(), is_complete: true,
        answer: Some(result.message.clone()),
        calculations: vec![
            crate::fee::types::FeeCalculation { label: "PAR 30".to_string(), value: result.par_30_pct, unit: "%".to_string() },
            crate::fee::types::FeeCalculation { label: "SASRA limit".to_string(), value: result.sasra_limit, unit: "%".to_string() },
        ],
        formula_used: "par_30_sasra".to_string(), rate_version,
    }
}

fn execute_runway(inputs: &extractor::QueryInputs, rate_version: u32) -> FeeResult {
    if inputs.amounts.len() < 2 {
        return FeeResult::needs_data(
            "CashRunway",
            "I need cash balance and monthly burn rate. \
             Example: 'Cash KES 120,000, burn KES 45,000 per month'",
        );
    }

    let cash = inputs.amounts[0];
    let burn = inputs.amounts[1];
    let result = monte_carlo::calculate(cash, burn, 1000);

    FeeResult {
        intent: "CashRunway".to_string(), is_complete: true,
        answer: Some(format!(
            "Cash Runway (1,000 simulations)\n\
             Cash balance:    KES {:.2}\n\
             Monthly burn:    KES {:.2}\n\
             Runway P10:      {:.1} months\n\
             Runway P50:      {:.1} months\n\
             Runway P90:      {:.1} months\n\n\
             {}",
            result.initial_cash, result.monthly_burn,
            result.p10_months, result.p50_months, result.p90_months,
            result.advisory,
        )),
        calculations: vec![
            crate::fee::types::FeeCalculation { label: "P50 runway".to_string(), value: result.p50_months, unit: "months".to_string() },
        ],
        formula_used: "monte_carlo_runway".to_string(), rate_version,
    }
}

fn execute_vat(inputs: &extractor::QueryInputs, rate_set: &rates::RateSet, rate_version: u32) -> FeeResult {
    let amount = match inputs.amounts.first().copied() {
        Some(v) => v,
        None    => return FeeResult::needs_data("CheckTaxVat", "I need the sale amount for VAT calculation."),
    };
    let result = vat::from_exclusive(amount, rate_set.vat_standard);
    FeeResult {
        intent: "CheckTaxVat".to_string(), is_complete: true,
        answer: Some(format!(
            "VAT Calculation\n\
             Exclusive:   KES {:.2}\n\
             VAT (16%):   KES {:.2}\n\
             Inclusive:   KES {:.2}",
            result.exclusive, result.vat_amount, result.inclusive
        )),
        calculations: vec![
            crate::fee::types::FeeCalculation { label: "VAT".to_string(), value: result.vat_amount, unit: "KES".to_string() },
        ],
        formula_used: "vat_ke_16pct".to_string(), rate_version,
    }
}

fn execute_nssf(inputs: &extractor::QueryInputs, rate_set: &rates::RateSet, rate_version: u32) -> FeeResult {
    let gross = match inputs.income.or_else(|| inputs.amounts.first().copied()) {
        Some(v) => v,
        None    => return FeeResult::needs_data("CheckTaxNssf", "I need the gross salary for NSSF calculation."),
    };
    let result = nssf::calculate(gross, rate_set);
    FeeResult {
        intent: "CheckTaxNssf".to_string(), is_complete: true,
        answer: Some(format!(
            "NSSF Contribution — KES {:.2} gross\n\
             Employee:   KES {:.2}\n\
             Employer:   KES {:.2}\n\
             Total:      KES {:.2}",
            gross, result.employee_contrib, result.employer_contrib, result.total_contrib
        )),
        calculations: vec![
            crate::fee::types::FeeCalculation { label: "Employee NSSF".to_string(), value: result.employee_contrib, unit: "KES".to_string() },
        ],
        formula_used: "nssf_ke_2022".to_string(), rate_version,
    }
}

fn execute_sha(inputs: &extractor::QueryInputs, rate_set: &rates::RateSet, rate_version: u32) -> FeeResult {
    let gross = match inputs.income.or_else(|| inputs.amounts.first().copied()) {
        Some(v) => v,
        None    => return FeeResult::needs_data("CheckTaxSha", "I need the gross salary for SHA calculation."),
    };
    let result = sha::calculate(gross, rate_set.sha_rate);
    FeeResult {
        intent: "CheckTaxSha".to_string(), is_complete: true,
        answer: Some(format!(
            "SHA Contribution\n\
             Gross: KES {:.2}\n\
             SHA ({:.2}%): KES {:.2}\n\n\
             {}",
            result.gross, result.rate_pct, result.sha_amount, result.note
        )),
        calculations: vec![
            crate::fee::types::FeeCalculation { label: "SHA".to_string(), value: result.sha_amount, unit: "KES".to_string() },
        ],
        formula_used: "sha_ke_2024".to_string(), rate_version,
    }
}

fn execute_housing(inputs: &extractor::QueryInputs, rate_set: &rates::RateSet, rate_version: u32) -> FeeResult {
    let gross = match inputs.income.or_else(|| inputs.amounts.first().copied()) {
        Some(v) => v,
        None    => return FeeResult::needs_data("CheckTaxHousingLevy", "I need the gross salary for Housing Levy calculation."),
    };
    let levy = (gross * rate_set.housing_levy_rate * 100.0).round() / 100.0;
    FeeResult {
        intent: "CheckTaxHousingLevy".to_string(), is_complete: true,
        answer: Some(format!(
            "Housing Levy — KES {:.2} gross\n\
             Rate: 1.5%\n\
             Employee: KES {:.2}\n\
             Employer matches: KES {:.2}",
            gross, levy, levy
        )),
        calculations: vec![
            crate::fee::types::FeeCalculation { label: "Housing Levy".to_string(), value: levy, unit: "KES".to_string() },
        ],
        formula_used: "housing_levy_ke_2023".to_string(), rate_version,
    }
}
