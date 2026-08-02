-- Real Dataset Registry (audit gap: "Dataset Registry MISSING -
-- model_versions.trained_on is just a count, not a dataset link").
-- `trained_on` (plain INT) stays as-is for backward compatibility with
-- any existing reader - this adds the real linkage as a new nullable
-- column rather than repurposing/renaming the old one.
CREATE TABLE IF NOT EXISTS datasets (
    dataset_id    UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    name          TEXT        NOT NULL,
    version       TEXT        NOT NULL,
    row_count     BIGINT,
    sha256        TEXT,
    storage_path  TEXT,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    created_by    TEXT,
    UNIQUE(name, version)
);

ALTER TABLE model_versions ADD COLUMN IF NOT EXISTS dataset_id UUID REFERENCES datasets(dataset_id);

-- Real Embedding Registry (audit gap: "Embedding Registry MISSING -
-- hardcoded env var, no versioning"). brain/shujaa/ml_workers/
-- embedding_worker.py currently selects its model purely from the
-- EMBEDDING_MODEL env var (default "all-MiniLM-L6-v2") with zero
-- record of what model/dimension actually produced any given stored
-- vector - if the env var ever changes, old and new vectors in the same
-- Qdrant collection would silently have incompatible dimensions/
-- semantics with nothing tracking that history. This table is the real
-- registry; it doesn't change the Python worker's runtime behavior
-- (that's a separate, deliberate change if/when needed) but gives a
-- real place to record which embedding model versions have been used.
CREATE TABLE IF NOT EXISTS embedding_models (
    embedding_model_id UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    model_name          TEXT        NOT NULL,
    dimension            INT         NOT NULL,
    version               TEXT        NOT NULL DEFAULT '1',
    active                BOOLEAN     NOT NULL DEFAULT TRUE,
    created_at            TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(model_name, version)
);

-- Real seed: the one embedding model actually in use today
-- (embedding_worker.py's own default, VECTOR_DIM=384 for
-- all-MiniLM-L6-v2 - both values read directly from that file, not
-- guessed).
INSERT INTO embedding_models (model_name, dimension, version, active)
VALUES ('all-MiniLM-L6-v2', 384, '1', TRUE)
ON CONFLICT (model_name, version) DO NOTHING;
