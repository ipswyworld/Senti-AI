use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};

/// Normalized event from any channel.
/// Telegram, WhatsApp, SMS, Email → same struct.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NormalizedEvent {
    pub event_id:        Uuid,
    pub idempotency_key: String,
    pub user_hash:       Option<String>,
    pub channel_type:    String,
    pub channel_id:      String,
    pub conversation_id: Option<Uuid>,
    pub event_type:      EventType,
    pub text:            Option<String>,
    pub attachments:     Vec<Attachment>,
    pub command:         Option<Command>,
    pub raw_message_id:  Option<String>,
    pub timestamp:       DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum EventType {
    TextMessage,
    Command,
    FileUpload,
    Approval,
    Callback,
    Start,     // /start on Telegram
    Help,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Attachment {
    pub attach_type: String,  // document|image|audio
    pub url:         Option<String>,
    pub bytes:       Option<Vec<u8>>,
    pub mime_type:   Option<String>,
    pub filename:    Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Command {
    pub name: String,   // "paye", "par", "emi", "budget", "help"
    pub args: Vec<String>,
}

/// Parse text for structured commands.
/// "sold 5000 unga" → Command { name: "sale", args: ["5000", "unga"] }
/// "/paye 75000"    → Command { name: "paye", args: ["75000"] }
pub fn parse_command(text: &str) -> Option<Command> {
    let t = text.trim().to_lowercase();

    // Explicit bot commands
    if let Some(cmd) = t.strip_prefix('/') {
        let parts: Vec<&str> = cmd.split_whitespace().collect();
        if let Some(name) = parts.first() {
            return Some(Command {
                name: name.to_string(),
                args: parts[1..].iter().map(|s| s.to_string()).collect(),
            });
        }
    }

    // Natural language shorthand
    let patterns: &[(&str, &str)] = &[
        ("paye ",     "paye"),
        ("hesabu paye", "paye"),
        ("emi ",      "emi"),
        ("par ",      "par"),
        ("budget ",   "budget"),
        ("bajeti ",   "budget"),
        ("convert ",  "convert"),
        ("help",      "help"),
        ("msaada",    "help"),
    ];

    for (pattern, cmd_name) in patterns {
        if t.starts_with(pattern) {
            let rest = t.trim_start_matches(pattern).trim();
            let args: Vec<String> = rest.split_whitespace()
                .map(String::from).collect();
            return Some(Command {
                name: cmd_name.to_string(),
                args,
            });
        }
    }

    None
}
