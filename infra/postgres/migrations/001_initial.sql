CREATE EXTENSION IF NOT EXISTS "uuid-ossp";

CREATE TABLE entities (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    ip_address VARCHAR(45) NOT NULL,
    user_agent TEXT,
    request_pattern_hash VARCHAR(64),
    device_fingerprint VARCHAR(256),
    risk_score DOUBLE PRECISION DEFAULT 0.0,
    first_seen TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    last_seen TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    metadata JSONB DEFAULT '{}'
);

CREATE TABLE threat_dna (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    entity_id UUID NOT NULL REFERENCES entities(id) ON DELETE CASCADE,
    fingerprint_hash VARCHAR(128) NOT NULL,
    behavior_hash VARCHAR(128) NOT NULL,
    request_pattern_hash VARCHAR(128),
    tls_fingerprint VARCHAR(256),
    ja3_hash VARCHAR(64),
    headers_hash VARCHAR(64),
    timing_signature DOUBLE PRECISION[],
    risk_score DOUBLE PRECISION DEFAULT 0.0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE sessions (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    entity_id UUID NOT NULL REFERENCES entities(id) ON DELETE CASCADE,
    session_token VARCHAR(256),
    ip_address VARCHAR(45) NOT NULL,
    user_agent TEXT,
    started_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    last_activity TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    is_active BOOLEAN DEFAULT TRUE,
    metadata JSONB DEFAULT '{}'
);

CREATE TABLE campaigns (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    name VARCHAR(256),
    campaign_type VARCHAR(64),
    risk_score DOUBLE PRECISION DEFAULT 0.0,
    entity_count INTEGER DEFAULT 0,
    first_detected TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    last_detected TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    is_active BOOLEAN DEFAULT TRUE,
    signature JSONB DEFAULT '{}',
    metadata JSONB DEFAULT '{}'
);

CREATE INDEX idx_threat_dna_entity ON threat_dna(entity_id);
CREATE INDEX idx_threat_dna_fingerprint ON threat_dna(fingerprint_hash);
CREATE INDEX idx_threat_dna_behavior ON threat_dna(behavior_hash);
CREATE INDEX idx_sessions_entity ON sessions(entity_id);
CREATE INDEX idx_sessions_active ON sessions(is_active);
CREATE INDEX idx_entities_ip ON entities(ip_address);
CREATE INDEX idx_entities_risk ON entities(risk_score DESC);
CREATE INDEX idx_campaigns_active ON campaigns(is_active);
CREATE INDEX idx_campaigns_type ON campaigns(campaign_type);
CREATE INDEX idx_campaigns_risk ON campaigns(risk_score DESC);
