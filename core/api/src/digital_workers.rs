// core/api/src/digital_workers.rs
//
// Track 2 Wave 3.21: Digital Workers — one persona built out fully as a
// template, per the backlog's own framing ("a thin persona layer over
// the same agent runtime/tool-binding/memory infra... not a second agent
// system"). `business/accountant` is the one built end-to-end here: a
// named scope (which tools it can call, restricting the live tool
// registry rather than exposing everything), a goal template it can
// kick off via Wave 2.13's Planning Engine, and a query endpoint that
// enforces the persona's tool allow-list via Wave 1.10's Policy Engine
// before handing off to the real pipeline. Once this shape is proven,
// fanning out to the other ~20 personas named in the backlog
// (bookkeeper, payroll_officer, finance_manager, ... ) is populating the
// same registry, not new architecture.
//
// Final Remediation Part 7 (2026-07-17): this persona registry and
// senti_control_centre/src/lib/roles.ts's ~215-role organizational
// catalog were confirmed to be two genuinely disconnected systems - no
// permission check gated which human role could invoke which persona.
// Closed here with `persona_allowed_roles`, checked against the real
// `user_roles` table (migrations/20250100000005_admin.sql - keyed by
// user_hash, matching Claims.sub directly; confirmed this table had
// zero readers anywhere in core/api/src before this). Per explicit user
// decision: the access rule is deliberately conservative, not an
// invented broader mapping - each persona is invocable only by the
// human role sharing its exact key, plus 'superadmin' as the universal
// override. Broadening this (e.g. letting 'finance_manager' invoke the
// 'accountant' persona) is a real product/security decision for a
// human to make explicitly, not something to infer here.

use axum::extract::{State, Path};
use axum::Json;
use serde::{Deserialize, Serialize};
use crate::{AppState, error::AppError, auth::Claims};
use crate::planning::{create_goal, CreateGoalPayload, GoalStepInput};

#[derive(Debug, Clone, Serialize)]
pub struct DigitalWorkerPersona {
    pub key:            String,
    pub display_name:   String,
    pub description:    String,
    pub allowed_tools:  Vec<String>,
    /// Named, pre-built goal templates this persona can kick off — each
    /// maps to an ordered list of (description, tool_name) pairs handed
    /// straight to the Planning Engine's create_goal.
    pub goal_templates: Vec<String>,
    /// Real access gate (Part 7): the real `user_roles.role` values
    /// (see migrations/20250100000005_admin.sql) allowed to invoke this
    /// persona via start_persona_goal. Conservative default: the
    /// persona's own key plus "superadmin" — see module header comment.
    pub persona_allowed_roles: Vec<String>,
}

fn persona_registry() -> Vec<DigitalWorkerPersona> {
    vec![
        DigitalWorkerPersona {
            key: "accountant".to_string(),
            display_name: "Digital Accountant".to_string(),
            description: "Handles journal entries, reconciliations, tax calculations, and standard financial reporting for a single tenant.".to_string(),
            allowed_tools: vec![
                "fee.vat_split".to_string(), "fee.paye".to_string(), "fee.tot".to_string(),
                "audit.duplicate_detect".to_string(), "audit.journal_risk".to_string(),
                "gen.excel_financial_model".to_string(), "gen.pdf_summary".to_string(),
                "superpack.domain_knowledge".to_string(),
            ],
            goal_templates: vec!["month_end_close".to_string()],
            persona_allowed_roles: vec!["accountant".to_string(), "superadmin".to_string()],
        },
        // business/ tier
        DigitalWorkerPersona {
            key: "bookkeeper".to_string(),
            display_name: "Digital Bookkeeper".to_string(),
            description: "Day-to-day transaction recording and periodic reconciliation — narrower and more frequent than the Accountant persona's month-end close.".to_string(),
            allowed_tools: vec![
                "fee.vat".to_string(), "fee.paye".to_string(), "fee.nssf".to_string(), "fee.sha".to_string(), "fee.housing_levy".to_string(),
                "audit.duplicate_detect".to_string(), "gen.excel_cashflow".to_string(), "gen.csv_export".to_string(),
            ],
            goal_templates: vec!["weekly_reconciliation".to_string()],
            persona_allowed_roles: vec!["bookkeeper".to_string(), "superadmin".to_string()],
        },
        DigitalWorkerPersona {
            key: "payroll_officer".to_string(),
            display_name: "Digital Payroll Officer".to_string(),
            description: "Runs the monthly payroll cycle: statutory deduction calculation, payslip generation, and the PAYE schedule for filing.".to_string(),
            allowed_tools: vec![
                "fee.paye".to_string(), "fee.nssf".to_string(), "fee.sha".to_string(), "fee.housing_levy".to_string(),
                "gen.excel_paye_schedule".to_string(), "gen.pdf_payslip".to_string(), "superpack.domain_knowledge".to_string(),
            ],
            goal_templates: vec!["monthly_payroll_run".to_string()],
            persona_allowed_roles: vec!["payroll_officer".to_string(), "superadmin".to_string()],
        },
        DigitalWorkerPersona {
            key: "compliance_officer".to_string(),
            display_name: "Digital Compliance Officer".to_string(),
            description: "Customer onboarding screening and ongoing AML pattern review for a single tenant's compliance function.".to_string(),
            allowed_tools: vec![
                "compliance.aml_screen".to_string(), "compliance.kyc_verify".to_string(),
                "audit.aml_pattern".to_string(), "superpack.domain_knowledge".to_string(),
            ],
            goal_templates: vec!["customer_onboarding_review".to_string()],
            persona_allowed_roles: vec!["compliance_officer".to_string(), "superadmin".to_string()],
        },
        // institutional/ tier
        DigitalWorkerPersona {
            key: "risk_officer".to_string(),
            display_name: "Digital Risk Officer".to_string(),
            description: "Quarterly prudential risk review for a regulated institution: capital, liquidity, and stress-test metrics in one pass.".to_string(),
            allowed_tools: vec![
                "bank.car".to_string(), "bank.lcr".to_string(), "bank.nsfr".to_string(),
                "bank.stress_test".to_string(), "bank.ifrs9_ecl".to_string(), "analytics.scenario_planner".to_string(),
            ],
            goal_templates: vec!["quarterly_risk_review".to_string()],
            persona_allowed_roles: vec!["risk_officer".to_string(), "superadmin".to_string()],
        },
        DigitalWorkerPersona {
            key: "aml_officer".to_string(),
            display_name: "Digital AML Officer".to_string(),
            description: "Prepares the evidence package for a Sentinel-flagged subject ahead of a Suspicious Activity Report filing decision.".to_string(),
            allowed_tools: vec![
                "compliance.aml_screen".to_string(), "audit.aml_pattern".to_string(),
                "audit.unexplained_wealth".to_string(), "superpack.domain_knowledge".to_string(),
            ],
            goal_templates: vec!["sar_investigation_prep".to_string()],
            persona_allowed_roles: vec!["aml_officer".to_string(), "superadmin".to_string()],
        },
        // personal/ tier
        DigitalWorkerPersona {
            key: "finance_assistant".to_string(),
            display_name: "Personal Finance Assistant".to_string(),
            description: "Individual budgeting, cash runway awareness, and simple spend-trend visibility for a personal-tier user.".to_string(),
            allowed_tools: vec![
                "fee.budget".to_string(), "fee.runway".to_string(),
                "analytics.kpi_calculator".to_string(), "gen.chart_trend".to_string(),
            ],
            goal_templates: vec!["personal_budget_review".to_string()],
            persona_allowed_roles: vec!["finance_assistant".to_string(), "superadmin".to_string()],
        },
        DigitalWorkerPersona {
            key: "budgeting".to_string(),
            display_name: "Personal Budgeting Assistant".to_string(),
            description: "Focused strictly on building and tracking a personal budget — narrower than finance_assistant's broader runway+trend view.".to_string(),
            allowed_tools: vec!["fee.budget".to_string(), "analytics.budget_variance".to_string(), "gen.excel_budget".to_string()],
            goal_templates: vec!["build_personal_budget".to_string()],
            persona_allowed_roles: vec!["budgeting".to_string(), "superadmin".to_string()],
        },
        DigitalWorkerPersona {
            key: "reminders".to_string(),
            display_name: "Personal Reminders Assistant".to_string(),
            description: "Periodic personal-finance check-in summaries — deliberately minimal tool scope since reminders are primarily a scheduling/notification concept, not a calculation one.".to_string(),
            allowed_tools: vec!["gen.pdf_summary".to_string()],
            goal_templates: vec!["periodic_checkin_summary".to_string()],
            persona_allowed_roles: vec!["reminders".to_string(), "superadmin".to_string()],
        },
        DigitalWorkerPersona {
            key: "planning".to_string(),
            display_name: "Personal Planning Assistant".to_string(),
            description: "Forward-looking personal financial planning: scenario comparison and goal tracking.".to_string(),
            allowed_tools: vec![
                "fee.budget".to_string(), "fee.runway".to_string(),
                "analytics.scenario_planner".to_string(), "analytics.kpi_calculator".to_string(),
            ],
            goal_templates: vec!["scenario_comparison".to_string()],
            persona_allowed_roles: vec!["planning".to_string(), "superadmin".to_string()],
        },
        DigitalWorkerPersona {
            key: "concierge".to_string(),
            display_name: "Personal Concierge".to_string(),
            description: "General-purpose personal assistant drawing on Superpack domain knowledge for everyday financial questions.".to_string(),
            allowed_tools: vec!["superpack.domain_knowledge".to_string(), "gen.pdf_summary".to_string(), "analytics.kpi_calculator".to_string()],
            goal_templates: vec!["general_inquiry_summary".to_string()],
            persona_allowed_roles: vec!["concierge".to_string(), "superadmin".to_string()],
        },
        // business/ tier (continued)
        DigitalWorkerPersona {
            key: "finance_manager".to_string(),
            display_name: "Digital Finance Manager".to_string(),
            description: "Broader than the Accountant persona — cashflow forecasting, profitability analysis, and budget variance across the whole business.".to_string(),
            allowed_tools: vec![
                "analytics.cashflow_forecast".to_string(), "analytics.profitability".to_string(), "analytics.budget_variance".to_string(),
                "gen.excel_financial_model".to_string(), "fee.vat".to_string(), "fee.paye".to_string(),
            ],
            goal_templates: vec!["monthly_finance_review".to_string()],
            persona_allowed_roles: vec!["finance_manager".to_string(), "superadmin".to_string()],
        },
        DigitalWorkerPersona {
            key: "procurement_officer".to_string(),
            display_name: "Digital Procurement Officer".to_string(),
            description: "Vendor invoice review and duplicate-payment detection ahead of procurement approval.".to_string(),
            allowed_tools: vec!["audit.duplicate_detect".to_string(), "gen.csv_export".to_string(), "superpack.domain_knowledge".to_string()],
            goal_templates: vec!["vendor_invoice_review".to_string()],
            persona_allowed_roles: vec!["procurement_officer".to_string(), "superadmin".to_string()],
        },
        DigitalWorkerPersona {
            key: "inventory_manager".to_string(),
            display_name: "Digital Inventory Manager".to_string(),
            description: "Inventory cost analysis and export for reconciliation against physical stock counts.".to_string(),
            allowed_tools: vec!["analytics.cost_analysis".to_string(), "gen.csv_export".to_string(), "superpack.domain_knowledge".to_string()],
            goal_templates: vec!["inventory_cost_review".to_string()],
            persona_allowed_roles: vec!["inventory_manager".to_string(), "superadmin".to_string()],
        },
        DigitalWorkerPersona {
            key: "sales_assistant".to_string(),
            display_name: "Digital Sales Assistant".to_string(),
            description: "Revenue breakdown and trend visualization to support a sales team's pipeline review.".to_string(),
            allowed_tools: vec!["analytics.revenue_breakdown".to_string(), "gen.chart_bar".to_string(), "gen.chart_trend".to_string(), "superpack.domain_knowledge".to_string()],
            goal_templates: vec!["sales_performance_review".to_string()],
            persona_allowed_roles: vec!["sales_assistant".to_string(), "superadmin".to_string()],
        },
        DigitalWorkerPersona {
            key: "operations_manager".to_string(),
            display_name: "Digital Operations Manager".to_string(),
            description: "Break-even and cost analysis with a consolidated BI dashboard for operational review.".to_string(),
            allowed_tools: vec!["analytics.breakeven".to_string(), "analytics.cost_analysis".to_string(), "gen.dashboard_bi".to_string()],
            goal_templates: vec!["operations_review".to_string()],
            persona_allowed_roles: vec!["operations_manager".to_string(), "superadmin".to_string()],
        },
        // institutional/ tier (continued)
        DigitalWorkerPersona {
            key: "fraud_analyst".to_string(),
            display_name: "Digital Fraud Analyst".to_string(),
            description: "Pattern-based fraud investigation: AML pattern analysis, Benford's Law screening, and unexplained-wealth checks.".to_string(),
            allowed_tools: vec!["audit.aml_pattern".to_string(), "audit.unexplained_wealth".to_string(), "audit.benfords_law".to_string(), "compliance.aml_screen".to_string()],
            goal_templates: vec!["fraud_investigation_prep".to_string()],
            persona_allowed_roles: vec!["fraud_analyst".to_string(), "superadmin".to_string()],
        },
        DigitalWorkerPersona {
            key: "auditor".to_string(),
            display_name: "Digital Auditor".to_string(),
            description: "Full internal-audit toolkit: duplicate detection, journal risk, ratio anomaly, sampling, and findings reporting.".to_string(),
            allowed_tools: vec![
                "audit.duplicate_detect".to_string(), "audit.journal_risk".to_string(), "audit.ratio_anomaly".to_string(),
                "audit.sampling_plan".to_string(), "audit.findings_report".to_string(), "audit.timeline_recon".to_string(),
                "audit.variance_analysis".to_string(), "audit.checklist_gen".to_string(),
            ],
            goal_templates: vec!["internal_audit_cycle".to_string()],
            persona_allowed_roles: vec!["auditor".to_string(), "superadmin".to_string()],
        },
        DigitalWorkerPersona {
            key: "regulator".to_string(),
            display_name: "Digital Regulatory Liaison".to_string(),
            description: "Prepares regulatory submission materials (e.g. CBK returns) for an institution — helps prepare for a regulator, is not itself a regulator.".to_string(),
            allowed_tools: vec!["bank.cbk_report".to_string(), "bank.car".to_string(), "bank.lcr".to_string(), "superpack.domain_knowledge".to_string()],
            goal_templates: vec!["regulatory_submission_prep".to_string()],
            persona_allowed_roles: vec!["regulator".to_string(), "superadmin".to_string()],
        },
        DigitalWorkerPersona {
            key: "treasury_officer".to_string(),
            display_name: "Digital Treasury Officer".to_string(),
            description: "ALCO-pack-style consolidated treasury review: NIM, yield on assets, cost-income, and FX exposure.".to_string(),
            allowed_tools: vec!["bank.alco_report".to_string(), "bank.nim".to_string(), "bank.yield_assets".to_string(), "bank.cost_income".to_string(), "fee.forex".to_string()],
            goal_templates: vec!["treasury_review".to_string()],
            persona_allowed_roles: vec!["treasury_officer".to_string(), "superadmin".to_string()],
        },
        DigitalWorkerPersona {
            key: "investment_officer".to_string(),
            display_name: "Digital Investment Officer".to_string(),
            description: "Scenario comparison and trend visualization to support investment allocation decisions.".to_string(),
            allowed_tools: vec!["analytics.scenario_planner".to_string(), "gen.chart_trend".to_string(), "superpack.domain_knowledge".to_string()],
            goal_templates: vec!["investment_scenario_review".to_string()],
            persona_allowed_roles: vec!["investment_officer".to_string(), "superadmin".to_string()],
        },
        DigitalWorkerPersona {
            key: "credit_officer".to_string(),
            display_name: "Digital Credit Officer".to_string(),
            description: "Loan EMI/PAR calculation and ratio-anomaly screening to support a credit decision.".to_string(),
            allowed_tools: vec!["fee.emi".to_string(), "fee.par".to_string(), "audit.ratio_anomaly".to_string(), "superpack.domain_knowledge".to_string()],
            goal_templates: vec!["credit_assessment".to_string()],
            persona_allowed_roles: vec!["credit_officer".to_string(), "superadmin".to_string()],
        },
        DigitalWorkerPersona {
            key: "portfolio_manager".to_string(),
            display_name: "Digital Portfolio Manager".to_string(),
            description: "Portfolio scenario analysis with a consolidated BI dashboard view.".to_string(),
            allowed_tools: vec!["analytics.scenario_planner".to_string(), "gen.chart_trend".to_string(), "gen.dashboard_bi".to_string()],
            goal_templates: vec!["portfolio_review".to_string()],
            persona_allowed_roles: vec!["portfolio_manager".to_string(), "superadmin".to_string()],
        },
        DigitalWorkerPersona {
            key: "executive_assistant".to_string(),
            display_name: "Digital Executive Assistant".to_string(),
            description: "Executive summary generation (PDF/PPTX) and KPI consolidation for leadership review.".to_string(),
            allowed_tools: vec!["gen.pdf_summary".to_string(), "gen.pptx_exec_summary".to_string(), "analytics.kpi_calculator".to_string()],
            goal_templates: vec!["executive_briefing_prep".to_string()],
            persona_allowed_roles: vec!["executive_assistant".to_string(), "superadmin".to_string()],
        },
    ]
}

fn goal_template_steps(template: &str) -> Option<Vec<GoalStepInput>> {
    match template {
        "month_end_close" => Some(vec![
            GoalStepInput { description: "Run duplicate-payment detection over the period's journal entries".to_string(), tool_name: Some("audit.duplicate_detect".to_string()), tool_params: None, depends_on: vec![] },
            GoalStepInput { description: "Score journal entries for anomaly risk".to_string(), tool_name: Some("audit.journal_risk".to_string()), tool_params: None, depends_on: vec![] },
            GoalStepInput { description: "Generate the period financial model".to_string(), tool_name: Some("gen.excel_financial_model".to_string()), tool_params: None, depends_on: vec![] },
            GoalStepInput { description: "Generate the summary PDF for review".to_string(), tool_name: Some("gen.pdf_summary".to_string()), tool_params: None, depends_on: vec![] },
        ]),
        "weekly_reconciliation" => Some(vec![
            GoalStepInput { description: "Run duplicate-payment detection over the week's transactions".to_string(), tool_name: Some("audit.duplicate_detect".to_string()), tool_params: None, depends_on: vec![] },
            GoalStepInput { description: "Export the reconciled cashflow to CSV".to_string(), tool_name: Some("gen.csv_export".to_string()), tool_params: None, depends_on: vec![] },
        ]),
        "monthly_payroll_run" => Some(vec![
            GoalStepInput { description: "Calculate PAYE for the payroll period".to_string(), tool_name: Some("fee.paye".to_string()), tool_params: None, depends_on: vec![] },
            GoalStepInput { description: "Calculate NSSF contributions".to_string(), tool_name: Some("fee.nssf".to_string()), tool_params: None, depends_on: vec![] },
            GoalStepInput { description: "Calculate SHIF contributions".to_string(), tool_name: Some("fee.sha".to_string()), tool_params: None, depends_on: vec![] },
            GoalStepInput { description: "Calculate Housing Levy".to_string(), tool_name: Some("fee.housing_levy".to_string()), tool_params: None, depends_on: vec![] },
            GoalStepInput { description: "Generate the PAYE filing schedule".to_string(), tool_name: Some("gen.excel_paye_schedule".to_string()), tool_params: None, depends_on: vec![] },
            GoalStepInput { description: "Generate payslips for the period".to_string(), tool_name: Some("gen.pdf_payslip".to_string()), tool_params: None, depends_on: vec![] },
        ]),
        "customer_onboarding_review" => Some(vec![
            GoalStepInput { description: "Run KYC verification on the new customer".to_string(), tool_name: Some("compliance.kyc_verify".to_string()), tool_params: None, depends_on: vec![] },
            GoalStepInput { description: "Screen the customer against AML watchlists".to_string(), tool_name: Some("compliance.aml_screen".to_string()), tool_params: None, depends_on: vec![] },
        ]),
        "quarterly_risk_review" => Some(vec![
            GoalStepInput { description: "Compute the capital adequacy ratio".to_string(), tool_name: Some("bank.car".to_string()), tool_params: None, depends_on: vec![] },
            GoalStepInput { description: "Compute the liquidity coverage ratio".to_string(), tool_name: Some("bank.lcr".to_string()), tool_params: None, depends_on: vec![] },
            GoalStepInput { description: "Compute the net stable funding ratio".to_string(), tool_name: Some("bank.nsfr".to_string()), tool_params: None, depends_on: vec![] },
            GoalStepInput { description: "Run the quarterly stress test".to_string(), tool_name: Some("bank.stress_test".to_string()), tool_params: None, depends_on: vec![] },
        ]),
        "sar_investigation_prep" => Some(vec![
            GoalStepInput { description: "Screen the subject against AML watchlists".to_string(), tool_name: Some("compliance.aml_screen".to_string()), tool_params: None, depends_on: vec![] },
            GoalStepInput { description: "Run AML pattern analysis over the subject's transaction history".to_string(), tool_name: Some("audit.aml_pattern".to_string()), tool_params: None, depends_on: vec![] },
            GoalStepInput { description: "Run an unexplained-wealth check against declared income".to_string(), tool_name: Some("audit.unexplained_wealth".to_string()), tool_params: None, depends_on: vec![] },
        ]),
        "personal_budget_review" => Some(vec![
            GoalStepInput { description: "Run the budget calculation for the period".to_string(), tool_name: Some("fee.budget".to_string()), tool_params: None, depends_on: vec![] },
            GoalStepInput { description: "Calculate cash runway at current spend rate".to_string(), tool_name: Some("fee.runway".to_string()), tool_params: None, depends_on: vec![] },
            GoalStepInput { description: "Generate a spend-trend chart".to_string(), tool_name: Some("gen.chart_trend".to_string()), tool_params: None, depends_on: vec![] },
        ]),
        "build_personal_budget" => Some(vec![
            GoalStepInput { description: "Build the budget".to_string(), tool_name: Some("fee.budget".to_string()), tool_params: None, depends_on: vec![] },
            GoalStepInput { description: "Check variance against the prior period's budget".to_string(), tool_name: Some("analytics.budget_variance".to_string()), tool_params: None, depends_on: vec![] },
            GoalStepInput { description: "Export the budget to Excel".to_string(), tool_name: Some("gen.excel_budget".to_string()), tool_params: None, depends_on: vec![] },
        ]),
        "periodic_checkin_summary" => Some(vec![
            GoalStepInput { description: "Generate a periodic check-in summary".to_string(), tool_name: Some("gen.pdf_summary".to_string()), tool_params: None, depends_on: vec![] },
        ]),
        "scenario_comparison" => Some(vec![
            GoalStepInput { description: "Run the budget calculation".to_string(), tool_name: Some("fee.budget".to_string()), tool_params: None, depends_on: vec![] },
            GoalStepInput { description: "Compare scenarios".to_string(), tool_name: Some("analytics.scenario_planner".to_string()), tool_params: None, depends_on: vec![] },
        ]),
        "general_inquiry_summary" => Some(vec![
            GoalStepInput { description: "Look up relevant domain knowledge".to_string(), tool_name: Some("superpack.domain_knowledge".to_string()), tool_params: None, depends_on: vec![] },
            GoalStepInput { description: "Summarize the finding".to_string(), tool_name: Some("gen.pdf_summary".to_string()), tool_params: None, depends_on: vec![] },
        ]),
        "monthly_finance_review" => Some(vec![
            GoalStepInput { description: "Forecast cashflow for the period".to_string(), tool_name: Some("analytics.cashflow_forecast".to_string()), tool_params: None, depends_on: vec![] },
            GoalStepInput { description: "Analyze profitability".to_string(), tool_name: Some("analytics.profitability".to_string()), tool_params: None, depends_on: vec![] },
            GoalStepInput { description: "Check budget variance".to_string(), tool_name: Some("analytics.budget_variance".to_string()), tool_params: None, depends_on: vec![] },
            GoalStepInput { description: "Generate the financial model".to_string(), tool_name: Some("gen.excel_financial_model".to_string()), tool_params: None, depends_on: vec![] },
        ]),
        "vendor_invoice_review" => Some(vec![
            GoalStepInput { description: "Run duplicate-payment detection over vendor invoices".to_string(), tool_name: Some("audit.duplicate_detect".to_string()), tool_params: None, depends_on: vec![] },
            GoalStepInput { description: "Export the review results".to_string(), tool_name: Some("gen.csv_export".to_string()), tool_params: None, depends_on: vec![] },
        ]),
        "inventory_cost_review" => Some(vec![
            GoalStepInput { description: "Run inventory cost analysis".to_string(), tool_name: Some("analytics.cost_analysis".to_string()), tool_params: None, depends_on: vec![] },
            GoalStepInput { description: "Export for reconciliation".to_string(), tool_name: Some("gen.csv_export".to_string()), tool_params: None, depends_on: vec![] },
        ]),
        "sales_performance_review" => Some(vec![
            GoalStepInput { description: "Break down revenue by segment".to_string(), tool_name: Some("analytics.revenue_breakdown".to_string()), tool_params: None, depends_on: vec![] },
            GoalStepInput { description: "Chart the revenue trend".to_string(), tool_name: Some("gen.chart_trend".to_string()), tool_params: None, depends_on: vec![] },
        ]),
        "operations_review" => Some(vec![
            GoalStepInput { description: "Calculate the break-even point".to_string(), tool_name: Some("analytics.breakeven".to_string()), tool_params: None, depends_on: vec![] },
            GoalStepInput { description: "Run cost analysis".to_string(), tool_name: Some("analytics.cost_analysis".to_string()), tool_params: None, depends_on: vec![] },
            GoalStepInput { description: "Build the consolidated BI dashboard".to_string(), tool_name: Some("gen.dashboard_bi".to_string()), tool_params: None, depends_on: vec![] },
        ]),
        "fraud_investigation_prep" => Some(vec![
            GoalStepInput { description: "Run AML pattern analysis".to_string(), tool_name: Some("audit.aml_pattern".to_string()), tool_params: None, depends_on: vec![] },
            GoalStepInput { description: "Run an unexplained-wealth check".to_string(), tool_name: Some("audit.unexplained_wealth".to_string()), tool_params: None, depends_on: vec![] },
            GoalStepInput { description: "Run Benford's Law screening".to_string(), tool_name: Some("audit.benfords_law".to_string()), tool_params: None, depends_on: vec![] },
        ]),
        "internal_audit_cycle" => Some(vec![
            GoalStepInput { description: "Build the audit sampling plan".to_string(), tool_name: Some("audit.sampling_plan".to_string()), tool_params: None, depends_on: vec![] },
            GoalStepInput { description: "Run duplicate-payment detection".to_string(), tool_name: Some("audit.duplicate_detect".to_string()), tool_params: None, depends_on: vec![] },
            GoalStepInput { description: "Score journal entry risk".to_string(), tool_name: Some("audit.journal_risk".to_string()), tool_params: None, depends_on: vec![] },
            GoalStepInput { description: "Run ratio anomaly detection".to_string(), tool_name: Some("audit.ratio_anomaly".to_string()), tool_params: None, depends_on: vec![] },
            GoalStepInput { description: "Generate the audit findings report".to_string(), tool_name: Some("audit.findings_report".to_string()), tool_params: None, depends_on: vec![] },
        ]),
        "regulatory_submission_prep" => Some(vec![
            GoalStepInput { description: "Compute the capital adequacy ratio".to_string(), tool_name: Some("bank.car".to_string()), tool_params: None, depends_on: vec![] },
            GoalStepInput { description: "Compute the liquidity coverage ratio".to_string(), tool_name: Some("bank.lcr".to_string()), tool_params: None, depends_on: vec![] },
            GoalStepInput { description: "Generate the CBK report".to_string(), tool_name: Some("bank.cbk_report".to_string()), tool_params: None, depends_on: vec![] },
        ]),
        "treasury_review" => Some(vec![
            GoalStepInput { description: "Generate the ALCO report".to_string(), tool_name: Some("bank.alco_report".to_string()), tool_params: None, depends_on: vec![] },
            GoalStepInput { description: "Compute net interest margin".to_string(), tool_name: Some("bank.nim".to_string()), tool_params: None, depends_on: vec![] },
            GoalStepInput { description: "Compute yield on assets".to_string(), tool_name: Some("bank.yield_assets".to_string()), tool_params: None, depends_on: vec![] },
        ]),
        "investment_scenario_review" => Some(vec![
            GoalStepInput { description: "Compare investment scenarios".to_string(), tool_name: Some("analytics.scenario_planner".to_string()), tool_params: None, depends_on: vec![] },
            GoalStepInput { description: "Chart the trend".to_string(), tool_name: Some("gen.chart_trend".to_string()), tool_params: None, depends_on: vec![] },
        ]),
        "credit_assessment" => Some(vec![
            GoalStepInput { description: "Calculate the loan EMI".to_string(), tool_name: Some("fee.emi".to_string()), tool_params: None, depends_on: vec![] },
            GoalStepInput { description: "Calculate portfolio-at-risk".to_string(), tool_name: Some("fee.par".to_string()), tool_params: None, depends_on: vec![] },
            GoalStepInput { description: "Screen for ratio anomalies".to_string(), tool_name: Some("audit.ratio_anomaly".to_string()), tool_params: None, depends_on: vec![] },
        ]),
        "portfolio_review" => Some(vec![
            GoalStepInput { description: "Run portfolio scenario analysis".to_string(), tool_name: Some("analytics.scenario_planner".to_string()), tool_params: None, depends_on: vec![] },
            GoalStepInput { description: "Build the consolidated dashboard".to_string(), tool_name: Some("gen.dashboard_bi".to_string()), tool_params: None, depends_on: vec![] },
        ]),
        "executive_briefing_prep" => Some(vec![
            GoalStepInput { description: "Consolidate KPIs".to_string(), tool_name: Some("analytics.kpi_calculator".to_string()), tool_params: None, depends_on: vec![] },
            GoalStepInput { description: "Generate the executive PDF summary".to_string(), tool_name: Some("gen.pdf_summary".to_string()), tool_params: None, depends_on: vec![] },
            GoalStepInput { description: "Generate the executive PPTX summary".to_string(), tool_name: Some("gen.pptx_exec_summary".to_string()), tool_params: None, depends_on: vec![] },
        ]),
        _ => None,
    }
}

pub async fn list_personas() -> Json<Vec<DigitalWorkerPersona>> {
    Json(persona_registry())
}

pub async fn get_persona(Path(key): Path<String>) -> Result<Json<DigitalWorkerPersona>, AppError> {
    persona_registry().into_iter().find(|p| p.key == key)
        .map(Json)
        .ok_or_else(|| AppError::NotFound(format!("No digital worker persona named '{}'", key)))
}

#[derive(Debug, Deserialize)]
pub struct StartPersonaGoalPayload {
    pub goal_template: String,
}

/// Real, shared implementation behind both the HTTP handler
/// (start_persona_goal, below) and the Part 6 scheduler
/// (scheduled_goals.rs), which has no live JWT to extract a `Claims`
/// from — it constructs one from the persisted `scheduled_goals` row's
/// own `tenant_id`/`created_by` instead. Same access-gate/tool-scope
/// enforcement either way; a scheduled goal is never allowed to bypass
/// the checks a live request would go through.
pub async fn start_persona_goal_internal(
    state: AppState,
    claims: Claims,
    key: &str,
    goal_template: &str,
) -> Result<serde_json::Value, AppError> {
    let persona = persona_registry().into_iter().find(|p| p.key == key)
        .ok_or_else(|| AppError::NotFound(format!("No digital worker persona named '{}'", key)))?;

    // Part 7 real access gate: the caller must hold one of this persona's
    // allowed real user_roles.role grants (tenant-scoped, matching the
    // real table's own PRIMARY KEY shape). A caller with zero matching
    // roles is refused before anything is planned or executed.
    let tenant_id = claims.tenant_id.clone().unwrap_or_else(|| "personal".to_string());
    let granted_roles: Vec<String> = sqlx::query_scalar!(
        r#"SELECT role FROM user_roles WHERE user_hash = $1 AND (tenant_id = $2 OR tenant_id = '')"#,
        claims.sub, tenant_id,
    )
    .fetch_all(&state.pg)
    .await
    .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

    let has_access = granted_roles.iter().any(|r| persona.persona_allowed_roles.contains(r));
    if !has_access {
        return Err(AppError::Validation(format!(
            "Persona '{}' requires one of these roles: {:?} — caller has: {:?}",
            key, persona.persona_allowed_roles, granted_roles
        )));
    }

    if !persona.goal_templates.iter().any(|t| t == goal_template) {
        return Err(AppError::Validation(format!(
            "Persona '{}' has no goal template '{}'. Available: {:?}",
            key, goal_template, persona.goal_templates
        )));
    }

    let steps = goal_template_steps(goal_template)
        .ok_or_else(|| AppError::Internal(format!("Goal template '{}' is registered but has no step definition", goal_template)))?;

    // Enforce the persona's tool allow-list before handing off — a
    // persona should never be able to kick off a goal step calling a
    // tool outside its declared scope, even via a template that (through
    // a future bug) named one.
    for step in &steps {
        if let Some(tool_name) = &step.tool_name {
            if !persona.allowed_tools.contains(tool_name) {
                return Err(AppError::Internal(format!(
                    "Goal template '{}' references tool '{}' outside persona '{}''s allowed scope — refusing to start",
                    goal_template, tool_name, key
                )));
            }
        }
    }

    let result = create_goal(
        State(state),
        claims,
        Json(CreateGoalPayload {
            description: format!("{}: {}", persona.display_name, goal_template),
            steps,
            parent_goal_id: None,
        }),
    ).await?;

    Ok(serde_json::to_value(result.0).unwrap_or_default())
}

/// Kick off one of a persona's pre-built goal templates via the Planning
/// Engine (Wave 2.13) — this is the "thin persona layer over the same
/// ... tool-binding" the backlog asks for: the persona doesn't have its
/// own execution engine, it just knows which named goal template to
/// start and which tools it's allowed to touch.
pub async fn start_persona_goal(
    State(state): State<AppState>,
    claims: Claims,
    Path(key): Path<String>,
    Json(payload): Json<StartPersonaGoalPayload>,
) -> Result<Json<serde_json::Value>, AppError> {
    let result = start_persona_goal_internal(state, claims, &key, &payload.goal_template).await?;
    Ok(Json(result))
}
