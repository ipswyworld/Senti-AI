-- migrations/20250101000042_can_onboard.sql
--
-- Resolves the canOnboard product decision (SENTI_TODO.md Track 2
-- [Compliance] #3): extends onboarding-capable roles from 5 to 34 —
-- every C-suite ("Chief *") title plus every `*_director`-suffixed role,
-- alongside the existing superadmin/founder/hr_director/hr_manager/hr_bp
-- — matching the exact set now in senti_control_centre/src/lib/roles.ts.
--
-- This column previously did not exist at all; `canOnboard` was
-- TypeScript-only metadata with zero DB persistence and zero enforcement
-- (Team.tsx's invite dropdown showed all 140 roles regardless). This
-- migration adds real persistence; the enforcement fix lives in
-- core/api/src/api/team.rs's invite_member handler and
-- senti_control_centre/src/pages/operations/Team.tsx's invite dropdown.

ALTER TABLE platform_roles ADD COLUMN IF NOT EXISTS can_onboard BOOLEAN NOT NULL DEFAULT FALSE;

UPDATE platform_roles SET can_onboard = TRUE WHERE role_key IN (
    'superadmin', 'founder', 'ceo', 'coo', 'cto', 'cio', 'cfo', 'cpo', 'cdo', 'caio',
    'ciso', 'cro', 'cco', 'clo', 'cmo', 'cro_revenue', 'cco_customer',
    'program_director', 'engineering_director', 'ai_director', 'data_platform_director',
    'product_director', 'finance_director', 'markets_director', 'compliance_director',
    'security_director', 'operations_director', 'research_director',
    'customer_success_director', 'sales_director', 'marketing_director',
    'hr_director', 'hr_manager', 'hr_bp'
);
