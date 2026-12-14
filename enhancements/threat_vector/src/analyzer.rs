use kohnex_common::AppError;
use kohnex_storage::repository::ThreatVectorRepository;
use uuid::Uuid;

use crate::engine::{DefaultThreatVectorEngine, ThreatVectorEngine};
use crate::models::{
    NeighborInfo, NeighborsResponse, VectorPathResponse, VectorPrediction, VectorPredictRequest,
};

pub struct ThreatVectorAnalyzer {
    engine: DefaultThreatVectorEngine,
    pub repo: ThreatVectorRepository,
}

impl ThreatVectorAnalyzer {
    pub fn new(repo: ThreatVectorRepository) -> Self {
        Self {
            engine: DefaultThreatVectorEngine::new(),
            repo,
        }
    }

    pub async fn predict(
        &self,
        request: VectorPredictRequest,
    ) -> Result<VectorPrediction, AppError> {
        let edges = self.repo.get_all_edges().await?;
        let edge_tuples: Vec<(Uuid, Uuid, f64)> = edges
            .iter()
            .map(|e| (e.source_node, e.destination_node, e.weight))
            .collect();
        self.engine
            .predict(request.current_node, request.depth, &edge_tuples)
            .await
    }

    pub async fn get_path(&self, node_id: Uuid) -> Result<VectorPathResponse, AppError> {
        let edges = self.repo.get_all_edges().await?;
        let edge_tuples: Vec<(Uuid, Uuid, f64)> = edges
            .iter()
            .map(|e| (e.source_node, e.destination_node, e.weight))
            .collect();
        let prediction = self.engine.predict(node_id, 10, &edge_tuples).await?;
        let mut nodes = vec![node_id];
        nodes.push(prediction.predicted_target);
        Ok(VectorPathResponse { nodes })
    }

    pub async fn get_neighbors(&self, node_id: Uuid) -> Result<NeighborsResponse, AppError> {
        let neighbors = self.repo.get_neighbors(node_id).await?;
        Ok(NeighborsResponse {
            neighbors: neighbors
                .into_iter()
                .map(|(node, weight)| NeighborInfo { node, weight })
                .collect(),
        })
    }
}

