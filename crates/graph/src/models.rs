use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub enum NodeType {
    Ip,
    Session,
    Account,
    Device,
    Campaign,
}

impl NodeType {
    pub fn as_str(&self) -> &'static str {
        match self {
            NodeType::Ip => "ip",
            NodeType::Session => "session",
            NodeType::Account => "account",
            NodeType::Device => "device",
            NodeType::Campaign => "campaign",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct GraphNode {
    pub id: Uuid,
    pub node_type: NodeType,
    pub external_id: String,
    pub label: String,
    pub risk_score: f64,
    pub properties: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct GraphEdge {
    pub id: Uuid,
    pub source_id: Uuid,
    pub target_id: Uuid,
    pub relationship: String,
    pub weight: f64,
    pub metadata: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct EntityGraph {
    pub nodes: Vec<GraphNode>,
    pub edges: Vec<GraphEdge>,
    pub metadata: serde_json::Value,
}

impl EntityGraph {
    pub fn new() -> Self {
        Self {
            nodes: Vec::new(),
            edges: Vec::new(),
            metadata: serde_json::json!({}),
        }
    }

    pub fn add_node(&mut self, node: GraphNode) {
        if !self.nodes.iter().any(|n| n.id == node.id) {
            self.nodes.push(node);
        }
    }

    pub fn add_edge(&mut self, edge: GraphEdge) {
        self.edges.push(edge);
    }

    pub fn get_node(&self, id: Uuid) -> Option<&GraphNode> {
        self.nodes.iter().find(|n| n.id == id)
    }

    pub fn get_edges_from(&self, node_id: Uuid) -> Vec<&GraphEdge> {
        self.edges
            .iter()
            .filter(|e| e.source_id == node_id)
            .collect()
    }

    pub fn get_edges_to(&self, node_id: Uuid) -> Vec<&GraphEdge> {
        self.edges
            .iter()
            .filter(|e| e.target_id == node_id)
            .collect()
    }

    pub fn neighbors(&self, node_id: Uuid) -> Vec<Uuid> {
        let mut result: Vec<Uuid> = self
            .edges
            .iter()
            .filter(|e| e.source_id == node_id)
            .map(|e| e.target_id)
            .collect();
        result.extend(
            self.edges
                .iter()
                .filter(|e| e.target_id == node_id)
                .map(|e| e.source_id),
        );
        result
    }

    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }

    pub fn edge_count(&self) -> usize {
        self.edges.len()
    }
}

impl Default for EntityGraph {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct AttackPath {
    pub path: Vec<Uuid>,
    pub total_risk: f64,
    pub total_weight: f64,
    pub path_length: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct GraphBuildRequest {
    pub entity_id: Option<Uuid>,
    pub session_id: Option<Uuid>,
    pub campaign_id: Option<Uuid>,
    pub depth: Option<usize>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct GraphAnalysisResponse {
    pub graph_score: f64,
    pub campaign_id: Option<String>,
    pub attack_path: Option<String>,
    pub node_count: usize,
    pub edge_count: usize,
    pub centrality_scores: Vec<CentralityScore>,
    pub top_risk_nodes: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CentralityScore {
    pub node_id: String,
    pub label: String,
    pub degree: f64,
    pub betweenness: f64,
    pub pagerank: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct RelationshipResult {
    pub source_id: Uuid,
    pub target_id: Uuid,
    pub relationship_score: f64,
    pub relationship_type: String,
    pub strength: f64,
}
