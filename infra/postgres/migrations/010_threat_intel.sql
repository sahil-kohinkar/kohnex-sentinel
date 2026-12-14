-- Threat Intelligence IOC table
CREATE TABLE IF NOT EXISTS threat_intel_iocs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    indicator_type VARCHAR(50) NOT NULL,       -- ip, domain, url, hash_md5, hash_sha256, email, etc.
    indicator_value TEXT NOT NULL,
    confidence DOUBLE PRECISION NOT NULL DEFAULT 0.5,
    severity VARCHAR(20) NOT NULL DEFAULT 'medium', -- low, medium, high, critical
    source VARCHAR(255) NOT NULL DEFAULT 'manual',
    description TEXT,
    first_seen TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    last_seen TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    expires_at TIMESTAMPTZ,
    tags TEXT[] DEFAULT '{}',
    active BOOLEAN NOT NULL DEFAULT TRUE,
    UNIQUE(indicator_type, indicator_value)
);

-- Index for fast IOC lookups
CREATE INDEX IF NOT EXISTS idx_iocs_type_value ON threat_intel_iocs (indicator_type, indicator_value);
CREATE INDEX IF NOT EXISTS idx_iocs_active ON threat_intel_iocs (active) WHERE active = TRUE;
CREATE INDEX IF NOT EXISTS idx_iocs_severity ON threat_intel_iocs (severity);
CREATE INDEX IF NOT EXISTS idx_iocs_source ON threat_intel_iocs (source);

-- IOC match log (for audit trail)
CREATE TABLE IF NOT EXISTS threat_intel_matches (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    ioc_id UUID NOT NULL REFERENCES threat_intel_iocs(id) ON DELETE CASCADE,
    entity_id UUID,
    match_type VARCHAR(50) NOT NULL,            -- ip_match, domain_match, hash_match, etc.
    match_value TEXT NOT NULL,
    context JSONB DEFAULT '{}',
    matched_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_ioc_matches_entity ON threat_intel_matches (entity_id);
CREATE INDEX IF NOT EXISTS idx_ioc_matches_ioc ON threat_intel_matches (ioc_id);
CREATE INDEX IF NOT EXISTS idx_ioc_matches_time ON threat_intel_matches (matched_at DESC);
