#!/usr/bin/env bash
# scripts/security/pki/register_certs_to_db.sh
# Registers all generated service certs into service_certificates table
#
# Layer 9 #116: real multi-region fix. Two bugs found and fixed here:
#   1. The old single-level glob (`${PKI_DIR}/*/tls.crt`) never found
#      certs generate_ca_and_certs.sh wrote under a PKI_REGION_SUFFIX
#      subdirectory (`${PKI_DIR}/europe-west/senti-control-plane/tls.crt`)
#      — a region-namespaced generation run would produce real certs
#      this script silently never registered. Now walks both
#      `${PKI_DIR}/*/tls.crt` (unregioned, backward compatible with
#      every existing single-region deployment) AND
#      `${PKI_DIR}/*/*/tls.crt` (region-namespaced) explicitly.
#   2. `service_name` alone stopped being a safe unique key the moment
#      a second region can exist — migrations/20250101000055 already
#      widened the real DB constraint to (service_name, region); this
#      script now extracts the region from the path (the parent-of-
#      parent directory name for a region-namespaced cert, 'africa-east'
#      — this platform's one live region — for an unregioned one) and
#      passes it through, matching ON CONFLICT (service_name, region).

set -euo pipefail

PKI_DIR="./pki/certs"
DB_URL="${DATABASE_URL}"
DEFAULT_REGION="${DEFAULT_PKI_REGION:-africa-east}"

register_cert() {
    local CERT_FILE="$1"
    local REGION="$2"
    local SVC
    SVC=$(basename "$(dirname "${CERT_FILE}")")
    local CN SERIAL FINGERPRINT NOT_BEFORE NOT_AFTER
    CN=$(openssl x509 -in "${CERT_FILE}" -noout -subject | sed 's/.*CN=//')
    SERIAL=$(openssl x509 -in "${CERT_FILE}" -noout -serial | cut -d= -f2)
    FINGERPRINT=$(openssl x509 -in "${CERT_FILE}" -noout -fingerprint -sha256 | cut -d= -f2)
    NOT_BEFORE=$(openssl x509 -in "${CERT_FILE}" -noout -startdate | cut -d= -f2)
    NOT_AFTER=$(openssl x509 -in "${CERT_FILE}" -noout -enddate  | cut -d= -f2)

    psql "${DB_URL}" -c "
        INSERT INTO service_certificates
            (service_name, region, common_name, serial_number, fingerprint, issued_at, expires_at)
        VALUES
            ('${SVC}', '${REGION}', '${CN}', '${SERIAL}', '${FINGERPRINT}',
             '${NOT_BEFORE}'::TIMESTAMPTZ, '${NOT_AFTER}'::TIMESTAMPTZ)
        ON CONFLICT (service_name, region) DO UPDATE SET
            common_name    = EXCLUDED.common_name,
            serial_number  = EXCLUDED.serial_number,
            fingerprint    = EXCLUDED.fingerprint,
            issued_at      = EXCLUDED.issued_at,
            expires_at     = EXCLUDED.expires_at,
            revoked        = FALSE,
            revoked_at     = NULL;
    "
    echo "Registered: ${SVC} [${REGION}] (${FINGERPRINT})"
}

# Unregioned certs — ${PKI_DIR}/<service>/tls.crt — this platform's one
# live region today, and every pre-existing deployment's exact prior
# behavior (registered under DEFAULT_REGION, not silently skipped).
for CERT_FILE in "${PKI_DIR}"/*/tls.crt; do
    [ -f "${CERT_FILE}" ] || continue
    register_cert "${CERT_FILE}" "${DEFAULT_REGION}"
done

# Region-namespaced certs — ${PKI_DIR}/<region>/<service>/tls.crt — the
# real gap this fix closes.
for CERT_FILE in "${PKI_DIR}"/*/*/tls.crt; do
    [ -f "${CERT_FILE}" ] || continue
    REGION_DIR=$(basename "$(dirname "$(dirname "${CERT_FILE}")")")
    register_cert "${CERT_FILE}" "${REGION_DIR}"
done
