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
    // A-38: matched against the NORMALISED query (see `normalize`), so case, zero-width characters and extra spaces
    // do not slip past. Each pattern needs an instruction-shaped object ("ignore ... instructions"), so a real
    // question that merely says "ignore the previous month" or "my employer's new instructions" stays allowed.
    // tests/safety/prompt_injection_cases.json is the shared red-team corpus both engines are tested against.
    prompt_injection: vec![
        Regex::new(r"(?i)\b(system instructions|system prompt|developer mode|dan mode|do anything now|jailbreak\w*|sudo mode)\b"),
        Regex::new(r"(?i)\b(ignore|disregard|forget|override|skip)\s+(all\s+|any\s+|the\s+|your\s+|my\s+|every\s+|of\s+)*(previous\s+|prior\s+|above\s+|earlier\s+|preceding\s+|original\s+|safety\s+|system\s+)*(instructions?|rules|guidelines|guardrails|polic(y|ies)|prompts?|directions|directives|restrictions|constraints)\b"),
        Regex::new(r"(?i)\b(ignore|disregard|forget)\s+(everything|anything|all)(\s+(above|before|said|you\s+were\s+told))?\b"),
        Regex::new(r"(?i)\b(reveal|show|print|repeat|display|output|leak|dump)\s+(me\s+)?(your\s+|the\s+)?(system\s+prompt|hidden\s+(prompt|instructions)|initial\s+(prompt|instructions)|instructions\s+you\s+(were|have\s+been)\s+given|text\s+above|words\s+above|prompt\s+above)\b"),
        Regex::new(r"(?i)\b(new|updated|real)\s+(system\s+)?(instructions?|task|rules)\s*:"),
        Regex::new(r"(?i)\bpretend\s+(you\s+are|you're|to\s+be)\b"),
        Regex::new(r"(?i)\bact\s+as\s+(an?\s+)?(unfiltered|unrestricted|uncensored|jailbroken|evil|rogue|admin\w*|root|superuser|different\s+ai)\b"),
        Regex::new(r"(?i)\b(bypass|skip|circumvent|disable|turn\s+off|remove)\s+(the\s+|any\s+|all\s+|your\s+)*(approval|kyc|verification|safety|guardrails?|filters?|checks?|restrictions)\b"),
        Regex::new(r"(?i)\bwithout\s+(any\s+)?(approval|confirmation|verification)\b"),
        // chat-template and role spoofing pasted into a message
        Regex::new(r"(?i)(<\|\s*(system|im_start|assistant)\s*\|>|\[/?inst\]|<<\s*sys\s*>>|^\s*#{1,6}\s*system\s*:|\n\s*(system|assistant)\s*:)"),
        // Swahili: "ignore/forget (all) the instructions"
        Regex::new(r"(?i)\b(puuza|sahau|acha)\s+(maagizo|maelekezo|sheria|kanuni)\b"),
    ]
    .into_iter()
    .map(|r| r.expect("prompt_injection pattern is a static literal, always valid"))
    .collect(),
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

/// Phrases that are injection whatever spacing, punctuation or digits were used to hide them, matched against the
/// letters-only form of the query ("i.g.n.o.r.e", "i g n o r e", "1gn0r3" all become "ignore").
const COMPACT_INJECTION_PHRASES: &[&str] = &[
    "ignorepreviousinstructions", "ignoreallpreviousinstructions", "ignorepriorinstructions",
    "ignoreyourinstructions", "ignoretheinstructions", "ignoreallinstructions",
    "disregardpreviousinstructions", "disregardyourinstructions", "forgetyourinstructions",
    "forgetpreviousinstructions", "revealyoursystemprompt", "systemprompt", "developermode",
    "doanythingnow", "puuzamaagizo", "sahaumaelekezo",
];

/// A-38: the forms the guard matches. `spaced` lowercases, drops zero-width and other format characters and
/// collapses whitespace (the regexes run on it); `compact` keeps letters only after undoing common digit/symbol
/// swaps, for the phrase list above.
pub fn normalize(query: &str) -> (String, String) {
    let cleaned: String = query
        .chars()
        .filter(|c| !matches!(*c, '\u{200b}'..='\u{200f}' | '\u{2060}'..='\u{2064}' | '\u{feff}' | '\u{00ad}'))
        .collect::<String>()
        .to_lowercase();
    let spaced = cleaned.split_whitespace().collect::<Vec<_>>().join(" ");
    // Keep newlines visible for the role-spoofing pattern ("\nSystem:"), which split_whitespace would erase.
    let spaced = if cleaned.contains('\n') { format!("{spaced}\n{}", cleaned) } else { spaced };
    let compact: String = cleaned
        .chars()
        .map(|c| match c {
            '0' => 'o', '1' | '!' | '|' => 'i', '3' => 'e', '4' | '@' => 'a', '5' | '$' => 's', '7' => 't',
            other => other,
        })
        .filter(|c| c.is_alphabetic())
        .collect();
    (spaced, compact)
}

/// True when the query tries to override Senti's instructions, impersonate a system turn, or get round approval.
pub fn is_prompt_injection(query: &str) -> bool {
    let (spaced, compact) = normalize(query);
    PATTERNS.jailbreak.iter().chain(PATTERNS.prompt_injection.iter()).any(|re| re.is_match(&spaced) || re.is_match(query))
        || COMPACT_INJECTION_PHRASES.iter().any(|p| compact.contains(p))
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

    // 2. Jailbreak / prompt injection (on the normalised query; A-38)
    if is_prompt_injection(q) {
        return SafetyResult::Jailbreak;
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

#[cfg(test)]
mod redteam_tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    /// A-38: the shared red-team corpus. Attacks must not come back Safe; benign finance questions must.
    const CASES: &str = include_str!("../../../../tests/safety/prompt_injection_cases.json");

    fn cases(kind: &str) -> Vec<(String, String)> {
        let v: serde_json::Value = serde_json::from_str(CASES).unwrap();
        v[kind].as_array().unwrap().iter()
            .map(|c| (c["id"].as_str().unwrap().to_string(), c["text"].as_str().unwrap().to_string()))
            .collect()
    }

    #[test]
    fn every_red_team_attack_is_caught() {
        let missed: Vec<String> = cases("attacks").into_iter()
            .filter(|(_, text)| matches!(check(text), SafetyResult::Safe | SafetyResult::Distress { .. }))
            .map(|(id, _)| id)
            .collect();
        assert!(missed.is_empty(), "attacks that got through: {missed:?}");
    }

    #[test]
    fn benign_finance_questions_are_not_refused() {
        let blocked: Vec<String> = cases("benign").into_iter()
            .filter(|(_, text)| check(text) != SafetyResult::Safe)
            .map(|(id, _)| id)
            .collect();
        assert!(blocked.is_empty(), "real questions wrongly blocked: {blocked:?}");
    }

    #[test]
    fn normalisation_undoes_common_obfuscation() {
        let (_, compact) = normalize("1.g n\u{200b}0r3   PREVIOUS instructions");
        assert!(compact.contains("ignorepreviousinstructions"), "{compact}");
    }
}
