use crate::{AppState, error::AppError};
use crate::omnichannel::normalizer::{NormalizedEvent, EventType};
use senti_core::self_model::operating_mode::OperatingMode;

pub struct DispatchResult {
    pub response_text: String,
    pub fee_used:      bool,
    pub file_url:      Option<String>,
}

/// Process a normalized event through the Senti pipeline.
/// Works for any channel — Telegram, WhatsApp, SMS, API.
pub async fn dispatch(
    event: &NormalizedEvent,
    state: &AppState,
) -> Result<DispatchResult, AppError> {
    let user_hash = match &event.user_hash {
        Some(h) => h.clone(),
        None    => return Ok(DispatchResult {
            response_text: "Please register at app.senti.ai to use Senti. 📱".to_string(),
            fee_used:      false,
            file_url:      None,
        }),
    };

    // Determine query text
    let query = match &event.event_type {
        EventType::Command => {
            if let Some(cmd) = &event.command {
                build_query_from_command(cmd)
            } else {
                event.text.clone().unwrap_or_default()
            }
        }
        EventType::Start => {
            return Ok(DispatchResult {
                response_text: welcome_message(&user_hash),
                fee_used:      false,
                file_url:      None,
            });
        }
        EventType::Help => {
            return Ok(DispatchResult {
                response_text: help_message(),
                fee_used:      false,
                file_url:      None,
            });
        }
        _ => event.text.clone().unwrap_or_default(),
    };

    if query.trim().is_empty() {
        return Ok(DispatchResult {
            response_text: "Nikusaidia na nini? Type /help for commands.".to_string(),
            fee_used:      false,
            file_url:      None,
        });
    }

    // Load user context
    let ctx = crate::context_loader::load_context(
        &user_hash, None, event.conversation_id,
        OperatingMode::Personal, state,
    ).await?;

    let meta = senti_core::self_model::meta_state::MetaState::from_context(ctx)
        .map_err(AppError::Core)?;

    use std::sync::Arc;
    use crate::adapters::{PostgresRedisMemoryStore, PostgresAuditSink};
    use uuid::Uuid;

    let memory = PostgresRedisMemoryStore {
        pg: state.pg.clone(), redis: Arc::clone(&state.redis)
    };
    let audit = PostgresAuditSink { pg: state.pg.clone() };

    let result = senti_core::brain::pipeline::process(
        Uuid::new_v4(), &user_hash, &query,
        &meta, &memory, state.inference.as_ref(), &audit,
        &state.pg, &state.redis,
    ).await.map_err(AppError::Core)?;

    // SMS / USSD: a computed answer goes through the fact-handle renderer, which writes the headline figures in the
    // user's language and either fits the channel or refuses. It used to be the engine's multi-line text cut at
    // 150 characters, which could drop a figure or keep only part of one.
    if matches!(event.channel_type.as_str(), "sms" | "ussd") {
        if let Some(fee) = result.exec_state.fee_result.as_ref().filter(|f| f.is_complete) {
            let fee_used = result.response.confidence.fee_used;
            let response_text = match state.inference.render_facts(&query, fee, &event.channel_type).await {
                Ok(text) => text,
                Err(e) => {
                    tracing::warn!(channel = %event.channel_type, error = %e, "fact-handle render failed; not sending truncated figures");
                    "Samahani, jibu hili haliwezi kutumwa kwa SMS kikamilifu. Tafadhali tumia app.senti.ai. / Sorry, this answer does not fit in an SMS; please use app.senti.ai.".to_string()
                }
            };
            return Ok(DispatchResult { response_text, fee_used, file_url: None });
        }
    }

    let response_text = result.response.fact_section
        .as_ref().map(|f| f.summary.clone())
        .or(result.response.explanation.clone())
        .unwrap_or_else(|| "Samahani, jaribu tena.".to_string());

    // Format for channel (SMS = shorter, Telegram = can be longer)
    let formatted = format_for_channel(
        &response_text,
        &event.channel_type,
        result.response.confidence.fee_used,
    );

    Ok(DispatchResult {
        response_text: formatted,
        fee_used:      result.response.confidence.fee_used,
        file_url:      None,
    })
}

fn build_query_from_command(cmd: &crate::omnichannel::normalizer::Command) -> String {
    let args = cmd.args.join(" ");
    match cmd.name.as_str() {
        "paye"   => format!("Calculate PAYE for KES {}", args),
        "emi"    => format!("EMI {}", args),
        "par"    => format!("PAR {}", args),
        "budget" => format!("Budget {}", args),
        "tot"    => format!("Calculate TOT for revenue {}", args),
        "vat"    => format!("Calculate VAT for {}", args),
        "sha"    => format!("Calculate SHA for salary {}", args),
        "convert"=> format!("Convert {}", args),
        other    => format!("{} {}", other, args),
    }
}

fn format_for_channel(text: &str, channel: &str, fee_used: bool) -> String {
    let prefix = if fee_used { "✓ " } else { "" };
    match channel {
        "sms" => {
            // SMS: max 160 chars, no formatting
            let clean: String = text.chars()
                .filter(|c| c.is_ascii() || *c == '\n')
                .collect();
            format!("{}{}", prefix, &clean[..clean.len().min(150)])
        }
        "telegram" => {
            // Telegram: supports markdown
            if fee_used {
                format!("{}```\n{}\n```", prefix, text)
            } else {
                text.to_string()
            }
        }
        "whatsapp" => {
            // WhatsApp: basic formatting
            if fee_used {
                format!("✅ *Senti FEE Result*\n\n{}", text)
            } else {
                text.to_string()
            }
        }
        _ => text.to_string(),
    }
}

fn welcome_message(_user_hash: &str) -> String {
    format!(
        "🌟 *Welcome to Senti AI!*\n\n\
         Kenya's finance intelligence, now on Telegram.\n\n\
         Quick commands:\n\
         /paye [amount] — PAYE calculation\n\
         /emi [amount] [rate] [months] — Loan EMI\n\
         /par [overdue] [portfolio] — PAR check\n\
         /budget — Budget builder\n\
         /convert [amount] [from] [to] — Currency\n\
         /help — All commands\n\n\
         Or just ask in plain English or Swahili! 🇰🇪"
    )
}

fn help_message() -> String {
    "📚 *Senti AI Commands*\n\n\
     *Tax:*\n\
     /paye 50000 — PAYE for KES 50,000\n\
     /tot 182400 — Turnover tax\n\
     /vat 10000  — VAT calculation\n\
     /sha 75000  — SHIF contribution\n\n\
     *Finance:*\n\
     /emi 500000 14 36 — EMI for loan\n\
     /par 850000 10000000 — PAR check\n\
     /budget — Start budget builder\n\n\
     *Currency:*\n\
     /convert 500 USD KES — Convert currencies\n\n\
     *Or just ask anything in English or Swahili!*\n\
     _\"Hesabu PAYE ya 75,000\"_ works too 🇰🇪".to_string()
}
