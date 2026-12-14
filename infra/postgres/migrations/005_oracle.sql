CREATE TABLE decisions (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    entity_id UUID NOT NULL REFERENCES entities(id) ON DELETE CASCADE,
    decision VARCHAR(32) NOT NULL,
    confidence DOUBLE PRECISION NOT NULL DEFAULT 0.0,
    reason TEXT NOT NULL DEFAULT '',
    quorum_data JSONB DEFAULT '{}',
    evidence_ids UUID[] DEFAULT '{}',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE evidence (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    entity_id UUID NOT NULL REFERENCES entities(id) ON DELETE CASCADE,
    source_layer VARCHAR(32) NOT NULL,
    evidence_type VARCHAR(64) NOT NULL,
    evidence_data JSONB DEFAULT '{}',
    score DOUBLE PRECISION NOT NULL DEFAULT 0.0,
    timestamp TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_decisions_entity ON decisions(entity_id);
CREATE INDEX idx_decisions_recency ON decisions(created_at DESC);
CREATE INDEX idx_decisions_action ON decisions(decision);
CREATE INDEX idx_evidence_entity ON evidence(entity_id);
CREATE INDEX idx_evidence_layer ON evidence(source_layer);
CREATE INDEX idx_evidence_type ON evidence(evidence_type);
