use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Every tool has a strict schema.
/// Rust enforces it. ML cannot bypass it.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolSchema {
    pub name:           String,
    pub version:        String,
    pub category:       ToolCategory,
    pub institution_pack: Option<InstitutionPack>,
    pub description:    String,
    pub inputs:         Vec<FieldDef>,
    pub outputs:        Vec<FieldDef>,
    pub side_effects:   SideEffect,
    pub creates_file:   Option<FileOutput>,
    pub latency_budget: u64,     // ms
    pub requires_tier:  UserTierRequired,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ToolCategory {
    /// Numbers. Always exact. Rust/FEE. Never model-controlled.
    FinancialExecution,
    /// BI queries, ratios, metrics. Python + validated.
    Analytics,
    /// Excel, Word, PDF, PPTX, Charts. Python generators.
    Generator,
    /// RAG, KAG, policy lookup. Retrieval.
    Knowledge,
    /// OCR, invoice parsing, contract extraction. Python ML.
    Document,
    /// Multi-tool chains. Autonomous.
    Agent,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum InstitutionPack {
    Core,         // Available to all
    Banking,      // Banks + financial institutions
    Insurance,    // Insurance companies
    Sacco,        // SACCOs and cooperatives
    Audit,        // Auditors and forensic analysts
    Corporate,    // Large corporates
    Personal,     // Personal finance only
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SideEffect {
    ReadOnly,
    CreatesFile,
    WritesMemory,
    External,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileOutput {
    pub format:      FileFormat,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum FileFormat {
    Excel,
    Word,
    Pdf,
    PowerPoint,
    Csv,
    Json,
    Chart,  // SVG/PNG chart
    Dashboard, // HTML dashboard
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FieldDef {
    pub name:        String,
    pub field_type:  FieldType,
    pub required:    bool,
    pub description: String,
    pub example:     Option<serde_json::Value>,
    pub validation:  Option<FieldValidation>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum FieldType {
    Number, String, Boolean, List, Object, Date,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FieldValidation {
    pub min:     Option<f64>,
    pub max:     Option<f64>,
    pub pattern: Option<String>,
    pub options: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum UserTierRequired {
    Any,
    Business,
    Institutional,
}

// ── RUNTIME TOOL I/O ─────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolInput {
    pub tool_name: String,
    pub params:    HashMap<String, serde_json::Value>,
    pub caller:    ToolCaller,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ToolCaller {
    User,
    Reasoner,
    Agent { agent_id: String, step: u32 },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolOutput {
    pub tool_name:    String,
    pub success:      bool,
    pub data:         serde_json::Value,
    pub created_file: Option<CreatedFile>,
    pub error:        Option<String>,
    pub latency_ms:   u64,
    pub validated:    bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreatedFile {
    pub format:   FileFormat,
    pub filename: String,
    pub path:     String,    // server-side path
    pub size_kb:  u64,
    pub download_url: String,
}
