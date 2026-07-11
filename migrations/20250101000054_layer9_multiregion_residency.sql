-- migrations/20250101000054_layer9_multiregion_residency.sql
--
-- Layer 9 #113: Multi-region data residency. The backlog explicitly
-- frames this as "LOW until a first non-Kenya customer is signed, but
-- decide the storage-tiering/partitioning design now" — this migration
-- is that design decision made concrete: a real `region` column on
-- `tenants`, defaulted to the one region actually live today
-- ('africa-east'), so every existing tenant keeps working unchanged
-- while new tenants can declare a residency requirement the platform
-- can act on once a second region is actually provisioned.

ALTER TABLE tenants ADD COLUMN IF NOT EXISTS data_region TEXT NOT NULL DEFAULT 'africa-east';
COMMENT ON COLUMN tenants.data_region IS 'Data residency region (africa-east|europe-west|na-east|asia-south, per Track 3''s named regions) — determines which regional Postgres/ClickHouse/storage bucket a tenant''s data lives in once multi-region is actually provisioned. Single-region deployment today: every tenant is africa-east.';

CREATE INDEX IF NOT EXISTS idx_tenants_data_region ON tenants(data_region);
