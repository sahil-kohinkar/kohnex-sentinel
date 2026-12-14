CREATE TABLE IF NOT EXISTS habituation_patterns (
    pattern_hash TEXT PRIMARY KEY,
    first_seen TIMESTAMPTZ NOT NULL,
    last_seen TIMESTAMPTZ NOT NULL,
    occurrence_count BIGINT NOT NULL,
    suppression_score DOUBLE PRECISION NOT NULL,
    confidence DOUBLE PRECISION NOT NULL,
    risk_score DOUBLE PRECISION NOT NULL,
    metadata JSONB
);

CREATE INDEX IF NOT EXISTS idx_habituation_last_seen
ON habituation_patterns(last_seen);

CREATE INDEX IF NOT EXISTS idx_habituation_score
ON habituation_patterns(suppression_score);
