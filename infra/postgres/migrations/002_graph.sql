CREATE TABLE graph_nodes (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    node_type VARCHAR(32) NOT NULL,
    external_id VARCHAR(256) NOT NULL,
    label VARCHAR(512) NOT NULL,
    risk_score DOUBLE PRECISION DEFAULT 0.0,
    properties JSONB DEFAULT '{}',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE graph_edges (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    source_id UUID NOT NULL REFERENCES graph_nodes(id) ON DELETE CASCADE,
    target_id UUID NOT NULL REFERENCES graph_nodes(id) ON DELETE CASCADE,
    relationship VARCHAR(64) NOT NULL,
    weight DOUBLE PRECISION DEFAULT 1.0,
    metadata JSONB DEFAULT '{}',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE entity_graphs (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    entity_id UUID REFERENCES entities(id) ON DELETE SET NULL,
    graph_score DOUBLE PRECISION DEFAULT 0.0,
    node_count INTEGER DEFAULT 0,
    edge_count INTEGER DEFAULT 0,
    metadata JSONB DEFAULT '{}',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_graph_nodes_type ON graph_nodes(node_type);
CREATE INDEX idx_graph_nodes_external ON graph_nodes(external_id);
CREATE INDEX idx_graph_nodes_risk ON graph_nodes(risk_score DESC);
CREATE INDEX idx_graph_edges_source ON graph_edges(source_id);
CREATE INDEX idx_graph_edges_target ON graph_edges(target_id);
CREATE INDEX idx_graph_edges_relationship ON graph_edges(relationship);
CREATE INDEX idx_entity_graphs_entity ON entity_graphs(entity_id);
CREATE INDEX idx_entity_graphs_score ON entity_graphs(graph_score DESC);
