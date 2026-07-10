use std::collections::HashMap;
use once_cell::sync::Lazy;
use uuid::Uuid;
use super::schema::*;

/// Global tool registry.
/// All tools registered here. Rust is the authority.
pub struct ToolRegistry {
    tools: HashMap<String, ToolDef>,
}

#[derive(Clone, Debug)]
pub struct ToolDef {
    pub schema:   ToolSchema,
    pub executor: ExecutorKind,
}

#[derive(Clone, Debug)]
pub enum ExecutorKind {
    /// Pure Rust — FEE or computation
    Rust,
    /// Python worker — complex ML/generation
    Python { worker_port: u16, endpoint: String },
    /// Agent chain — sequences other tools
    Agent { steps: Vec<String> },
    /// External MCP server tool call
    Mcp { connection_id: Uuid, server_url: String, access_token: Option<String> },
}

pub static TOOL_REGISTRY: Lazy<ToolRegistry> = Lazy::new(|| {
    ToolRegistry::build()
});

impl Default for ToolRegistry {
    fn default() -> Self {
        ToolRegistry::build()
    }
}

impl ToolRegistry {
    pub fn register_mcp_tool(&mut self, mcp_tool: crate::mcp_client::loader::McpTool) {
        let name = mcp_tool.tool_name.clone();
        self.tools.insert(name.clone(), ToolDef {
            schema: ToolSchema {
                name,
                version:          "2.0.0".to_string(),
                category:         ToolCategory::FinancialExecution,
                institution_pack: Some(InstitutionPack::Core),
                description:      mcp_tool.description.clone(),
                inputs:           Vec::new(),
                outputs:          Vec::new(),
                side_effects:     SideEffect::External,
                creates_file:     None,
                latency_budget:   30_000,
                requires_tier:    UserTierRequired::Any,
            },
            executor: ExecutorKind::Mcp {
                connection_id: mcp_tool.connection_id,
                server_url:    mcp_tool.server_url.clone(),
                access_token:  mcp_tool.access_token.clone(),
            },
        });
    }

    fn build() -> Self {
        let mut tools = HashMap::new();

        // ── CORE FINANCIAL EXECUTION (Rust/FEE) ─────────────
        Self::register_fee_tools(&mut tools);
        // ── ANALYTICS (Python port 8300) ─────────────────────
        Self::register_analytics_tools(&mut tools);
        // ── GENERATORS (Python port 8301) ────────────────────
        Self::register_generator_tools(&mut tools);
        // ── KNOWLEDGE (Python port 8302) ─────────────────────
        Self::register_knowledge_tools(&mut tools);
        // ── DOCUMENT (Python port 8303) ──────────────────────
        Self::register_document_tools(&mut tools);
        // ── INSTITUTION PACKS ────────────────────────────────
        Self::register_banking_pack(&mut tools);
        Self::register_insurance_pack(&mut tools);
        Self::register_sacco_pack(&mut tools);
        Self::register_audit_pack(&mut tools);
        // ── PAYMENTS (Rust — M-Pesa Daraja) ──────────────────
        Self::register_payment_tools(&mut tools);
        // ── COMPLIANCE (Rust — AML/KYC) ───────────────────────
        Self::register_compliance_tools(&mut tools);
        // ── OPEN BANKING (Python port 8317 — bank_import service) ──
        Self::register_open_banking_tools(&mut tools);
        // ── AGENTS ───────────────────────────────────────────
        Self::register_agents(&mut tools);
        // ── PLATFORM / TEAM (Rust — Track 2 #58, internal-ops agents) ──
        Self::register_platform_tools(&mut tools);
        Self::register_team_tools(&mut tools);

        ToolRegistry { tools }
    }

    /// Track 2 [Backend] #58: the 54 agents/platform/**/*.toml agents'
    /// real tool bindings - dispatch bodies in platform_ops.rs. Shares
    /// one schema shape across all of them (Analytics category,
    /// Institutional tier - the closest existing fits for "internal
    /// operational tooling", since ToolCategory/UserTierRequired have
    /// no dedicated Internal/Staff variant to add without rippling into
    /// ToolValidator's other match sites) rather than inventing 21
    /// bespoke schemas for what are fundamentally homogeneous
    /// introspection/state-mutation tools.
    fn register_platform_tools(tools: &mut HashMap<String, ToolDef>) {
        let platform = vec![
            ("platform.health_report",          "Real-time HealthMetrics snapshot (agents/runtime)"),
            ("platform.queue_status",            "Real per-priority queue depth (7 queue types)"),
            ("platform.pool_stats",               "Real fleet agent-pool borrow/return stats for a role"),
            ("platform.fleet_dispatch_check",      "Real fleet dispatch decision dry-run (assign/queue/reject)"),
            ("platform.cost_metrics",               "Real per-agent token cost + latency tracking"),
            ("platform.recovery_decide",             "Real deterministic recovery-action decision for a failure type"),
            ("platform.lifecycle_transition",         "Real per-agent lifecycle state machine transition"),
            ("platform.mission_plan",                  "Real mission goal decomposition into a task/resource/duration plan"),
            ("platform.swarm_registry",                 "Real swarm register/lookup/remove against an in-memory registry"),
            ("platform.consensus_elect_leader",          "Real term-based majority-vote leader election"),
            ("platform.consensus_quorum_vote",            "Real quorum-based proposal voting"),
            ("platform.blackboard_read",                   "Real optimistic-concurrency shared-state read"),
            ("platform.blackboard_write",                   "Real optimistic-concurrency shared-state write (CAS)"),
            ("platform.distributed_lock",                    "Real distributed mutual-exclusion lock acquire/release/status"),
            ("platform.circuit_breaker",                      "Real three-state (closed/open/half-open) circuit breaker per service"),
            ("platform.agent_registry_lookup",                 "Real lookup against the loaded 404-agent TOML catalog"),
            ("platform.tool_catalog",                           "Real lookup/listing against this very TOOL_REGISTRY"),
        ];
        for (name, desc) in platform {
            tools.insert(name.to_string(), ToolDef {
                schema: ToolSchema {
                    name: name.to_string(), version: "1.0.0".to_string(),
                    category: ToolCategory::Analytics, institution_pack: Some(InstitutionPack::Core),
                    description: desc.to_string(), inputs: Vec::new(), outputs: Vec::new(),
                    side_effects: SideEffect::WritesMemory, creates_file: None,
                    latency_budget: 2_000, requires_tier: UserTierRequired::Institutional,
                },
                executor: ExecutorKind::Rust,
            });
        }
    }

    /// Track 2 [Backend] #58: the 56 agents/team/**/*.toml agents' real
    /// tool bindings - dispatch bodies in team_ops.rs.
    fn register_team_tools(tools: &mut HashMap<String, ToolDef>) {
        let team = vec![
            ("team.dataset_stats",              "Real read of the ML training pipeline's dataset_stats.json"),
            ("team.prompt_catalog",               "Real listing of the 41 real system-prompt files"),
            ("team.code_review_checklist",         "Real per-language code review checklist"),
            ("team.release_notes_draft",            "Real commit-message categorization into Added/Fixed/Changed"),
            ("team.infra_service_lookup",             "Real docker-compose.yml service definition lookup"),
            ("team.marketplace_pack_validate",         "Real pack_common manifest validation"),
            ("team.marketplace_pack_events",            "Real pack_events lifecycle history for a pack"),
            ("team.feature_prioritize",                  "Real RICE-score feature prioritization"),
            ("team.feedback_categorize",                  "Real keyword-bucket feedback categorization"),
            ("team.architecture_insight",                  "Real excerpt of graphify's own GRAPH_REPORT.md"),
            ("team.tech_debt_score",                        "Real weighted tech-debt scoring formula"),
        ];
        for (name, desc) in team {
            tools.insert(name.to_string(), ToolDef {
                schema: ToolSchema {
                    name: name.to_string(), version: "1.0.0".to_string(),
                    category: ToolCategory::Analytics, institution_pack: Some(InstitutionPack::Core),
                    description: desc.to_string(), inputs: Vec::new(), outputs: Vec::new(),
                    side_effects: SideEffect::ReadOnly, creates_file: None,
                    latency_budget: 2_000, requires_tier: UserTierRequired::Institutional,
                },
                executor: ExecutorKind::Rust,
            });
        }
    }

    pub fn get(&self, name: &str) -> Option<&ToolDef> {
        self.tools.get(name)
    }

    pub fn list_for_pack(&self, pack: &InstitutionPack) -> Vec<&ToolDef> {
        self.tools.values().filter(|t| {
            t.schema.institution_pack.as_ref()
                .map(|p| p == pack || p == &InstitutionPack::Core)
                .unwrap_or(true)
        }).collect()
    }

    pub fn list_by_category(&self, cat: &ToolCategory) -> Vec<&ToolDef> {
        self.tools.values()
            .filter(|t| &t.schema.category == cat)
            .collect()
    }

    fn register_fee_tools(tools: &mut HashMap<String, ToolDef>) {
        let fee_tools = vec![
            ("fee.paye",          "PAYE Calculator",       "Calculate Kenya PAYE, NSSF, SHA, Housing Levy"),
            ("fee.emi",           "Loan EMI Calculator",   "Reducing balance EMI for any loan"),
            ("fee.tot",           "TOT Calculator",        "Turnover tax 3%"),
            ("fee.vat",           "VAT Calculator",        "VAT 16% exclusive/inclusive"),
            ("fee.budget",        "Budget Builder",        "Monthly income vs expenses"),
            ("fee.par",           "PAR Calculator",        "Portfolio at risk + SASRA compliance"),
            ("fee.nssf",          "NSSF Calculator",       "NSSF employee + employer contribution"),
            ("fee.sha",           "SHA Calculator",        "Social health insurance 2.75%"),
            ("fee.housing_levy",  "Housing Levy",          "Affordable housing deduction 1.5%"),
            ("fee.runway",        "Cash Runway",           "Monte Carlo burn rate simulation"),
            ("fee.vat_split",     "VAT Split",             "Split inclusive amount into ex-VAT + VAT"),
            ("fee.forex",         "Forex Conversion",      "Convert currencies to KES at CBK rates"),
            ("fee.chama_split",   "Chama Debt Minimizer",  "Minimize transfers in group debt"),
        ];

        for (name, _label, desc) in fee_tools {
            tools.insert(name.to_string(), ToolDef {
                schema: ToolSchema {
                    name:             name.to_string(),
                    version:          "2.0.0".to_string(),
                    category:         ToolCategory::FinancialExecution,
                    institution_pack: Some(InstitutionPack::Core),
                    description:      desc.to_string(),
                    inputs:           Vec::new(),
                    outputs:          Vec::new(),
                    side_effects:     SideEffect::ReadOnly,
                    creates_file:     None,
                    latency_budget:   100,
                    requires_tier:    UserTierRequired::Any,
                },
                executor: ExecutorKind::Rust,
            });
        }
    }

    fn register_analytics_tools(tools: &mut HashMap<String, ToolDef>) {
        let analytics = vec![
            // General analytics
            ("analytics.revenue_breakdown",   "Revenue Breakdown",     InstitutionPack::Core,    8300, "/analytics/revenue"),
            ("analytics.cost_analysis",       "Cost Analysis",          InstitutionPack::Core,    8300, "/analytics/cost"),
            ("analytics.kpi_calculator",      "KPI Calculator",         InstitutionPack::Core,    8300, "/analytics/kpi"),
            ("analytics.cashflow_forecast",   "Cash Flow Forecast",     InstitutionPack::Core,    8300, "/analytics/cashflow"),
            ("analytics.breakeven",           "Break-even Analysis",    InstitutionPack::Core,    8300, "/analytics/breakeven"),
            ("analytics.scenario_planner",    "Scenario Planner",       InstitutionPack::Core,    8300, "/analytics/scenarios"),
            ("analytics.budget_variance",     "Budget vs Actual",       InstitutionPack::Corporate, 8300, "/analytics/variance"),
            ("analytics.profitability",       "Profitability Ratios",   InstitutionPack::Corporate, 8300, "/analytics/profitability"),
            ("analytics.formula",             "Formula Calculator",     InstitutionPack::Core,    8300, "/analytics/formula"),
        ];

        for (name, label, pack, port, endpoint) in analytics {
            tools.insert(name.to_string(), ToolDef {
                schema: ToolSchema {
                    name:             name.to_string(),
                    version:          "2.0.0".to_string(),
                    category:         ToolCategory::Analytics,
                    institution_pack: Some(pack),
                    description:      label.to_string(),
                    inputs:           Vec::new(),
                    outputs:          Vec::new(),
                    side_effects:     SideEffect::ReadOnly,
                    creates_file:     None,
                    latency_budget:   5000,
                    requires_tier:    UserTierRequired::Business,
                },
                executor: ExecutorKind::Python {
                    worker_port: port,
                    endpoint:    endpoint.to_string(),
                },
            });
        }
    }

    fn register_generator_tools(tools: &mut HashMap<String, ToolDef>) {
        let generators = vec![
            ("gen.excel_loan_schedule",  "Loan Amortization Excel",   FileFormat::Excel,      "/gen/excel/loan_schedule"),
            ("gen.excel_paye_schedule",  "PAYE Schedule Excel",        FileFormat::Excel,      "/gen/excel/paye"),
            ("gen.excel_budget",         "Budget Excel Template",      FileFormat::Excel,      "/gen/excel/budget"),
            ("gen.excel_par_report",     "PAR Report Excel",           FileFormat::Excel,      "/gen/excel/par"),
            ("gen.excel_financial_model","Financial Model Excel",       FileFormat::Excel,      "/gen/excel/model"),
            ("gen.excel_cashflow",       "Cash Flow Excel",            FileFormat::Excel,      "/gen/excel/cashflow"),
            ("gen.word_report",          "Word Report Generator",      FileFormat::Word,       "/gen/word/report"),
            ("gen.word_letter",          "Letter/Memo Generator",      FileFormat::Word,       "/gen/word/letter"),
            ("gen.word_audit_report",    "Audit Report Word",          FileFormat::Word,       "/gen/word/audit"),
            ("gen.pdf_summary",          "PDF Summary Report",         FileFormat::Pdf,        "/gen/pdf/summary"),
            ("gen.pdf_payslip",          "Payslip PDF",                FileFormat::Pdf,        "/gen/pdf/payslip"),
            ("gen.pdf_offer_letter",     "Loan Offer Letter PDF",      FileFormat::Pdf,        "/gen/pdf/offer"),
            ("gen.pptx_exec_summary",    "Executive Summary PPTX",     FileFormat::PowerPoint, "/gen/pptx/exec"),
            ("gen.pptx_board_pack",      "Board Pack PPTX",            FileFormat::PowerPoint, "/gen/pptx/board"),
            ("gen.chart_trend",          "Trend Line Chart",           FileFormat::Chart,      "/gen/chart/trend"),
            ("gen.chart_bar",            "Bar Chart",                  FileFormat::Chart,      "/gen/chart/bar"),
            ("gen.chart_pie",            "Pie Chart",                  FileFormat::Chart,      "/gen/chart/pie"),
            ("gen.dashboard_bi",         "BI Dashboard HTML",          FileFormat::Dashboard,  "/gen/dashboard/bi"),
            ("gen.csv_export",           "Data Export CSV",            FileFormat::Csv,        "/gen/csv/export"),
        ];

        for (name, label, fmt, endpoint) in generators {
            tools.insert(name.to_string(), ToolDef {
                schema: ToolSchema {
                    name:             name.to_string(),
                    version:          "2.0.0".to_string(),
                    category:         ToolCategory::Generator,
                    institution_pack: Some(InstitutionPack::Core),
                    description:      label.to_string(),
                    inputs:           Vec::new(),
                    outputs:          Vec::new(),
                    side_effects:     SideEffect::CreatesFile,
                    creates_file:     Some(FileOutput { format: fmt, description: label.to_string() }),
                    latency_budget:   15_000,
                    requires_tier:    UserTierRequired::Business,
                },
                executor: ExecutorKind::Python {
                    worker_port: 8301,
                    endpoint:    endpoint.to_string(),
                },
            });
        }
    }

    fn register_document_tools(tools: &mut HashMap<String, ToolDef>) {
        let documents = vec![
            ("doc.ocr",      "OCR Text Extractor",       "/doc/ocr"),
            ("doc.invoice",  "Invoice PDF Parser",       "/doc/invoice"),
            ("doc.contract", "Contract Clause Extractor", "/doc/contract"),
        ];

        for (name, label, endpoint) in documents {
            tools.insert(name.to_string(), ToolDef {
                schema: ToolSchema {
                    name:             name.to_string(),
                    version:          "2.0.0".to_string(),
                    category:         ToolCategory::Document,
                    institution_pack: Some(InstitutionPack::Core),
                    description:      label.to_string(),
                    inputs:           Vec::new(),
                    outputs:          Vec::new(),
                    side_effects:     SideEffect::ReadOnly,
                    creates_file:     None,
                    latency_budget:   10_000,
                    requires_tier:    UserTierRequired::Any,
                },
                executor: ExecutorKind::Python {
                    worker_port: 8303,
                    endpoint:    endpoint.to_string(),
                },
            });
        }
    }

    fn register_banking_pack(tools: &mut HashMap<String, ToolDef>) {
        let banking = vec![
            ("bank.car",         "Capital Adequacy Ratio (CAR)",        "/bank/car"),
            ("bank.lcr",         "Liquidity Coverage Ratio (LCR)",      "/bank/lcr"),
            ("bank.nsfr",        "Net Stable Funding Ratio (NSFR)",     "/bank/nsfr"),
            ("bank.nim",         "Net Interest Margin (NIM)",           "/bank/nim"),
            ("bank.roe",         "Return on Equity (ROE)",              "/bank/roe"),
            ("bank.npl_ratio",   "NPL Ratio Calculator",                "/bank/npl"),
            ("bank.ifrs9_ecl",   "IFRS 9 Expected Credit Loss",         "/bank/ecl"),
            ("bank.alco_report", "ALCO Dashboard Generator",           "/bank/alco"),
            ("bank.basel3",      "Basel III Compliance Checker",        "/bank/basel3"),
            ("bank.stress_test", "Stress Test Scenario Runner",         "/bank/stress"),
            ("bank.cost_income", "Cost-to-Income Ratio",                "/bank/cost_income"),
            ("bank.yield_assets","Yield on Assets",                      "/bank/yield"),
            ("bank.cbk_report",  "CBK Regulatory Return Generator",     "/bank/cbk_report"),
        ];

        for (name, label, endpoint) in banking {
            tools.insert(name.to_string(), ToolDef {
                schema: ToolSchema {
                    name:             name.to_string(),
                    version:          "2.0.0".to_string(),
                    category:         ToolCategory::Analytics,
                    institution_pack: Some(InstitutionPack::Banking),
                    description:      label.to_string(),
                    inputs:           Vec::new(),
                    outputs:          Vec::new(),
                    side_effects:     SideEffect::ReadOnly,
                    creates_file:     None,
                    latency_budget:   10_000,
                    requires_tier:    UserTierRequired::Institutional,
                },
                executor: ExecutorKind::Python {
                    worker_port: 8304,
                    endpoint:    endpoint.to_string(),
                },
            });
        }
    }

    fn register_insurance_pack(tools: &mut HashMap<String, ToolDef>) {
        let insurance = vec![
            ("ins.combined_ratio",   "Combined Ratio",             "/ins/combined_ratio"),
            ("ins.loss_ratio",       "Loss Ratio",                 "/ins/loss_ratio"),
            ("ins.expense_ratio",    "Expense Ratio",              "/ins/expense_ratio"),
            ("ins.solvency_margin",  "Solvency Margin (IRA)",      "/ins/solvency"),
            ("ins.premium_calc",     "Premium Rate Calculator",    "/ins/premium"),
            ("ins.claims_triangle",  "Claims Development Triangle","/ins/claims_triangle"),
            ("ins.reinsurance",      "Reinsurance Premium Calc",   "/ins/reinsurance"),
            ("ins.mortality_table",  "Mortality Table Lookup",     "/ins/mortality"),
            ("ins.life_valuation",   "Life Policy Valuation",      "/ins/life_val"),
            ("ins.ira_return",       "IRA Regulatory Return",      "/ins/ira_return"),
        ];

        for (name, label, endpoint) in insurance {
            tools.insert(name.to_string(), ToolDef {
                schema: ToolSchema {
                    name:             name.to_string(),
                    version:          "2.0.0".to_string(),
                    category:         ToolCategory::Analytics,
                    institution_pack: Some(InstitutionPack::Insurance),
                    description:      label.to_string(),
                    inputs:           Vec::new(),
                    outputs:          Vec::new(),
                    side_effects:     SideEffect::ReadOnly,
                    creates_file:     None,
                    latency_budget:   10_000,
                    requires_tier:    UserTierRequired::Institutional,
                },
                executor: ExecutorKind::Python {
                    worker_port: 8305,
                    endpoint:    endpoint.to_string(),
                },
            });
        }
    }

    fn register_sacco_pack(tools: &mut HashMap<String, ToolDef>) {
        let sacco = vec![
            ("sacco.par_analysis",       "PAR Deep Analysis",          "/sacco/par_full"),
            ("sacco.member_loan_book",   "Member Loan Book Report",    "/sacco/loan_book"),
            ("sacco.dividend_calc",      "Dividend Calculator",        "/sacco/dividend"),
            ("sacco.sasra_return",       "SASRA Annual Return",        "/sacco/sasra_return"),
            ("sacco.liquidity_ratio",    "Liquidity Ratio",            "/sacco/liquidity"),
            ("sacco.capital_ratio",      "Capital to Asset Ratio",     "/sacco/capital"),
            ("sacco.agm_report",         "AGM Financial Report",       "/sacco/agm"),
            ("sacco.member_statement",   "Member Account Statement",   "/sacco/statement"),
            ("sacco.delinquency_report", "Delinquency Aging Report",   "/sacco/delinquency"),
            ("sacco.collection_eff",     "Collection Efficiency",      "/sacco/collection"),
        ];

        for (name, label, endpoint) in sacco {
            tools.insert(name.to_string(), ToolDef {
                schema: ToolSchema {
                    name:             name.to_string(),
                    version:          "2.0.0".to_string(),
                    category:         ToolCategory::Analytics,
                    institution_pack: Some(InstitutionPack::Sacco),
                    description:      label.to_string(),
                    inputs:           Vec::new(),
                    outputs:          Vec::new(),
                    side_effects:     SideEffect::ReadOnly,
                    creates_file:     None,
                    latency_budget:   8_000,
                    requires_tier:    UserTierRequired::Business,
                },
                executor: ExecutorKind::Python {
                    worker_port: 8306,
                    endpoint:    endpoint.to_string(),
                },
            });
        }
    }

    fn register_audit_pack(tools: &mut HashMap<String, ToolDef>) {
        let audit = vec![
            ("audit.benfords_law",      "Benford's Law Analyzer",       "/audit/benfords"),
            ("audit.duplicate_detect",  "Duplicate Payment Detector",   "/audit/duplicates"),
            ("audit.journal_risk",      "Journal Entry Risk Scorer",    "/audit/journal_risk"),
            ("audit.variance_analysis", "Variance Analyzer",            "/audit/variance"),
            ("audit.timeline_recon",    "Transaction Timeline",         "/audit/timeline"),
            ("audit.sampling_plan",     "Audit Sampling Plan",          "/audit/sampling"),
            ("audit.checklist_gen",     "Audit Checklist Generator",    "/audit/checklist"),
            ("audit.findings_report",   "Audit Findings Report",        "/audit/findings"),
            ("audit.aml_pattern",       "AML Pattern Scanner",          "/audit/aml"),
            ("audit.unexplained_wealth","Unexplained Wealth Analysis",  "/audit/wealth_check"),
            ("audit.ratio_anomaly",     "Financial Ratio Anomaly",      "/audit/ratio_anomaly"),
        ];

        for (name, label, endpoint) in audit {
            tools.insert(name.to_string(), ToolDef {
                schema: ToolSchema {
                    name:             name.to_string(),
                    version:          "2.0.0".to_string(),
                    category:         ToolCategory::Analytics,
                    institution_pack: Some(InstitutionPack::Audit),
                    description:      label.to_string(),
                    inputs:           Vec::new(),
                    outputs:          Vec::new(),
                    side_effects:     SideEffect::ReadOnly,
                    creates_file:     None,
                    latency_budget:   15_000,
                    requires_tier:    UserTierRequired::Institutional,
                },
                executor: ExecutorKind::Python {
                    worker_port: 8307,
                    endpoint:    endpoint.to_string(),
                },
            });
        }
    }

    fn register_payment_tools(tools: &mut HashMap<String, ToolDef>) {
        tools.insert("payments.mpesa_stk_push".to_string(), ToolDef {
            schema: ToolSchema {
                name:             "payments.mpesa_stk_push".to_string(),
                version:          "1.0.0".to_string(),
                category:         ToolCategory::FinancialExecution,
                institution_pack: Some(InstitutionPack::Core),
                description:      "Initiate an M-Pesa STK push (Safaricom Daraja) for customer-initiated payment".to_string(),
                inputs:           Vec::new(),
                outputs:          Vec::new(),
                side_effects:     SideEffect::External,
                creates_file:     None,
                latency_budget:   20_000, // Daraja round-trip is slow; the customer confirms on their phone
                requires_tier:    UserTierRequired::Any,
            },
            executor: ExecutorKind::Rust,
        });

        tools.insert("payments.mpesa_status".to_string(), ToolDef {
            schema: ToolSchema {
                name:             "payments.mpesa_status".to_string(),
                version:          "1.0.0".to_string(),
                category:         ToolCategory::FinancialExecution,
                institution_pack: Some(InstitutionPack::Core),
                description:      "Check the status of a previously-initiated M-Pesa transaction".to_string(),
                inputs:           Vec::new(),
                outputs:          Vec::new(),
                side_effects:     SideEffect::ReadOnly,
                creates_file:     None,
                latency_budget:   10_000,
                requires_tier:    UserTierRequired::Any,
            },
            executor: ExecutorKind::Rust,
        });
    }

    fn register_compliance_tools(tools: &mut HashMap<String, ToolDef>) {
        tools.insert("compliance.aml_screen".to_string(), ToolDef {
            schema: ToolSchema {
                name:             "compliance.aml_screen".to_string(),
                version:          "1.0.0".to_string(),
                category:         ToolCategory::FinancialExecution,
                institution_pack: Some(InstitutionPack::Core),
                description:      "Screen a customer name against internal sanctions/PEP/adverse-media watchlists".to_string(),
                inputs:           Vec::new(),
                outputs:          Vec::new(),
                side_effects:     SideEffect::WritesMemory, // records a watchlist_entries row on a hit
                creates_file:     None,
                latency_budget:   5_000,
                requires_tier:    UserTierRequired::Any,
            },
            executor: ExecutorKind::Rust,
        });

        tools.insert("compliance.kyc_verify".to_string(), ToolDef {
            schema: ToolSchema {
                name:             "compliance.kyc_verify".to_string(),
                version:          "1.0.0".to_string(),
                category:         ToolCategory::FinancialExecution,
                institution_pack: Some(InstitutionPack::Core),
                description:      "Verify a customer's KYC document set is present and verified in the evidence vault".to_string(),
                inputs:           Vec::new(),
                outputs:          Vec::new(),
                side_effects:     SideEffect::ReadOnly,
                creates_file:     None,
                latency_budget:   5_000,
                requires_tier:    UserTierRequired::Any,
            },
            executor: ExecutorKind::Rust,
        });

        tools.insert("sacco.loan_decision".to_string(), ToolDef {
            schema: ToolSchema {
                name:             "sacco.loan_decision".to_string(),
                version:          "1.0.0".to_string(),
                category:         ToolCategory::FinancialExecution,
                institution_pack: Some(InstitutionPack::Sacco),
                description:      "Approve/refer/decline a SACCO loan application based on debt-to-income ratio".to_string(),
                inputs:           Vec::new(),
                outputs:          Vec::new(),
                side_effects:     SideEffect::ReadOnly,
                creates_file:     None,
                latency_budget:   500,
                requires_tier:    UserTierRequired::Business,
            },
            executor: ExecutorKind::Rust,
        });
    }

    /// Live multi-bank open-banking connectivity (Equity JENGA, KCB Buni —
    /// connectors/ml_integrations/bank_connector.py's BankConnector
    /// implementations), served by the `bank_import` Python worker on
    /// port 8317 (models/senti_ml/bank_import/main.py). Distinct from
    /// `bank.*` (register_banking_pack, port 8304 — institutional
    /// regulatory ratio calculators, not live bank API access) to avoid
    /// name collision and to keep "call a real bank's API" separate from
    /// "compute a ratio from figures you already have".
    fn register_open_banking_tools(tools: &mut HashMap<String, ToolDef>) {
        tools.insert("banking.open_banking_balance".to_string(), ToolDef {
            schema: ToolSchema {
                name:             "banking.open_banking_balance".to_string(),
                version:          "1.0.0".to_string(),
                category:         ToolCategory::FinancialExecution,
                institution_pack: Some(InstitutionPack::Core),
                description:      "Get a customer's live account balance from a connected bank (Equity JENGA, KCB Buni)".to_string(),
                inputs:           Vec::new(),
                outputs:          Vec::new(),
                side_effects:     SideEffect::ReadOnly,
                creates_file:     None,
                latency_budget:   10_000,
                requires_tier:    UserTierRequired::Any,
            },
            executor: ExecutorKind::Python {
                worker_port: 8317,
                endpoint:    "/open-banking/v2/balance".to_string(),
            },
        });

        tools.insert("banking.open_banking_transactions".to_string(), ToolDef {
            schema: ToolSchema {
                name:             "banking.open_banking_transactions".to_string(),
                version:          "1.0.0".to_string(),
                category:         ToolCategory::FinancialExecution,
                institution_pack: Some(InstitutionPack::Core),
                description:      "Get a customer's transaction history from a connected bank (Equity JENGA, KCB Buni)".to_string(),
                inputs:           Vec::new(),
                outputs:          Vec::new(),
                side_effects:     SideEffect::ReadOnly,
                creates_file:     None,
                latency_budget:   12_000,
                requires_tier:    UserTierRequired::Any,
            },
            executor: ExecutorKind::Python {
                worker_port: 8317,
                endpoint:    "/open-banking/v2/transactions".to_string(),
            },
        });
    }

    fn register_knowledge_tools(tools: &mut HashMap<String, ToolDef>) {
        let knowledge = vec![
            ("know.regulation_lookup",  "Kenya Law Regulation Lookup", "/know/regulation"),
            ("know.tax_rate_lookup",    "Kenya Tax Rate Lookup",       "/know/tax_rate"),
            ("know.cbk_circular",       "CBK Circular Search",         "/know/cbk_circular"),
            ("know.sasra_guideline",    "SASRA Guideline Search",      "/know/sasra"),
            ("know.rag_search",         "Finance Document RAG",        "/know/rag"),
            ("know.kag_query",          "Knowledge Graph Query",       "/know/kag"),
            ("know.precedent_lookup",   "Tax Appeal Precedent",        "/know/precedent"),
            // Track 2 Wave 3.17: Superpacks first slice — real knowledge
            // base content for taxation/banking/lending/compliance/
            // accounting, backed by the knowledge_worker service this
            // pass also created (models/senti_ml/knowledge_worker/main.py,
            // port 8302 — previously nothing listened there at all despite
            // every other tool in this list already pointing at it).
            ("superpack.domain_knowledge", "Superpack Domain Knowledge Lookup", "/know/domain_lookup"),
        ];

        for (name, label, endpoint) in knowledge {
            tools.insert(name.to_string(), ToolDef {
                schema: ToolSchema {
                    name:             name.to_string(),
                    version:          "2.0.0".to_string(),
                    category:         ToolCategory::Knowledge,
                    institution_pack: Some(InstitutionPack::Core),
                    description:      label.to_string(),
                    inputs:           Vec::new(),
                    outputs:          Vec::new(),
                    side_effects:     SideEffect::ReadOnly,
                    creates_file:     None,
                    latency_budget:   10_000,
                    requires_tier:    UserTierRequired::Any,
                },
                executor: ExecutorKind::Python {
                    worker_port: 8302,
                    endpoint:    endpoint.to_string(),
                },
            });
        }
    }

    fn register_agents(tools: &mut HashMap<String, ToolDef>) {
        let agents = vec![
            ("agent.tax_filing",   "Tax Filing Agent",         vec!["fee.paye","fee.tot","fee.vat","gen.excel_paye_schedule","gen.word_report"]),
            ("agent.loan_originate","Loan Origination Agent",  vec!["fee.emi","analytics.profitability","gen.pdf_offer_letter","gen.excel_loan_schedule"]),
            ("agent.par_remediate","PAR Remediation Agent",    vec!["fee.par","sacco.par_analysis","sacco.delinquency_report","gen.excel_par_report","gen.word_report"]),
            ("agent.audit_basic",  "Basic Audit Agent",        vec!["audit.benfords_law","audit.duplicate_detect","audit.journal_risk","audit.findings_report","gen.word_audit_report"]),
            ("agent.financial_model","Financial Model Agent",  vec!["analytics.revenue_breakdown","analytics.cashflow_forecast","analytics.scenario_planner","gen.excel_financial_model","gen.pptx_board_pack"]),
            ("agent.monthly_report","Monthly Report Agent",    vec!["analytics.budget_variance","analytics.kpi_calculator","gen.chart_trend","gen.excel_budget","gen.pdf_summary"]),
            ("agent.board_pack",   "Board Pack Agent",         vec!["analytics.profitability","analytics.scenario_planner","gen.chart_trend","gen.chart_bar","gen.pptx_board_pack"]),
            ("agent.sasra_return", "SASRA Return Agent",       vec!["fee.par","sacco.sasra_return","sacco.liquidity_ratio","sacco.capital_ratio","gen.excel_par_report","gen.pdf_summary"]),
            ("agent.alco",         "ALCO Report Agent",        vec!["bank.lcr","bank.nsfr","bank.nim","bank.alco_report","gen.excel_financial_model","gen.pptx_board_pack"]),
        ];

        for (name, label, steps) in agents {
            tools.insert(name.to_string(), ToolDef {
                schema: ToolSchema {
                    name:             name.to_string(),
                    version:          "2.0.0".to_string(),
                    category:         ToolCategory::Agent,
                    institution_pack: Some(InstitutionPack::Core),
                    description:      format!("{} — runs {} tools autonomously", label, steps.len()),
                    inputs:           Vec::new(),
                    outputs:          Vec::new(),
                    side_effects:     SideEffect::CreatesFile,
                    creates_file:     None,
                    latency_budget:   120_000,
                    requires_tier:    UserTierRequired::Business,
                },
                executor: ExecutorKind::Agent {
                    steps: steps.into_iter().map(String::from).collect(),
                },
            });
        }
    }
}
