use std::collections::HashMap;
use uuid::Uuid;

use crate::models::EntityGraph;

#[derive(Clone)]
pub struct PageRankEngine {
    damping_factor: f64,
    max_iterations: usize,
    convergence_threshold: f64,
}

impl PageRankEngine {
    pub fn new() -> Self {
        Self {
            damping_factor: 0.85,
            max_iterations: 100,
            convergence_threshold: 1e-6,
        }
    }

    pub fn with_params(
        damping_factor: f64,
        max_iterations: usize,
        convergence_threshold: f64,
    ) -> Self {
        Self {
            damping_factor,
            max_iterations,
            convergence_threshold,
        }
    }

    pub fn compute(&self, graph: &EntityGraph) -> HashMap<Uuid, f64> {
        let n = graph.node_count();
        if n == 0 {
            return HashMap::new();
        }

        let mut ranks: HashMap<Uuid, f64> = HashMap::new();
        let initial_rank = 1.0 / n as f64;

        for node in &graph.nodes {
            ranks.insert(node.id, initial_rank);
        }

        let mut incoming: HashMap<Uuid, Vec<Uuid>> = HashMap::new();
        let mut outgoing_counts: HashMap<Uuid, usize> = HashMap::new();

        for node in &graph.nodes {
            outgoing_counts.insert(node.id, 0);
            incoming.insert(node.id, Vec::new());
        }

        for edge in &graph.edges {
            outgoing_counts
                .entry(edge.source_id)
                .and_modify(|c| *c += 1)
                .or_insert(1);
            incoming
                .entry(edge.target_id)
                .and_modify(|v| v.push(edge.source_id))
                .or_insert_with(|| vec![edge.source_id]);
        }

        for iteration in 0..self.max_iterations {
            let mut new_ranks: HashMap<Uuid, f64> = HashMap::with_capacity(n);
            let mut max_diff: f64 = 0.0;

            let dangling_sum: f64 = ranks
                .iter()
                .filter(|(id, _)| outgoing_counts.get(id).copied().unwrap_or(0) == 0)
                .map(|(_, rank)| *rank)
                .sum();

            for node in &graph.nodes {
                let mut rank_sum = 0.0;

                if let Some(incoming_nodes) = incoming.get(&node.id) {
                    for &in_id in incoming_nodes {
                        if let Some(out_count) = outgoing_counts.get(&in_id) {
                            if *out_count > 0 {
                                if let Some(in_rank) = ranks.get(&in_id) {
                                    rank_sum += in_rank / *out_count as f64;
                                }
                            }
                        }
                    }
                }

                let rank = (1.0 - self.damping_factor) / n as f64
                    + self.damping_factor * (rank_sum + dangling_sum / n as f64);

                let old_rank = ranks.get(&node.id).copied().unwrap_or(0.0);
                max_diff = max_diff.max((rank - old_rank).abs());

                new_ranks.insert(node.id, rank);
            }

            ranks = new_ranks;

            if max_diff < self.convergence_threshold {
                tracing::debug!("PageRank converged after {iteration} iterations");
                break;
            }
        }

        let max_rank = ranks.values().copied().fold(0.0_f64, f64::max);
        if max_rank > 0.0 {
            for rank in ranks.values_mut() {
                *rank /= max_rank;
            }
        }

        ranks
    }

    pub fn damping_factor(&self) -> f64 {
        self.damping_factor
    }
}

impl Default for PageRankEngine {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{GraphNode, NodeType};

    fn make_simple_graph() -> EntityGraph {
        let mut graph = EntityGraph::new();
        let n1 = GraphNode {
            id: Uuid::new_v4(),
            node_type: NodeType::Ip,
            external_id: "a".into(),
            label: "A".into(),
            risk_score: 0.5,
            properties: serde_json::json!({}),
        };
        let n2 = GraphNode {
            id: Uuid::new_v4(),
            node_type: NodeType::Ip,
            external_id: "b".into(),
            label: "B".into(),
            risk_score: 0.5,
            properties: serde_json::json!({}),
        };
        let n3 = GraphNode {
            id: Uuid::new_v4(),
            node_type: NodeType::Ip,
            external_id: "c".into(),
            label: "C".into(),
            risk_score: 0.5,
            properties: serde_json::json!({}),
        };
        graph.add_node(n1.clone());
        graph.add_node(n2.clone());
        graph.add_node(n3.clone());

        graph.add_edge(crate::models::GraphEdge {
            id: Uuid::new_v4(),
            source_id: n1.id,
            target_id: n2.id,
            relationship: "links".into(),
            weight: 1.0,
            metadata: serde_json::json!({}),
        });
        graph.add_edge(crate::models::GraphEdge {
            id: Uuid::new_v4(),
            source_id: n2.id,
            target_id: n3.id,
            relationship: "links".into(),
            weight: 1.0,
            metadata: serde_json::json!({}),
        });
        graph.add_edge(crate::models::GraphEdge {
            id: Uuid::new_v4(),
            source_id: n3.id,
            target_id: n1.id,
            relationship: "links".into(),
            weight: 1.0,
            metadata: serde_json::json!({}),
        });
        graph
    }

    #[test]
    fn test_pagerank_three_node_cycle() {
        let graph = make_simple_graph();
        let engine = PageRankEngine::new();
        let scores = engine.compute(&graph);
        assert_eq!(scores.len(), 3);
        for score in scores.values() {
            assert!(*score > 0.0);
            assert!(*score <= 1.0);
        }
    }

    #[test]
    fn test_pagerank_empty_graph() {
        let graph = EntityGraph::new();
        let engine = PageRankEngine::new();
        let scores = engine.compute(&graph);
        assert!(scores.is_empty());
    }

    #[test]
    fn test_pagerank_normalized() {
        let graph = make_simple_graph();
        let engine = PageRankEngine::new();
        let scores = engine.compute(&graph);
        let max_score = scores.values().copied().fold(0.0_f64, f64::max);
        assert!((max_score - 1.0).abs() < 1e-6);
    }

    #[test]
    fn test_damping_factor_default() {
        let engine = PageRankEngine::new();
        assert!((engine.damping_factor() - 0.85).abs() < 1e-10);
    }

    #[test]
    fn test_custom_params() {
        let engine = PageRankEngine::with_params(0.9, 50, 1e-4);
        assert!((engine.damping_factor() - 0.9).abs() < 1e-10);
    }
}
