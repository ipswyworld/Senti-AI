#!/usr/bin/env bash
# scripts/security/pki/generate_ca_and_certs.sh
# Generates internal CA + per-service certificates for mTLS
# Run once during platform setup; rotate annually
#
# Track 3 Wave 3.7: multi-region PKI readiness. Two changes from the
# Kenya-only original:
#   1. Country/state/locality are now parameterized (PKI_COUNTRY_CODE/
#      PKI_STATE/PKI_LOCALITY env vars), defaulting to the original
#      hardcoded KE/Nairobi values so an unparameterized run behaves
#      exactly as before.
#   2. The CA itself is no longer unconditionally regenerated on every
#      run. A second region's certs need to chain to the SAME root of
#      trust every other service already trusts — blindly re-running the
#      original script for a new region would silently rotate the CA out
#      from under every already-issued cert. CA generation now only
#      happens if ca.crt/ca.key don't already exist, or if
#      FORCE_CA_ROTATION=true is explicitly set (the genuine annual-
#      rotation case).
#   3. PKI_REGION_SUFFIX (optional) namespaces the SERVICES array's
#      output under `${CERTS_DIR}/${PKI_REGION_SUFFIX}/` instead of
#      `${CERTS_DIR}/` directly, so a second region's cert set doesn't
#      overwrite the first region's — both sign against the one shared
#      CA above.

set -euo pipefail

PKI_COUNTRY_CODE="${PKI_COUNTRY_CODE:-KE}"
PKI_STATE="${PKI_STATE:-Nairobi}"
PKI_LOCALITY="${PKI_LOCALITY:-Nairobi}"
PKI_REGION_SUFFIX="${PKI_REGION_SUFFIX:-}"
FORCE_CA_ROTATION="${FORCE_CA_ROTATION:-false}"

# On Windows/MSYS Git-Bash, a bare argument that starts with a single "/"
# (like our -subj "/C=KE/...") gets silently rewritten into a Windows path
# by MSYS's path-conversion heuristic (it doesn't know the difference between
# "this is a real path" and "this string just happens to start with /"). We
# can't blanket-disable path conversion (MSYS_NO_PATHCONV) because the genuine
# file-path arguments elsewhere (-config, -extfile, -CA, -CAkey, ...) still
# need real conversion to a Windows path to be openable by native openssl.exe.
# Instead, the two `openssl req` calls below that take -subj are prefixed with
# a scoped MSYS2_ARG_CONV_EXCL for just that invocation, excluding only
# arguments starting with "/C=" from conversion — everything else in the
# script still converts normally. This has no effect on Linux/macOS (the
# variable is simply unused there).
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

# ── STEP 0: Resolve the system openssl.cnf portably ──────────
# Don't hardcode /etc/ssl/openssl.cnf — that path doesn't exist on every
# platform this script runs on (e.g. Windows/MSYS puts it under
# /mingw64/etc/ssl/). Respect an explicit OPENSSL_CONF override first,
# then derive it from `openssl version -d` (OPENSSLDIR), which is correct
# on every platform OpenSSL itself runs on.
if [ -n "${OPENSSL_CONF:-}" ] && [ -f "${OPENSSL_CONF}" ]; then
    SYSTEM_OPENSSL_CNF="${OPENSSL_CONF}"
else
    OPENSSLDIR="$(openssl version -d | sed -n 's/OPENSSLDIR: "\(.*\)"/\1/p')"
    SYSTEM_OPENSSL_CNF="${OPENSSLDIR}/openssl.cnf"
fi
if [ ! -f "${SYSTEM_OPENSSL_CNF}" ]; then
    echo "ERROR: could not locate a usable openssl.cnf (looked at ${SYSTEM_OPENSSL_CNF})." >&2
    echo "Set OPENSSL_CONF to a valid openssl.cnf path and re-run." >&2
    exit 1
fi
# Pin OPENSSL_CONF for every openssl invocation in this script, in case some
# other locally-installed tool (seen in practice: PostgreSQL's psqlODBC) has
# set a global OPENSSL_CONF pointing at a config that isn't actually readable
# in this shell — every `openssl` call below should use the same known-good
# config we just resolved, not whatever happens to be in the ambient environment.
export OPENSSL_CONF="${SYSTEM_OPENSSL_CNF}"

# ── STEP 1: Generate Root CA (skipped if one already exists, unless
#            FORCE_CA_ROTATION=true — see header note) ───────────────
if [ -f "${CA_DIR}/ca.crt" ] && [ -f "${CA_DIR}/ca.key" ] && [ "${FORCE_CA_ROTATION}" != "true" ]; then
    echo "Existing CA found at ${CA_DIR}/ca.crt — reusing it (set FORCE_CA_ROTATION=true to rotate instead)."
else
    echo "Generating Senti Internal Root CA..."

    openssl genrsa -out "${CA_DIR}/ca.key" 4096

    # Use a real temp file instead of process substitution (<(...)) — MSYS/Git-Bash's
    # /proc/<pid>/fd/<n> paths aren't understood by the native Windows openssl.exe
    # binary, so process substitution silently fails there. A plain temp file works
    # identically on every platform, including Linux CI.
    CA_CNF_TMP="$(mktemp)"
    trap 'rm -f "${CA_CNF_TMP}"' EXIT
    cat "${SYSTEM_OPENSSL_CNF}" > "${CA_CNF_TMP}"
    cat >> "${CA_CNF_TMP}" <<'EOF'
[v3_ca]
basicConstraints=critical,CA:TRUE
keyUsage=critical,keyCertSign,cRLSign
subjectKeyIdentifier=hash
EOF

    MSYS2_ARG_CONV_EXCL="/C=" openssl req -new -x509 \
        -key "${CA_DIR}/ca.key" \
        -out "${CA_DIR}/ca.crt" \
        -days ${DAYS_CA} \
        -subj "/C=${PKI_COUNTRY_CODE}/ST=${PKI_STATE}/L=${PKI_LOCALITY}/O=Senti AI/OU=Platform Security/CN=Senti Internal CA" \
        -extensions v3_ca \
        -config "${CA_CNF_TMP}"

    rm -f "${CA_CNF_TMP}"
    trap - EXIT

    echo "Root CA generated: ${CA_DIR}/ca.crt"
fi

# ── STEP 2: Generate per-service certs ───────────────────────
# When PKI_REGION_SUFFIX is set, output goes under a region-namespaced
# subdirectory and the CN/SAN carry the region too, so a second region's
# cert set can't collide with (or be silently confused for) the first
# region's — both still sign against the one CA from Step 1.
CERT_OUTPUT_DIR="${CERTS_DIR}"
CN_SUFFIX=""
if [ -n "${PKI_REGION_SUFFIX}" ]; then
    CERT_OUTPUT_DIR="${CERTS_DIR}/${PKI_REGION_SUFFIX}"
    CN_SUFFIX=".${PKI_REGION_SUFFIX}"
fi

for SVC in "${SERVICES[@]}"; do
    SVC_DIR="${CERT_OUTPUT_DIR}/${SVC}"
    mkdir -p "${SVC_DIR}"

    echo "Generating cert for: ${SVC}${CN_SUFFIX}"

    # Private key (2048-bit per service)
    openssl genrsa -out "${SVC_DIR}/tls.key" 2048

    # CSR
    MSYS2_ARG_CONV_EXCL="/C=" openssl req -new \
        -key "${SVC_DIR}/tls.key" \
        -out "${SVC_DIR}/tls.csr" \
        -subj "/C=${PKI_COUNTRY_CODE}/ST=${PKI_STATE}/O=Senti AI/OU=Services/CN=${SVC}${CN_SUFFIX}.senti.internal"

    # Sign with internal CA (real temp file, not process substitution — see note above)
    SVC_EXT_TMP="$(mktemp)"
    cat > "${SVC_EXT_TMP}" <<EOF
[v3_req]
basicConstraints=CA:FALSE
keyUsage=critical,digitalSignature,keyEncipherment
extendedKeyUsage=serverAuth,clientAuth
subjectAltName=DNS:${SVC}${CN_SUFFIX}.senti.internal,DNS:localhost,IP:127.0.0.1
EOF

    openssl x509 -req \
        -in "${SVC_DIR}/tls.csr" \
        -CA "${CA_DIR}/ca.crt" \
        -CAkey "${CA_DIR}/ca.key" \
        -CAcreateserial \
        -out "${SVC_DIR}/tls.crt" \
        -days ${DAYS_SVC} \
        -extensions v3_req \
        -extfile "${SVC_EXT_TMP}"

    rm -f "${SVC_EXT_TMP}"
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
echo "Services: ${CERT_OUTPUT_DIR}/"
echo ""
echo "Next steps:"
echo "  1. Store private keys in Google Secret Manager (never commit to git)"
echo "  2. Register fingerprints in service_certificates table"
echo "  3. Configure each service to present its cert on outbound connections"
echo "  4. Set MTLS_CA_PATH, MTLS_CERT_PATH, MTLS_KEY_PATH env vars per service"
