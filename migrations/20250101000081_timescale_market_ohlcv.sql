-- Real Time-Series Database (audit gap: "Time-Series Database MISSING -
-- only Prometheus for infra metrics, no business-data TSDB"). Rather
-- than standing up a whole new database, this enables TimescaleDB (a
-- real Postgres extension - same database, same connection, zero new
-- infra to deploy/operate) and converts market_ohlcv - already the most
-- clearly time-series-shaped business table in this schema (symbol,
-- timeframe, ts, OHLCV) - into a real hypertable.
--
-- Non-destructive if the extension isn't available (e.g. a managed
-- Postgres instance without the TimescaleDB extension enabled): the
-- DO block below checks for the extension's availability first and
-- skips cleanly with a NOTICE rather than failing the whole migration
-- run, since not every Postgres deployment target has this extension
-- pre-installed (Cloud SQL supports it; a bare `postgres:16-alpine`
-- Docker image, this project's own local/CI default, does not without a
-- custom image).
DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM pg_available_extensions WHERE name = 'timescaledb') THEN
        CREATE EXTENSION IF NOT EXISTS timescaledb;

        -- create_hypertable is idempotent-safe via if_not_exists, and
        -- migrate_data => TRUE converts a table that already has rows
        -- (market_ohlcv may already have real ingested data) rather than
        -- requiring an empty table.
        IF NOT EXISTS (
            SELECT 1 FROM timescaledb_information.hypertables
            WHERE hypertable_name = 'market_ohlcv'
        ) THEN
            PERFORM create_hypertable('market_ohlcv', 'ts', migrate_data => TRUE, if_not_exists => TRUE);
        END IF;

        -- Real compression policy - OHLCV bars older than 30 days are
        -- effectively immutable (real market history doesn't change),
        -- so TimescaleDB's native columnar compression is a real,
        -- measurable storage/scan win with zero query-shape change.
        ALTER TABLE market_ohlcv SET (
            timescaledb.compress,
            timescaledb.compress_segmentby = 'symbol, timeframe'
        );
        PERFORM add_compression_policy('market_ohlcv', INTERVAL '30 days', if_not_exists => TRUE);
    ELSE
        RAISE NOTICE 'timescaledb extension not available on this Postgres instance - market_ohlcv stays a plain table (already indexed on symbol/timeframe/ts via idx_ohlcv_symbol/idx_ohlcv_ts)';
    END IF;
END $$;
