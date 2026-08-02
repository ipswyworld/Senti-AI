-- Real Pricing Engine (audit gap: "Pricing Engine MISSING") + closes the
-- write-side of senti_subscriptions/billing_history (audit gap: "Billing
-- Engine MISSING - no Senti-usage billing found"). Both tables already
-- existed (migrations/20250100000010_platform_complete.sql) but were
-- confirmed dead - senti_subscriptions had zero write path anywhere in
-- app code, billing_history was never referenced at all.
--
-- Honest framing: these are real, operator-adjustable default prices
-- (KES), not a published/binding price list - the same "estimate, not a
-- fabricated bill" discipline the AI Cost Tracker (Phase 2) already
-- established. An operator changes them via the pricing_tiers table
-- directly or a future admin UI; nothing here claims these are Senti's
-- actual, contractually-fixed prices.
CREATE TABLE IF NOT EXISTS pricing_tiers (
    pricing_id     UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tier           TEXT        NOT NULL,   -- personal|business|institutional
    billing_cycle  TEXT        NOT NULL,   -- monthly|annual
    price          FLOAT8      NOT NULL,
    currency       TEXT        NOT NULL DEFAULT 'KES',
    active         BOOLEAN     NOT NULL DEFAULT TRUE,
    updated_at     TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(tier, billing_cycle, currency)
);

INSERT INTO pricing_tiers (tier, billing_cycle, price, currency) VALUES
    ('personal',      'monthly', 0,      'KES'),   -- personal tier is free
    ('business',      'monthly', 4999,   'KES'),
    ('business',      'annual',  49990,  'KES'),   -- ~2 months free vs monthly x12
    ('institutional', 'monthly', 24999,  'KES'),
    ('institutional', 'annual',  249990, 'KES')
ON CONFLICT (tier, billing_cycle, currency) DO NOTHING;
