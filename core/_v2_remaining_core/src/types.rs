/// Shared types used across core modules.
/// Avoids circular dependencies between brain and fee.
/// Intent lives here — both brain and fee import from types.

#[derive(Debug, Clone, PartialEq)]
pub enum Intent {
    CheckTaxPaye,
    CheckTaxTot,
    CheckTaxVat,
    CheckTaxNssf,
    CheckTaxSha,
    CheckTaxHousingLevy,
    CalculateLoanEmi,
    BuildBudget,
    CalculatePar,
    CashRunway,
    CreditScore,
    MarketAnalysis,
    LegalQuery,
    RiskAssessment,
    IslamicFinance,
    PensionQuery,
    RemittanceQuery,
    InsuranceQuery,
    AccountingQuery,
    WealthQuery,
    SaccoQuery,
    BusinessQuery,
    GeneralQuery,
    DistressSignal,
}

impl Intent {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::CheckTaxPaye          => "CheckTaxPaye",
            Self::CheckTaxTot           => "CheckTaxTot",
            Self::CheckTaxVat           => "CheckTaxVat",
            Self::CheckTaxNssf          => "CheckTaxNssf",
            Self::CheckTaxSha           => "CheckTaxSha",
            Self::CheckTaxHousingLevy   => "CheckTaxHousingLevy",
            Self::CalculateLoanEmi      => "CalculateLoanEmi",
            Self::BuildBudget           => "BuildBudget",
            Self::CalculatePar          => "CalculatePar",
            Self::CashRunway            => "CashRunway",
            Self::CreditScore           => "CreditScore",
            Self::MarketAnalysis        => "MarketAnalysis",
            Self::LegalQuery            => "LegalQuery",
            Self::RiskAssessment        => "RiskAssessment",
            Self::IslamicFinance        => "IslamicFinance",
            Self::PensionQuery          => "PensionQuery",
            Self::RemittanceQuery       => "RemittanceQuery",
            Self::InsuranceQuery        => "InsuranceQuery",
            Self::AccountingQuery       => "AccountingQuery",
            Self::WealthQuery           => "WealthQuery",
            Self::SaccoQuery            => "SaccoQuery",
            Self::BusinessQuery         => "BusinessQuery",
            Self::GeneralQuery          => "GeneralQuery",
            Self::DistressSignal        => "DistressSignal",
        }
    }

    pub fn requires_fee(&self) -> bool {
        matches!(self,
            Self::CheckTaxPaye |
            Self::CheckTaxTot  |
            Self::CheckTaxVat  |
            Self::CheckTaxNssf |
            Self::CheckTaxSha  |
            Self::CheckTaxHousingLevy |
            Self::CalculateLoanEmi    |
            Self::BuildBudget         |
            Self::CalculatePar        |
            Self::CashRunway
        )
    }

    pub fn from_str(s: &str) -> Self {
        match s {
            "CheckTaxPaye"          => Self::CheckTaxPaye,
            "CheckTaxTot"           => Self::CheckTaxTot,
            "CheckTaxVat"           => Self::CheckTaxVat,
            "CheckTaxNssf"          => Self::CheckTaxNssf,
            "CheckTaxSha"           => Self::CheckTaxSha,
            "CheckTaxHousingLevy"   => Self::CheckTaxHousingLevy,
            "CalculateLoanEmi"      => Self::CalculateLoanEmi,
            "BuildBudget"           => Self::BuildBudget,
            "CalculatePar"          => Self::CalculatePar,
            "CashRunway"            => Self::CashRunway,
            "CreditScore"           => Self::CreditScore,
            "MarketAnalysis"        => Self::MarketAnalysis,
            "LegalQuery"            => Self::LegalQuery,
            "RiskAssessment"        => Self::RiskAssessment,
            "IslamicFinance"        => Self::IslamicFinance,
            "PensionQuery"          => Self::PensionQuery,
            "RemittanceQuery"       => Self::RemittanceQuery,
            "InsuranceQuery"        => Self::InsuranceQuery,
            "AccountingQuery"       => Self::AccountingQuery,
            "WealthQuery"           => Self::WealthQuery,
            "SaccoQuery"            => Self::SaccoQuery,
            "BusinessQuery"         => Self::BusinessQuery,
            "DistressSignal"        => Self::DistressSignal,
            _                       => Self::GeneralQuery,
        }
    }
}
