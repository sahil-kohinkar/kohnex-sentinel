use std::collections::HashMap;
use uuid::Uuid;

use crate::similarity::SimilarityEngine;

#[derive(Debug, Clone)]
pub struct CampaignCluster {
    pub id: Uuid,
    pub name: String,
    pub centroid: Vec<f64>,
    pub members: Vec<Uuid>,
    pub avg_similarity: f64,
}

#[derive(Clone)]
pub struct CampaignClusteringEngine {
    similarity_engine: SimilarityEngine,
    clusters: Vec<CampaignCluster>,
    similarity_threshold: f64,
}

impl CampaignClusteringEngine {
    pub fn new(similarity_engine: SimilarityEngine) -> Self {
        Self {
            similarity_engine,
            clusters: Vec::new(),
            similarity_threshold: 0.75,
        }
    }

    pub fn with_threshold(mut self, threshold: f64) -> Self {
        self.similarity_threshold = threshold.clamp(0.0, 1.0);
        self
    }

    pub fn assign_to_cluster(
        &mut self,
        entity_id: Uuid,
        behavior_vector: &[f64],
    ) -> (Option<Uuid>, f64) {
        let mut best_match = None;
        let mut best_similarity = 0.0_f64;

        for cluster in &self.clusters {
            let sim = self
                .similarity_engine
                .cosine_similarity(behavior_vector, &cluster.centroid);
            if sim > best_similarity && sim >= self.similarity_threshold {
                best_similarity = sim;
                best_match = Some(cluster.id);
            }
        }

        if let Some(cluster_id) = best_match {
            let idx = self.clusters.iter().position(|c| c.id == cluster_id);
            if let Some(idx) = idx {
                let cluster = &mut self.clusters[idx];
                if !cluster.members.contains(&entity_id) {
                    cluster.members.push(entity_id);
                }
            }
            let avg_sim = self.recalculate_centroid(cluster_id);
            if let Some(cluster) = self.clusters.iter_mut().find(|c| c.id == cluster_id) {
                cluster.avg_similarity = avg_sim;
            }
        }

        (best_match, best_similarity)
    }

    pub fn create_cluster(&mut self, name: String, centroid: Vec<f64>) -> Uuid {
        let id = Uuid::new_v4();
        self.clusters.push(CampaignCluster {
            id,
            name,
            centroid,
            members: Vec::new(),
            avg_similarity: 1.0,
        });
        id
    }

    fn recalculate_centroid(&mut self, cluster_id: Uuid) -> f64 {
        let cluster_idx = match self.clusters.iter().position(|c| c.id == cluster_id) {
            Some(idx) => idx,
            None => return 0.0,
        };

        if self.clusters[cluster_idx].members.is_empty() {
            return 1.0;
        }

        let centroid = self.clusters[cluster_idx].centroid.clone();
        if centroid.is_empty() {
            return 0.0;
        }

        let mut similarities = Vec::new();
        for &member_id in &self.clusters[cluster_idx].members {
            if let Some(member_vec) = self.get_entity_vector(member_id) {
                let sim = self
                    .similarity_engine
                    .cosine_similarity(&centroid, &member_vec);
                similarities.push(sim);
            }
        }

        if similarities.is_empty() {
            return 0.0;
        }

        similarities.iter().sum::<f64>() / similarities.len() as f64
    }

    fn get_entity_vector(&self, _entity_id: Uuid) -> Option<Vec<f64>> {
        None
    }

    pub fn clusters(&self) -> &[CampaignCluster] {
        &self.clusters
    }

    pub fn find_similar_entities(
        &self,
        vector: &[f64],
        all_vectors: &HashMap<Uuid, Vec<f64>>,
        top_k: usize,
    ) -> Vec<(Uuid, f64)> {
        let mut similarities: Vec<(Uuid, f64)> = all_vectors
            .iter()
            .map(|(&id, v)| {
                let sim = self.similarity_engine.cosine_similarity(vector, v);
                (id, sim)
            })
            .collect();

        similarities.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        similarities.truncate(top_k);
        similarities
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::similarity::SimilarityEngine;

    fn make_engine() -> CampaignClusteringEngine {
        let sim = SimilarityEngine::new();
        CampaignClusteringEngine::new(sim).with_threshold(0.5)
    }

    #[test]
    fn test_create_cluster() {
        let mut engine = make_engine();
        let id = engine.create_cluster("test-cluster".into(), vec![0.5, 0.5, 0.5]);
        assert_eq!(engine.clusters().len(), 1);
        assert_eq!(engine.clusters()[0].name, "test-cluster");
        assert_eq!(engine.clusters()[0].id, id);
    }

    #[test]
    fn test_assign_to_cluster_matches() {
        let mut engine = make_engine();
        engine.create_cluster("bot-cluster".into(), vec![0.9, 0.8, 0.7]);
        let entity_id = Uuid::new_v4();
        let (cluster_id, sim) = engine.assign_to_cluster(entity_id, &[0.85, 0.78, 0.72]);
        assert!(cluster_id.is_some());
        assert!(sim > 0.5);
    }

    #[test]
    fn test_assign_to_cluster_no_match() {
        let mut engine = make_engine().with_threshold(0.9);
        engine.create_cluster("bot-cluster".into(), vec![1.0, 0.0, 0.0]);
        let entity_id = Uuid::new_v4();
        let (cluster_id, _sim) = engine.assign_to_cluster(entity_id, &[0.0, 1.0, 0.0]);
        assert!(cluster_id.is_none());
    }

    #[test]
    fn test_find_similar_entities_returns_top_k() {
        let engine = make_engine();
        let id1 = Uuid::new_v4();
        let id2 = Uuid::new_v4();
        let id3 = Uuid::new_v4();
        let mut vectors = HashMap::new();
        vectors.insert(id1, vec![1.0, 0.0, 0.0]);
        vectors.insert(id2, vec![0.0, 1.0, 0.0]);
        vectors.insert(id3, vec![0.5, 0.5, 0.0]);

        let query = vec![0.9, 0.1, 0.0];
        let results = engine.find_similar_entities(&query, &vectors, 2);
        assert_eq!(results.len(), 2);
        assert!(results[0].1 >= results[1].1);
    }

    #[test]
    fn test_empty_clusters() {
        let engine = make_engine();
        assert_eq!(engine.clusters().len(), 0);
    }

    #[test]
    fn test_assign_without_clusters_returns_none() {
        let mut engine = make_engine();
        let (cluster_id, sim) = engine.assign_to_cluster(Uuid::new_v4(), &[0.5, 0.5]);
        assert!(cluster_id.is_none());
        assert_eq!(sim, 0.0);
    }
}
