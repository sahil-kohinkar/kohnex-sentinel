use uuid::Uuid;

use crate::models::{EntityGraph, GraphEdge, GraphNode, NodeType};

#[derive(Clone)]
pub struct GraphifyEngine;

impl GraphifyEngine {
    pub fn new() -> Self {
        Self
    }

    pub fn build_graph(&self, entities: &[GraphNode], edges: &[GraphEdge]) -> EntityGraph {
        let mut graph = EntityGraph::new();

        for node in entities {
            graph.add_node(node.clone());
        }

        for edge in edges {
            graph.add_edge(edge.clone());
        }

        graph.metadata = serde_json::json!({
            "built_at": chrono::Utc::now().to_rfc3339(),
            "node_count": graph.node_count(),
            "edge_count": graph.edge_count(),
        });

        graph
    }

    pub fn add_entity_relationship(
        &self,
        graph: &mut EntityGraph,
        source_id: Uuid,
        target_id: Uuid,
        relationship: &str,
        weight: f64,
    ) {
        let edge = GraphEdge {
            id: Uuid::new_v4(),
            source_id,
            target_id,
            relationship: relationship.to_string(),
            weight,
            metadata: serde_json::json!({
                "created_at": chrono::Utc::now().to_rfc3339(),
            }),
        };
        graph.add_edge(edge);
    }

    pub fn build_from_ip(&self, graph: &mut EntityGraph, ip: &str, risk: f64) -> Uuid {
        let id = Uuid::new_v4();
        let node = GraphNode {
            id,
            node_type: NodeType::Ip,
            external_id: ip.to_string(),
            label: format!("IP: {ip}"),
            risk_score: risk,
            properties: serde_json::json!({
                "ip_address": ip,
                "first_seen": chrono::Utc::now().to_rfc3339(),
            }),
        };
        graph.add_node(node);
        id
    }

    pub fn build_from_session(&self, graph: &mut EntityGraph, session_id: &str, risk: f64) -> Uuid {
        let id = Uuid::new_v4();
        let node = GraphNode {
            id,
            node_type: NodeType::Session,
            external_id: session_id.to_string(),
            label: format!("Session: {session_id}"),
            risk_score: risk,
            properties: serde_json::json!({
                "session_id": session_id,
                "created_at": chrono::Utc::now().to_rfc3339(),
            }),
        };
        graph.add_node(node);
        id
    }

    pub fn build_campaign_node(
        &self,
        graph: &mut EntityGraph,
        campaign_id: &str,
        risk: f64,
    ) -> Uuid {
        let id = Uuid::new_v4();
        let node = GraphNode {
            id,
            node_type: NodeType::Campaign,
            external_id: campaign_id.to_string(),
            label: format!("Campaign: {campaign_id}"),
            risk_score: risk,
            properties: serde_json::json!({
                "campaign_id": campaign_id,
                "detected_at": chrono::Utc::now().to_rfc3339(),
            }),
        };
        graph.add_node(node);
        id
    }

    pub fn connect(
        &self,
        graph: &mut EntityGraph,
        from: Uuid,
        to: Uuid,
        relationship: &str,
        weight: f64,
    ) {
        self.add_entity_relationship(graph, from, to, relationship, weight);
    }

    pub fn calculate_graph_score(&self, graph: &EntityGraph) -> f64 {
        if graph.node_count() == 0 {
            return 0.0;
        }

        let avg_risk: f64 =
            graph.nodes.iter().map(|n| n.risk_score).sum::<f64>() / graph.node_count() as f64;
        let density = if graph.node_count() > 1 {
            let max_edges = graph.node_count() * (graph.node_count() - 1);
            graph.edge_count() as f64 / max_edges as f64
        } else {
            0.0
        };

        (avg_risk * 0.6) + (density * 0.4)
    }
}

impl Default for GraphifyEngine {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::GraphEdge;

    fn make_test_graph() -> EntityGraph {
        let mut graph = EntityGraph::new();
        let n1 = GraphNode {
            id: uuid::Uuid::new_v4(),
            node_type: NodeType::Ip,
            external_id: "10.0.0.1".into(),
            label: "IP: 10.0.0.1".into(),
            risk_score: 0.8,
            properties: serde_json::json!({}),
        };
        let n2 = GraphNode {
            id: uuid::Uuid::new_v4(),
            node_type: NodeType::Session,
            external_id: "sess-1".into(),
            label: "Session: sess-1".into(),
            risk_score: 0.6,
            properties: serde_json::json!({}),
        };
        let n3 = GraphNode {
            id: uuid::Uuid::new_v4(),
            node_type: NodeType::Campaign,
            external_id: "camp-1".into(),
            label: "Campaign: camp-1".into(),
            risk_score: 0.9,
            properties: serde_json::json!({}),
        };
        let ids = [n1.id, n2.id, n3.id];
        graph.add_node(n1);
        graph.add_node(n2);
        graph.add_node(n3);

        graph.add_edge(GraphEdge {
            id: uuid::Uuid::new_v4(),
            source_id: ids[0],
            target_id: ids[1],
            relationship: "has_session".into(),
            weight: 0.7,
            metadata: serde_json::json!({}),
        });
        graph.add_edge(GraphEdge {
            id: uuid::Uuid::new_v4(),
            source_id: ids[1],
            target_id: ids[2],
            relationship: "part_of_campaign".into(),
            weight: 0.8,
            metadata: serde_json::json!({}),
        });
        graph
    }

    #[test]
    fn test_build_graph() {
        let engine = GraphifyEngine::new();
        let temp = make_test_graph();
        let graph = engine.build_graph(&temp.nodes, &temp.edges);
        assert_eq!(graph.node_count(), 3);
        assert_eq!(graph.edge_count(), 2);
    }

    #[test]
    fn test_build_from_ip() {
        let engine = GraphifyEngine::new();
        let mut graph = EntityGraph::new();
        let id = engine.build_from_ip(&mut graph, "192.168.1.1", 0.7);
        assert_eq!(graph.node_count(), 1);
        let node = graph.get_node(id).unwrap();
        assert_eq!(node.label, "IP: 192.168.1.1");
        assert!((node.risk_score - 0.7).abs() < 1e-10);
    }

    #[test]
    fn test_build_from_session() {
        let engine = GraphifyEngine::new();
        let mut graph = EntityGraph::new();
        let id = engine.build_from_session(&mut graph, "abc123", 0.5);
        assert_eq!(graph.node_count(), 1);
        let node = graph.get_node(id).unwrap();
        assert!(node.label.contains("abc123"));
    }

    #[test]
    fn test_connect_nodes() {
        let engine = GraphifyEngine::new();
        let mut graph = EntityGraph::new();
        let a = engine.build_from_ip(&mut graph, "10.0.0.1", 0.5);
        let b = engine.build_from_session(&mut graph, "sess-1", 0.3);
        engine.connect(&mut graph, a, b, "has_session", 0.9);
        assert_eq!(graph.edge_count(), 1);
        assert_eq!(graph.neighbors(a).len(), 1);
    }

    #[test]
    fn test_graph_score() {
        let engine = GraphifyEngine::new();
        let graph = make_test_graph();
        let score = engine.calculate_graph_score(&graph);
        assert!(score > 0.0);
        assert!(score <= 1.0);
    }

    #[test]
    fn test_empty_graph_score() {
        let engine = GraphifyEngine::new();
        let graph = EntityGraph::new();
        assert!((engine.calculate_graph_score(&graph) - 0.0).abs() < 1e-10);
    }

    #[test]
    fn test_campaign_node() {
        let engine = GraphifyEngine::new();
        let mut graph = EntityGraph::new();
        let id = engine.build_campaign_node(&mut graph, "camp-xyz", 0.95);
        let node = graph.get_node(id).unwrap();
        assert!(matches!(node.node_type, NodeType::Campaign));
        assert!((node.risk_score - 0.95).abs() < 1e-10);
    }

    #[test]
    fn test_add_entity_relationship() {
        let engine = GraphifyEngine::new();
        let mut graph = EntityGraph::new();
        let a = engine.build_from_ip(&mut graph, "1.1.1.1", 0.0);
        let b = engine.build_from_session(&mut graph, "sess-2", 0.0);
        engine.add_entity_relationship(&mut graph, a, b, "related", 0.5);
        assert_eq!(graph.edge_count(), 1);
        assert_eq!(graph.get_edges_from(a).len(), 1);
    }
}
