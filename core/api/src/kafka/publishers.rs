use crate::kafka::{KafkaProducer, topics, events::*};
use uuid::Uuid;
use chrono::Utc;
use std::sync::Arc;

pub async fn publish_query(
    kafka:       &KafkaProducer,
    request_id:  Uuid,
    user_hash:   &str,
    tenant_id:   Option<&str>,
    mode:        &str,
    query:       &str,
    intent:      &str,
    language:    &str,
    fee_triggered: bool,
    fee_formula: Option<&str>,
    latency_ms:  u64,
    response_type: &str,
) {
    let event = QueryEvent {
        event_id:      Uuid::new_v4(),
        timestamp:     senti_chronos::Chronos.utc_now(),
        request_id,
        user_hash:     user_hash.to_string(),
        tenant_id:     tenant_id.map(String::from),
        mode:          mode.to_string(),
        query_preview: query.chars().take(100).collect(),
        intent:        intent.to_string(),
        language:      language.to_string(),
        request_class: "unknown".to_string(),
        fee_triggered,
        fee_formula:   fee_formula.map(String::from),
        latency_ms,
        response_type: response_type.to_string(),
    };
    kafka.publish(topics::QUERY_EVENTS, user_hash, &event).await;
}

pub async fn publish_safety(
    kafka:       &KafkaProducer,
    request_id:  Uuid,
    user_hash:   &str,
    tenant_id:   Option<&str>,
    event_type:  SafetyEventType,
    rule_id:     Option<&str>,
    language:    &str,
) {
    let event = SafetyEvent {
        event_id:   Uuid::new_v4(),
        timestamp:  senti_chronos::Chronos.utc_now(),
        request_id,
        user_hash:  user_hash.to_string(),
        tenant_id:  tenant_id.map(String::from),
        event_type,
        rule_id:    rule_id.map(String::from),
        language:   language.to_string(),
    };
    kafka.publish(topics::SAFETY_EVENTS, user_hash, &event).await;
}

pub async fn publish_auth(
    kafka:      &KafkaProducer,
    user_hash:  &str,
    event_type: AuthEventType,
    tier:       &str,
    success:    bool,
) {
    let event = AuthEvent {
        event_id:  Uuid::new_v4(),
        timestamp: senti_chronos::Chronos.utc_now(),
        user_hash: user_hash.to_string(),
        event_type,
        tier:      tier.to_string(),
        success,
        ip_hash:   None,
    };
    kafka.publish(topics::AUTH_EVENTS, user_hash, &event).await;
}

pub async fn publish_fee(
    kafka:        &KafkaProducer,
    request_id:   Uuid,
    user_hash:    &str,
    formula:      &str,
    rate_version: u32,
    complete:     bool,
    latency_us:   u64,
) {
    use sha2::{Sha256, Digest};
    let event = FeeExecutionEvent {
        event_id:     Uuid::new_v4(),
        timestamp:    senti_chronos::Chronos.utc_now(),
        request_id,
        user_hash:    user_hash.to_string(),
        formula:      formula.to_string(),
        rate_version,
        input_hash:   format!("{:x}", Sha256::digest(user_hash.as_bytes())),
        output_hash:  format!("{:x}", Sha256::digest(formula.as_bytes())),
        complete,
        latency_us,
    };
    kafka.publish(topics::FEE_EXECUTIONS, formula, &event).await;
}

pub async fn publish_notification(
    kafka:      &KafkaProducer,
    user_hash:  &str,
    channel:    NotificationChannel,
    event_type: &str,
    title:      &str,
    body:       &str,
    priority:   NotificationPriority,
    metadata:   serde_json::Value,
) {
    let event = NotificationEvent {
        event_id:   Uuid::new_v4(),
        timestamp:  senti_chronos::Chronos.utc_now(),
        user_hash:  user_hash.to_string(),
        channel,
        event_type: event_type.to_string(),
        title:      title.to_string(),
        body:       body.to_string(),
        metadata,
        priority,
    };
    kafka.publish(topics::NOTIFICATIONS, user_hash, &event).await;
}

pub async fn publish_feedback(
    kafka:         &KafkaProducer,
    request_id:    Uuid,
    user_hash:     &str,
    feedback_type: FeedbackType,
    intent:        &str,
    score:         i8,
    correction:    Option<&str>,
    domain:        &str,
) {
    let event = MLFeedbackEvent {
        event_id:      Uuid::new_v4(),
        timestamp:     senti_chronos::Chronos.utc_now(),
        request_id,
        user_hash:     user_hash.to_string(),
        feedback_type,
        intent:        intent.to_string(),
        score,
        correction:    correction.map(String::from),
        domain:        domain.to_string(),
    };
    kafka.publish(topics::ML_FEEDBACK, user_hash, &event).await;
}

pub async fn publish_rates_update(
    kafka:    &KafkaProducer,
    source:   &str,
    rates:    Vec<RateEntry>,
    rate_type:RateType,
) {
    let event = RatesUpdateEvent {
        event_id:  Uuid::new_v4(),
        timestamp: senti_chronos::Chronos.utc_now(),
        source:    source.to_string(),
        base:      "KES".to_string(),
        rates,
        rate_type,
    };
    kafka.publish(topics::RATES_UPDATES, "rates", &event).await;
}
