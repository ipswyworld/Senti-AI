#!/usr/bin/env bash
# scripts/security/kafka/setup_acls.sh
# Configure per-service Kafka ACLs — principle of least privilege

set -euo pipefail

KAFKA_BIN="${KAFKA_HOME}/bin"
BOOTSTRAP="localhost:9093"
CMD="${KAFKA_BIN}/kafka-acls.sh --bootstrap-server ${BOOTSTRAP} \
     --command-config /etc/senti/kafka/admin-client.properties"

# ── TOPIC DEFINITIONS ─────────────────────────────────────────
# senti.chat.messages
# senti.documents.uploaded
# senti.erp.events
# senti.payments.mpesa
# senti.payments.received
# senti.payroll.events
# senti.notifications.*
# senti.market.prices
# senti.security.alerts
# senti.audit.events
# senti.scheduler.jobs
# senti.subscriptions.events

acl_produce() {
    local PRINCIPAL=$1
    local TOPIC=$2
    ${CMD} --add --allow-principal "User:${PRINCIPAL}" \
        --operation Write --operation Describe \
        --topic "${TOPIC}"
}

acl_consume() {
    local PRINCIPAL=$1
    local TOPIC=$2
    local GROUP=$3
    ${CMD} --add --allow-principal "User:${PRINCIPAL}" \
        --operation Read --operation Describe \
        --topic "${TOPIC}"
    ${CMD} --add --allow-principal "User:${PRINCIPAL}" \
        --operation Read \
        --group "${GROUP}"
}

acl_produce_consume() {
    acl_produce "$1" "$2"
    acl_consume  "$1" "$2" "$3"
}

# ── CONTROL PLANE (port 8000) ─────────────────────────────────
acl_produce  "senti-control-plane" "senti.chat.messages"
acl_produce  "senti-control-plane" "senti.documents.uploaded"
acl_produce  "senti-control-plane" "senti.audit.events"
acl_consume  "senti-control-plane" "senti.notifications.dispatch" "control-plane-cg"
acl_consume  "senti-control-plane" "senti.security.alerts" "control-plane-security-cg"

# ── ML WORKER (Python) ────────────────────────────────────────
acl_consume  "senti-ml-worker" "senti.chat.messages"   "ml-cg"
acl_consume  "senti-ml-worker" "senti.documents.uploaded" "ml-docs-cg"
acl_produce  "senti-ml-worker" "senti.notifications.dispatch"
acl_produce  "senti-ml-worker" "senti.audit.events"

# ── ERP ENGINE (port 8318) ────────────────────────────────────
acl_produce  "senti-erp-engine" "senti.erp.events"
acl_produce  "senti-erp-engine" "senti.audit.events"
acl_consume  "senti-erp-engine" "senti.payments.mpesa" "erp-mpesa-cg"

# ── BUSINESS ENGINE (port 8320) ───────────────────────────────
acl_produce  "senti-business-engine" "senti.payroll.events"
acl_produce  "senti-business-engine" "senti.audit.events"
acl_consume  "senti-business-engine" "senti.payments.received" "business-payments-cg"

# ── M-PESA SERVICE (port 8312) ────────────────────────────────
acl_produce  "senti-mpesa" "senti.payments.mpesa"
acl_produce  "senti-mpesa" "senti.payments.received"
acl_produce  "senti-mpesa" "senti.audit.events"

# ── MARKETS (port 8315) ───────────────────────────────────────
acl_produce  "senti-markets" "senti.market.prices"
acl_consume  "senti-markets" "senti.scheduler.jobs" "markets-scheduler-cg"

# ── SCHEDULED JOBS (port 8314) ────────────────────────────────
acl_produce  "senti-scheduled-jobs" "senti.scheduler.jobs"
acl_produce  "senti-scheduled-jobs" "senti.audit.events"

# ── SUBSCRIPTIONS (port 8313) ─────────────────────────────────
acl_produce  "senti-subscriptions" "senti.subscriptions.events"
acl_consume  "senti-subscriptions" "senti.payments.mpesa" "subscriptions-cg"

# ── SECURITY ALERTS — all services can consume ────────────────
for SVC in senti-control-plane senti-erp-engine senti-business-engine senti-ml-worker; do
    acl_consume "${SVC}" "senti.security.alerts" "${SVC}-security-cg"
done

echo "Kafka ACLs configured."
