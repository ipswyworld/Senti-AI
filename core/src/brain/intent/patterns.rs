use once_cell::sync::Lazy;
use crate::types::Intent;

/// O(1) exact phrase matching — highest confidence
/// These override keyword scoring
pub static EXACT_PATTERNS: Lazy<Vec<(Vec<&'static str>, Intent, f32)>> =
    Lazy::new(|| vec![
        // PAYE — multiple phrasings including Swahili/Sheng
        (vec!["calculate paye", "compute paye", "my paye", "what is paye for",
              "paye for kes", "paye kwa mshahara", "hesabu kodi", "kodi ya mapato",
              "income tax for", "nikuambie paye"], Intent::CheckTaxPaye, 0.97),

        // TOT
        (vec!["calculate tot", "turnover tax", "my tot", "tot for",
              "tot kwa", "hesabu tot", "kodi ya mauzo"],
         Intent::CheckTaxTot, 0.97),

        // EMI / Loan
        (vec!["calculate emi", "loan repayment", "monthly repayment",
              "what is my emi", "loan of kes", "borrow kes", "loan amount",
              "at 14%", "at 18%", "at 12%"],
         Intent::CalculateLoanEmi, 0.95),

        // Budget
        (vec!["build budget", "my budget", "create budget", "plan budget",
              "nifanye bajeti", "bajeti yangu", "what is left",
              "remaining after", "how much left"],
         Intent::BuildBudget, 0.95),

        // VAT
        (vec!["calculate vat", "vat on", "value added tax", "vat amount"],
         Intent::CheckTaxVat, 0.97),

        // NSSF
        (vec!["nssf contribution", "calculate nssf", "nssf deduction"],
         Intent::CheckTaxNssf, 0.97),

        // SHA
        (vec!["sha contribution", "calculate sha", "social health",
              "sha deduction", "sha amount"], Intent::CheckTaxSha, 0.97),

        // Housing Levy
        (vec!["calculate housing levy", "housing levy", "housing tax", "housing deduction"], Intent::CheckTaxHousingLevy, 0.97),

        // PAR
        (vec!["calculate par", "portfolio at risk", "par 30", "par 90"], Intent::CalculatePar, 0.97),

        // Cash Runway
        (vec!["calculate runway", "cash runway", "burn rate", "runway months"], Intent::CashRunway, 0.97),
    ]);
