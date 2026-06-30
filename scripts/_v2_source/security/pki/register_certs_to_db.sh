#!/usr/bin/env bash
# scripts/security/pki/register_certs_to_db.sh
# Registers all generated service certs into service_certificates table

set -euo pipefail

PKI_DIR="./pki/certs"
DB_URL="${DATABASE_URL}"

for CERT_FILE in "${PKI_DIR}"/*/tls.crt; do
    SVC=$(basename "$(dirname "${CERT_FILE}")")
    CN=$(openssl x509 -in "${CERT_FILE}" -noout -subject | sed 's/.*CN=//')
    SERIAL=$(openssl x509 -in "${CERT_FILE}" -noout -serial | cut -d= -f2)
    FINGERPRINT=$(openssl x509 -in "${CERT_FILE}" -noout -fingerprint -sha256 | cut -d= -f2)
    NOT_BEFORE=$(openssl x509 -in "${CERT_FILE}" -noout -startdate | cut -d= -f2)
    NOT_AFTER=$(openssl x509 -in "${CERT_FILE}" -noout -enddate  | cut -d= -f2)

    psql "${DB_URL}" -c "
        INSERT INTO service_certificates
            (service_name, common_name, serial_number, fingerprint, issued_at, expires_at)
        VALUES
            ('${SVC}', '${CN}', '${SERIAL}', '${FINGERPRINT}',
             '${NOT_BEFORE}'::TIMESTAMPTZ, '${NOT_AFTER}'::TIMESTAMPTZ)
        ON CONFLICT (service_name) DO UPDATE SET
            common_name    = EXCLUDED.common_name,
            serial_number  = EXCLUDED.serial_number,
            fingerprint    = EXCLUDED.fingerprint,
            issued_at      = EXCLUDED.issued_at,
            expires_at     = EXCLUDED.expires_at,
            revoked        = FALSE,
            revoked_at     = NULL;
    "
    echo "Registered: ${SVC} (${FINGERPRINT})"
done
