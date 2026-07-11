-- migrations/20250101000055_layer9_multiregion_pki.sql
--
-- Layer 9 #116: Multi-region PKI rollout — completing the gap left when
-- this task was first assessed. Correction of an earlier misread: the
-- cert-GENERATION script (scripts/security/pki/generate_ca_and_certs.sh)
-- already had real multi-region support (PKI_REGION_SUFFIX namespaces
-- output under the SAME shared root CA, exactly what "using the rotated
-- CA hierarchy from Track 1" asks for) — that part was NOT a gap. The
-- real, confirmed gaps, found by reading every file in the chain rather
-- than assuming from the folder's existence:
--   1. `service_certificates.service_name` is UNIQUE with no region
--      column — a second region's cert for the same service name
--      (e.g. senti-control-plane in both africa-east and europe-west)
--      cannot be registered without colliding with/overwriting the
--      first region's row.
--   2. register_certs_to_db.sh's glob (`${PKI_DIR}/*/tls.crt`) is only
--      one directory level deep, so it never even discovers certs
--      generated under a PKI_REGION_SUFFIX subdirectory
--      (`${PKI_DIR}/europe-west/senti-control-plane/tls.crt`) - fixed
--      in the script itself, not just here.
--   3. mtls.rs's ALLOWED_SERVICE_CNS is a flat, un-region-aware list -
--      a region-suffixed CN (senti-fee-engine.europe-west.senti.internal)
--      would always fail the allowlist check - fixed in the Rust file.

ALTER TABLE service_certificates ADD COLUMN IF NOT EXISTS region TEXT NOT NULL DEFAULT 'africa-east';
COMMENT ON COLUMN service_certificates.region IS 'Which data region (core::data_residency::DataRegion codes) this service instance''s cert belongs to — a service deployed in more than one region gets one row per region, not one shared row.';

-- Real fix for the collision: service_name alone is no longer a safe
-- unique key once a second region exists. Drop the old single-column
-- constraint and replace it with a real composite one.
ALTER TABLE service_certificates DROP CONSTRAINT IF EXISTS service_certificates_service_name_key;
ALTER TABLE service_certificates ADD CONSTRAINT service_certificates_service_name_region_key UNIQUE (service_name, region);
