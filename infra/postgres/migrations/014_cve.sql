CREATE TABLE IF NOT EXISTS cve_mappings (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    ioc_id UUID REFERENCES threat_intel_iocs(id) ON DELETE CASCADE,
    cve_id VARCHAR(20) NOT NULL,
    description TEXT,
    cvss_score DOUBLE PRECISION,
    severity VARCHAR(20),
    affected_product TEXT,
    vector_string TEXT,
    matched_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(ioc_id, cve_id)
);

CREATE INDEX IF NOT EXISTS idx_cve_mappings_cve_id ON cve_mappings(cve_id);
CREATE INDEX IF NOT EXISTS idx_cve_mappings_ioc_id ON cve_mappings(ioc_id);
