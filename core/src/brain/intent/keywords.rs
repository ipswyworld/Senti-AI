use crate::types::Intent;

pub fn classify(query: &str) -> Intent {
    let q = query.to_lowercase();
    if q.contains("paye") || q.contains("salary") || q.contains("mshahara") || q.contains("income tax") {
        Intent::CheckTaxPaye
    } else if q.contains("tot") || q.contains("turnover") {
        Intent::CheckTaxTot
    } else if q.contains("vat") {
        Intent::CheckTaxVat
    } else if q.contains("nssf") {
        Intent::CheckTaxNssf
    } else if q.contains("sha") || q.contains("health") {
        Intent::CheckTaxSha
    } else if q.contains("levy") || q.contains("housing") {
        Intent::CheckTaxHousingLevy
    } else if q.contains("emi") || q.contains("loan") || q.contains("repayment") {
        Intent::CalculateLoanEmi
    } else if q.contains("budget") || q.contains("bajeti") || q.contains("rent") || q.contains("food") {
        Intent::BuildBudget
    } else if q.contains("par") || q.contains("overdue") || q.contains("portfolio") {
        Intent::CalculatePar
    } else if q.contains("runway") || q.contains("burn") {
        Intent::CashRunway
    } else {
        Intent::GeneralQuery
    }
}
