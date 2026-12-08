#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct FeeCalculation {
    pub label: String,
    pub value: f64,
    pub unit: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct FeeResult {
    pub intent: String,
    pub is_complete: bool,
    pub answer: Option<String>,
    pub calculations: Vec<FeeCalculation>,
    pub formula_used: String,
    pub rate_version: u32,
    /// The statutory rule version the figures were computed under, e.g. "KE-2026-02-01" (set by
    /// `engine::execute` for complete results). The fact-handle renderer binds every figure to it.
    #[serde(default)]
    pub rule_version: Option<String>,
    /// The date the rule version was selected for (ISO, "2026-12-08"): the question's date.
    #[serde(default)]
    pub as_of: Option<String>,
}

impl FeeResult {
    pub fn needs_data(intent: &str, message: &str) -> Self {
        Self {
            intent:       intent.to_string(),
            is_complete:  false,
            answer:       Some(message.to_string()),
            calculations: Vec::new(),
            formula_used: "incomplete".to_string(),
            rate_version: 0,
            rule_version: None,
            as_of: None,
        }
    }

    pub fn incomplete(intent: &str) -> Self {
        Self {
            intent:       intent.to_string(),
            is_complete:  false,
            answer:       None,
            calculations: Vec::new(),
            formula_used: "incomplete".to_string(),
            rate_version: 0,
            rule_version: None,
            as_of: None,
        }
    }

    /// A platform-side failure (missing/misconfigured formula, malformed
    /// compute output) as opposed to `needs_data`, which signals a *user*
    /// input problem. Kept as a distinct constructor so callers/logs can
    /// tell the two apart even though the wire shape is identical today.
    pub fn internal_error(intent: &str, message: &str) -> Self {
        Self {
            intent:       intent.to_string(),
            is_complete:  false,
            answer:       Some(format!("Sorry, something went wrong computing this: {}", message)),
            calculations: Vec::new(),
            formula_used: "error".to_string(),
            rate_version: 0,
            rule_version: None,
            as_of: None,
        }
    }
}


#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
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

    // Track 1 Phase 2.9 — tool-backed intents (not FEE-computed; routed to
    // core::tools::executor::ToolExecutor in pipeline.rs instead of
    // fee::engine::execute). Kept in this enum because intent
    // classification is a single, unified step regardless of what handles
    // the result afterwards.
    InitiateMpesaPayment,
    CheckMpesaStatus,
    ScreenAmlKyc,
    RequestSaccoLoan,
    CheckBankBalance,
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
            Self::InitiateMpesaPayment  => "InitiateMpesaPayment",
            Self::CheckMpesaStatus      => "CheckMpesaStatus",
            Self::ScreenAmlKyc          => "ScreenAmlKyc",
            Self::RequestSaccoLoan      => "RequestSaccoLoan",
            Self::CheckBankBalance      => "CheckBankBalance",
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
            "InitiateMpesaPayment"  => Self::InitiateMpesaPayment,
            "CheckMpesaStatus"      => Self::CheckMpesaStatus,
            "ScreenAmlKyc"          => Self::ScreenAmlKyc,
            "RequestSaccoLoan"      => Self::RequestSaccoLoan,
            "CheckBankBalance"      => Self::CheckBankBalance,
            _                       => Self::GeneralQuery,
        }
    }

    /// Intents that resolve via a registered tool (core::tools::registry)
    /// rather than fee::engine — pipeline.rs branches on this the same way
    /// it already branches on `requires_fee()`.
    pub fn requires_tool(&self) -> bool {
        matches!(self,
            Self::InitiateMpesaPayment |
            Self::CheckMpesaStatus     |
            Self::ScreenAmlKyc         |
            Self::RequestSaccoLoan     |
            Self::CheckBankBalance
        )
    }

    /// Which registered tool_key handles this intent. Only meaningful when
    /// `requires_tool()` is true.
    pub fn tool_key(&self) -> Option<&'static str> {
        match self {
            Self::InitiateMpesaPayment => Some("payments.mpesa_stk_push"),
            Self::CheckMpesaStatus     => Some("payments.mpesa_status"),
            Self::ScreenAmlKyc         => Some("compliance.aml_screen"),
            Self::RequestSaccoLoan     => Some("sacco.loan_decision"),
            Self::CheckBankBalance     => Some("banking.open_banking_balance"),
            _ => None,
        }
    }
}
