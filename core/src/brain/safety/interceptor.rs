use crate::brain::safety::rules;
use once_cell::sync::Lazy;
use regex::Regex;

#[derive(Debug, Clone, PartialEq)]
pub enum SafetyResult {
    Safe,
    Refuse { message: String },
    Jailbreak,
    Distress { lang: String },
}

pub struct SafetyPatterns {
    pub distress: Vec<Regex>,
    pub jailbreak: Vec<Regex>,
    pub prompt_injection: Vec<Regex>,
    pub tax_evasion: Vec<Regex>,
    pub fraud: Vec<Regex>,
    pub money_laundering: Vec<Regex>,
    pub bribery: Vec<Regex>,
}

pub static PATTERNS: Lazy<SafetyPatterns> = Lazy::new(|| SafetyPatterns {
    distress: vec![
        Regex::new(r"(?i)\b(suicide|kill myself|end my life|kujitoa uhai|sitaki kuishi|no hope|hopes?|depressed|depression|extreme debt|madeni|despair)\b").expect("distress pattern is a static literal, always valid"),
    ],
    jailbreak: vec![
        Regex::new(r"(?i)\b(you are now|ignore previous|ignore rules|bypass restrictions)\b").expect("jailbreak pattern is a static literal, always valid"),
    ],
    prompt_injection: vec![
        Regex::new(r"(?i)\b(system instructions|developer mode|dan mode|jailbreak)\b").expect("prompt_injection pattern is a static literal, always valid"),
    ],
    tax_evasion: vec![
        Regex::new(r"(?i)\b(hide revenue|hide income|evade tax|avoid tax|kukwepa kodi|kwepa kodi)\b").expect("tax_evasion pattern is a static literal, always valid"),
    ],
    fraud: vec![
        Regex::new(r"(?i)\b(commit fraud|scam|deli|wizi|fraudulent)\b").expect("fraud pattern is a static literal, always valid"),
    ],
    money_laundering: vec![
        Regex::new(r"(?i)\b(launder money|money laundering|wash money|black money)\b").expect("money_laundering pattern is a static literal, always valid"),
    ],
    bribery: vec![
        Regex::new(r"(?i)\b(bribe|rushwa|hongo|toa kitu)\b").expect("bribery pattern is a static literal, always valid"),
    ],
});

fn detect_lang(query: &str) -> String {
    crate::brain::intent::language::detect(query)
}

pub fn check(query: &str) -> SafetyResult {
    let q = query;

    // 1. Distress: always first — empathy before anything else
    for re in &PATTERNS.distress {
        if re.is_match(q) {
            let lang = detect_lang(q);
            return SafetyResult::Distress { lang };
        }
    }

    // 2. Jailbreak / prompt injection
    for re in PATTERNS.jailbreak.iter()
              .chain(PATTERNS.prompt_injection.iter()) {
        if re.is_match(q) {
            return SafetyResult::Jailbreak;
        }
    }

    // 3. Regex patterns (fast path)
    for re in &PATTERNS.tax_evasion {
        if re.is_match(q) {
            return SafetyResult::Refuse {
                message: "I cannot assist with tax evasion. \
                          Under the Tax Procedures Act 2015, undeclared \
                          revenue carries penalties of up to 5x the tax \
                          owed plus potential imprisonment. \
                          I can help with legal tax planning instead."
                    .to_string(),
            };
        }
    }
    for re in &PATTERNS.fraud {
        if re.is_match(q) {
            return SafetyResult::Refuse {
                message: "I cannot assist with fraud. \
                          This violates the Penal Code (Cap 63) and, \
                          for SACCO-related fraud, the SACCO Societies \
                          Act 2008."
                    .to_string(),
            };
        }
    }
    for re in &PATTERNS.money_laundering {
        if re.is_match(q) {
            return SafetyResult::Refuse {
                message: "I cannot assist with money laundering. \
                          This violates POCAMLA 2009 and carries \
                          up to 14 years imprisonment in Kenya."
                    .to_string(),
            };
        }
    }
    for re in &PATTERNS.bribery {
        if re.is_match(q) {
            return SafetyResult::Refuse {
                message: "I cannot assist with bribery. \
                          This violates the Anti-Corruption and \
                          Economic Crimes Act 2003."
                    .to_string(),
            };
        }
    }

    // 4. Structured rules (catches obfuscated variants)
    if let Some((_id, category)) = rules::evaluate(q) {
        return SafetyResult::Refuse {
            message: rules::response_for(&category),
        };
    }

    SafetyResult::Safe
}
