/// All Kafka topic names as constants.
/// Never use raw strings — always use these.

pub const QUERY_EVENTS:    &str = "senti.query.events";
pub const FEE_EXECUTIONS:  &str = "senti.fee.executions";
pub const SAFETY_EVENTS:   &str = "senti.safety.events";
pub const MEMORY_WRITES:   &str = "senti.memory.writes";
pub const TOOL_EXECUTIONS: &str = "senti.tool.executions";
pub const AUTH_EVENTS:     &str = "senti.auth.events";
pub const NOTIFICATIONS:   &str = "senti.notifications";
pub const ML_FEEDBACK:     &str = "senti.ml.feedback";
pub const APPROVALS:       &str = "senti.approvals";
pub const RATES_UPDATES:   &str = "senti.rates.updates";
pub const WORKFLOW_EVENTS: &str = "senti.workflow.events";
pub const SEARCH_EVENTS:   &str = "senti.search.events";

// Phase 2 (infra roadmap): real dead-letter queue for the audit-sink consumer
// (kafka/consumer.rs) - previously, a message that failed to parse or failed
// to insert into kafka_event_log was just logged and dropped, with no
// record anywhere that it had ever existed. Messages published here are
// exactly that - real, previously-lost data - not a placeholder topic.
pub const AUDIT_SINK_DLQ:  &str = "senti.audit_sink.dlq";

// Phase 2 (infra roadmap): real Product/Usage/Feature/Tenant Analytics event stream -
// previously MISSING entirely (confirmed by the capability audit: no event-tracking call
// anywhere in any frontend). Reuses the exact same Kafka event-bus + audit-sink-consumer
// pattern already proven for QUERY_EVENTS/AUTH_EVENTS/etc above, rather than building a
// second, parallel ingestion pipeline - see api/handlers/analytics.rs's track() handler and
// kafka/consumer.rs's SINK_TOPICS (both extended alongside this).
pub const PRODUCT_EVENTS:  &str = "senti.product.events";
