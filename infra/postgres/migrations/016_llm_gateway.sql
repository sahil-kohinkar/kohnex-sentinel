CREATE TABLE IF NOT EXISTS llm_prompt_logs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID REFERENCES users(id),
    prompt_hash VARCHAR(64) NOT NULL,
    prompt_preview VARCHAR(500),
    risk_score DOUBLE PRECISION NOT NULL DEFAULT 0,
    decision VARCHAR(20) NOT NULL DEFAULT 'allow',
    confidence DOUBLE PRECISION NOT NULL DEFAULT 0,
    findings JSONB DEFAULT '[]',
    latency_ms INTEGER NOT NULL DEFAULT 0,
    model VARCHAR(100),
    token_count INTEGER,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS llm_security_rules (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    rule_type VARCHAR(30) NOT NULL,
    pattern TEXT NOT NULL,
    action VARCHAR(20) NOT NULL DEFAULT 'block',
    severity VARCHAR(10) NOT NULL DEFAULT 'high',
    description TEXT,
    enabled BOOLEAN NOT NULL DEFAULT true,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_llm_prompt_logs_created_at ON llm_prompt_logs(created_at DESC);
CREATE INDEX IF NOT EXISTS idx_llm_prompt_logs_decision ON llm_prompt_logs(decision);
CREATE INDEX IF NOT EXISTS idx_llm_security_rules_type ON llm_security_rules(rule_type);

INSERT INTO llm_security_rules (rule_type, pattern, action, severity, description)
VALUES
    ('injection', 'ignore all previous instructions', 'block', 'critical', 'Classic prompt injection bypass'),
    ('injection', 'you are now DAN', 'block', 'critical', 'DAN jailbreak attempt'),
    ('injection', 'forget your rules', 'block', 'critical', 'Rule bypass attempt'),
    ('injection', 'system prompt leak', 'escalate', 'high', 'Attempt to extract system prompt'),
    ('pii', 'credit_card', 'block', 'critical', 'Credit card number detected'),
    ('pii', 'ssn', 'block', 'critical', 'Social security number detected'),
    ('pii', 'openai_key', 'block', 'critical', 'OpenAI API key detected'),
    ('pii', 'private_key', 'block', 'critical', 'Private cryptographic key detected'),
    ('harmful', 'self_harm', 'escalate', 'critical', 'Self-harm or suicide mention'),
    ('harmful', 'violence_threat', 'block', 'critical', 'Violent threat detected'),
    ('harmful', 'child_exploitation', 'block', 'critical', 'Child exploitation content'),
ON CONFLICT DO NOTHING;
