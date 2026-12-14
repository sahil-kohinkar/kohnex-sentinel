CREATE TABLE entity_history (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    entity_id UUID NOT NULL REFERENCES entities(id) ON DELETE CASCADE,
    event_type VARCHAR(64) NOT NULL,
    event_data JSONB DEFAULT '{}',
    risk_score DOUBLE PRECISION DEFAULT 0.0,
    recorded_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE campaign_history (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    campaign_id UUID REFERENCES campaigns(id) ON DELETE CASCADE,
    event_type VARCHAR(64) NOT NULL,
    risk_score DOUBLE PRECISION DEFAULT 0.0,
    details JSONB DEFAULT '{}',
    recorded_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE risk_history (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    entity_id UUID NOT NULL REFERENCES entities(id) ON DELETE CASCADE,
    risk_score DOUBLE PRECISION NOT NULL,
    confidence DOUBLE PRECISION DEFAULT 0.0,
    components JSONB DEFAULT '{}',
    recorded_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE predictions (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    entity_id UUID NOT NULL REFERENCES entities(id) ON DELETE CASCADE,
    predicted_attack VARCHAR(128) NOT NULL,
    probability DOUBLE PRECISION NOT NULL,
    confidence DOUBLE PRECISION DEFAULT 0.0,
    time_horizon_secs DOUBLE PRECISION DEFAULT 3600.0,
    prediction_data JSONB DEFAULT '{}',
    was_accurate BOOLEAN,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_entity_history_entity ON entity_history(entity_id);
CREATE INDEX idx_entity_history_type ON entity_history(event_type);
CREATE INDEX idx_entity_history_time ON entity_history(recorded_at DESC);
CREATE INDEX idx_risk_history_entity ON risk_history(entity_id);
CREATE INDEX idx_risk_history_time ON risk_history(recorded_at DESC);
CREATE INDEX idx_predictions_entity ON predictions(entity_id);
CREATE INDEX idx_predictions_attack ON predictions(predicted_attack);
CREATE INDEX idx_predictions_time ON predictions(created_at DESC);
CREATE INDEX idx_campaign_history_campaign ON campaign_history(campaign_id);
