/// Tool Intelligence Layer.
/// Routes requests to the correct tool(s).
/// ML assists, Rust decides.

use crate::tools::registry::{TOOL_REGISTRY, ToolDef};
use crate::tools::schema::{ToolCategory, InstitutionPack, ToolInput, UserTierRequired};
use crate::self_model::meta_state::{MetaState, UserTier};
use crate::error::CoreError;

pub struct ToolIntelligenceLayer;

pub struct RouteDecision {
    pub tool_name:   String,
    pub confidence:  f32,
    pub fallback:    Option<String>,
    pub reason:      String,
}

impl ToolIntelligenceLayer {

    /// Given a user intent and query, select the best tool(s).
    /// Returns ordered list (most likely first).
    pub fn route(
        query:   &str,
        intent:  &str,
        meta:    &MetaState,
    ) -> Result<Vec<RouteDecision>, CoreError> {
        let q = query.to_lowercase();

        // 1. Exact intent → known tool mapping
        if let Some(tool) = Self::intent_to_tool(intent) {
            if Self::user_can_access(meta, tool) {
                return Ok(vec![RouteDecision {
                    tool_name:  tool.to_string(),
                    confidence: 0.97,
                    fallback:   None,
                    reason:     "Intent direct mapping".to_string(),
                }]);
            }
        }

        // 2. Keyword-based routing
        let candidates = Self::keyword_route(&q, meta);
        if !candidates.is_empty() {
            return Ok(candidates);
        }

        // 3. Generator detection
        if let Some(gen) = Self::detect_generator_request(&q, meta) {
            return Ok(vec![RouteDecision {
                tool_name:  gen,
                confidence: 0.88,
                fallback:   None,
                reason:     "Generator request detected".to_string(),
            }]);
        }

        // 4. Agent detection
        if let Some(agent) = Self::detect_agent_request(&q, meta) {
            return Ok(vec![RouteDecision {
                tool_name:  agent,
                confidence: 0.82,
                fallback:   Some("gen.word_report".to_string()),
                reason:     "Multi-step agent task".to_string(),
            }]);
        }

        // 5. Knowledge fallback
        Ok(vec![RouteDecision {
            tool_name:  "know.rag_search".to_string(),
            confidence: 0.55,
            fallback:   None,
            reason:     "Knowledge retrieval fallback".to_string(),
        }])
    }

    fn intent_to_tool(intent: &str) -> Option<&'static str> {
        match intent {
            "CheckTaxPaye"         => Some("fee.paye"),
            "CheckTaxTot"          => Some("fee.tot"),
            "CheckTaxVat"          => Some("fee.vat"),
            "CheckTaxNssf"         => Some("fee.nssf"),
            "CheckTaxSha"          => Some("fee.sha"),
            "CheckTaxHousingLevy"  => Some("fee.housing_levy"),
            "CalculateLoanEmi"     => Some("fee.emi"),
            "BuildBudget"          => Some("fee.budget"),
            "CalculatePar"         => Some("fee.par"),
            "CashRunway"           => Some("fee.runway"),
            _                      => None,
        }
    }

    fn keyword_route(q: &str, meta: &MetaState) -> Vec<RouteDecision> {
        let mut results = Vec::new();

        // Generator signals
        let gen_keywords = [
            ("excel", "gen.excel_financial_model", 0.85),
            ("spreadsheet", "gen.excel_financial_model", 0.83),
            ("word doc", "gen.word_report", 0.85),
            ("word report", "gen.word_report", 0.90),
            ("pdf report", "gen.pdf_summary", 0.85),
            ("pdf summary", "gen.pdf_summary", 0.85),
            ("payslip", "gen.pdf_payslip", 0.95),
            ("offer letter", "gen.pdf_offer_letter", 0.95),
            ("dashboard", "gen.dashboard_bi", 0.88),
            ("powerpoint", "gen.pptx_exec_summary", 0.90),
            ("board pack", "gen.pptx_board_pack", 0.92),
            ("chart", "gen.chart_trend", 0.80),
            ("trend", "gen.chart_trend", 0.75),
            ("csv", "gen.csv_export", 0.90),
        ];

        for (kw, tool, conf) in &gen_keywords {
            if q.contains(kw) && Self::user_can_access(meta, tool) {
                results.push(RouteDecision {
                    tool_name:  tool.to_string(),
                    confidence: *conf,
                    fallback:   None,
                    reason:     format!("Keyword match: '{}'", kw),
                });
            }
        }

        // Analytics signals
        let analytics_keywords = [
            ("variance",          "analytics.budget_variance",   0.82),
            ("kpi",               "analytics.kpi_calculator",    0.88),
            ("break even",        "analytics.breakeven",         0.90),
            ("break-even",        "analytics.breakeven",         0.90),
            ("cash flow",         "analytics.cashflow_forecast", 0.80),
            ("scenario",          "analytics.scenario_planner",  0.85),
            ("profitability",     "analytics.profitability",     0.88),
            ("revenue breakdown", "analytics.revenue_breakdown", 0.90),
        ];

        for (kw, tool, conf) in &analytics_keywords {
            if q.contains(kw) && Self::user_can_access(meta, tool) {
                results.push(RouteDecision {
                    tool_name:  tool.to_string(),
                    confidence: *conf,
                    fallback:   None,
                    reason:     format!("Analytics keyword: '{}'", kw),
                });
            }
        }

        // Institution pack signals
        let bank_keywords = [
            ("capital adequacy", "bank.car",        0.95),
            ("car ratio",        "bank.car",        0.92),
            ("liquidity coverage","bank.lcr",       0.95),
            ("lcr",              "bank.lcr",        0.90),
            ("net interest margin","bank.nim",      0.95),
            ("nim ",             "bank.nim",        0.88),
            ("npl ratio",        "bank.npl_ratio",  0.95),
            ("ifrs 9",           "bank.ifrs9_ecl",  0.95),
            ("expected credit loss","bank.ifrs9_ecl",0.92),
            ("ecl",              "bank.ifrs9_ecl",  0.85),
            ("stress test",      "bank.stress_test", 0.90),
            ("alco",             "bank.alco_report", 0.95),
        ];

        for (kw, tool, conf) in &bank_keywords {
            if q.contains(kw) && Self::user_can_access(meta, tool) {
                results.push(RouteDecision {
                    tool_name:  tool.to_string(),
                    confidence: *conf,
                    fallback:   None,
                    reason:     format!("Banking keyword: '{}'", kw),
                });
            }
        }

        let audit_keywords = [
            ("benford",         "audit.benfords_law",    0.97),
            ("duplicate",       "audit.duplicate_detect", 0.88),
            ("journal entry",   "audit.journal_risk",    0.85),
            ("audit finding",   "audit.findings_report", 0.90),
            ("aml",             "audit.aml_pattern",     0.88),
            ("audit sampling",  "audit.sampling_plan",   0.92),
        ];

        for (kw, tool, conf) in &audit_keywords {
            if q.contains(kw) && Self::user_can_access(meta, tool) {
                results.push(RouteDecision {
                    tool_name:  tool.to_string(),
                    confidence: *conf,
                    fallback:   None,
                    reason:     format!("Audit keyword: '{}'", kw),
                });
            }
        }

        results.sort_by(|a, b| b.confidence.partial_cmp(&a.confidence).unwrap_or(std::cmp::Ordering::Equal));
        results
    }

    fn detect_generator_request(q: &str, _meta: &MetaState) -> Option<String> {
        let create_signals = ["create", "generate", "build", "make", "produce", "export", "download"];
        let has_create     = create_signals.iter().any(|s| q.contains(s));
        if !has_create {
            return None;
        }

        if q.contains("excel") || q.contains("spreadsheet") {
            return Some("gen.excel_financial_model".to_string());
        }
        if q.contains("word") || q.contains("report") {
            return Some("gen.word_report".to_string());
        }
        if q.contains("pdf") {
            return Some("gen.pdf_summary".to_string());
        }
        if q.contains("presentation") || q.contains("slides") || q.contains("pptx") {
            return Some("gen.pptx_exec_summary".to_string());
        }
        if q.contains("dashboard") {
            return Some("gen.dashboard_bi".to_string());
        }
        if q.contains("chart") || q.contains("graph") {
            return Some("gen.chart_trend".to_string());
        }
        None
    }

    fn detect_agent_request(q: &str, _meta: &MetaState) -> Option<String> {
        if q.contains("tax return") || (q.contains("file") && q.contains("tax")) {
            return Some("agent.tax_filing".to_string());
        }
        if q.contains("loan application") || q.contains("originate loan") {
            return Some("agent.loan_originate".to_string());
        }
        if q.contains("par") && (q.contains("report") || q.contains("remediat")) {
            return Some("agent.par_remediate".to_string());
        }
        if q.contains("audit") && q.contains("full") {
            return Some("agent.audit_basic".to_string());
        }
        if q.contains("board pack") || q.contains("board report") {
            return Some("agent.board_pack".to_string());
        }
        if q.contains("financial model") || q.contains("3-year model") || q.contains("5-year") {
            return Some("agent.financial_model".to_string());
        }
        if q.contains("alco") {
            return Some("agent.alco".to_string());
        }
        if q.contains("sasra return") || q.contains("annual return") {
            return Some("agent.sasra_return".to_string());
        }
        None
    }

    fn user_can_access(meta: &MetaState, tool_name: &str) -> bool {
        let def = match TOOL_REGISTRY.get(tool_name) {
            Some(d) => d,
            None    => return false,
        };

        match &def.schema.requires_tier {
            UserTierRequired::Any          => true,
            UserTierRequired::Business     => {
                matches!(meta.user_tier,
                    UserTier::Business | UserTier::Institutional)
            }
            UserTierRequired::Institutional => {
                matches!(meta.user_tier, UserTier::Institutional)
            }
        }
    }
}
