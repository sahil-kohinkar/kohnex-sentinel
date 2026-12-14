-- Data retention settings table
CREATE TABLE IF NOT EXISTS retention_config (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

INSERT INTO retention_config (key, value) VALUES
    ('retain_audit_days', '90'),
    ('retain_risk_days', '365'),
    ('retain_ioc_days', '180')
ON CONFLICT (key) DO NOTHING;
