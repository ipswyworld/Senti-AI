#!/usr/bin/env bash
# scripts/security/redis/setup_redis_acls.sh
# Redis 7+ ACL configuration — per-service least-privilege users

set -euo pipefail

REDIS_CLI="redis-cli -a ${REDIS_ADMIN_PASSWORD}"

# Control plane: session cache, rate limiting, feature flags
${REDIS_CLI} ACL SETUSER senti-control-plane on \
    ">$(openssl rand -base64 32)" \
    "~session:*" "~rate:*" "~feature:*" "~tenant:*" "~jwt_blacklist:*" \
    "+GET" "+SET" "+DEL" "+EXPIRE" "+TTL" "+EXISTS" "+INCR" "+INCRBY" \
    "+SETEX" "+SETNX" "+GETSET" "+MGET" "+KEYS" \
    "+ZADD" "+ZRANGE" "+ZREM" "+ZCARD" "+ZSCORE"

# ML worker: model cache, response cache
${REDIS_CLI} ACL SETUSER senti-ml-worker on \
    ">$(openssl rand -base64 32)" \
    "~model:*" "~response:*" "~context:*" \
    "+GET" "+SET" "+DEL" "+EXPIRE" "+TTL" "+EXISTS" "+SETEX"

# ERP engine: connection config cache, sync state
${REDIS_CLI} ACL SETUSER senti-erp-engine on \
    ">$(openssl rand -base64 32)" \
    "~erp:*" "~sync:*" \
    "+GET" "+SET" "+DEL" "+EXPIRE" "+TTL" "+SETEX" "+EXISTS"

# Business engine: GL balance cache, payroll state
${REDIS_CLI} ACL SETUSER senti-business-engine on \
    ">$(openssl rand -base64 32)" \
    "~gl:*" "~payroll:*" "~pos:*" "~treasury:*" \
    "+GET" "+SET" "+DEL" "+EXPIRE" "+TTL" "+SETEX" "+EXISTS" "+INCR"

# Markets: price cache, feed state
${REDIS_CLI} ACL SETUSER senti-markets on \
    ">$(openssl rand -base64 32)" \
    "~market:*" "~price:*" "~feed:*" \
    "+GET" "+SET" "+SETEX" "+EXPIRE" "+HGET" "+HSET" "+HGETALL"

# M-Pesa: idempotency keys, callback dedup
${REDIS_CLI} ACL SETUSER senti-mpesa on \
    ">$(openssl rand -base64 32)" \
    "~mpesa:*" "~idempotency:*" \
    "+GET" "+SET" "+SETEX" "+SETNX" "+DEL" "+EXISTS" "+TTL"

# Currency: FX rate cache
${REDIS_CLI} ACL SETUSER senti-currency on \
    ">$(openssl rand -base64 32)" \
    "~fx:*" "~currency:*" \
    "+GET" "+SET" "+SETEX" "+EXPIRE" "+EXISTS"

# Disable default user
${REDIS_CLI} ACL SETUSER default off

echo "Redis ACLs configured."
${REDIS_CLI} ACL LIST
