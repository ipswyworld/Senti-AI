-- migrations/20250101000009_senti_markets_global.sql

-- ── EXCHANGES ─────────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS exchanges (
    exchange_id     TEXT         PRIMARY KEY,   -- "NYSE", "NSE_KE", "JSE", "NGX"
    name            TEXT         NOT NULL,
    country         TEXT         NOT NULL,
    region          TEXT         NOT NULL,      -- africa|americas|europe|asia_pacific|middle_east
    currency        TEXT         NOT NULL,
    timezone        TEXT         NOT NULL,      -- "Africa/Nairobi", "America/New_York"
    open_time       TEXT         NOT NULL,      -- "09:30"
    close_time      TEXT         NOT NULL,      -- "16:00"
    yfinance_suffix TEXT,                       -- ".NR", ".JO", ".L", "" for US
    is_african      BOOLEAN      NOT NULL DEFAULT FALSE,
    is_active       BOOLEAN      NOT NULL DEFAULT TRUE,
    metadata        JSONB        NOT NULL DEFAULT '{}'
);

INSERT INTO exchanges VALUES
  -- Africa (first-class)
  ('NSE_KE', 'Nairobi Securities Exchange',          'Kenya',        'africa',       'KES', 'Africa/Nairobi',     '09:30', '15:30', '.NR', TRUE,  TRUE, '{}'),
  ('JSE',    'Johannesburg Stock Exchange',           'South Africa', 'africa',       'ZAR', 'Africa/Johannesburg','09:00', '17:00', '.JO', TRUE,  TRUE, '{}'),
  ('NGX',    'Nigerian Exchange Group',               'Nigeria',      'africa',       'NGN', 'Africa/Lagos',       '10:00', '14:30', '.LG', TRUE,  TRUE, '{}'),
  ('GSE',    'Ghana Stock Exchange',                  'Ghana',        'africa',       'GHS', 'Africa/Accra',       '09:30', '15:00', '.GH', TRUE,  TRUE, '{}'),
  ('BRVM',   'Bourse Régionale Valeurs Mobilières',  'West Africa',  'africa',       'XOF', 'Africa/Abidjan',     '09:00', '15:30', NULL,  TRUE,  TRUE, '{}'),
  ('EGX',    'Egyptian Exchange',                     'Egypt',        'africa',       'EGP', 'Africa/Cairo',       '10:00', '14:30', '.CA', TRUE,  TRUE, '{}'),
  ('CASE',   'Casablanca Stock Exchange',             'Morocco',      'africa',       'MAD', 'Africa/Casablanca',  '09:30', '15:30', '.CS', TRUE,  TRUE, '{}'),
  ('DSE',    'Dar es Salaam Stock Exchange',          'Tanzania',     'africa',       'TZS', 'Africa/Dar_es_Salaam','10:00','14:00', NULL,  TRUE,  TRUE, '{}'),
  ('USE',    'Uganda Securities Exchange',            'Uganda',       'africa',       'UGX', 'Africa/Kampala',     '10:00', '14:00', NULL,  TRUE,  TRUE, '{}'),
  ('ZSE',    'Zimbabwe Stock Exchange',               'Zimbabwe',     'africa',       'ZWL', 'Africa/Harare',      '10:00', '15:30', NULL,  TRUE,  TRUE, '{}'),
  -- Americas
  ('NYSE',   'New York Stock Exchange',               'USA',          'americas',     'USD', 'America/New_York',   '09:30', '16:00', '',    FALSE, TRUE, '{}'),
  ('NASDAQ', 'NASDAQ',                                'USA',          'americas',     'USD', 'America/New_York',   '09:30', '16:00', '',    FALSE, TRUE, '{}'),
  ('TSX',    'Toronto Stock Exchange',                'Canada',       'americas',     'CAD', 'America/Toronto',    '09:30', '16:00', '.TO', FALSE, TRUE, '{}'),
  ('B3',     'B3 Brazilian Exchange',                 'Brazil',       'americas',     'BRL', 'America/Sao_Paulo',  '10:00', '17:55', '.SA', FALSE, TRUE, '{}'),
  -- Europe
  ('LSE',    'London Stock Exchange',                 'UK',           'europe',       'GBP', 'Europe/London',      '08:00', '16:30', '.L',  FALSE, TRUE, '{}'),
  ('XETRA',  'Deutsche Börse XETRA',                 'Germany',      'europe',       'EUR', 'Europe/Berlin',      '09:00', '17:30', '.DE', FALSE, TRUE, '{}'),
  ('EURONEXT','Euronext Paris',                       'France',       'europe',       'EUR', 'Europe/Paris',       '09:00', '17:35', '.PA', FALSE, TRUE, '{}'),
  ('SIX',    'SIX Swiss Exchange',                    'Switzerland',  'europe',       'CHF', 'Europe/Zurich',      '09:00', '17:30', '.SW', FALSE, TRUE, '{}'),
  -- Asia-Pacific
  ('TSE',    'Tokyo Stock Exchange',                  'Japan',        'asia_pacific', 'JPY', 'Asia/Tokyo',         '09:00', '15:30', '.T',  FALSE, TRUE, '{}'),
  ('HKEX',   'Hong Kong Stock Exchange',              'Hong Kong',    'asia_pacific', 'HKD', 'Asia/Hong_Kong',     '09:30', '16:00', '.HK', FALSE, TRUE, '{}'),
  ('SGX',    'Singapore Exchange',                    'Singapore',    'asia_pacific', 'SGD', 'Asia/Singapore',     '09:00', '17:00', '.SI', FALSE, TRUE, '{}'),
  ('BSE',    'Bombay Stock Exchange',                 'India',        'asia_pacific', 'INR', 'Asia/Kolkata',       '09:15', '15:30', '.BO', FALSE, TRUE, '{}'),
  ('NSE_IN', 'National Stock Exchange India',         'India',        'asia_pacific', 'INR', 'Asia/Kolkata',       '09:15', '15:30', '.NS', FALSE, TRUE, '{}'),
  ('ASX',    'Australian Securities Exchange',        'Australia',    'asia_pacific', 'AUD', 'Australia/Sydney',   '10:00', '16:00', '.AX', FALSE, TRUE, '{}'),
  ('SSE',    'Shanghai Stock Exchange',               'China',        'asia_pacific', 'CNY', 'Asia/Shanghai',      '09:30', '15:00', '.SS', FALSE, TRUE, '{}'),
  -- Middle East
  ('TADAWUL','Saudi Exchange (Tadawul)',               'Saudi Arabia', 'middle_east',  'SAR', 'Asia/Riyadh',        '10:00', '15:00', '.SR', FALSE, TRUE, '{}'),
  ('DFM',    'Dubai Financial Market',                'UAE',          'middle_east',  'AED', 'Asia/Dubai',         '10:00', '14:00', '.DU', FALSE, TRUE, '{}')
ON CONFLICT (exchange_id) DO NOTHING;

-- ── GLOBAL SYMBOLS ────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS market_symbols (
    symbol_id       UUID         PRIMARY KEY DEFAULT gen_random_uuid(),
    ticker          TEXT         NOT NULL,
    yf_ticker       TEXT         NOT NULL UNIQUE,   -- Yahoo Finance format: "SCOM.NR", "AAPL", "BP.L"
    name            TEXT         NOT NULL,
    exchange_id     TEXT         NOT NULL REFERENCES exchanges(exchange_id),
    asset_class     TEXT         NOT NULL,          -- equity|etf|index|forex|crypto|bond|commodity|fund
    currency        TEXT         NOT NULL,
    sector          TEXT,
    industry        TEXT,
    country         TEXT,
    isin            TEXT,
    is_active       BOOLEAN      NOT NULL DEFAULT TRUE,
    metadata        JSONB        NOT NULL DEFAULT '{}',
    created_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);
CREATE UNIQUE INDEX idx_symbols_ticker_exchange ON market_symbols(ticker, exchange_id);
CREATE INDEX idx_symbols_exchange    ON market_symbols(exchange_id, asset_class);
CREATE INDEX idx_symbols_asset_class ON market_symbols(asset_class);
CREATE INDEX idx_symbols_fts ON market_symbols USING gin(to_tsvector('english', name || ' ' || ticker || ' ' || COALESCE(sector, '')));

-- Seed global symbols
INSERT INTO market_symbols (ticker, yf_ticker, name, exchange_id, asset_class, currency, sector) VALUES
  -- NSE Kenya
  ('SCOM',    'SCOM.NR',    'Safaricom PLC',               'NSE_KE', 'equity', 'KES', 'Technology'),
  ('KCB',     'KCB.NR',     'KCB Group PLC',               'NSE_KE', 'equity', 'KES', 'Financials'),
  ('EQTY',    'EQTY.NR',    'Equity Group Holdings',        'NSE_KE', 'equity', 'KES', 'Financials'),
  ('ABSA',    'ABSA.NR',    'Absa Bank Kenya',              'NSE_KE', 'equity', 'KES', 'Financials'),
  ('COOP',    'COOP.NR',    'Co-operative Bank Kenya',      'NSE_KE', 'equity', 'KES', 'Financials'),
  ('EABL',    'EABL.NR',    'East African Breweries',       'NSE_KE', 'equity', 'KES', 'Consumer Staples'),
  -- JSE South Africa
  ('NPN',     'NPN.JO',     'Naspers Limited',              'JSE',    'equity', 'ZAR', 'Technology'),
  ('MTN',     'MTN.JO',     'MTN Group',                    'JSE',    'equity', 'ZAR', 'Communication'),
  ('SBK',     'SBK.JO',     'Standard Bank Group',          'JSE',    'equity', 'ZAR', 'Financials'),
  ('FSR',     'FSR.JO',     'FirstRand Group',              'JSE',    'equity', 'ZAR', 'Financials'),
  -- NGX Nigeria
  ('DANGCEM', 'DANGCEM.LG', 'Dangote Cement PLC',          'NGX',    'equity', 'NGN', 'Materials'),
  ('MTNN',    'MTNN.LG',    'MTN Nigeria Communications',   'NGX',    'equity', 'NGN', 'Communication'),
  ('ZENITHBA','ZENITHBA.LG','Zenith Bank PLC',              'NGX',    'equity', 'NGN', 'Financials'),
  ('GTCO',    'GTCO.LG',    'Guaranty Trust Holding Co',    'NGX',    'equity', 'NGN', 'Financials'),
  -- EGX Egypt
  ('COMI',    'COMI.CA',    'Commercial International Bank','EGX',    'equity', 'EGP', 'Financials'),
  -- US
  ('AAPL',    'AAPL',       'Apple Inc.',                   'NASDAQ', 'equity', 'USD', 'Technology'),
  ('MSFT',    'MSFT',       'Microsoft Corporation',        'NASDAQ', 'equity', 'USD', 'Technology'),
  ('GOOGL',   'GOOGL',      'Alphabet Inc.',                'NASDAQ', 'equity', 'USD', 'Technology'),
  ('AMZN',    'AMZN',       'Amazon.com Inc.',              'NASDAQ', 'equity', 'USD', 'Consumer Discretionary'),
  ('NVDA',    'NVDA',       'NVIDIA Corporation',           'NASDAQ', 'equity', 'USD', 'Technology'),
  ('META',    'META',       'Meta Platforms Inc.',          'NASDAQ', 'equity', 'USD', 'Communication'),
  ('TSLA',    'TSLA',       'Tesla Inc.',                   'NASDAQ', 'equity', 'USD', 'Consumer Discretionary'),
  ('JPM',     'JPM',        'JPMorgan Chase & Co.',         'NYSE',   'equity', 'USD', 'Financials'),
  -- UK
  ('BP',      'BP.L',       'BP PLC',                       'LSE',    'equity', 'GBP', 'Energy'),
  ('HSBA',    'HSBA.L',     'HSBC Holdings PLC',            'LSE',    'equity', 'GBP', 'Financials'),
  ('AZN',     'AZN.L',      'AstraZeneca PLC',              'LSE',    'equity', 'GBP', 'Healthcare'),
  -- Germany
  ('SAP',     'SAP.DE',     'SAP SE',                       'XETRA',  'equity', 'EUR', 'Technology'),
  ('BAYN',    'BAYN.DE',    'Bayer AG',                     'XETRA',  'equity', 'EUR', 'Healthcare'),
  -- India
  ('RELIANCE','RELIANCE.NS','Reliance Industries',          'NSE_IN', 'equity', 'INR', 'Energy'),
  ('TCS',     'TCS.NS',     'Tata Consultancy Services',    'NSE_IN', 'equity', 'INR', 'Technology'),
  -- Global Indices
  ('SPX',     '^GSPC',      'S&P 500',                      'NYSE',   'index',  'USD', NULL),
  ('DJI',     '^DJI',       'Dow Jones Industrial Average', 'NYSE',   'index',  'USD', NULL),
  ('NDX',     '^IXIC',      'NASDAQ Composite',             'NASDAQ', 'index',  'USD', NULL),
  ('FTSE',    '^FTSE',      'FTSE 100',                     'LSE',    'index',  'GBP', NULL),
  ('N225',    '^N225',      'Nikkei 225',                   'TSE',    'index',  'JPY', NULL),
  ('HSI',     '^HSI',       'Hang Seng Index',              'HKEX',   'index',  'HKD', NULL),
  ('NSE20',   '^NSE20',     'NSE 20 Share Index',           'NSE_KE', 'index',  'KES', NULL),
  ('JSE40',   '^JN0U.JO',   'JSE Top 40',                   'JSE',    'index',  'ZAR', NULL)
ON CONFLICT (yf_ticker) DO NOTHING;

-- ── LIVE QUOTES (latest price per symbol) ────────────────────
CREATE TABLE IF NOT EXISTS market_quotes (
    yf_ticker       TEXT         PRIMARY KEY,
    ticker          TEXT         NOT NULL,
    exchange_id     TEXT         NOT NULL,
    name            TEXT         NOT NULL,
    price           FLOAT8       NOT NULL,
    price_usd       FLOAT8,                     -- Always available for cross-asset comparison
    open            FLOAT8,
    high            FLOAT8,
    low             FLOAT8,
    prev_close      FLOAT8,
    change_abs      FLOAT8       NOT NULL DEFAULT 0,
    change_pct      FLOAT8       NOT NULL DEFAULT 0,
    volume          BIGINT,
    market_cap      FLOAT8,
    pe_ratio        FLOAT8,
    week_52_high    FLOAT8,
    week_52_low     FLOAT8,
    currency        TEXT         NOT NULL DEFAULT 'USD',
    asset_class     TEXT         NOT NULL DEFAULT 'equity',
    source          TEXT         NOT NULL DEFAULT 'yfinance',
    market_state    TEXT         NOT NULL DEFAULT 'CLOSED',   -- OPEN|CLOSED|PRE|POST
    timestamp       TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_quotes_exchange ON market_quotes(exchange_id, change_pct DESC);
CREATE INDEX idx_quotes_asset    ON market_quotes(asset_class);

-- ── OHLCV CANDLES ────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS market_candles (
    candle_id       BIGSERIAL    PRIMARY KEY,
    yf_ticker       TEXT         NOT NULL,
    timeframe       TEXT         NOT NULL,   -- 1m|5m|15m|1h|1d|1wk|1mo
    open_time       TIMESTAMPTZ  NOT NULL,
    open            FLOAT8       NOT NULL,
    high            FLOAT8       NOT NULL,
    low             FLOAT8       NOT NULL,
    close           FLOAT8       NOT NULL,
    volume          BIGINT       NOT NULL DEFAULT 0,
    UNIQUE(yf_ticker, timeframe, open_time)
);
CREATE INDEX idx_candles ON market_candles(yf_ticker, timeframe, open_time DESC);

-- ── GLOBAL MARKET NEWS ────────────────────────────────────────
CREATE TABLE IF NOT EXISTS market_news (
    news_id         UUID         PRIMARY KEY DEFAULT gen_random_uuid(),
    headline        TEXT         NOT NULL,
    summary         TEXT,
    source          TEXT         NOT NULL,
    url             TEXT         UNIQUE,
    author          TEXT,
    image_url       TEXT,
    related_tickers TEXT[]       NOT NULL DEFAULT '{}',
    related_exchanges TEXT[]     NOT NULL DEFAULT '{}',
    countries       TEXT[]       NOT NULL DEFAULT '{}',
    sentiment_score FLOAT4,
    importance      TEXT         NOT NULL DEFAULT 'normal',
    category        TEXT         NOT NULL DEFAULT 'general',
    language        TEXT         NOT NULL DEFAULT 'en',
    published_at    TIMESTAMPTZ  NOT NULL,
    created_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_news_pub      ON market_news(published_at DESC);
CREATE INDEX idx_news_tickers  ON market_news USING gin(related_tickers);
CREATE INDEX idx_news_countries ON market_news USING gin(countries);
CREATE INDEX idx_news_imp      ON market_news(importance, published_at DESC);

-- ── WATCHLISTS ────────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS market_watchlists (
    watchlist_id    UUID         PRIMARY KEY DEFAULT gen_random_uuid(),
    user_hash       TEXT         NOT NULL,
    tenant_id       TEXT,
    name            TEXT         NOT NULL,
    description     TEXT,
    is_default      BOOLEAN      NOT NULL DEFAULT FALSE,
    is_shared       BOOLEAN      NOT NULL DEFAULT FALSE,
    mode            TEXT         NOT NULL DEFAULT 'personal',
    created_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_watchlists_user ON market_watchlists(user_hash);

CREATE TABLE IF NOT EXISTS watchlist_items (
    item_id         UUID         PRIMARY KEY DEFAULT gen_random_uuid(),
    watchlist_id    UUID         NOT NULL REFERENCES market_watchlists(watchlist_id) ON DELETE CASCADE,
    yf_ticker       TEXT         NOT NULL,
    ticker          TEXT         NOT NULL,
    exchange_id     TEXT,
    notes           TEXT,
    alert_above     FLOAT8,
    alert_below     FLOAT8,
    alert_pct_change FLOAT8,
    added_at        TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    UNIQUE(watchlist_id, yf_ticker)
);

-- ── PORTFOLIOS ────────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS market_portfolios (
    portfolio_id    UUID         PRIMARY KEY DEFAULT gen_random_uuid(),
    user_hash       TEXT         NOT NULL,
    tenant_id       TEXT,
    name            TEXT         NOT NULL DEFAULT 'Global Portfolio',
    base_currency   TEXT         NOT NULL DEFAULT 'KES',   -- Display currency
    benchmark       TEXT         DEFAULT '^GSPC',
    mode            TEXT         NOT NULL DEFAULT 'personal',
    created_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS portfolio_positions (
    position_id     UUID         PRIMARY KEY DEFAULT gen_random_uuid(),
    portfolio_id    UUID         NOT NULL REFERENCES market_portfolios(portfolio_id) ON DELETE CASCADE,
    yf_ticker       TEXT         NOT NULL,
    ticker          TEXT         NOT NULL,
    exchange_id     TEXT         NOT NULL,
    quantity        FLOAT8       NOT NULL,
    avg_cost        FLOAT8       NOT NULL,
    cost_currency   TEXT         NOT NULL,
    opened_at       TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    closed_at       TIMESTAMPTZ,
    UNIQUE(portfolio_id, yf_ticker)
);

CREATE TABLE IF NOT EXISTS portfolio_transactions (
    txn_id          UUID         PRIMARY KEY DEFAULT gen_random_uuid(),
    portfolio_id    UUID         NOT NULL REFERENCES market_portfolios(portfolio_id),
    yf_ticker       TEXT         NOT NULL,
    ticker          TEXT         NOT NULL,
    txn_type        TEXT         NOT NULL,
    quantity        FLOAT8       NOT NULL,
    price           FLOAT8       NOT NULL,
    currency        TEXT         NOT NULL,
    fees            FLOAT8       NOT NULL DEFAULT 0,
    fx_rate         FLOAT8,                        -- rate to base_currency at time of trade
    notes           TEXT,
    executed_at     TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);

-- ── ALERTS ────────────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS market_alerts (
    alert_id        UUID         PRIMARY KEY DEFAULT gen_random_uuid(),
    user_hash       TEXT         NOT NULL,
    yf_ticker       TEXT         NOT NULL,
    ticker          TEXT         NOT NULL,
    exchange_id     TEXT,
    alert_type      TEXT         NOT NULL,
    threshold       FLOAT8,
    condition_data  JSONB        NOT NULL DEFAULT '{}',
    channels        TEXT[]       NOT NULL DEFAULT '{"InApp"}',
    is_active       BOOLEAN      NOT NULL DEFAULT TRUE,
    last_triggered  TIMESTAMPTZ,
    created_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_alerts_user   ON market_alerts(user_hash, is_active);
CREATE INDEX idx_alerts_ticker ON market_alerts(yf_ticker, is_active);

-- ── STRATEGIES + BACKTESTS ────────────────────────────────────
CREATE TABLE IF NOT EXISTS market_strategies (
    strategy_id     UUID         PRIMARY KEY DEFAULT gen_random_uuid(),
    user_hash       TEXT         NOT NULL,
    name            TEXT         NOT NULL,
    description     TEXT,
    universe        TEXT[]       NOT NULL DEFAULT '{}',
    rules           JSONB        NOT NULL DEFAULT '{}',
    status          TEXT         NOT NULL DEFAULT 'draft',
    created_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS backtests (
    backtest_id     UUID         PRIMARY KEY DEFAULT gen_random_uuid(),
    strategy_id     UUID         REFERENCES market_strategies(strategy_id),
    user_hash       TEXT         NOT NULL,
    from_date       DATE         NOT NULL,
    to_date         DATE         NOT NULL,
    initial_capital FLOAT8       NOT NULL DEFAULT 1000000,
    base_currency   TEXT         NOT NULL DEFAULT 'KES',
    final_value     FLOAT8,
    total_return    FLOAT8,
    annualized_return FLOAT8,
    max_drawdown    FLOAT8,
    sharpe_ratio    FLOAT8,
    sortino_ratio   FLOAT8,
    total_trades    INT,
    win_rate        FLOAT8,
    results_json    JSONB,
    status          TEXT         NOT NULL DEFAULT 'pending',
    created_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);

-- ── TRADE JOURNAL ─────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS trade_journal (
    entry_id        UUID         PRIMARY KEY DEFAULT gen_random_uuid(),
    user_hash       TEXT         NOT NULL,
    yf_ticker       TEXT         NOT NULL,
    ticker          TEXT         NOT NULL,
    exchange_id     TEXT,
    direction       TEXT         NOT NULL,
    entry_price     FLOAT8       NOT NULL,
    exit_price      FLOAT8,
    quantity        FLOAT8       NOT NULL,
    currency        TEXT         NOT NULL,
    entry_date      TIMESTAMPTZ  NOT NULL,
    exit_date       TIMESTAMPTZ,
    pnl             FLOAT8,
    pnl_pct         FLOAT8,
    thesis          TEXT,
    tags            TEXT[]       NOT NULL DEFAULT '{}',
    exit_reason     TEXT,
    rating          INT,
    notes           TEXT,
    created_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);