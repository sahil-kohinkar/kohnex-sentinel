use std::collections::{BinaryHeap, HashMap};
use std::cmp::Ordering;
use uuid::Uuid;

use crate::models::{AttackPath, EntityGraph, GraphEdge};

#[derive(Debug, Clone, PartialEq)]
struct State {
    node_id: Uuid,
    cost: f64,
}

impl Eq for State {}

impl PartialOrd for State {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for State {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .cost
            .partial_cmp(&self.cost)
            .unwrap_or(Ordering::Equal)
    }
}

#[derive(Clone)]
pub struct DijkstraEngine;

impl DijkstraEngine {
    pub fn new() -> Self {
        Self
    }

    pub fn shortest_path(
        &self,
        graph: &EntityGraph,
        start: Uuid,
        end: Uuid,
    ) -> Option<AttackPath> {
        let mut distances: HashMap<Uuid, f64> = HashMap::new();
        let mut previous: HashMap<Uuid, Uuid> = HashMap::new();
        let mut heap = BinaryHeap::new();

        distances.insert(start, 0.0);
        heap.push(State {
            node_id: start,
            cost: 0.0,
        });

        while let Some(State { node_id, cost }) = heap.pop() {
            if node_id == end {
                let path = self.reconstruct_path(&previous, start, end);
                let total_weight = distances.get(&end).copied().unwrap_or(0.0);
                let total_risk: f64 = path
                    .iter()
                    .filter_map(|id| graph.get_node(*id))
                    .map(|n| n.risk_score)
                    .sum();
                return Some(AttackPath {
                    path,
                    total_risk,
                    total_weight,
                    path_length: distances.len(),
                });
            }

            if cost > distances.get(&node_id).copied().unwrap_or(f64::MAX) {
                continue;
            }

            let edges = graph.get_edges_from(node_id);
            for edge in &edges {
                let next = edge.target_id;
                let new_cost = cost + edge.weight;

                if new_cost < distances.get(&next).copied().unwrap_or(f64::MAX) {
                    distances.insert(next, new_cost);
                    previous.insert(next, node_id);
                    heap.push(State {
                        node_id: next,
                        cost: new_cost,
                    });
                }
            }

            let reverse_edges = graph.get_edges_to(node_id);
            for edge in &reverse_edges {
                let next = edge.source_id;
                let new_cost = cost + edge.weight;

                if new_cost < distances.get(&next).copied().unwrap_or(f64::MAX) {
                    distances.insert(next, new_cost);
                    previous.insert(next, node_id);
                    heap.push(State {
                        node_id: next,
                        cost: new_cost,
                    });
                }
            }
        }

        None
    }

    pub fn find_attack_paths(
        &self,
        graph: &EntityGraph,
        from: Uuid,
        max_paths: usize,
    ) -> Vec<AttackPath> {
        let mut paths = Vec::new();
        let targets: Vec<Uuid> = graph
            .nodes
            .iter()
            .filter(|n| n.id != from && n.risk_score > 0.5)
            .map(|n| n.id)
            .collect();

        for target in targets.iter().take(max_paths) {
            if let Some(path) = self.shortest_path(graph, from, *target) {
                paths.push(path);
            }
        }

        paths.sort_by(|a, b| {
            b.total_risk
                .partial_cmp(&a.total_risk)
                .unwrap_or(Ordering::Equal)
        });
        paths.truncate(max_paths);
        paths
    }

    pub fn risk_weighted_path(
        &self,
        graph: &EntityGraph,
        start: Uuid,
        end: Uuid,
        risk_weight: f64,
    ) -> Option<AttackPath> {
        let mut adjusted_graph = EntityGraph::new();
        for node in &graph.nodes {
            adjusted_graph.add_node(node.clone());
        }
        for edge in &graph.edges {
            let source_risk = graph
                .get_node(edge.source_id)
                .map(|n| n.risk_score)
                .unwrap_or(0.0);
            let adjusted_weight = edge.weight * (1.0 - source_risk * risk_weight);
            let e = GraphEdge {
                weight: adjusted_weight.max(0.001),
                ..edge.clone()
            };
            adjusted_graph.add_edge(e);
        }
        self.shortest_path(&adjusted_graph, start, end)
    }

    fn reconstruct_path(
        &self,
        previous: &HashMap<Uuid, Uuid>,
        start: Uuid,
        end: Uuid,
    ) -> Vec<Uuid> {
        let mut path = Vec::new();
        let mut current = end;

        while current != start {
            path.push(current);
            match previous.get(&current) {
                Some(prev) => current = *prev,
                None => break,
            }
        }
        path.push(start);
        path.reverse();
        path
    }
}

impl Default for DijkstraEngine {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{GraphNode, NodeType};

    fn make_path_graph() -> EntityGraph {
        let mut graph = EntityGraph::new();
        let nodes: Vec<GraphNode> = (0..5)
            .map(|i| GraphNode {
                id: uuid::Uuid::new_v4(),
                node_type: NodeType::Ip,
                external_id: format!("node-{i}"),
                label: format!("Node {i}"),
                risk_score: i as f64 * 0.2,
                properties: serde_json::json!({}),
            })
            .collect();

        for n in &nodes {
            graph.add_node(n.clone());
        }

        for i in 0..4 {
            graph.add_edge(GraphEdge {
                id: uuid::Uuid::new_v4(),
                source_id: nodes[i].id,
                target_id: nodes[i + 1].id,
                relationship: "connects".into(),
                weight: 1.0,
                metadata: serde_json::json!({}),
            });
        }
        graph
    }

    #[test]
    fn test_shortest_path_direct() {
        let graph = make_path_graph();
        let engine = DijkstraEngine::new();
        let ids: Vec<Uuid> = graph.nodes.iter().map(|n| n.id).collect();
        let path = engine.shortest_path(&graph, ids[0], ids[1]);
        assert!(path.is_some());
        let path = path.unwrap();
        assert_eq!(path.path.len(), 2);
    }

    #[test]
    fn test_shortest_path_through_chain() {
        let graph = make_path_graph();
        let engine = DijkstraEngine::new();
        let ids: Vec<Uuid> = graph.nodes.iter().map(|n| n.id).collect();
        let path = engine.shortest_path(&graph, ids[0], ids[4]);
        assert!(path.is_some());
        let path = path.unwrap();
        assert_eq!(path.path.len(), 5);
        assert!((path.total_weight - 4.0).abs() < 0.01);
    }

    #[test]
    fn test_no_path_exists() {
        let mut graph = make_path_graph();
        let engine = DijkstraEngine::new();
        let orphan = Uuid::new_v4();
        graph.add_node(GraphNode {
            id: orphan,
            node_type: NodeType::Ip,
            external_id: "orphan".into(),
            label: "Orphan".into(),
            risk_score: 0.0,
            properties: serde_json::json!({}),
        });
        let ids: Vec<Uuid> = graph.nodes.iter().map(|n| n.id).collect();
        let path = engine.shortest_path(&graph, ids[0], orphan);
        assert!(path.is_none());
    }

    #[test]
    fn test_find_attack_paths() {
        let graph = make_path_graph();
        let engine = DijkstraEngine::new();
        let ids: Vec<Uuid> = graph.nodes.iter().map(|n| n.id).collect();
        let paths = engine.find_attack_paths(&graph, ids[0], 3);
        assert!(!paths.is_empty());
    }

    #[test]
    fn test_empty_graph() {
        let graph = EntityGraph::new();
        let engine = DijkstraEngine::new();
        let path = engine.shortest_path(&graph, Uuid::new_v4(), Uuid::new_v4());
        assert!(path.is_none());
    }

    #[test]
    fn test_risk_weighted_path() {
        let graph = make_path_graph();
        let engine = DijkstraEngine::new();
        let ids: Vec<Uuid> = graph.nodes.iter().map(|n| n.id).collect();
        let path = engine.risk_weighted_path(&graph, ids[0], ids[4], 0.5);
        assert!(path.is_some());
    }
}
