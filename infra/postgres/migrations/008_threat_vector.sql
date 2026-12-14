CREATE TABLE IF NOT EXISTS threat_nodes (
    node_id UUID PRIMARY KEY,
    entity_type TEXT NOT NULL,
    threat_score DOUBLE PRECISION NOT NULL,
    created_at TIMESTAMPTZ NOT NULL,
    metadata JSONB
);

CREATE TABLE IF NOT EXISTS threat_edges (
    edge_id UUID PRIMARY KEY,
    source_node UUID NOT NULL,
    destination_node UUID NOT NULL,
    weight DOUBLE PRECISION NOT NULL,
    created_at TIMESTAMPTZ NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_threat_edges_source
ON threat_edges(source_node);

CREATE INDEX IF NOT EXISTS idx_threat_edges_destination
ON threat_edges(destination_node);
