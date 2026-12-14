use std::collections::HashSet;
use uuid::Uuid;

use crate::models::{EntityGraph, RelationshipResult};

#[derive(Clone)]
pub struct RelationshipEngine;

impl RelationshipEngine {
    pub fn new() -> Self {
        Self
    }

    pub fn score(
        &self,
        graph: &EntityGraph,
        source_id: Uuid,
        target_id: Uuid,
    ) -> RelationshipResult {
        let direct_edges: Vec<&crate::models::GraphEdge> = graph
            .edges
            .iter()
            .filter(|e| {
                (e.source_id == source_id && e.target_id == target_id)
                    || (e.source_id == target_id && e.target_id == source_id)
            })
            .collect();

        let weight_sum: f64 = direct_edges.iter().map(|e| e.weight).sum();
        let relationship_types: HashSet<&str> = direct_edges
            .iter()
            .map(|e| e.relationship.as_str())
            .collect();

        let shared_neighbors = self.shared_neighbors(graph, source_id, target_id);
        let jaccard =
            if graph.neighbors(source_id).is_empty() && graph.neighbors(target_id).is_empty() {
                0.0
            } else {
                let union_size = graph
                    .neighbors(source_id)
                    .iter()
                    .chain(graph.neighbors(target_id).iter())
                    .collect::<HashSet<_>>()
                    .len();
                if union_size == 0 {
                    0.0
                } else {
                    shared_neighbors as f64 / union_size as f64
                }
            };

        let edge_strength = if direct_edges.is_empty() {
            0.0
        } else {
            (weight_sum / direct_edges.len() as f64).clamp(0.0, 1.0)
        };

        let relationship_score = if direct_edges.is_empty() {
            jaccard * 0.3
        } else {
            edge_strength * 0.6 + jaccard * 0.4
        };

        RelationshipResult {
            source_id,
            target_id,
            relationship_score: relationship_score.clamp(0.0, 1.0),
            relationship_type: relationship_types
                .into_iter()
                .next()
                .unwrap_or("unknown")
                .to_string(),
            strength: edge_strength,
        }
    }

    pub fn shared_neighbors(&self, graph: &EntityGraph, a: Uuid, b: Uuid) -> usize {
        let neighbors_a: HashSet<Uuid> = graph.neighbors(a).into_iter().collect();
        let neighbors_b: HashSet<Uuid> = graph.neighbors(b).into_iter().collect();
        neighbors_a.intersection(&neighbors_b).count()
    }

    pub fn relationship_density(&self, graph: &EntityGraph) -> f64 {
        let n = graph.node_count();
        if n <= 1 {
            return 0.0;
        }

        let max_possible = n * (n - 1);
        if max_possible == 0 {
            return 0.0;
        }

        graph.edge_count() as f64 / max_possible as f64
    }

    pub fn campaign_graph_score(&self, graph: &EntityGraph) -> f64 {
        if graph.node_count() == 0 {
            return 0.0;
        }

        let campaign_nodes: Vec<&crate::models::GraphNode> = graph
            .nodes
            .iter()
            .filter(|n| matches!(n.node_type, crate::models::NodeType::Campaign))
            .collect();

        if campaign_nodes.is_empty() {
            return 0.0;
        }

        let avg_campaign_risk: f64 =
            campaign_nodes.iter().map(|n| n.risk_score).sum::<f64>() / campaign_nodes.len() as f64;

        let edges_to_campaigns: usize = graph
            .edges
            .iter()
            .filter(|e| {
                graph
                    .get_node(e.source_id)
                    .map(|n| matches!(n.node_type, crate::models::NodeType::Campaign))
                    .unwrap_or(false)
                    || graph
                        .get_node(e.target_id)
                        .map(|n| matches!(n.node_type, crate::models::NodeType::Campaign))
                        .unwrap_or(false)
            })
            .count();

        let connectivity = if campaign_nodes.len() > 1 {
            edges_to_campaigns as f64 / campaign_nodes.len() as f64 / 10.0
        } else {
            0.5
        };

        (avg_campaign_risk * 0.7 + connectivity.min(1.0) * 0.3).clamp(0.0, 1.0)
    }
}

impl Default for RelationshipEngine {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{GraphNode, NodeType};

    fn make_graph() -> EntityGraph {
        let mut graph = EntityGraph::new();
        let n1 = GraphNode {
            id: Uuid::new_v4(),
            node_type: NodeType::Ip,
            external_id: "10.0.0.1".into(),
            label: "IP1".into(),
            risk_score: 0.8,
            properties: serde_json::json!({}),
        };
        let n2 = GraphNode {
            id: Uuid::new_v4(),
            node_type: NodeType::Ip,
            external_id: "10.0.0.2".into(),
            label: "IP2".into(),
            risk_score: 0.6,
            properties: serde_json::json!({}),
        };
        let n3 = GraphNode {
            id: Uuid::new_v4(),
            node_type: NodeType::Campaign,
            external_id: "camp-1".into(),
            label: "Campaign1".into(),
            risk_score: 0.9,
            properties: serde_json::json!({}),
        };
        graph.add_node(n1.clone());
        graph.add_node(n2.clone());
        graph.add_node(n3.clone());

        graph.add_edge(crate::models::GraphEdge {
            id: Uuid::new_v4(),
            source_id: n1.id,
            target_id: n2.id,
            relationship: "communicates".into(),
            weight: 0.7,
            metadata: serde_json::json!({}),
        });
        graph.add_edge(crate::models::GraphEdge {
            id: Uuid::new_v4(),
            source_id: n1.id,
            target_id: n3.id,
            relationship: "part_of_campaign".into(),
            weight: 0.9,
            metadata: serde_json::json!({}),
        });
        graph.add_edge(crate::models::GraphEdge {
            id: Uuid::new_v4(),
            source_id: n2.id,
            target_id: n3.id,
            relationship: "part_of_campaign".into(),
            weight: 0.8,
            metadata: serde_json::json!({}),
        });
        graph
    }

    #[test]
    fn test_relationship_score_direct_edge() {
        let graph = make_graph();
        let engine = RelationshipEngine::new();
        let ids: Vec<Uuid> = graph.nodes.iter().map(|n| n.id).collect();
        let result = engine.score(&graph, ids[0], ids[1]);
        assert!(result.relationship_score > 0.0);
        assert_eq!(result.relationship_type, "communicates");
    }

    #[test]
    fn test_relationship_score_no_edge() {
        let mut empty = EntityGraph::new();
        let a = Uuid::new_v4();
        let b = Uuid::new_v4();
        empty.add_node(GraphNode {
            id: a,
            node_type: NodeType::Ip,
            external_id: "x".into(),
            label: "X".into(),
            risk_score: 0.0,
            properties: serde_json::json!({}),
        });
        empty.add_node(GraphNode {
            id: b,
            node_type: NodeType::Ip,
            external_id: "y".into(),
            label: "Y".into(),
            risk_score: 0.0,
            properties: serde_json::json!({}),
        });
        let engine = RelationshipEngine::new();
        let result = engine.score(&empty, a, b);
        assert!((result.relationship_score - 0.0).abs() < 1e-10);
    }

    #[test]
    fn test_shared_neighbors() {
        let graph = make_graph();
        let engine = RelationshipEngine::new();
        let ids: Vec<Uuid> = graph.nodes.iter().map(|n| n.id).collect();
        let shared = engine.shared_neighbors(&graph, ids[0], ids[1]);
        assert_eq!(shared, 1);
    }

    #[test]
    fn test_relationship_density() {
        let graph = make_graph();
        let engine = RelationshipEngine::new();
        let density = engine.relationship_density(&graph);
        assert!(density > 0.0);
    }

    #[test]
    fn test_campaign_graph_score() {
        let graph = make_graph();
        let engine = RelationshipEngine::new();
        let score = engine.campaign_graph_score(&graph);
        assert!(score > 0.0);
        assert!(score <= 1.0);
    }

    #[test]
    fn test_campaign_graph_score_empty() {
        let graph = EntityGraph::new();
        let engine = RelationshipEngine::new();
        assert!((engine.campaign_graph_score(&graph) - 0.0).abs() < 1e-10);
    }
}
