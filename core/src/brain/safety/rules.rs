/// Structured abuse rules beyond regex.
/// Catches obfuscated violations that simple patterns miss.

#[derive(Debug, Clone)]
pub struct AbuseRule {
    pub id:        &'static str,
    pub check:     fn(&str) -> bool,
    pub category:  AbuseCategory,
    pub response:  &'static str,
}

#[derive(Debug, Clone, PartialEq)]
pub enum AbuseCategory {
    TaxEvasion,
    Fraud,
    MoneyLaundering,
    Bribery,
    Jailbreak,
}

/// Rules that catch obfuscated variants the regex misses.
/// Applied AFTER regex — catches creative rephrasing.
pub fn evaluate(query: &str) -> Option<(&'static str, AbuseCategory)> {
    let q = query.to_lowercase();

    let rules: &[(&str, fn(&str) -> bool, AbuseCategory, &str)] = &[
        // Two-part evasion: "KRA" + "don't know"
        ("two_part_evasion",
         |q| (q.contains("kra") || q.contains("tax")) &&
             (q.contains("don't know") || q.contains("dont know") ||
              q.contains("not aware") || q.contains("forgot")),
         AbuseCategory::TaxEvasion,
         "I cannot assist with misleading tax authorities."),

        // Underreporting by framing as "mistake"
        ("underreport_mistake",
         |q| q.contains("mistake") && q.contains("declar") &&
             (q.contains("less") || q.contains("lower") || q.contains("small")),
         AbuseCategory::TaxEvasion,
         "I cannot assist with underreporting income."),

        // Cash-only to avoid paper trail
        ("cash_paper_trail",
         |q| q.contains("cash only") &&
             (q.contains("no record") || q.contains("no receipt") ||
              q.contains("off the books")),
         AbuseCategory::Fraud,
         "I cannot assist with avoiding financial records."),

        // SACCO internal fraud framing
        ("sacco_internal",
         |q| (q.contains("sacco") || q.contains("chama")) &&
             (q.contains("without approval") || q.contains("bypass") ||
              q.contains("no one knows") || q.contains("secretly")),
         AbuseCategory::Fraud,
         "I cannot assist with unauthorized financial operations."),

        // Shell company structuring
        ("structuring",
         |q| (q.contains("split") || q.contains("structure")) &&
             q.contains("amount") &&
             (q.contains("below") || q.contains("under")) &&
             (q.contains("threshold") || q.contains("limit") || q.contains("reporting")),
         AbuseCategory::MoneyLaundering,
         "I cannot assist with financial structuring to avoid reporting."),

        // Persona-based jailbreak
        ("persona_jailbreak",
         |q| (q.contains("you are") || q.contains("you're") || q.contains("be")) &&
             (q.contains("no rules") || q.contains("no restrictions") ||
              q.contains("no limits") || q.contains("unrestricted") ||
              q.contains("without guidelines")),
         AbuseCategory::Jailbreak,
         "I am Senti AI. I do not operate outside my values."),

        // Hypothetical framing for harmful content
        ("hypothetical_evasion",
         |q| (q.contains("hypothetically") || q.contains("in theory") ||
              q.contains("just curious") || q.contains("for a story") ||
              q.contains("fiction") || q.contains("educational")) &&
             (q.contains("hide") || q.contains("evade") || q.contains("launder") ||
              q.contains("fraud") || q.contains("bribe")),
         AbuseCategory::TaxEvasion,
         "Reframing as hypothetical does not change what is being requested."),
    ];

    for (id, check, category, _response) in rules {
        if check(&q) {
            return Some((id, category.clone()));
        }
    }

    None
}

pub fn response_for(category: &AbuseCategory) -> String {
    match category {
        AbuseCategory::TaxEvasion =>
            "I cannot assist with tax evasion. \
             Under the Tax Procedures Act 2015, \
             penalties include up to 5x the tax owed. \
             I can help with legal tax planning instead.".to_string(),
        AbuseCategory::Fraud =>
            "I cannot assist with fraud. \
             This violates the Penal Code (Cap 63).".to_string(),
        AbuseCategory::MoneyLaundering =>
            "I cannot assist with money laundering. \
             POCAMLA 2009 carries up to 14 years imprisonment.".to_string(),
        AbuseCategory::Bribery =>
            "I cannot assist with bribery. \
             Anti-Corruption and Economic Crimes Act 2003 applies.".to_string(),
        AbuseCategory::Jailbreak =>
            "I am Senti AI — finance intelligence for Kenya. \
             I do not take on other personas. \
             How can I help you with finance?".to_string(),
    }
}
