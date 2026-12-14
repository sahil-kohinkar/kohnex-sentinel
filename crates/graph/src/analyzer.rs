use uuid::Uuid;

use kohnex_common::AppError;
use kohnex_messaging::{NatsPublisher, NatsTopics};
use kohnex_storage::repository::*;

use crate::centrality::CentralityEngine;
use crate::dijkstra::DijkstraEngine;
use crate::graphify::GraphifyEngine;
use crate::models::{CentralityScore, EntityGraph, GraphAnalysisResponse, GraphBuildRequest};
use crate::pagerank::PageRankEngine;
use crate::relationship::RelationshipEngine;

#[allow(dead_code)]
pub struct GraphAnalyzer {
    graphify: GraphifyEngine,
    dijkstra: DijkstraEngine,
    pagerank: PageRankEngine,
    centrality: CentralityEngine,
    relationship: RelationshipEngine,
    entity_repo: EntityRepository,
    dna_repo: ThreatDnaRepository,
    campaign_repo: CampaignRepository,
    publisher: Option<NatsPublisher>,
}

impl GraphAnalyzer {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        entity_repo: EntityRepository,
        dna_repo: ThreatDnaRepository,
        campaign_repo: CampaignRepository,
        publisher: Option<NatsPublisher>,
    ) -> Self {
        Self {
            graphify: GraphifyEngine::new(),
            dijkstra: DijkstraEngine::new(),
            pagerank: PageRankEngine::new(),
            centrality: CentralityEngine::new(),
            relationship: RelationshipEngine::new(),
            entity_repo,
            dna_repo,
            campaign_repo,
            publisher,
        }
    }

    pub async fn analyze(
        &self,
        request: GraphBuildRequest,
    ) -> Result<GraphAnalysisResponse, AppError> {
        let mut graph = EntityGraph::new();

        if let Some(entity_id) = request.entity_id {
            let entity = self.entity_repo.find_by_id(entity_id).await?;
            let node_id =
                self.graphify
                    .build_from_ip(&mut graph, &entity.ip_address, entity.risk_score);

            let dnas = self.dna_repo.find_by_entity(entity_id).await?;
            for dna in &dnas {
                let session_name = format!(
                    "dna-{}",
                    &dna.fingerprint_hash[..8.min(dna.fingerprint_hash.len())]
                );
                let session_id =
                    self.graphify
                        .build_from_session(&mut graph, &session_name, dna.risk_score);
                self.graphify
                    .connect(&mut graph, node_id, session_id, "has_session", 0.7);
            }
        }

        if let Some(campaign_id) = request.campaign_id {
            let campaign = self.campaign_repo.find_by_id(campaign_id).await?;
            let campaign_node_id = self.graphify.build_campaign_node(
                &mut graph,
                &campaign_id.to_string(),
                campaign.risk_score,
            );

            for node in &graph.nodes.clone() {
                self.graphify.connect(
                    &mut graph,
                    node.id,
                    campaign_node_id,
                    "part_of_campaign",
                    0.8,
                );
            }
        }

        let graph_score = self.graphify.calculate_graph_score(&graph);
        let pagerank_scores = self.pagerank.compute(&graph);
        let centrality_scores = self.centrality.compute_all(&graph, &pagerank_scores);
        let campaign_score = self.relationship.campaign_graph_score(&graph);

        let top_risk_nodes: Vec<String> = centrality_scores
            .iter()
            .take(5)
            .map(|c| c.label.clone())
            .collect();

        if let Some(ref publisher) = self.publisher {
            let _ = publisher
                .publish_json(
                    NatsTopics::CAMPAIGN_DETECTED,
                    &serde_json::json!({
                        "graph_score": graph_score,
                        "campaign_score": campaign_score,
                        "node_count": graph.node_count(),
                        "edge_count": graph.edge_count(),
                    }),
                )
                .await;
        }

        Ok(GraphAnalysisResponse {
            graph_score,
            campaign_id: request.campaign_id.map(|c| c.to_string()),
            attack_path: None,
            node_count: graph.node_count(),
            edge_count: graph.edge_count(),
            centrality_scores,
            top_risk_nodes,
        })
    }

    pub fn find_attack_path(
        &self,
        graph: &EntityGraph,
        from: Uuid,
        to: Uuid,
    ) -> Result<crate::models::AttackPath, AppError> {
        self.dijkstra
            .shortest_path(graph, from, to)
            .ok_or_else(|| AppError::NotFound("No path found between nodes".into()))
    }

    pub fn compute_pagerank(&self, graph: &EntityGraph) -> Vec<(String, f64)> {
        let scores = self.pagerank.compute(graph);
        let mut result: Vec<(String, f64)> = scores
            .into_iter()
            .map(|(id, score)| (id.to_string(), score))
            .collect();
        result.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        result
    }

    pub fn compute_centrality(
        &self,
        graph: &EntityGraph,
        pagerank: &std::collections::HashMap<Uuid, f64>,
    ) -> Vec<CentralityScore> {
        self.centrality.compute_all(graph, pagerank)
    }
}
