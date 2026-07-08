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
    } else if q.contains("sacco") && (q.contains("loan") || q.contains("approv")) {
        // Checked ahead of the generic "loan" match below: a SACCO loan
        // query is asking for an approve/refer/decline decision, not an
        // EMI figure.
        Intent::RequestSaccoLoan
    } else if q.contains("emi") || q.contains("loan") || q.contains("repayment") {
        Intent::CalculateLoanEmi
    } else if q.contains("budget") || q.contains("bajeti") || q.contains("rent") || q.contains("food") {
        Intent::BuildBudget
    } else if q.contains("par") || q.contains("overdue") || q.contains("portfolio") {
        Intent::CalculatePar
    } else if q.contains("runway") || q.contains("burn") {
        Intent::CashRunway
    } else if q.contains("mpesa") && (q.contains("status") || q.contains("confirm") || q.contains("gone through")) {
        Intent::CheckMpesaStatus
    } else if q.contains("mpesa") {
        Intent::InitiateMpesaPayment
    } else if q.contains("aml") || q.contains("kyc") || q.contains("sanctions") || q.contains("watchlist") || q.contains("pep check") {
        Intent::ScreenAmlKyc
    } else if q.contains("bank") && (q.contains("balance") || q.contains("statement") || q.contains("account")) {
        Intent::CheckBankBalance
    } else {
        Intent::GeneralQuery
    }
}
