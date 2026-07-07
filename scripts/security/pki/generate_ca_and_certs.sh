#!/usr/bin/env bash
# scripts/security/pki/generate_ca_and_certs.sh
# Generates internal CA + per-service certificates for mTLS
# Run once during platform setup; rotate annually

set -euo pipefail

PKI_DIR="./pki"
CA_DIR="${PKI_DIR}/ca"
CERTS_DIR="${PKI_DIR}/certs"
DAYS_CA=3650    # 10 years for internal CA
DAYS_SVC=365    # 1 year per service cert

SERVICES=(
    "senti-control-plane"
    "senti-fee-engine"
    "senti-ml-worker"
    "senti-erp-engine"
    "senti-business-engine"
    "senti-docgen"
    "senti-markets"
    "senti-mpesa"
    "senti-bank-import"
    "senti-currency"
    "senti-search"
    "senti-subscriptions"
    "senti-scheduled-jobs"
    "senti-validation-service"
    "senti-kafka-broker"
    "senti-redis"
)

mkdir -p "${CA_DIR}" "${CERTS_DIR}"

# ── STEP 1: Generate Root CA ──────────────────────────────────
echo "Generating Senti Internal Root CA..."

openssl genrsa -out "${CA_DIR}/ca.key" 4096

openssl req -new -x509 \
    -key "${CA_DIR}/ca.key" \
    -out "${CA_DIR}/ca.crt" \
    -days ${DAYS_CA} \
    -subj "/C=KE/ST=Nairobi/L=Nairobi/O=Senti AI/OU=Platform Security/CN=Senti Internal CA" \
    -extensions v3_ca \
    -config <(cat /etc/ssl/openssl.cnf; echo "[v3_ca]
basicConstraints=critical,CA:TRUE
keyUsage=critical,keyCertSign,cRLSign
subjectKeyIdentifier=hash")

echo "Root CA generated: ${CA_DIR}/ca.crt"

# ── STEP 2: Generate per-service certs ───────────────────────
for SVC in "${SERVICES[@]}"; do
    SVC_DIR="${CERTS_DIR}/${SVC}"
    mkdir -p "${SVC_DIR}"

    echo "Generating cert for: ${SVC}"

    # Private key (2048-bit per service)
    openssl genrsa -out "${SVC_DIR}/tls.key" 2048

    # CSR
    openssl req -new \
        -key "${SVC_DIR}/tls.key" \
        -out "${SVC_DIR}/tls.csr" \
        -subj "/C=KE/ST=Nairobi/O=Senti AI/OU=Services/CN=${SVC}.senti.internal"

    # Sign with internal CA
    openssl x509 -req \
        -in "${SVC_DIR}/tls.csr" \
        -CA "${CA_DIR}/ca.crt" \
        -CAkey "${CA_DIR}/ca.key" \
        -CAcreateserial \
        -out "${SVC_DIR}/tls.crt" \
        -days ${DAYS_SVC} \
        -extensions v3_req \
        -extfile <(cat <<EOF
[v3_req]
basicConstraints=CA:FALSE
keyUsage=critical,digitalSignature,keyEncipherment
extendedKeyUsage=serverAuth,clientAuth
subjectAltName=DNS:${SVC}.senti.internal,DNS:localhost,IP:127.0.0.1
EOF
)
    # Cleanup CSR
    rm "${SVC_DIR}/tls.csr"

    echo "  cert: ${SVC_DIR}/tls.crt"
    echo "  key:  ${SVC_DIR}/tls.key"
done

# ── STEP 3: Bundle CA chain for services ─────────────────────
cp "${CA_DIR}/ca.crt" "${PKI_DIR}/ca-bundle.crt"

echo ""
echo "PKI generation complete."
echo "CA:       ${CA_DIR}/ca.crt"
echo "Services: ${CERTS_DIR}/"
echo ""
echo "Next steps:"
echo "  1. Store private keys in Google Secret Manager (never commit to git)"
echo "  2. Register fingerprints in service_certificates table"
echo "  3. Configure each service to present its cert on outbound connections"
echo "  4. Set MTLS_CA_PATH, MTLS_CERT_PATH, MTLS_KEY_PATH env vars per service"
