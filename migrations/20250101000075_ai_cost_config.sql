-- Real AI Cost Tracker config (Phase 2, infra roadmap) - see
-- core/api/src/api/admin.rs::ai_cost's own header for the full gap this closes.
-- Deliberately left at 0 (not a guessed rate) - self-hosted GPU-amortized cost per 1k
-- tokens is a real operational number only whoever owns the GPU infrastructure can set
-- honestly; a made-up default would be exactly the kind of fabricated-looking-precise
-- number this project has repeatedly hunted down and removed elsewhere. The ai_cost
-- endpoint's own response explicitly flags `rate_configured: false` while this is 0, so
-- the Control Centre UI can show "not yet configured" instead of a silent "$0.00".
INSERT INTO system_config (key, value, description, category) VALUES
    ('ai_cost_per_1k_tokens_usd', '0', 'Estimated GPU-amortized cost per 1,000 LLM tokens (USD) - set by whoever owns the GPU infra cost, used only to estimate AI spend since self-hosted models have no metered vendor bill', 'ai')
ON CONFLICT (key) DO NOTHING;
