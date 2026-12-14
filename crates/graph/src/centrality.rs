use std::collections::{HashMap, VecDeque};
use uuid::Uuid;

use crate::models::{CentralityScore, EntityGraph};

#[derive(Clone)]
pub struct CentralityEngine;

impl CentralityEngine {
    pub fn new() -> Self {
        Self
    }

    pub fn compute_all(&self, graph: &EntityGraph, pagerank_scores: &HashMap<Uuid, f64>) -> Vec<CentralityScore> {
        let degree = self.degree_centrality(graph);
        let betweenness = self.betweenness_centrality(graph);

        graph
            .nodes
            .iter()
            .map(|node| {
                CentralityScore {
                    node_id: node.id.to_string(),
                    label: node.label.clone(),
                    degree: degree.get(&node.id).copied().unwrap_or(0.0),
                    betweenness: betweenness.get(&node.id).copied().unwrap_or(0.0),
                    pagerank: pagerank_scores.get(&node.id).copied().unwrap_or(0.0),
                }
            })
            .collect()
    }

    pub fn degree_centrality(&self, graph: &EntityGraph) -> HashMap<Uuid, f64> {
        let mut scores: HashMap<Uuid, f64> = HashMap::new();
        let n = graph.node_count();

        if n <= 2 {
            for node in &graph.nodes {
                scores.insert(node.id, 1.0);
            }
            return scores;
        }

        for node in &graph.nodes {
            let degree = graph.neighbors(node.id).len();
            scores.insert(node.id, degree as f64 / (n - 1) as f64);
        }

        scores
    }

    pub fn betweenness_centrality(&self, graph: &EntityGraph) -> HashMap<Uuid, f64> {
        let mut scores: HashMap<Uuid, f64> = HashMap::new();
        for node in &graph.nodes {
            scores.insert(node.id, 0.0);
        }

        let n = graph.node_count();
        if n <= 2 {
            return scores;
        }

        for s in &graph.nodes {
            let mut stack: Vec<Uuid> = Vec::new();
            let mut predecessors: HashMap<Uuid, Vec<Uuid>> = HashMap::new();
            let mut shortest_paths: HashMap<Uuid, usize> = HashMap::new();
            let mut distance: HashMap<Uuid, i64> = HashMap::new();

            for node in &graph.nodes {
                predecessors.insert(node.id, Vec::new());
                shortest_paths.insert(node.id, 0);
                distance.insert(node.id, -1);
            }

            shortest_paths.insert(s.id, 1);
            distance.insert(s.id, 0);

            let mut queue: VecDeque<Uuid> = VecDeque::new();
            queue.push_back(s.id);

            while let Some(v) = queue.pop_front() {
                stack.push(v);
                let v_dist = distance.get(&v).copied().unwrap_or(-1);

                for neighbor in graph.neighbors(v) {
                    if distance.get(&neighbor).copied().unwrap_or(-1) < 0 {
                        queue.push_back(neighbor);
                        distance.insert(neighbor, v_dist + 1);
                    }

                    if distance.get(&neighbor).copied().unwrap_or(-1) == v_dist + 1 {
                        let v_paths = shortest_paths.get(&v).copied().unwrap_or(0);
                        let n_paths = shortest_paths.get(&neighbor).copied().unwrap_or(0);
                        shortest_paths.insert(neighbor, n_paths + v_paths);
                        predecessors
                            .entry(neighbor)
                            .or_default()
                            .push(v);
                    }
                }
            }

            let mut dependency: HashMap<Uuid, f64> = HashMap::new();
            for node in &graph.nodes {
                dependency.insert(node.id, 0.0);
            }

            while let Some(w) = stack.pop() {
                for &v in predecessors.get(&w).unwrap_or(&Vec::new()) {
                    let sp_v = shortest_paths.get(&v).copied().unwrap_or(1) as f64;
                    let sp_w = shortest_paths.get(&w).copied().unwrap_or(1) as f64;
                    let dep_w = dependency.get(&w).copied().unwrap_or(0.0);
                    let delta = (sp_v / sp_w) * (1.0 + dep_w);
                    dependency
                        .entry(v)
                        .and_modify(|d| *d += delta)
                        .or_insert(delta);
                }
                if w != s.id {
                    scores
                        .entry(w)
                        .and_modify(|s| *s += dependency.get(&w).copied().unwrap_or(0.0));
                }
            }
        }

        if n > 2 {
            let normalizer = (n - 1) * (n - 2);
            for score in scores.values_mut() {
                *score /= normalizer as f64;
            }
        }

        scores
    }
}

impl Default for CentralityEngine {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{GraphNode, NodeType};

    fn make_line_graph() -> EntityGraph {
        let mut graph = EntityGraph::new();
        let n1 = GraphNode {
            id: Uuid::new_v4(),
            node_type: NodeType::Ip,
            external_id: "a".into(),
            label: "A".into(),
            risk_score: 0.0,
            properties: serde_json::json!({}),
        };
        let n2 = GraphNode {
            id: Uuid::new_v4(),
            node_type: NodeType::Ip,
            external_id: "b".into(),
            label: "B".into(),
            risk_score: 0.0,
            properties: serde_json::json!({}),
        };
        let n3 = GraphNode {
            id: Uuid::new_v4(),
            node_type: NodeType::Ip,
            external_id: "c".into(),
            label: "C".into(),
            risk_score: 0.0,
            properties: serde_json::json!({}),
        };
        graph.add_node(n1.clone());
        graph.add_node(n2.clone());
        graph.add_node(n3.clone());

        graph.add_edge(crate::models::GraphEdge {
            id: Uuid::new_v4(),
            source_id: n1.id,
            target_id: n2.id,
            relationship: "connects".into(),
            weight: 1.0,
            metadata: serde_json::json!({}),
        });
        graph.add_edge(crate::models::GraphEdge {
            id: Uuid::new_v4(),
            source_id: n2.id,
            target_id: n3.id,
            relationship: "connects".into(),
            weight: 1.0,
            metadata: serde_json::json!({}),
        });
        graph
    }

    #[test]
    fn test_degree_centrality() {
        let graph = make_line_graph();
        let engine = CentralityEngine::new();
        let scores = engine.degree_centrality(&graph);
        assert_eq!(scores.len(), 3);
    }

    #[test]
    fn test_degree_centrality_empty() {
        let graph = EntityGraph::new();
        let engine = CentralityEngine::new();
        let scores = engine.degree_centrality(&graph);
        assert!(scores.is_empty());
    }

    #[test]
    fn test_compute_all() {
        let graph = make_line_graph();
        let engine = CentralityEngine::new();
        let pr_scores: HashMap<Uuid, f64> = graph.nodes.iter().map(|n| (n.id, 0.5)).collect();
        let results = engine.compute_all(&graph, &pr_scores);
        assert_eq!(results.len(), 3);
        for r in &results {
            assert!(!r.node_id.is_empty());
            assert!(r.degree >= 0.0);
            assert!(r.betweenness >= 0.0);
            assert!((r.pagerank - 0.5).abs() < 1e-10);
        }
    }
}
