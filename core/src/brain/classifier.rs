#[derive(Debug, Clone, PartialEq)]
pub enum RequestClass {
    Simple,        // FEE only, no ML, minimal memory
    Memory,        // Profile + domain lookup, no swarm
    Advisory,      // Full stack, swarm, all memory tiers
    Conversational,// Session only, light memory
}

impl RequestClass {
    pub fn classify(query: &str, _intent: &str) -> Self {
        let q = query.to_lowercase();

        // Numeric intent signals → SIMPLE (FEE path)
        let simple_patterns = [
            "calculate", "compute", "paye", "emi", "tot",
            "vat", "nssf", "sha", "shif", "housing levy", "par",
            "how much", "what is my tax", "loan repayment",
        ];
        if simple_patterns.iter().any(|p| crate::brain::intent::keywords::contains_phrase(&q, p)) {
            if q.chars().any(|c| c.is_numeric()) {
                return Self::Simple;
            }
        }

        // Multi-domain compound signals → ADVISORY
        let advisory_patterns = [
            "can i afford", "should i", "compare", "vs",
            "recommend", "what should", "help me plan",
            "analyze", "review my", "audit",
        ];
        if advisory_patterns.iter().any(|p| q.contains(p)) {
            return Self::Advisory;
        }

        // Pure lookup → MEMORY
        let memory_patterns = [
            "what did i", "last time", "my previous",
            "what was my", "remember when", "my income",
        ];
        if memory_patterns.iter().any(|p| q.contains(p)) {
            return Self::Memory;
        }

        // Default: conversational
        Self::Conversational
    }

    pub fn needs_swarm(&self) -> bool {
        matches!(self, Self::Advisory)
    }

    pub fn needs_semantic_memory(&self) -> bool {
        matches!(self, Self::Advisory)
    }
}
