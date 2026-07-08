#!/bin/sh
# core/validation/java_validation_service/entrypoint.sh
#
# application.yml configures Spring's embedded server for mutual TLS,
# reading PKCS12 keystore/truststore files:
#   server.ssl.key-store   = /etc/senti/pki/certs/senti-validation-service/keystore.p12
#   server.ssl.trust-store = /etc/senti/pki/ca/truststore.p12
#
# But the platform's PKI tooling (scripts/security/pki/generate_ca_and_certs.sh)
# only produces PEM files (tls.crt/tls.key/ca.crt) — no PKCS12 keystores exist
# anywhere. This entrypoint converts the mounted PEM cert/key/CA into the
# PKCS12 files Spring expects, then hands off to the actual application.
# Regenerating on every start is cheap and means a cert rotation just needs a
# container restart, not a separate manual keystore-rebuild step.

set -eu

# Source PEM material: mounted read-only from the shared platform PKI volume.
CERT_DIR="${VALIDATION_CERT_DIR:-/etc/senti/pki/certs/senti-validation-service}"
CA_DIR="${VALIDATION_CA_DIR:-/etc/senti/pki/ca}"
# Generated PKCS12 output: a container-local, writable directory — never
# written back into the read-only PKI mount, so this container never needs
# write access to certs/keys shared with every other service.
KEYSTORE_DIR="/app/keystores"

: "${VALIDATION_KEYSTORE_PASSWORD:?VALIDATION_KEYSTORE_PASSWORD must be set}"
: "${VALIDATION_TRUSTSTORE_PASSWORD:?VALIDATION_TRUSTSTORE_PASSWORD must be set}"

if [ ! -f "${CERT_DIR}/tls.crt" ] || [ ! -f "${CERT_DIR}/tls.key" ]; then
    echo "FATAL: expected ${CERT_DIR}/tls.crt and tls.key (mount the service's PKI cert directory)." >&2
    exit 1
fi
if [ ! -f "${CA_DIR}/ca.crt" ]; then
    echo "FATAL: expected ${CA_DIR}/ca.crt (mount the platform CA directory)." >&2
    exit 1
fi

mkdir -p "${KEYSTORE_DIR}"

echo "Building PKCS12 keystore from ${CERT_DIR}/tls.{crt,key}..."
openssl pkcs12 -export \
    -in "${CERT_DIR}/tls.crt" \
    -inkey "${CERT_DIR}/tls.key" \
    -name senti-validation-service \
    -out "${KEYSTORE_DIR}/keystore.p12" \
    -passout "pass:${VALIDATION_KEYSTORE_PASSWORD}"

echo "Building PKCS12 truststore from ${CA_DIR}/ca.crt..."
rm -f "${KEYSTORE_DIR}/truststore.p12"
keytool -importcert -noprompt \
    -alias senti-internal-ca \
    -file "${CA_DIR}/ca.crt" \
    -keystore "${KEYSTORE_DIR}/truststore.p12" \
    -storetype PKCS12 \
    -storepass "${VALIDATION_TRUSTSTORE_PASSWORD}"

exec java -jar /app/app.jar
