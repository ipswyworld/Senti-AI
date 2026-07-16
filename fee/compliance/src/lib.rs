//! # Regulatory Compliance & Threshold Checking
//!
//! Contains capital adequacy checkers, compliance scoring models, and threshold checkers
//! for Basel III standards, Central Bank of Kenya (CBK) guidelines, and SASRA SACCO guidelines.
//!
//! Designed to be fully deterministic, error-safe, and does not panic or unwrap.

use serde::{Serialize, Deserialize};
use std::error::Error;
use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum ComplianceError {
    GreaterThanZeroRequired { field: String },
    NonNegativeRequired { field: String },
    DivisionByZero { field: String },
}

impl fmt::Display for ComplianceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::GreaterThanZeroRequired { field } => write!(f, "Value must be greater than zero: {}", field),
            Self::NonNegativeRequired { field } => write!(f, "Value must be non-negative: {}", field),
            Self::DivisionByZero { field } => write!(f, "Division by zero when calculating ratio for {}", field),
        }
    }
}

impl Error for ComplianceError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ComplianceStatus {
    Compliant,
    Breached,
    Warning, // Close to breach (within predefined buffer)
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ComplianceCheck {
    pub metric_name: String,
    pub actual_value_pct: f64,
    pub required_threshold_pct: f64,
    pub status: ComplianceStatus,
    pub notes: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ComplianceReport {
    pub regulatory_framework: String,
    pub checks: Vec<ComplianceCheck>,
    pub overall_score: f64, // Percentage of checks passed (0.0 to 100.0)
    pub total_passed: usize,
    pub total_failed: usize,
    pub is_fully_compliant: bool,
}

// Helper to round value to 2 decimal places
fn round_2(val: f64) -> f64 {
    (val * 100.0).round() / 100.0
}

// ────────────────────────────────────────────────────────
// 1. Basel III Banking Capital Adequacy
// ────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Basel3Metrics {
    pub cet1_capital: f64,
    pub tier_1_capital: f64,
    pub tier_2_capital: f64,
    pub rwa: f64, // Risk Weighted Assets
    pub total_exposure: f64, // For leverage ratio
    pub hqla: f64, // High Quality Liquid Assets
    pub net_outflows_30d: f64, // Net cash outflows over 30 days
    pub asf: f64, // Available Stable Funding
    pub rsf: f64, // Required Stable Funding
}

impl Basel3Metrics {
    pub fn validate(&self) -> Result<(), ComplianceError> {
        if self.cet1_capital < 0.0 { return Err(ComplianceError::NonNegativeRequired { field: "cet1_capital".to_string() }); }
        if self.tier_1_capital < 0.0 { return Err(ComplianceError::NonNegativeRequired { field: "tier_1_capital".to_string() }); }
        if self.tier_2_capital < 0.0 { return Err(ComplianceError::NonNegativeRequired { field: "tier_2_capital".to_string() }); }
        if self.rwa <= 0.0 { return Err(ComplianceError::GreaterThanZeroRequired { field: "rwa".to_string() }); }
        if self.total_exposure <= 0.0 { return Err(ComplianceError::GreaterThanZeroRequired { field: "total_exposure".to_string() }); }
        if self.hqla < 0.0 { return Err(ComplianceError::NonNegativeRequired { field: "hqla".to_string() }); }
        if self.net_outflows_30d <= 0.0 { return Err(ComplianceError::GreaterThanZeroRequired { field: "net_outflows_30d".to_string() }); }
        if self.asf < 0.0 { return Err(ComplianceError::NonNegativeRequired { field: "asf".to_string() }); }
        if self.rsf <= 0.0 { return Err(ComplianceError::GreaterThanZeroRequired { field: "rsf".to_string() }); }
        Ok(())
    }
}

/// Checks Basel III compliance metrics.
pub fn check_basel3(metrics: &Basel3Metrics) -> Result<ComplianceReport, ComplianceError> {
    metrics.validate()?;

    let mut checks = Vec::new();

    // CET1 Ratio: Threshold >= 4.5%, Warning if < 5.5% (includes Capital Conservation Buffer buffer region)
    let cet1_ratio = (metrics.cet1_capital / metrics.rwa) * 100.0;
    let cet1_status = if cet1_ratio < 4.5 {
        ComplianceStatus::Breached
    } else if cet1_ratio < 5.5 {
        ComplianceStatus::Warning
    } else {
        ComplianceStatus::Compliant
    };
    checks.push(ComplianceCheck {
        metric_name: "CET1 Capital Ratio".to_string(),
        actual_value_pct: round_2(cet1_ratio),
        required_threshold_pct: 4.5,
        status: cet1_status,
        notes: "Basel III minimum CET1 capital requirement".to_string(),
    });

    // Tier 1 Capital Ratio: Threshold >= 6.0%, Warning if < 7.0%
    let tier1_ratio = (metrics.tier_1_capital / metrics.rwa) * 100.0;
    let tier1_status = if tier1_ratio < 6.0 {
        ComplianceStatus::Breached
    } else if tier1_ratio < 7.0 {
        ComplianceStatus::Warning
    } else {
        ComplianceStatus::Compliant
    };
    checks.push(ComplianceCheck {
        metric_name: "Tier 1 Capital Ratio".to_string(),
        actual_value_pct: round_2(tier1_ratio),
        required_threshold_pct: 6.0,
        status: tier1_status,
        notes: "Basel III minimum Tier 1 capital requirement".to_string(),
    });

    // Total Capital Adequacy Ratio (CAR): Threshold >= 8.0%, Warning if < 9.5%
    let total_capital = metrics.tier_1_capital + metrics.tier_2_capital;
    let car = (total_capital / metrics.rwa) * 100.0;
    let car_status = if car < 8.0 {
        ComplianceStatus::Breached
    } else if car < 9.5 {
        ComplianceStatus::Warning
    } else {
        ComplianceStatus::Compliant
    };
    checks.push(ComplianceCheck {
        metric_name: "Total Capital Adequacy Ratio (CAR)".to_string(),
        actual_value_pct: round_2(car),
        required_threshold_pct: 8.0,
        status: car_status,
        notes: "Basel III minimum Total Capital adequacy ratio".to_string(),
    });

    // Leverage Ratio: Threshold >= 3.0%, Warning if < 3.5%
    let leverage_ratio = (metrics.tier_1_capital / metrics.total_exposure) * 100.0;
    let leverage_status = if leverage_ratio < 3.0 {
        ComplianceStatus::Breached
    } else if leverage_ratio < 3.5 {
        ComplianceStatus::Warning
    } else {
        ComplianceStatus::Compliant
    };
    checks.push(ComplianceCheck {
        metric_name: "Tier 1 Leverage Ratio".to_string(),
        actual_value_pct: round_2(leverage_ratio),
        required_threshold_pct: 3.0,
        status: leverage_status,
        notes: "Basel III non-risk-based leverage ratio".to_string(),
    });

    // Liquidity Coverage Ratio (LCR): Threshold >= 100.0%, Warning if < 110.0%
    let lcr = (metrics.hqla / metrics.net_outflows_30d) * 100.0;
    let lcr_status = if lcr < 100.0 {
        ComplianceStatus::Breached
    } else if lcr < 110.0 {
        ComplianceStatus::Warning
    } else {
        ComplianceStatus::Compliant
    };
    checks.push(ComplianceCheck {
        metric_name: "Liquidity Coverage Ratio (LCR)".to_string(),
        actual_value_pct: round_2(lcr),
        required_threshold_pct: 100.0,
        status: lcr_status,
        notes: "High Quality Liquid Assets to 30-day net outflows".to_string(),
    });

    // Net Stable Funding Ratio (NSFR): Threshold >= 100.0%, Warning if < 110.0%
    let nsfr = (metrics.asf / metrics.rsf) * 100.0;
    let nsfr_status = if nsfr < 100.0 {
        ComplianceStatus::Breached
    } else if nsfr < 110.0 {
        ComplianceStatus::Warning
    } else {
        ComplianceStatus::Compliant
    };
    checks.push(ComplianceCheck {
        metric_name: "Net Stable Funding Ratio (NSFR)".to_string(),
        actual_value_pct: round_2(nsfr),
        required_threshold_pct: 100.0,
        status: nsfr_status,
        notes: "Available Stable Funding to Required Stable Funding".to_string(),
    });

    Ok(generate_report("Basel III Regulatory Framework".to_string(), checks))
}

// ────────────────────────────────────────────────────────
// 2. Central Bank of Kenya (CBK) Prudential Requirements
// ────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CbkBankingMetrics {
    pub core_capital: f64,
    pub total_capital: f64,
    pub rwa: f64,
    pub total_deposits: f64,
    pub liquid_assets: f64,
    pub statutory_liabilities: f64, // Deposits + other short-term liabilities used for liquidity ratio
}

impl CbkBankingMetrics {
    pub fn validate(&self) -> Result<(), ComplianceError> {
        if self.core_capital < 0.0 { return Err(ComplianceError::NonNegativeRequired { field: "core_capital".to_string() }); }
        if self.total_capital < 0.0 { return Err(ComplianceError::NonNegativeRequired { field: "total_capital".to_string() }); }
        if self.rwa <= 0.0 { return Err(ComplianceError::GreaterThanZeroRequired { field: "rwa".to_string() }); }
        if self.total_deposits <= 0.0 { return Err(ComplianceError::GreaterThanZeroRequired { field: "total_deposits".to_string() }); }
        if self.liquid_assets < 0.0 { return Err(ComplianceError::NonNegativeRequired { field: "liquid_assets".to_string() }); }
        if self.statutory_liabilities <= 0.0 { return Err(ComplianceError::GreaterThanZeroRequired { field: "statutory_liabilities".to_string() }); }
        Ok(())
    }
}

/// Checks Central Bank of Kenya (CBK) prudential guidelines compliance.
pub fn check_cbk(metrics: &CbkBankingMetrics) -> Result<ComplianceReport, ComplianceError> {
    metrics.validate()?;

    let mut checks = Vec::new();

    // Core Capital to Risk Weighted Assets (RWA): Threshold >= 10.5% (includes CBK buffer), Warning if < 11.5%
    let core_to_rwa = (metrics.core_capital / metrics.rwa) * 100.0;
    let core_to_rwa_status = if core_to_rwa < 10.5 {
        ComplianceStatus::Breached
    } else if core_to_rwa < 11.5 {
        ComplianceStatus::Warning
    } else {
        ComplianceStatus::Compliant
    };
    checks.push(ComplianceCheck {
        metric_name: "Core Capital to Risk Weighted Assets".to_string(),
        actual_value_pct: round_2(core_to_rwa),
        required_threshold_pct: 10.5,
        status: core_to_rwa_status,
        notes: "CBK minimum Core Capital to risk assets ratio".to_string(),
    });

    // Total Capital to Risk Weighted Assets (RWA): Threshold >= 14.5% (includes CBK buffer), Warning if < 15.5%
    let total_to_rwa = (metrics.total_capital / metrics.rwa) * 100.0;
    let total_to_rwa_status = if total_to_rwa < 14.5 {
        ComplianceStatus::Breached
    } else if total_to_rwa < 15.5 {
        ComplianceStatus::Warning
    } else {
        ComplianceStatus::Compliant
    };
    checks.push(ComplianceCheck {
        metric_name: "Total Capital to Risk Weighted Assets".to_string(),
        actual_value_pct: round_2(total_to_rwa),
        required_threshold_pct: 14.5,
        status: total_to_rwa_status,
        notes: "CBK minimum Total Capital adequacy ratio".to_string(),
    });

    // Core Capital to Total Deposits: Threshold >= 8.0%, Warning if < 9.0%
    let core_to_deposits = (metrics.core_capital / metrics.total_deposits) * 100.0;
    let core_to_deposits_status = if core_to_deposits < 8.0 {
        ComplianceStatus::Breached
    } else if core_to_deposits < 9.0 {
        ComplianceStatus::Warning
    } else {
        ComplianceStatus::Compliant
    };
    checks.push(ComplianceCheck {
        metric_name: "Core Capital to Total Deposits".to_string(),
        actual_value_pct: round_2(core_to_deposits),
        required_threshold_pct: 8.0,
        status: core_to_deposits_status,
        notes: "CBK gearing ratio based on deposits".to_string(),
    });

    // Liquidity Ratio: Threshold >= 20.0%, Warning if < 22.0%
    let liquidity_ratio = (metrics.liquid_assets / metrics.statutory_liabilities) * 100.0;
    let liquidity_status = if liquidity_ratio < 20.0 {
        ComplianceStatus::Breached
    } else if liquidity_ratio < 22.0 {
        ComplianceStatus::Warning
    } else {
        ComplianceStatus::Compliant
    };
    checks.push(ComplianceCheck {
        metric_name: "Statutory Liquidity Ratio".to_string(),
        actual_value_pct: round_2(liquidity_ratio),
        required_threshold_pct: 20.0,
        status: liquidity_status,
        notes: "CBK minimum liquid assets to demand liabilities".to_string(),
    });

    Ok(generate_report("CBK Prudential Guidelines".to_string(), checks))
}

// ────────────────────────────────────────────────────────
// 3. SASRA SACCO Prudential Requirements (Kenya)
// ────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SasraSaccoMetrics {
    pub core_capital: f64,
    pub institutional_capital: f64,
    pub total_assets: f64,
    pub total_deposits: f64,
    pub liquid_assets: f64,
    pub short_term_liabilities: f64,
}

impl SasraSaccoMetrics {
    pub fn validate(&self) -> Result<(), ComplianceError> {
        if self.core_capital < 0.0 { return Err(ComplianceError::NonNegativeRequired { field: "core_capital".to_string() }); }
        if self.institutional_capital < 0.0 { return Err(ComplianceError::NonNegativeRequired { field: "institutional_capital".to_string() }); }
        if self.total_assets <= 0.0 { return Err(ComplianceError::GreaterThanZeroRequired { field: "total_assets".to_string() }); }
        if self.total_deposits <= 0.0 { return Err(ComplianceError::GreaterThanZeroRequired { field: "total_deposits".to_string() }); }
        if self.liquid_assets < 0.0 { return Err(ComplianceError::NonNegativeRequired { field: "liquid_assets".to_string() }); }
        if self.short_term_liabilities <= 0.0 { return Err(ComplianceError::GreaterThanZeroRequired { field: "short_term_liabilities".to_string() }); }
        Ok(())
    }
}

/// Checks SASRA compliance guidelines for SACCOs in Kenya.
pub fn check_sasra(metrics: &SasraSaccoMetrics) -> Result<ComplianceReport, ComplianceError> {
    metrics.validate()?;

    let mut checks = Vec::new();

    // Core Capital to Total Assets: Threshold >= 10.0%, Warning if < 11.0%
    let core_to_assets = (metrics.core_capital / metrics.total_assets) * 100.0;
    let core_to_assets_status = if core_to_assets < 10.0 {
        ComplianceStatus::Breached
    } else if core_to_assets < 11.0 {
        ComplianceStatus::Warning
    } else {
        ComplianceStatus::Compliant
    };
    checks.push(ComplianceCheck {
        metric_name: "Core Capital to Total Assets".to_string(),
        actual_value_pct: round_2(core_to_assets),
        required_threshold_pct: 10.0,
        status: core_to_assets_status,
        notes: "SASRA minimum Core Capital to Assets leverage ratio".to_string(),
    });

    // Core Capital to Subscribed Deposits: Threshold >= 8.0%, Warning if < 9.0%
    let core_to_deposits = (metrics.core_capital / metrics.total_deposits) * 100.0;
    let core_to_deposits_status = if core_to_deposits < 8.0 {
        ComplianceStatus::Breached
    } else if core_to_deposits < 9.0 {
        ComplianceStatus::Warning
    } else {
        ComplianceStatus::Compliant
    };
    checks.push(ComplianceCheck {
        metric_name: "Core Capital to Subscribed Deposits".to_string(),
        actual_value_pct: round_2(core_to_deposits),
        required_threshold_pct: 8.0,
        status: core_to_deposits_status,
        notes: "SASRA minimum Core Capital to Deposits gearing ratio".to_string(),
    });

    // Institutional Capital to Total Assets: Threshold >= 8.0%, Warning if < 9.0%
    let inst_to_assets = (metrics.institutional_capital / metrics.total_assets) * 100.0;
    let inst_to_assets_status = if inst_to_assets < 8.0 {
        ComplianceStatus::Breached
    } else if inst_to_assets < 9.0 {
        ComplianceStatus::Warning
    } else {
        ComplianceStatus::Compliant
    };
    checks.push(ComplianceCheck {
        metric_name: "Institutional Capital to Total Assets".to_string(),
        actual_value_pct: round_2(inst_to_assets),
        required_threshold_pct: 8.0,
        status: inst_to_assets_status,
        notes: "SASRA minimum Institutional Capital to Assets ratio".to_string(),
    });

    // Liquidity Ratio (Liquid Assets to Short Term Liabilities): Threshold >= 15.0%, Warning if < 17.0%
    let liquidity_ratio = (metrics.liquid_assets / metrics.short_term_liabilities) * 100.0;
    let liquidity_status = if liquidity_ratio < 15.0 {
        ComplianceStatus::Breached
    } else if liquidity_ratio < 17.0 {
        ComplianceStatus::Warning
    } else {
        ComplianceStatus::Compliant
    };
    checks.push(ComplianceCheck {
        metric_name: "Sacco Liquidity Ratio".to_string(),
        actual_value_pct: round_2(liquidity_ratio),
        required_threshold_pct: 15.0,
        status: liquidity_status,
        notes: "SASRA minimum liquid assets to short-term savings/deposits".to_string(),
    });

    Ok(generate_report("SASRA Sacco Prudential Guidelines".to_string(), checks))
}

// ────────────────────────────────────────────────────────
// 4. Utility Report Generator
// ────────────────────────────────────────────────────────

fn generate_report(regulatory_framework: String, checks: Vec<ComplianceCheck>) -> ComplianceReport {
    let mut total_passed = 0;
    let mut total_failed = 0;
    let mut is_fully_compliant = true;

    for check in &checks {
        match check.status {
            ComplianceStatus::Compliant | ComplianceStatus::Warning => {
                total_passed += 1;
            }
            ComplianceStatus::Breached => {
                total_failed += 1;
                is_fully_compliant = false;
            }
        }
    }

    let overall_score = if checks.is_empty() {
        100.0
    } else {
        round_2((total_passed as f64 / checks.len() as f64) * 100.0)
    };

    ComplianceReport {
        regulatory_framework,
        checks,
        overall_score,
        total_passed,
        total_failed,
        is_fully_compliant,
    }
}

#[cfg(test)]
mod tests {
    // Test code - .unwrap() on a known-good fixture is standard and acceptable here.
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn test_basel3_compliant() {
        let metrics = Basel3Metrics {
            cet1_capital: 60.0,
            tier_1_capital: 80.0,
            tier_2_capital: 20.0,
            rwa: 1000.0,
            total_exposure: 2000.0,
            hqla: 120.0,
            net_outflows_30d: 100.0,
            asf: 115.0,
            rsf: 100.0,
        };
        let report = check_basel3(&metrics).unwrap();
        assert!(report.is_fully_compliant);
        assert_eq!(report.overall_score, 100.0);
        assert_eq!(report.total_passed, 6);
        assert_eq!(report.total_failed, 0);
    }

    #[test]
    fn test_basel3_breached() {
        let metrics = Basel3Metrics {
            cet1_capital: 40.0, // 4.0% - breached (threshold 4.5%)
            tier_1_capital: 50.0, // 5.0% - breached (threshold 6%)
            tier_2_capital: 20.0,
            rwa: 1000.0,
            total_exposure: 2000.0,
            hqla: 80.0, // 80% - breached (threshold 100%)
            net_outflows_30d: 100.0,
            asf: 115.0,
            rsf: 100.0,
        };
        let report = check_basel3(&metrics).unwrap();
        assert!(!report.is_fully_compliant);
        assert_eq!(report.total_failed, 3);
        assert_eq!(report.total_passed, 3);
    }

    #[test]
    fn test_cbk_warning() {
        let metrics = CbkBankingMetrics {
            core_capital: 110.0, // 11% core to RWA - warning (threshold 10.5% but buffer warning region < 11.5%)
            total_capital: 150.0,
            rwa: 1000.0,
            total_deposits: 1000.0,
            liquid_assets: 250.0,
            statutory_liabilities: 1000.0,
        };
        let report = check_cbk(&metrics).unwrap();
        assert!(report.is_fully_compliant); // Warning counts as passed compliance-wise but flags a warning status
        assert_eq!(report.checks[0].status, ComplianceStatus::Warning);
    }
}
