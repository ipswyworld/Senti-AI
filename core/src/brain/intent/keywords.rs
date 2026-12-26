use crate::types::Intent;

/// True when `needle` occurs in `haystack` as a whole word or phrase: the characters on both sides of the match are
/// not letters or digits. Both are expected lowercase. Plain `contains` sent "what is the total cost" to Turnover
/// Tax ("tot"), "private school fees" to VAT, "compare" and "parent" to PAR, "current account" to the budget
/// ("rent"), "premium" to EMI and "shares" to the health levy ("sha").
pub fn contains_phrase(haystack: &str, needle: &str) -> bool {
    if needle.is_empty() {
        return false;
    }
    let boundary = |c: Option<char>| c.map_or(true, |c| !c.is_alphanumeric());
    let mut from = 0;
    while let Some(pos) = haystack[from..].find(needle) {
        let start = from + pos;
        let end = start + needle.len();
        if boundary(haystack[..start].chars().next_back()) && boundary(haystack[end..].chars().next()) {
            return true;
        }
        from = start + haystack[start..].chars().next().map_or(1, char::len_utf8);
    }
    false
}

/// True when some word of `haystack` starts with `stem` ("approv" matches "approve", "approval", "approved").
fn has_stem(haystack: &str, stem: &str) -> bool {
    haystack.split(|c: char| !c.is_alphanumeric()).any(|w| w.starts_with(stem))
}

fn any_of(q: &str, words: &[&str]) -> bool {
    words.iter().any(|w| contains_phrase(q, w))
}

pub fn classify(query: &str) -> Intent {
    let q = query.to_lowercase();
    let q = q.as_str();
    if any_of(q, &["paye", "salary", "salaries", "mshahara", "income tax"]) {
        Intent::CheckTaxPaye
    } else if any_of(q, &["tot", "turnover"]) {
        Intent::CheckTaxTot
    } else if any_of(q, &["vat"]) {
        Intent::CheckTaxVat
    } else if any_of(q, &["nssf"]) {
        Intent::CheckTaxNssf
    } else if any_of(q, &["sha", "shif", "nhif", "health"]) {
        // SHIF is the levy, SHA the authority that collects it (it replaced NHIF in October 2024): any of the three
        // asks the same calculation.
        Intent::CheckTaxSha
    } else if any_of(q, &["levy", "housing"]) {
        Intent::CheckTaxHousingLevy
    } else if any_of(q, &["sacco"]) && (has_stem(q, "loan") || has_stem(q, "approv")) {
        // Checked ahead of the generic "loan" match below: a SACCO loan
        // query is asking for an approve/refer/decline decision, not an
        // EMI figure.
        Intent::RequestSaccoLoan
    } else if any_of(q, &["emi"]) || has_stem(q, "loan") || has_stem(q, "repayment") {
        Intent::CalculateLoanEmi
    } else if has_stem(q, "budget") || any_of(q, &["bajeti", "rent", "food"]) {
        Intent::BuildBudget
    } else if any_of(q, &["par", "overdue", "portfolio"]) {
        Intent::CalculatePar
    } else if any_of(q, &["runway", "burn", "burn rate"]) {
        Intent::CashRunway
    } else if any_of(q, &["mpesa", "m-pesa"]) && (any_of(q, &["status", "gone through"]) || has_stem(q, "confirm")) {
        Intent::CheckMpesaStatus
    } else if any_of(q, &["mpesa", "m-pesa"]) {
        Intent::InitiateMpesaPayment
    } else if any_of(q, &["aml", "kyc", "sanctions", "watchlist", "pep check"]) {
        Intent::ScreenAmlKyc
    } else if any_of(q, &["bank"]) && (any_of(q, &["balance", "statement"]) || has_stem(q, "account")) {
        Intent::CheckBankBalance
    } else {
        Intent::GeneralQuery
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whole_words_only() {
        assert!(contains_phrase("tot for 2m", "tot"));
        assert!(!contains_phrase("what is the total cost", "tot"));
        assert!(contains_phrase("vat on 1000", "vat"));
        assert!(!contains_phrase("private school fees", "vat"));
        assert!(contains_phrase("loan at 14% for 2 years", "at 14%"));
        assert!(contains_phrase("calculate vat.", "vat"));
        assert!(!contains_phrase("", "vat"));
    }

    #[test]
    fn substrings_no_longer_hijack_the_route() {
        assert_eq!(classify("What is the total cost of my wedding?"), Intent::GeneralQuery);
        assert_eq!(classify("Is a private school worth it?"), Intent::GeneralQuery);
        assert_eq!(classify("Should I compare two shares?"), Intent::GeneralQuery);
        assert_eq!(classify("How much is my insurance premium?"), Intent::GeneralQuery);
        assert_eq!(classify("Which current account is different?"), Intent::GeneralQuery);
    }

    #[test]
    fn the_real_questions_still_route() {
        assert_eq!(classify("TOT for revenue of 2,000,000"), Intent::CheckTaxTot);
        assert_eq!(classify("VAT on 1,160"), Intent::CheckTaxVat);
        assert_eq!(classify("What is my SHIF on 50,000?"), Intent::CheckTaxSha);
        assert_eq!(classify("sha on 75000"), Intent::CheckTaxSha);
        assert_eq!(classify("PAYE for a salary of 80,000"), Intent::CheckTaxPaye);
        assert_eq!(classify("Can my SACCO approve a loan of 200,000?"), Intent::RequestSaccoLoan);
        assert_eq!(classify("loans of 500k over 2 years"), Intent::CalculateLoanEmi);
        assert_eq!(classify("I pay rent of 20,000"), Intent::BuildBudget);
        assert_eq!(classify("Has my M-Pesa payment gone through?"), Intent::CheckMpesaStatus);
        assert_eq!(classify("bank account balance"), Intent::CheckBankBalance);
    }
}
