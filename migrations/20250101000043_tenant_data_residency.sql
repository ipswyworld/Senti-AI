-- migrations/20250101000043_tenant_data_residency.sql
--
-- Data residency — Track 3 completion pass. Adds the tenant-level region
-- tag that `platform/geography_truth`'s `CountryProfile.data_residency_region`
-- field was always meant to feed (see that crate's own doc comment: "the
-- field this decision hangs on"). Populated going forward at tenant
-- creation (core/api/src/api/handlers/auth.rs's business_register) from
-- a real geography_truth::lookup() call, not a placeholder.
--
-- Honest scope note (matches this whole pass's pattern of stating limits
-- plainly): this is the schema + tagging half. Actual cross-region
-- query-routing middleware — choosing which regional Postgres instance a
-- request should hit based on this column — needs a second live region
-- to build and verify against, which isn't available in this
-- environment. Existing tenants default to 'africa_east' (Kenya, this
-- platform's home region) rather than being left NULL.

ALTER TABLE tenants ADD COLUMN IF NOT EXISTS data_residency_region TEXT NOT NULL DEFAULT 'africa_east';
COMMENT ON COLUMN tenants.data_residency_region IS
    'Matches senti_geography_truth::CountryProfile.data_residency_region — set at tenant creation from the registering business''s country. Not yet used for actual cross-region query routing (needs a second live region to build/verify).';
