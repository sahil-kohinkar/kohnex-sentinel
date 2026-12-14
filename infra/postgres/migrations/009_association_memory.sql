CREATE TABLE IF NOT EXISTS association_memory (
    pattern_id UUID PRIMARY KEY,
    attack_type TEXT NOT NULL,
    frequency BIGINT NOT NULL,
    confidence DOUBLE PRECISION NOT NULL,
    association_strength DOUBLE PRECISION NOT NULL,
    created_at TIMESTAMPTZ NOT NULL,
    updated_at TIMESTAMPTZ NOT NULL,
    event_sequence JSONB NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_association_attack_type
ON association_memory(attack_type);

CREATE INDEX IF NOT EXISTS idx_association_strength
ON association_memory(association_strength);
