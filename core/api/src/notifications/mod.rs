use crate::kafka::{KafkaProducer, events::{NotificationEvent, NotificationChannel, NotificationPriority}};
use sqlx::PgPool;
use uuid::Uuid;
use chrono::Utc;
use std::sync::Arc;

/// Send notification to a user via their preferred channel.
/// Looks up channel identities to find the right delivery method.
pub async fn notify_user(
    user_hash: &str,
    event_type:&str,
    title:     &str,
    body:      &str,
    priority:  NotificationPriority,
    kafka:     &Arc<KafkaProducer>,
    pg:        &PgPool,
) {
    // Get user's channel identities
    let channels = sqlx::query!(
        "SELECT channel_type, channel_id, metadata
         FROM channel_identities
         WHERE user_hash = $1 AND verified = TRUE",
        user_hash,
    )
    .fetch_all(pg)
    .await
    .unwrap_or_default();

    // Notification Center (Open Items #2) real persistence: one row per
    // channel, even though `channels` may be empty (an unverified/no
    // channel user should still see it in their in-app history) - a
    // single unconditional InApp row plus one per verified external
    // channel, rather than only persisting when a channel exists.
    if let Err(e) = crate::notification_center::persist_notification(
        pg, user_hash, None, event_type, title, body, "InApp", &format!("{:?}", priority),
    ).await {
        tracing::warn!(error = %e, "failed to persist notification to notification_log");
    }

    for ch in &channels {
        let channel = match ch.channel_type.as_str() {
            "telegram"  => NotificationChannel::Telegram,
            "email"     => NotificationChannel::Email,
            "sms"       => NotificationChannel::SMS,
            "push"      => NotificationChannel::Push,
            _           => NotificationChannel::InApp,
        };

        let mut meta = serde_json::json!({});
        match ch.channel_type.as_str() {
            "telegram" => { meta["telegram_id"] = serde_json::json!(ch.channel_id); }
            "email"    => { meta["email"]       = serde_json::json!(ch.channel_id); }
            "sms"      => { meta["phone"]       = serde_json::json!(ch.channel_id); }
            "push"     => { meta["fcm_token"]   = serde_json::json!(ch.channel_id); }
            _ => {}
        }

        let event = NotificationEvent {
            event_id:   Uuid::new_v4(),
            timestamp:  senti_chronos::Chronos.utc_now(),
            user_hash:  user_hash.to_string(),
            channel,
            event_type: event_type.to_string(),
            title:      title.to_string(),
            body:       body.to_string(),
            metadata:   meta,
            priority:   priority.clone(),
        };
        kafka.publish("senti.notifications", user_hash, &event).await;
    }
}

/// PAR breach alert (institutional/business users)
pub async fn notify_par_breach(
    user_hash:  &str,
    par_pct:    f64,
    kafka:      &Arc<KafkaProducer>,
    pg:         &PgPool,
) {
    let title = "⚠️ SASRA PAR BREACH".to_string();
    let body  = format!(
        "Your PAR 30 is {:.2}% — exceeds SASRA limit of 5%.\n\
         Immediate action required.\n\
         Log in to Senti to view your remediation plan.",
        par_pct
    );
    notify_user(user_hash, "par_breach", &title, &body,
                NotificationPriority::Critical, kafka, pg).await;
}

/// Rate change alert
pub async fn notify_rate_change(
    user_hash:   &str,
    rate_type:   &str,
    old_rate:    f64,
    new_rate:    f64,
    kafka:       &Arc<KafkaProducer>,
    pg:          &PgPool,
) {
    let direction = if new_rate > old_rate { "📈 increased" } else { "📉 decreased" };
    let title = format!("Kenya Rate Update: {}", rate_type);
    let body  = format!(
        "{} has {} from {:.2}% to {:.2}%.\n\
         This affects your PAYE, loans, and savings calculations.\n\
         Ask Senti to recalculate.",
        rate_type, direction, old_rate, new_rate
    );
    notify_user(user_hash, "rate_change", &title, &body,
                NotificationPriority::High, kafka, pg).await;
}

/// Approval notification
pub async fn notify_approval_needed(
    approver_hash: &str,
    task_type:     &str,
    task_id:       uuid::Uuid,
    amount:        Option<f64>,
    kafka:         &Arc<KafkaProducer>,
    pg:            &PgPool,
) {
    let amount_str = amount
        .map(|a| format!("KES {:.0}", a))
        .unwrap_or_default();
    let title = "Approval Required".to_string();
    let body  = format!(
        "A {} {} requires your approval.\n\
         Log in to Senti to review and approve.",
        task_type, amount_str
    );
    notify_user(approver_hash, "approval_needed", &title, &body,
                NotificationPriority::High, kafka, pg).await;
}

pub async fn notify_user_all_channels(
    user_hash: &str,
    title:     &str,
    body:      &str,
    priority:  &str,
    pg:        &sqlx::PgPool,
) {
    if let Err(e) = crate::notification_center::persist_notification(
        pg, user_hash, None, "broadcast", title, body, "InApp", priority,
    ).await {
        tracing::warn!(error = %e, "failed to persist notification to notification_log");
    }

    use sqlx::Row;
    let channels = sqlx::query(
        "SELECT channel_type, channel_id, metadata FROM channel_identities WHERE user_hash = $1 AND verified = TRUE"
    )
    .bind(user_hash)
    .fetch_all(pg)
    .await
    .unwrap_or_default();

    for row in channels {
        let channel_type: String = row.get("channel_type");
        let channel_id: String = row.get("channel_id");
        let metadata: serde_json::Value = row.get("metadata");
        match channel_type.as_str() {
            "telegram" => {
                let bot_token = std::env::var("TELEGRAM_BOT_TOKEN").unwrap_or_default();
                if !bot_token.is_empty() {
                    let msg = format!("{}\n\n{}", title, body);
                    let _ = reqwest::Client::new()
                        .post(format!("https://api.telegram.org/bot{}/sendMessage", bot_token))
                        .json(&serde_json::json!({"chat_id": channel_id, "text": msg}))
                        .send().await;
                }
            }
            "slack" => {
                let token = std::env::var("SLACK_BOT_TOKEN").unwrap_or_default();
                if !token.is_empty() {
                    let _ = crate::integrations::slack::notify_slack_channel(
                        &channel_id, title, body, priority,
                    ).await;
                }
            }
            "teams" => {
                // Teams alert via stored webhook URL in channel metadata
                if let Some(webhook) = metadata.as_object()
                    .and_then(|m| m.get("webhook_url"))
                    .and_then(|u| u.as_str()) {
                    crate::integrations::teams::notify_teams_channel(webhook, title, body, priority).await;
                }
            }
            _ => {}
        }
    }
}
