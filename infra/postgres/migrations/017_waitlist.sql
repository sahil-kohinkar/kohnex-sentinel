CREATE TABLE IF NOT EXISTS waitlist (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    email VARCHAR(255) NOT NULL,
    company VARCHAR(255),
    role VARCHAR(50),
    interests TEXT[] DEFAULT '{}',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    notified_at TIMESTAMPTZ,
    source VARCHAR(50) DEFAULT 'website',
    CONSTRAINT chk_waitlist_email CHECK (email ~* '^[^@]+@[^@]+\.[^@]+$')
);

CREATE UNIQUE INDEX idx_waitlist_email_lower ON waitlist(LOWER(email));
CREATE INDEX idx_waitlist_created_at ON waitlist(created_at DESC);
