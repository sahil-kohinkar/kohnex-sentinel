CREATE TABLE risk_scores (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    entity_id UUID NOT NULL REFERENCES entities(id) ON DELETE CASCADE,
    risk_score DOUBLE PRECISION NOT NULL,
    confidence DOUBLE PRECISION NOT NULL DEFAULT 0.0,
    identity_contribution DOUBLE PRECISION DEFAULT 0.0,
    graph_contribution DOUBLE PRECISION DEFAULT 0.0,
    memory_contribution DOUBLE PRECISION DEFAULT 0.0,
    prediction_contribution DOUBLE PRECISION DEFAULT 0.0,
    factors JSONB DEFAULT '[]',
    recommendation VARCHAR(32) NOT NULL DEFAULT 'monitor',
    calculated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_risk_scores_entity ON risk_scores(entity_id);
CREATE INDEX idx_risk_scores_recency ON risk_scores(calculated_at DESC);
CREATE INDEX idx_risk_scores_high_risk ON risk_scores(risk_score DESC) WHERE risk_score > 0.7;
