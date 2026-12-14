use std::collections::{BinaryHeap, HashMap};

use kohnex_common::AppError;
use uuid::Uuid;

use crate::models::VectorPrediction;

#[async_trait::async_trait]
pub trait ThreatVectorEngine: Send + Sync {
    async fn predict(
        &self,
        node_id: Uuid,
        depth: usize,
        edges: &[(Uuid, Uuid, f64)],
    ) -> Result<VectorPrediction, AppError>;
}

pub struct DefaultThreatVectorEngine;

impl Default for DefaultThreatVectorEngine {
    fn default() -> Self {
        Self
    }
}

impl DefaultThreatVectorEngine {
    pub fn new() -> Self {
        Self
    }

    fn dijkstra(
        start: Uuid,
        edges: &[(Uuid, Uuid, f64)],
        max_depth: usize,
    ) -> HashMap<Uuid, (f64, usize)> {
        let mut adj: HashMap<Uuid, Vec<(Uuid, f64)>> = HashMap::new();
        for &(ref src, ref dst, w) in edges {
            adj.entry(*src).or_default().push((*dst, w));
        }

        let mut distances: HashMap<Uuid, (f64, usize)> = HashMap::new();
        let mut heap = BinaryHeap::new();

        distances.insert(start, (1.0, 0));
        heap.push(State {
            cost: 1.0,
            position: start,
            depth: 0,
        });

        while let Some(State {
            cost,
            position,
            depth,
        }) = heap.pop()
        {
            if depth >= max_depth {
                continue;
            }
            if let Some(&(best_cost, _)) = distances.get(&position) {
                if cost < best_cost {
                    continue;
                }
            }
            if let Some(neighbors) = adj.get(&position) {
                for &(next, w) in neighbors {
                    let next_cost = cost * w;
                    let next_depth = depth + 1;
                    let is_better = match distances.get(&next) {
                        Some(&(existing_cost, _)) => next_cost > existing_cost,
                        None => true,
                    };
                    if is_better {
                        distances.insert(next, (next_cost, next_depth));
                        heap.push(State {
                            cost: next_cost,
                            position: next,
                            depth: next_depth,
                        });
                    }
                }
            }
        }

        distances
    }

    fn compute_centrality(edges: &[(Uuid, Uuid, f64)]) -> HashMap<Uuid, f64> {
        let mut degree: HashMap<Uuid, usize> = HashMap::new();
        for (src, dst, _) in edges {
            *degree.entry(*src).or_insert(0) += 1;
            *degree.entry(*dst).or_insert(0) += 1;
        }
        let max_deg = degree.values().copied().max().unwrap_or(1) as f64;
        degree
            .into_iter()
            .map(|(k, v)| (k, v as f64 / max_deg))
            .collect()
    }

    fn find_best_target(
        distances: &HashMap<Uuid, (f64, usize)>,
        centrality: &HashMap<Uuid, f64>,
        start: Uuid,
    ) -> Option<(Uuid, f64, usize)> {
        distances
            .iter()
            .filter(|(&node, _)| node != start)
            .map(|(&node, &(dist, depth))| {
                let centrality_bonus = centrality.get(&node).copied().unwrap_or(0.0);
                let score = dist * (1.0 + centrality_bonus * 0.3);
                (node, score, depth)
            })
            .max_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal))
    }
}

struct State {
    cost: f64,
    position: Uuid,
    depth: usize,
}

impl std::cmp::Ord for State {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.cost
            .partial_cmp(&other.cost)
            .unwrap_or(std::cmp::Ordering::Equal)
    }
}

impl std::cmp::PartialOrd for State {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl std::cmp::Eq for State {}
impl std::cmp::PartialEq for State {
    fn eq(&self, other: &Self) -> bool {
        self.cost == other.cost
    }
}

#[async_trait::async_trait]
impl ThreatVectorEngine for DefaultThreatVectorEngine {
    async fn predict(
        &self,
        node_id: Uuid,
        depth: usize,
        edges: &[(Uuid, Uuid, f64)],
    ) -> Result<VectorPrediction, AppError> {
        let distances = Self::dijkstra(node_id, edges, depth);
        let centrality = Self::compute_centrality(edges);

        match Self::find_best_target(&distances, &centrality, node_id) {
            Some((target, score, path_len)) => {
                let confidence =
                    (score.min(1.0) * 0.7 + (path_len as f64 / depth as f64) * 0.3).min(1.0);
                Ok(VectorPrediction {
                    predicted_target: target,
                    confidence,
                    path_length: path_len,
                })
            }
            None => Err(AppError::NotFound("no reachable targets".into())),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_linear_path() {
        let engine = DefaultThreatVectorEngine::new();
        let a = Uuid::new_v4();
        let b = Uuid::new_v4();
        let c = Uuid::new_v4();
        let edges = vec![(a, b, 0.9), (b, c, 0.8)];
        let result = engine.predict(a, 5, &edges).await.unwrap();
        assert!(result.confidence > 0.0, "should produce a confidence score");
        assert!(result.path_length > 0, "should have positive path length");
    }

    #[tokio::test]
    async fn test_branching_graph() {
        let engine = DefaultThreatVectorEngine::new();
        let a = Uuid::new_v4();
        let b = Uuid::new_v4();
        let c = Uuid::new_v4();
        let d = Uuid::new_v4();
        let edges = vec![(a, b, 0.9), (a, c, 0.7), (b, d, 0.8), (c, d, 0.6)];
        let result = engine.predict(a, 5, &edges).await.unwrap();
        assert!(result.confidence > 0.0, "should find a target");
    }

    #[tokio::test]
    async fn test_single_node() {
        let engine = DefaultThreatVectorEngine::new();
        let a = Uuid::new_v4();
        let edges = vec![];
        let result = engine.predict(a, 5, &edges).await;
        assert!(result.is_err(), "should error with no reachable targets");
    }

    #[tokio::test]
    async fn test_depth_limit() {
        let engine = DefaultThreatVectorEngine::new();
        let a = Uuid::new_v4();
        let b = Uuid::new_v4();
        let c = Uuid::new_v4();
        let edges = vec![(a, b, 0.9), (b, c, 0.8)];
        let result = engine.predict(a, 1, &edges).await.unwrap();
        assert_eq!(result.predicted_target, b, "depth 1 should only reach b");
        assert_eq!(result.path_length, 1);
    }
}
