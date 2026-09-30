-- migrations/20250101000018_senti_markets_full.sql

-- ═══════════════════════════════════════════════════════════════
-- UNIVERSAL INSTRUMENT ONTOLOGY
-- Single identity layer for every tradeable instrument globally
-- ═══════════════════════════════════════════════════════════════

CREATE TABLE IF NOT EXISTS instruments (
    instrument_id   UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    -- Identity
    symbol          TEXT        NOT NULL,          -- Normalized symbol e.g. AAPL, EURUSD, BTC
    ticker          TEXT        NOT NULL,          -- Exchange-native ticker
    exchange        TEXT        NOT NULL,          -- NYSE, NSE, LSE, FOREX, CRYPTO
    exchange_suffix TEXT,                          -- .KE, .L, .TO etc
    yf_symbol       TEXT,                          -- yfinance symbol e.g. AAPL, EURUSD=X
    -- Classification
    asset_class     TEXT        NOT NULL,          -- equity|forex|crypto|index|commodity|bond|etf|futures
    instrument_type TEXT        NOT NULL DEFAULT 'spot', -- spot|futures|option|perpetual
    sector          TEXT,                          -- Technology, Financials, Energy etc
    industry        TEXT,
    region          TEXT        NOT NULL DEFAULT 'global', -- us|europe|asia|africa|latam|mena|global
    country         TEXT,                          -- ISO country code
    -- Metadata
    name            TEXT        NOT NULL,
    description     TEXT,
    currency        TEXT        NOT NULL DEFAULT 'USD',
    base_currency   TEXT,                          -- For forex: EUR in EURUSD
    quote_currency  TEXT,                          -- For forex: USD in EURUSD
    -- Trading characteristics
    lot_size        NUMERIC(18,8) NOT NULL DEFAULT 1,
    tick_size       NUMERIC(18,8),
    avg_spread_pips NUMERIC(8,4),
    typical_daily_vol NUMERIC(18,2),
    -- Status
    is_active       BOOLEAN     NOT NULL DEFAULT TRUE,
    listed_at       DATE,
    delisted_at     DATE,
    -- External IDs
    isin            TEXT,
    figi            TEXT,
    cusip           TEXT,
    sedol           TEXT,
    -- Data quality
    data_start_date DATE,
    last_price_at   TIMESTAMPTZ,
    coverage_quality TEXT       NOT NULL DEFAULT 'good', -- excellent|good|partial|poor
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(symbol, exchange)
);
CREATE INDEX idx_inst_symbol      ON instruments(symbol, is_active);
CREATE INDEX idx_inst_asset_class ON instruments(asset_class, region);
CREATE INDEX idx_inst_exchange    ON instruments(exchange, is_active);
CREATE INDEX idx_inst_sector      ON instruments(sector) WHERE sector IS NOT NULL;

-- Seed core instruments
INSERT INTO instruments
    (symbol, ticker, exchange, yf_symbol, asset_class, region, country, name, currency, base_currency, quote_currency)
VALUES
-- ── US EQUITIES (Major) ───────────────────────────────────────
('AAPL',  'AAPL',  'NASDAQ', 'AAPL',   'equity', 'us',     'US', 'Apple Inc.',                'USD', NULL, NULL),
('MSFT',  'MSFT',  'NASDAQ', 'MSFT',   'equity', 'us',     'US', 'Microsoft Corporation',     'USD', NULL, NULL),
('GOOGL', 'GOOGL', 'NASDAQ', 'GOOGL',  'equity', 'us',     'US', 'Alphabet Inc.',             'USD', NULL, NULL),
('AMZN',  'AMZN',  'NASDAQ', 'AMZN',   'equity', 'us',     'US', 'Amazon.com Inc.',           'USD', NULL, NULL),
('NVDA',  'NVDA',  'NASDAQ', 'NVDA',   'equity', 'us',     'US', 'NVIDIA Corporation',        'USD', NULL, NULL),
('META',  'META',  'NASDAQ', 'META',   'equity', 'us',     'US', 'Meta Platforms Inc.',       'USD', NULL, NULL),
('TSLA',  'TSLA',  'NASDAQ', 'TSLA',   'equity', 'us',     'US', 'Tesla Inc.',                'USD', NULL, NULL),
('JPM',   'JPM',   'NYSE',   'JPM',    'equity', 'us',     'US', 'JPMorgan Chase & Co.',      'USD', NULL, NULL),
('GS',    'GS',    'NYSE',   'GS',     'equity', 'us',     'US', 'Goldman Sachs Group Inc.',  'USD', NULL, NULL),
('SPY',   'SPY',   'NYSE',   'SPY',    'etf',    'us',     'US', 'SPDR S&P 500 ETF Trust',   'USD', NULL, NULL),
('QQQ',   'QQQ',   'NASDAQ', 'QQQ',    'etf',    'us',     'US', 'Invesco QQQ Trust',        'USD', NULL, NULL),
-- ── US INDICES ────────────────────────────────────────────────
('SPX',   '^GSPC', 'INDEX',  '^GSPC',  'index',  'us',     'US', 'S&P 500 Index',             'USD', NULL, NULL),
('NDX',   '^NDX',  'INDEX',  '^NDX',   'index',  'us',     'US', 'NASDAQ-100 Index',          'USD', NULL, NULL),
('DJI',   '^DJI',  'INDEX',  '^DJI',   'index',  'us',     'US', 'Dow Jones Industrial Avg', 'USD', NULL, NULL),
('VIX',   '^VIX',  'INDEX',  '^VIX',   'index',  'us',     'US', 'CBOE Volatility Index',    'USD', NULL, NULL),
-- ── EUROPEAN EQUITIES + INDICES ───────────────────────────────
('DAX',   '^GDAXI','INDEX',  '^GDAXI', 'index',  'europe', 'DE', 'DAX Performance Index',    'EUR', NULL, NULL),
('FTSE',  '^FTSE', 'INDEX',  '^FTSE',  'index',  'europe', 'GB', 'FTSE 100 Index',           'GBP', NULL, NULL),
('CAC40', '^FCHI', 'INDEX',  '^FCHI',  'index',  'europe', 'FR', 'CAC 40 Index',             'EUR', NULL, NULL),
('AEX',   '^AEX',  'INDEX',  '^AEX',   'index',  'europe', 'NL', 'AEX Index',                'EUR', NULL, NULL),
-- ── ASIAN INDICES ─────────────────────────────────────────────
('NIKKEI','^N225', 'INDEX',  '^N225',  'index',  'asia',   'JP', 'Nikkei 225 Index',         'JPY', NULL, NULL),
('HSI',   '^HSI',  'INDEX',  '^HSI',   'index',  'asia',   'HK', 'Hang Seng Index',          'HKD', NULL, NULL),
('SSE',   '000001.SS','INDEX','000001.SS','index','asia',  'CN', 'Shanghai Composite',       'CNY', NULL, NULL),
('SENSEX','^BSESN','INDEX',  '^BSESN', 'index',  'asia',   'IN', 'BSE Sensex Index',         'INR', NULL, NULL),
-- ── AFRICAN INDICES ───────────────────────────────────────────
('NSE20', '^N20',  'NSE',    '^N20',   'index',  'africa', 'KE', 'NSE 20 Share Index',       'KES', NULL, NULL),
('JSE',   '^JN0I', 'JSE',    '^JN0I',  'index',  'africa', 'ZA', 'JSE All Share Index',      'ZAR', NULL, NULL),
-- ── FOREX MAJORS ──────────────────────────────────────────────
('EURUSD','EURUSD','FOREX',  'EURUSD=X','forex', 'global', NULL, 'Euro / US Dollar',          'USD', 'EUR', 'USD'),
('GBPUSD','GBPUSD','FOREX',  'GBPUSD=X','forex', 'global', NULL, 'British Pound / US Dollar', 'USD', 'GBP', 'USD'),
('USDJPY','USDJPY','FOREX',  'USDJPY=X','forex', 'global', NULL, 'US Dollar / Japanese Yen', 'JPY', 'USD', 'JPY'),
('USDCHF','USDCHF','FOREX',  'USDCHF=X','forex', 'global', NULL, 'US Dollar / Swiss Franc',  'CHF', 'USD', 'CHF'),
('AUDUSD','AUDUSD','FOREX',  'AUDUSD=X','forex', 'global', NULL, 'Australian Dollar / USD',  'USD', 'AUD', 'USD'),
('USDCAD','USDCAD','FOREX',  'USDCAD=X','forex', 'global', NULL, 'US Dollar / Canadian Dollar','CAD','USD','CAD'),
('NZDUSD','NZDUSD','FOREX',  'NZDUSD=X','forex', 'global', NULL, 'New Zealand Dollar / USD', 'USD', 'NZD', 'USD'),
-- ── FOREX CROSSES ─────────────────────────────────────────────
('EURGBP','EURGBP','FOREX',  'EURGBP=X','forex', 'global', NULL, 'Euro / British Pound',     'GBP', 'EUR', 'GBP'),
('EURJPY','EURJPY','FOREX',  'EURJPY=X','forex', 'global', NULL, 'Euro / Japanese Yen',      'JPY', 'EUR', 'JPY'),
('GBPJPY','GBPJPY','FOREX',  'GBPJPY=X','forex', 'global', NULL, 'British Pound / Yen',      'JPY', 'GBP', 'JPY'),
-- ── AFRICAN FOREX ─────────────────────────────────────────────
('USDKES','USDKES','FOREX',  'USDKES=X','forex', 'africa', 'KE', 'US Dollar / Kenya Shilling','KES','USD','KES'),
('USDNGN','USDNGN','FOREX',  'USDNGN=X','forex', 'africa', 'NG', 'US Dollar / Nigerian Naira','NGN','USD','NGN'),
('USDZAR','USDZAR','FOREX',  'USDZAR=X','forex', 'africa', 'ZA', 'US Dollar / South African Rand','ZAR','USD','ZAR'),
('USDGHS','USDGHS','FOREX',  'USDGHS=X','forex', 'africa', 'GH', 'US Dollar / Ghanaian Cedi','GHS','USD','GHS'),
-- ── CRYPTO ────────────────────────────────────────────────────
('BTCUSD','BTC-USD','CRYPTO','BTC-USD', 'crypto', 'global', NULL, 'Bitcoin / USD',            'USD', 'BTC', 'USD'),
('ETHUSD','ETH-USD','CRYPTO','ETH-USD', 'crypto', 'global', NULL, 'Ethereum / USD',           'USD', 'ETH', 'USD'),
('BNBUSD','BNB-USD','CRYPTO','BNB-USD', 'crypto', 'global', NULL, 'BNB / USD',                'USD', 'BNB', 'USD'),
('SOLUSD','SOL-USD','CRYPTO','SOL-USD', 'crypto', 'global', NULL, 'Solana / USD',             'USD', 'SOL', 'USD'),
('XRPUSD','XRP-USD','CRYPTO','XRP-USD', 'crypto', 'global', NULL, 'XRP / USD',                'USD', 'XRP', 'USD'),
-- ── COMMODITIES ───────────────────────────────────────────────
('XAUUSD','GC=F',  'COMMOD', 'GC=F',   'commodity','global',NULL, 'Gold / USD (Futures)',     'USD', 'XAU', 'USD'),
('XAGUSD','SI=F',  'COMMOD', 'SI=F',   'commodity','global',NULL, 'Silver / USD (Futures)',   'USD', 'XAG', 'USD'),
('CL',    'CL=F',  'COMMOD', 'CL=F',   'commodity','global',NULL, 'Crude Oil WTI (Futures)',  'USD', NULL, NULL),
('NG',    'NG=F',  'COMMOD', 'NG=F',   'commodity','global',NULL, 'Natural Gas (Futures)',    'USD', NULL, NULL),
('ZC',    'ZC=F',  'COMMOD', 'ZC=F',   'commodity','global',NULL, 'Corn Futures',             'USD', NULL, NULL),
('ZW',    'ZW=F',  'COMMOD', 'ZW=F',   'commodity','global',NULL, 'Wheat Futures',            'USD', NULL, NULL),
('KC',    'KC=F',  'COMMOD', 'KC=F',   'commodity','global',NULL, 'Coffee Futures (Arabica)', 'USD', NULL, NULL),
('CT',    'CT=F',  'COMMOD', 'CT=F',   'commodity','global',NULL, 'Cotton Futures',           'USD', NULL, NULL),
-- ── US BONDS / RATES ──────────────────────────────────────────
('US10Y', '^TNX',  'RATES',  '^TNX',   'bond',   'us',     'US', 'US 10-Year Treasury Yield','USD', NULL, NULL),
('US2Y',  '^IRX',  'RATES',  '^IRX',   'bond',   'us',     'US', 'US 2-Year Treasury Yield', 'USD', NULL, NULL),
('DXY',   'DX-Y.NYB','INDEX','DX-Y.NYB','index', 'global', NULL, 'US Dollar Index',          'USD', NULL, NULL)
ON CONFLICT (symbol, exchange) DO NOTHING;

-- ── MARKET DATA (OHLCV) ───────────────────────────────────────

CREATE TABLE IF NOT EXISTS market_ohlcv (
    data_id         UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    instrument_id   UUID        NOT NULL REFERENCES instruments(instrument_id),
    symbol          TEXT        NOT NULL,
    timeframe       TEXT        NOT NULL,          -- 1m|5m|15m|30m|1h|4h|1d|1w|1mo
    ts              TIMESTAMPTZ NOT NULL,
    open            NUMERIC(24,8) NOT NULL,
    high            NUMERIC(24,8) NOT NULL,
    low             NUMERIC(24,8) NOT NULL,
    close           NUMERIC(24,8) NOT NULL,
    volume          NUMERIC(24,2) NOT NULL DEFAULT 0,
    adj_close       NUMERIC(24,8),
    vwap            NUMERIC(24,8),
    -- Data provenance
    source          TEXT        NOT NULL DEFAULT 'yfinance',
    quality_score   NUMERIC(5,2) NOT NULL DEFAULT 100,  -- 0-100
    is_adjusted     BOOLEAN     NOT NULL DEFAULT FALSE,
    UNIQUE(symbol, timeframe, ts, source)
);
CREATE INDEX idx_ohlcv_symbol    ON market_ohlcv(symbol, timeframe, ts DESC);
CREATE INDEX idx_ohlcv_ts        ON market_ohlcv(ts DESC);

-- ── CORPORATE ACTIONS ─────────────────────────────────────────

CREATE TABLE IF NOT EXISTS corporate_actions (
    action_id       UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    instrument_id   UUID        NOT NULL REFERENCES instruments(instrument_id),
    symbol          TEXT        NOT NULL,
    action_type     TEXT        NOT NULL,  -- split|dividend|rights_issue|bonus|merger|delisting|symbol_change
    ex_date         DATE        NOT NULL,
    record_date     DATE,
    pay_date        DATE,
    ratio           NUMERIC(18,8),          -- For splits: 2.0 = 2:1 split
    cash_amount     NUMERIC(18,8),          -- For dividends
    currency        TEXT        NOT NULL DEFAULT 'USD',
    description     TEXT,
    source          TEXT        NOT NULL DEFAULT 'yfinance',
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_corp_actions ON corporate_actions(symbol, ex_date DESC);

-- ── DATA SOURCES REGISTRY ─────────────────────────────────────

CREATE TABLE IF NOT EXISTS data_sources (
    source_id       UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    name            TEXT        NOT NULL UNIQUE,   -- yfinance|fred|coingecko|newsapi|alphavantage|ecb|worldbank|finnhub
    display_name    TEXT        NOT NULL,
    source_type     TEXT        NOT NULL,           -- price|fundamental|macro|news|sentiment|alternative
    coverage        TEXT[]      NOT NULL DEFAULT '{}', -- asset classes covered
    rate_limit_rpm  INT,
    is_free         BOOLEAN     NOT NULL DEFAULT TRUE,
    is_active       BOOLEAN     NOT NULL DEFAULT TRUE,
    last_success_at TIMESTAMPTZ,
    last_error_at   TIMESTAMPTZ,
    last_error      TEXT,
    total_requests  BIGINT      NOT NULL DEFAULT 0,
    success_rate    NUMERIC(5,2) NOT NULL DEFAULT 100,
    avg_latency_ms  INT,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

INSERT INTO data_sources (name, display_name, source_type, coverage, is_free) VALUES
    ('yfinance',     'Yahoo Finance',              'price',       ARRAY['equity','forex','crypto','index','commodity','etf','bond'], TRUE),
    ('fred',         'FRED (Federal Reserve)',     'macro',       ARRAY['macro','bond','rates'],                                   TRUE),
    ('coingecko',    'CoinGecko',                  'price',       ARRAY['crypto'],                                                 TRUE),
    ('newsapi',      'NewsAPI',                    'news',        ARRAY['all'],                                                    TRUE),
    ('alphavantage', 'Alpha Vantage (Free)',        'fundamental', ARRAY['equity','forex'],                                        TRUE),
    ('ecb',          'European Central Bank',      'macro',       ARRAY['macro','forex'],                                         TRUE),
    ('worldbank',    'World Bank',                 'macro',       ARRAY['macro'],                                                  TRUE),
    ('finnhub',      'Finnhub (Free Tier)',         'fundamental', ARRAY['equity'],                                                TRUE),
    ('cbk',          'Central Bank of Kenya',      'macro',       ARRAY['forex','macro'],                                         TRUE),
    ('duckduckgo',   'DuckDuckGo News Search',     'news',        ARRAY['all'],                                                   TRUE)
ON CONFLICT (name) DO NOTHING;

-- ── DATA QUALITY LOG ──────────────────────────────────────────

CREATE TABLE IF NOT EXISTS data_quality_log (
    log_id          UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    symbol          TEXT        NOT NULL,
    source          TEXT        NOT NULL,
    timeframe       TEXT,
    issue_type      TEXT        NOT NULL,  -- stale|gap|outlier|missing|duplicate|corrupt
    description     TEXT,
    detected_at     TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    resolved        BOOLEAN     NOT NULL DEFAULT FALSE
);

-- ── MARKET REGIMES ────────────────────────────────────────────

CREATE TABLE IF NOT EXISTS market_regimes (
    regime_id       UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    symbol          TEXT        NOT NULL,
    timeframe       TEXT        NOT NULL DEFAULT '1d',
    ts              TIMESTAMPTZ NOT NULL,
    -- Trend regime
    trend           TEXT        NOT NULL, -- strong_uptrend|uptrend|ranging|downtrend|strong_downtrend
    trend_strength  NUMERIC(5,2),         -- 0-100
    -- Volatility regime
    vol_regime      TEXT        NOT NULL, -- low|normal|elevated|high|extreme
    realized_vol    NUMERIC(10,6),        -- annualized
    -- Market regime
    market_regime   TEXT        NOT NULL, -- risk_on|risk_off|mixed|event_driven|crisis|recovery
    -- Session
    session         TEXT,                 -- asia|europe|us|overlap|off_hours
    -- Confidence
    confidence      NUMERIC(5,2) NOT NULL DEFAULT 70,
    method          TEXT        NOT NULL DEFAULT 'composite', -- hmm|adx_based|volatility_based|composite
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(symbol, timeframe, ts)
);
CREATE INDEX idx_regime_symbol ON market_regimes(symbol, timeframe, ts DESC);

-- ── MACRO INDICATORS ──────────────────────────────────────────

CREATE TABLE IF NOT EXISTS macro_indicators (
    indicator_id    UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    series_id       TEXT        NOT NULL,    -- FRED series ID e.g. FEDFUNDS, CPIAUCSL
    name            TEXT        NOT NULL,
    description     TEXT,
    country         TEXT        NOT NULL DEFAULT 'US',
    category        TEXT        NOT NULL,    -- rates|inflation|growth|employment|trade|money_supply|sentiment
    frequency       TEXT        NOT NULL DEFAULT 'monthly', -- daily|weekly|monthly|quarterly|annual
    unit            TEXT,
    ts              DATE        NOT NULL,
    value           NUMERIC(24,8),
    prev_value      NUMERIC(24,8),
    surprise        NUMERIC(10,4),           -- actual vs estimate
    source          TEXT        NOT NULL DEFAULT 'fred',
    UNIQUE(series_id, ts)
);
CREATE INDEX idx_macro_series ON macro_indicators(series_id, ts DESC);
CREATE INDEX idx_macro_country ON macro_indicators(country, category);

-- ── FUNDAMENTALS ──────────────────────────────────────────────

CREATE TABLE IF NOT EXISTS instrument_fundamentals (
    fundamental_id  UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    symbol          TEXT        NOT NULL,
    period          TEXT        NOT NULL,    -- annual|quarterly
    period_date     DATE        NOT NULL,
    -- Income statement
    revenue         NUMERIC(24,2),
    gross_profit    NUMERIC(24,2),
    operating_income NUMERIC(24,2),
    net_income      NUMERIC(24,2),
    eps             NUMERIC(12,4),
    eps_diluted     NUMERIC(12,4),
    -- Balance sheet
    total_assets    NUMERIC(24,2),
    total_liabilities NUMERIC(24,2),
    total_equity    NUMERIC(24,2),
    cash            NUMERIC(24,2),
    total_debt      NUMERIC(24,2),
    -- Cash flow
    operating_cf    NUMERIC(24,2),
    capex           NUMERIC(24,2),
    free_cf         NUMERIC(24,2),
    -- Valuation (as of report date)
    pe_ratio        NUMERIC(12,4),
    pb_ratio        NUMERIC(12,4),
    ps_ratio        NUMERIC(12,4),
    ev_ebitda       NUMERIC(12,4),
    debt_equity     NUMERIC(12,4),
    roe             NUMERIC(12,4),
    roa             NUMERIC(12,4),
    gross_margin    NUMERIC(8,4),
    net_margin      NUMERIC(8,4),
    -- Dividends
    dividend_yield  NUMERIC(8,4),
    payout_ratio    NUMERIC(8,4),
    source          TEXT        NOT NULL DEFAULT 'yfinance',
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(symbol, period, period_date)
);

-- ── MARKET EVENTS / CALENDAR ──────────────────────────────────

CREATE TABLE IF NOT EXISTS market_events (
    event_id        UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    event_type      TEXT        NOT NULL, -- earnings|dividend|split|central_bank|cpi|nfp|pmi|gdp|ipo|fomc|ecb|boe|boj|cbk
    symbol          TEXT,                 -- NULL for macro events
    country         TEXT,
    title           TEXT        NOT NULL,
    description     TEXT,
    scheduled_at    TIMESTAMPTZ NOT NULL,
    actual_at       TIMESTAMPTZ,
    -- Expected vs actual
    estimate        NUMERIC(24,8),
    actual          NUMERIC(24,8),
    previous        NUMERIC(24,8),
    surprise_pct    NUMERIC(10,4),
    impact          TEXT        NOT NULL DEFAULT 'medium', -- low|medium|high|critical
    outcome         TEXT,              -- beat|miss|inline|pending
    source          TEXT        NOT NULL DEFAULT 'finnhub',
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_events_type      ON market_events(event_type, scheduled_at DESC);
CREATE INDEX idx_events_symbol    ON market_events(symbol, scheduled_at DESC) WHERE symbol IS NOT NULL;
CREATE INDEX idx_events_country   ON market_events(country, scheduled_at DESC) WHERE country IS NOT NULL;
CREATE INDEX idx_events_upcoming  ON market_events(scheduled_at) WHERE actual_at IS NULL;

-- ── NEWS + SENTIMENT ──────────────────────────────────────────

-- Renamed from market_news to market_news_v2: this file and
-- 20250100000009_senti_markets_global.sql both originally defined a
-- `market_news` table with genuinely different schemas (that one has
-- related_tickers/importance/category/language; this one has the richer
-- NLP-oriented sentiment_label/impact_score/entities/topics/cluster_id).
-- Since both used CREATE TABLE IF NOT EXISTS, keeping both named
-- `market_news` would let file 000009 (which sorts first) win silently and
-- drop this richer schema. Renamed here rather than deleted so nothing is
-- lost; reconciling which one the markets/ flagship pack should actually
-- use is a follow-up decision, not something to resolve implicitly here.
CREATE TABLE IF NOT EXISTS market_news_v2 (
    news_id         UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    headline        TEXT        NOT NULL,
    summary         TEXT,
    url             TEXT,
    source_name     TEXT,
    published_at    TIMESTAMPTZ NOT NULL,
    -- NLP outputs
    sentiment_score NUMERIC(5,4),     -- -1.0 to 1.0
    sentiment_label TEXT,             -- very_bearish|bearish|neutral|bullish|very_bullish
    impact_score    NUMERIC(5,2),     -- 0-100 estimated market impact
    entities        JSONB       NOT NULL DEFAULT '[]', -- [{type:"stock",value:"AAPL"},{type:"country",value:"US"}]
    topics          TEXT[]      NOT NULL DEFAULT '{}', -- earnings|rates|macro|geopolitics|tech|energy
    related_symbols TEXT[]      NOT NULL DEFAULT '{}',
    -- Clustering
    cluster_id      TEXT,             -- Group duplicate/related stories
    is_duplicate    BOOLEAN     NOT NULL DEFAULT FALSE,
    -- Source quality
    source_credibility NUMERIC(5,2) NOT NULL DEFAULT 70,
    data_source     TEXT        NOT NULL DEFAULT 'newsapi',
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_news_v2_published  ON market_news_v2(published_at DESC);
CREATE INDEX idx_news_v2_symbols    ON market_news_v2 USING gin(related_symbols);
CREATE INDEX idx_news_v2_sentiment  ON market_news_v2(sentiment_label, published_at DESC);
CREATE INDEX idx_news_v2_impact     ON market_news_v2(impact_score DESC) WHERE impact_score > 60;

-- ── STRATEGIES ────────────────────────────────────────────────

CREATE TABLE IF NOT EXISTS trading_strategies (
    strategy_id     UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    name            TEXT        NOT NULL,
    description     TEXT,
    strategy_type   TEXT        NOT NULL, -- momentum|mean_reversion|breakout|event_driven|sentiment|pairs|sector_rotation|volatility|carry
    asset_classes   TEXT[]      NOT NULL DEFAULT '{}',
    timeframes      TEXT[]      NOT NULL DEFAULT '{}',
    -- Rules (JSON rule tree)
    entry_rules     JSONB       NOT NULL DEFAULT '{}',
    exit_rules      JSONB       NOT NULL DEFAULT '{}',
    position_sizing JSONB       NOT NULL DEFAULT '{}',
    risk_rules      JSONB       NOT NULL DEFAULT '{}',
    -- Regime fit
    best_regimes    TEXT[]      NOT NULL DEFAULT '{}', -- which regimes it works in
    worst_regimes   TEXT[]      NOT NULL DEFAULT '{}',
    -- Performance summary (from latest backtest)
    sharpe_ratio    NUMERIC(8,4),
    sortino_ratio   NUMERIC(8,4),
    max_drawdown    NUMERIC(8,4),
    win_rate        NUMERIC(8,4),
    profit_factor   NUMERIC(8,4),
    expectancy      NUMERIC(12,4),
    avg_trade_days  NUMERIC(8,2),
    -- Metadata
    is_generated    BOOLEAN     NOT NULL DEFAULT FALSE, -- AI-generated vs human-authored
    generation_method TEXT,
    confidence_score NUMERIC(5,2) NOT NULL DEFAULT 50,
    is_validated    BOOLEAN     NOT NULL DEFAULT FALSE,
    is_active       BOOLEAN     NOT NULL DEFAULT TRUE,
    requires_review BOOLEAN     NOT NULL DEFAULT TRUE,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_strategy_type   ON trading_strategies(strategy_type, is_active);
CREATE INDEX idx_strategy_sharpe ON trading_strategies(sharpe_ratio DESC) WHERE is_validated = TRUE;

-- ── BACKTEST RESULTS ──────────────────────────────────────────

CREATE TABLE IF NOT EXISTS backtest_results (
    backtest_id     UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    strategy_id     UUID        NOT NULL REFERENCES trading_strategies(strategy_id),
    symbol          TEXT        NOT NULL,
    timeframe       TEXT        NOT NULL DEFAULT '1d',
    period_from     DATE        NOT NULL,
    period_to       DATE        NOT NULL,
    -- Performance metrics
    total_return    NUMERIC(12,6),
    annualized_return NUMERIC(12,6),
    sharpe_ratio    NUMERIC(8,4),
    sortino_ratio   NUMERIC(8,4),
    calmar_ratio    NUMERIC(8,4),
    max_drawdown    NUMERIC(8,4),
    max_drawdown_duration_days INT,
    win_rate        NUMERIC(8,4),
    profit_factor   NUMERIC(8,4),
    expectancy      NUMERIC(12,4),
    total_trades    INT,
    winning_trades  INT,
    losing_trades   INT,
    avg_win         NUMERIC(12,4),
    avg_loss        NUMERIC(12,4),
    -- Costs modeled
    commission_pct  NUMERIC(8,6) NOT NULL DEFAULT 0.001,
    slippage_pct    NUMERIC(8,6) NOT NULL DEFAULT 0.0005,
    spread_pips     NUMERIC(8,4),
    -- Walk-forward
    is_walk_forward BOOLEAN     NOT NULL DEFAULT FALSE,
    oos_sharpe      NUMERIC(8,4),    -- out-of-sample Sharpe
    oos_return      NUMERIC(12,6),   -- out-of-sample return
    -- Monte Carlo
    mc_95th_drawdown NUMERIC(8,4),
    mc_5th_return   NUMERIC(12,6),
    -- Trades detail
    trades          JSONB       NOT NULL DEFAULT '[]',
    equity_curve    JSONB       NOT NULL DEFAULT '[]',
    -- Validation
    regime_breakdown JSONB      NOT NULL DEFAULT '{}',
    robustness_score NUMERIC(5,2),
    notes           TEXT,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_backtest_strategy ON backtest_results(strategy_id, created_at DESC);
CREATE INDEX idx_backtest_symbol   ON backtest_results(symbol, timeframe);

-- ── SIGNALS ───────────────────────────────────────────────────

CREATE TABLE IF NOT EXISTS market_signals (
    signal_id       UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    symbol          TEXT        NOT NULL,
    timeframe       TEXT        NOT NULL DEFAULT '1d',
    ts              TIMESTAMPTZ NOT NULL,
    signal_type     TEXT        NOT NULL, -- momentum|mean_reversion|breakout|event|sentiment|pattern|fundamental|macro|composite
    direction       TEXT        NOT NULL, -- long|short|neutral|exit_long|exit_short
    strength        NUMERIC(5,2) NOT NULL DEFAULT 50,  -- 0-100
    confidence      NUMERIC(5,2) NOT NULL DEFAULT 50,  -- 0-100 (ML confidence overlay)
    -- Context
    strategy_id     UUID        REFERENCES trading_strategies(strategy_id),
    regime          TEXT,
    price_at_signal NUMERIC(24,8),
    -- Trade plan
    entry_price     NUMERIC(24,8),
    stop_loss       NUMERIC(24,8),
    take_profit_1   NUMERIC(24,8),
    take_profit_2   NUMERIC(24,8),
    risk_reward     NUMERIC(8,4),
    -- Evidence
    evidence        JSONB       NOT NULL DEFAULT '{}', -- {indicators, patterns, news, macro}
    invalidation    TEXT,                              -- what would invalidate this signal
    -- Status
    status          TEXT        NOT NULL DEFAULT 'active', -- active|hit_tp1|hit_tp2|stopped_out|expired|invalidated
    outcome         TEXT,                              -- win|loss|breakeven|pending
    pnl_pct         NUMERIC(10,6),
    -- Risk check
    passed_risk_check BOOLEAN   NOT NULL DEFAULT TRUE,
    risk_warnings   TEXT[]      NOT NULL DEFAULT '{}',
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    expires_at      TIMESTAMPTZ
);
CREATE INDEX idx_signal_symbol  ON market_signals(symbol, timeframe, ts DESC);
CREATE INDEX idx_signal_active  ON market_signals(status, created_at DESC) WHERE status = 'active';
CREATE INDEX idx_signal_type    ON market_signals(signal_type, direction, created_at DESC);

-- ── WATCHLISTS ────────────────────────────────────────────────

CREATE TABLE IF NOT EXISTS watchlists (
    watchlist_id    UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT        NOT NULL,
    user_id         TEXT        NOT NULL,
    name            TEXT        NOT NULL,
    description     TEXT,
    symbols         TEXT[]      NOT NULL DEFAULT '{}',
    alert_on_signals BOOLEAN    NOT NULL DEFAULT TRUE,
    is_default      BOOLEAN     NOT NULL DEFAULT FALSE,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_watchlists_tenant_user ON watchlists(tenant_id, user_id);  -- idx_watchlist_user is taken by watchlist_entries (migration 8)

-- ── SCREENER CONFIGS ──────────────────────────────────────────

CREATE TABLE IF NOT EXISTS screener_configs (
    config_id       UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT        NOT NULL,
    user_id         TEXT        NOT NULL,
    name            TEXT        NOT NULL,
    asset_class     TEXT        NOT NULL DEFAULT 'equity',
    filters         JSONB       NOT NULL DEFAULT '{}', -- {rsi_max:30, trend:"uptrend", vol_min:1000000}
    sort_by         TEXT        NOT NULL DEFAULT 'signal_strength',
    is_saved        BOOLEAN     NOT NULL DEFAULT TRUE,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- ── TRADE PLANS ───────────────────────────────────────────────

CREATE TABLE IF NOT EXISTS trade_plans (
    plan_id         UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT        NOT NULL,
    user_id         TEXT,
    symbol          TEXT        NOT NULL,
    timeframe       TEXT        NOT NULL DEFAULT '1d',
    direction       TEXT        NOT NULL,    -- long|short
    -- Levels
    entry_zone_low  NUMERIC(24,8) NOT NULL,
    entry_zone_high NUMERIC(24,8) NOT NULL,
    stop_loss       NUMERIC(24,8) NOT NULL,
    take_profit_1   NUMERIC(24,8) NOT NULL,
    take_profit_2   NUMERIC(24,8),
    take_profit_3   NUMERIC(24,8),
    -- Risk management
    risk_per_trade_pct NUMERIC(8,4) NOT NULL DEFAULT 1.0,
    risk_reward_1   NUMERIC(8,4),
    risk_reward_2   NUMERIC(8,4),
    position_size   NUMERIC(18,8),
    -- Context
    rationale       TEXT,
    signal_id       UUID        REFERENCES market_signals(signal_id),
    regime          TEXT,
    regime_fit      TEXT,        -- good|fair|poor
    -- Calendar awareness
    avoid_events    TEXT[]      NOT NULL DEFAULT '{}',   -- Event IDs to avoid
    best_session    TEXT,        -- asia|europe|us|any
    -- Lifecycle
    status          TEXT        NOT NULL DEFAULT 'pending', -- pending|active|hit_tp1|hit_tp2|stopped_out|cancelled
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    expires_at      TIMESTAMPTZ,
    invalidation_condition TEXT
);
CREATE INDEX idx_trade_plan_user ON trade_plans(tenant_id, user_id, created_at DESC);

-- ── PORTFOLIO SNAPSHOTS ───────────────────────────────────────

CREATE TABLE IF NOT EXISTS portfolio_snapshots (
    snapshot_id     UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT        NOT NULL,
    user_id         TEXT        NOT NULL,
    snapshot_at     TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    positions       JSONB       NOT NULL DEFAULT '[]',  -- [{symbol, qty, entry, current, pnl}]
    total_value     NUMERIC(24,2),
    cash            NUMERIC(24,2),
    total_pnl       NUMERIC(24,2),
    total_pnl_pct   NUMERIC(10,6),
    -- Risk metrics
    total_exposure  NUMERIC(24,2),
    max_drawdown    NUMERIC(10,6),
    sharpe_rolling  NUMERIC(8,4),
    -- Concentration
    largest_position_pct NUMERIC(8,4),
    sector_exposure JSONB       NOT NULL DEFAULT '{}',
    region_exposure JSONB       NOT NULL DEFAULT '{}',
    currency_exposure JSONB     NOT NULL DEFAULT '{}'
);
CREATE INDEX idx_portfolio_user ON portfolio_snapshots(tenant_id, user_id, snapshot_at DESC);

-- ── MARKET KNOWLEDGE BASE ─────────────────────────────────────

CREATE TABLE IF NOT EXISTS market_knowledge (
    knowledge_id    UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    category        TEXT        NOT NULL,   -- indicator|strategy|pattern|concept|event_type|market|sector
    key             TEXT        NOT NULL UNIQUE,
    title           TEXT        NOT NULL,
    summary         TEXT        NOT NULL,
    detail          TEXT,
    related_keys    TEXT[]      NOT NULL DEFAULT '{}',
    tags            TEXT[]      NOT NULL DEFAULT '{}',
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Seed knowledge base
INSERT INTO market_knowledge (category, key, title, summary) VALUES
    ('indicator', 'rsi',          'Relative Strength Index',      'Momentum oscillator measuring speed and change of price movements. Overbought >70, oversold <30. More reliable in ranging markets.'),
    ('indicator', 'macd',         'MACD',                         'Moving Average Convergence Divergence. Trend-following momentum indicator. Signal line crossovers indicate direction changes.'),
    ('indicator', 'bollinger',    'Bollinger Bands',              'Volatility bands placed above and below a moving average. Squeeze signals low volatility before expansion.'),
    ('indicator', 'vwap',         'VWAP',                         'Volume Weighted Average Price. Institutional benchmark. Price above VWAP = bullish bias. Key intraday level.'),
    ('indicator', 'atr',          'Average True Range',           'Volatility indicator. Used for stop placement and position sizing. Higher ATR = wider stops needed.'),
    ('indicator', 'adx',          'Average Directional Index',    'Measures trend strength (not direction). ADX >25 = trending. ADX <20 = ranging.'),
    ('pattern',   'head_shoulders','Head and Shoulders',          'Reversal pattern. Three peaks with middle highest. Neckline break confirms reversal.'),
    ('pattern',   'double_bottom', 'Double Bottom',               'Reversal pattern. Two troughs at same level. Break above neckline confirms upside.'),
    ('pattern',   'triangle',     'Triangle Patterns',            'Consolidation pattern. Ascending (bullish), descending (bearish), symmetrical (neutral) triangles.'),
    ('concept',   'regime',       'Market Regime',                'The prevailing market condition. Trending, ranging, high-volatility, crisis, or recovery. Strategies perform differently in each.'),
    ('concept',   'risk_reward',  'Risk-Reward Ratio',            'Potential profit vs potential loss on a trade. Minimum 1:1.5 recommended. 1:3 or better is institutional standard.'),
    ('concept',   'position_sizing','Position Sizing',            'How much capital to risk per trade. Kelly Criterion, fixed fractional (1-2% per trade), or volatility-adjusted.'),
    ('strategy',  'momentum',     'Momentum Strategy',            'Buy strength, sell weakness. Works in trending regimes. Fails in choppy markets.'),
    ('strategy',  'mean_reversion','Mean Reversion Strategy',     'Assets tend to return to average. Works in ranging regimes. Dangerous in strong trends.'),
    ('strategy',  'breakout',     'Breakout Strategy',            'Enter when price breaks key levels with volume confirmation. Best after consolidation.'),
    ('market',    'forex_sessions','Forex Sessions',              'Asia (00:00-09:00 UTC), London (08:00-17:00 UTC), New York (13:00-22:00 UTC). Overlaps have highest liquidity.'),
    ('market',    'us_market',    'US Market Structure',          'World largest equity market. S&P 500 leads global risk sentiment. Fed policy is primary driver. Earnings season 4x per year.'),
    ('market',    'europe_market','European Market Structure',    'ECB policy drives fixed income and EUR. Germany (DAX) leads. UK (FTSE) partially decoupled post-Brexit. Rate-sensitive.'),
    ('market',    'asia_market',  'Asian Market Structure',       'Japan (BOJ policy), China (PBOC, political risk), India (fastest growing), Hong Kong (CNY proxy). Reacts to US overnight.'),
    ('market',    'africa_market','African Market Structure',     'NSE Kenya, JSE South Africa, NGX Nigeria. Less liquid. Commodity-sensitive. USD strength is primary FX driver.')
ON CONFLICT (key) DO NOTHING;
