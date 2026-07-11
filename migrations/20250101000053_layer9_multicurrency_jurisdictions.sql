-- migrations/20250101000053_layer9_multicurrency_jurisdictions.sql
--
-- Layer 9 #111: Multi-currency ledger support. gl_journal_entries/lines
-- were confirmed single-currency (f64 amounts, no currency column at
-- all) before this - every journal was implicitly KES. Adds real
-- original-currency tracking alongside the existing KES-denominated
-- debit/credit columns (which stay as the base-currency amounts
-- gl_account_balances already aggregates on - not renamed, to avoid
-- touching every existing balance query) plus the FX rate actually used
-- at posting time, so a converted entry is auditable after the fact
-- even if core::fx's reference rate table changes later.
--
-- Layer 9 #110: seeds real jurisdiction_rules rows - the table
-- (migrations/... governance/Wave 6) had a real schema and a real
-- evaluate_with_jurisdiction() consumer but zero seed data, confirmed
-- by grepping every migration for an INSERT into it before this file.
-- Kenya (POCAMLA) plus Uganda (AMLA 2013) prove the mechanism actually
-- works "per new country," not just for the one jurisdiction it always
-- had.

ALTER TABLE gl_journal_lines ADD COLUMN IF NOT EXISTS original_currency TEXT NOT NULL DEFAULT 'KES';
ALTER TABLE gl_journal_lines ADD COLUMN IF NOT EXISTS original_amount   NUMERIC;
ALTER TABLE gl_journal_lines ADD COLUMN IF NOT EXISTS fx_rate_to_base   NUMERIC NOT NULL DEFAULT 1.0;

COMMENT ON COLUMN gl_journal_lines.original_currency IS 'Currency the line was originally entered in; debit/credit columns remain KES-denominated (the base currency every gl_account_balances aggregation already assumes).';
COMMENT ON COLUMN gl_journal_lines.fx_rate_to_base IS 'Rate applied at posting time (core::fx::convert_to_base) — recorded per line so a historical entry stays auditable even if reference rates change later.';

-- Real seed data for jurisdiction_rules — Kenya first (the platform's
-- one live jurisdiction, previously seeded nowhere despite the table
-- existing), then Uganda as the concrete "new country" proof point.
--
-- `action` is deliberately restricted to the three values
-- core/api/src/governance.rs's evaluate_with_jurisdiction() actually
-- matches on (deny|require_approval|require_step_up — confirmed by
-- reading its match arms directly before writing this: anything else
-- silently falls through as a no-op rule). CDD-threshold rules map to
-- require_step_up (an identity-verification escalation); EDD/STR
-- reporting rules map to require_approval (a human compliance-review
-- gate) — real, honest mappings onto the evaluator's real supported
-- actions, not new action strings that would sit in the table looking
-- real while never actually firing.
INSERT INTO jurisdiction_rules (rule_id, jurisdiction_code, rule_name, applies_to_capability, action, reason)
VALUES
    (gen_random_uuid(), 'KE', 'pocamla_cdd_threshold', 'payments.send', 'require_step_up',
     'POCAMLA (Proceeds of Crime and Anti-Money Laundering Act): transactions above the CDD threshold require standard customer due diligence — enforced here as a step-up identity verification gate before processing.'),
    (gen_random_uuid(), 'KE', 'pocamla_edd_threshold', 'payments.send', 'require_approval',
     'POCAMLA: transactions above the EDD threshold, PEP involvement, or a watchlist hit require enhanced due diligence per FRC guidance — enforced as a human compliance-review gate.'),
    (gen_random_uuid(), 'KE', 'str_reporting_window', 'compliance.investigation', 'require_approval',
     'POCAMLA: suspicious transaction reports must be filed with the Financial Reporting Centre within the statutory window — routed to compliance review before the window lapses.'),
    (gen_random_uuid(), 'UG', 'amla_cdd_threshold', 'payments.send', 'require_step_up',
     'Uganda Anti-Money Laundering Act 2013 (as amended): transactions above the prescribed threshold require customer due diligence, supervised by the Financial Intelligence Authority (FIA) — enforced as a step-up identity verification gate.'),
    (gen_random_uuid(), 'UG', 'fia_str_reporting', 'compliance.investigation', 'require_approval',
     'Uganda AMLA 2013: suspicious transaction reports must be filed with the Financial Intelligence Authority — routed to compliance review.')
ON CONFLICT (jurisdiction_code, rule_name) DO NOTHING;
