-- migrations/20250101000110_template_terminology_ai_hints.sql
--
-- new_additions.md Phase 1 items 1+2: give each business template two
-- genuinely-consumed fields.
--
--   terminology     - per-industry vocabulary the AI should use when
--                     talking to a tenant on this template. A SACCO's
--                     "customer" is a "member"; a landlord's is a
--                     "tenant"; an M-Pesa agent's is a "customer" but
--                     their "inventory" is "float". Read at agent-
--                     invocation time (agent_invocation.rs) and prepended
--                     to the resolved system prompt, so Shujaa uses the
--                     right words for that business without a separate
--                     agent per industry.
--   ai_domain_hints - short domain-focus phrases that steer the model's
--                     default expertise for this template (e.g. an
--                     agro-vet tenant -> "seasonal farmer credit, input
--                     stock cycles, chemical expiry tracking"). Same
--                     injection point.
--
-- Both default to empty ({}), so a template with neither set behaves
-- exactly as before - the injection block is skipped entirely when both
-- are empty, never adding noise to the prompt.

ALTER TABLE business_template_catalog
    ADD COLUMN IF NOT EXISTS terminology     JSONB    NOT NULL DEFAULT '{}',
    ADD COLUMN IF NOT EXISTS ai_domain_hints TEXT[]   NOT NULL DEFAULT '{}';

-- Seed the 12 real templates from migration 68. Only genuinely
-- industry-distinct vocabulary/focus - where a template's words and focus
-- are the generic retail defaults, the fields stay empty rather than
-- padding them with restatements of "customer -> customer".

UPDATE business_template_catalog SET
    terminology = '{"customer":"customer","stock":"stock","sale":"sale","debt":"madeni"}',
    ai_domain_hints = ARRAY['fast-moving everyday essentials','heavy informal customer credit (madeni) tracking','thin margins, high transaction count']
    WHERE template_key = 'kiosk';

UPDATE business_template_catalog SET
    terminology = '{"customer":"customer","stock":"stock","aisle":"aisle","shift":"cashier shift"}',
    ai_domain_hints = ARRAY['barcode/aisle-bin inventory','cashier shift reconciliation and till variance','shrinkage and theft-loss control']
    WHERE template_key = 'mini_market';

UPDATE business_template_catalog SET
    terminology = '{"customer":"contractor","quote":"quotation","stock":"stock","credit":"contractor credit"}',
    ai_domain_hints = ARRAY['quotation-to-invoice conversion','multi-unit-of-measure sales','contractor credit accounts and delivery/freight costs']
    WHERE template_key = 'hardware';

UPDATE business_template_catalog SET
    terminology = '{"customer":"customer","recipe":"recipe/BOM","order":"order","deposit":"order deposit"}',
    ai_domain_hints = ARRAY['recipe/BOM ingredient costing','ingredient wastage tracking','customer order deposits']
    WHERE template_key = 'bakery';

UPDATE business_template_catalog SET
    terminology = '{"customer":"customer","table":"table/tab","order":"order","tip":"service charge"}',
    ai_domain_hints = ARRAY['table/tab management','recipe costing and raw-food inventory','food wastage and spoilage']
    WHERE template_key = 'restaurant';

UPDATE business_template_catalog SET
    terminology = '{"customer":"customer","tab":"tab","stock":"liquor/beverage stock","deposit":"bottle/crate deposit"}',
    ai_domain_hints = ARRAY['tab management','bottle/crate deposit liability','liquor shrinkage (tot variance) monitoring']
    WHERE template_key = 'bar';

UPDATE business_template_catalog SET
    terminology = '{"customer":"passenger","staff":"crew","revenue":"route collections","vehicle":"matatu"}',
    ai_domain_hints = ARRAY['route and stage fare collection','fuel and county/stage levy deductions','driver/conductor daily target splits']
    WHERE template_key = 'matatu';

UPDATE business_template_catalog SET
    terminology = '{"customer":"client","staff":"stylist","booking":"appointment","commission":"stylist commission"}',
    ai_domain_hints = ARRAY['booth-rental vs commission splits (house/stylist)','appointment scheduling']
    WHERE template_key = 'salon';

UPDATE business_template_catalog SET
    terminology = '{"customer":"customer","stock":"e-float","commission":"agent commission","balance":"float balance"}',
    ai_domain_hints = ARRAY['M-Pesa/bank-agent float and e-value rebalancing','daily agent commission calculation']
    WHERE template_key = 'mpesa_agent';

UPDATE business_template_catalog SET
    terminology = '{"customer":"tenant","stock":"unit","sale":"rent","deposit":"security deposit"}',
    ai_domain_hints = ARRAY['rent income and arrears tracking','tenant security deposits','property maintenance and utility recharge']
    WHERE template_key = 'property_management';

UPDATE business_template_catalog SET
    terminology = '{"customer":"member","stock":"loan book","sale":"contribution","loan":"member loan"}',
    ai_domain_hints = ARRAY['member contributions and table banking','member loan issuance and interest income','group savings cycles']
    WHERE template_key = 'chama_sacco';

UPDATE business_template_catalog SET
    terminology = '{"customer":"farmer","stock":"chemicals/feed/inputs","credit":"seasonal farmer credit","sale":"sale"}',
    ai_domain_hints = ARRAY['seasonal farmer credit','agricultural input stock cycles','chemical/feed expiry tracking and write-offs']
    WHERE template_key = 'agro_vet';
