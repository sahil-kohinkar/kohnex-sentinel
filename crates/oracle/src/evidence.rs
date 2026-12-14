use chrono::Utc;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

use crate::models::EvidenceRecord;

#[derive(Clone)]
pub struct EvidenceEngine;

impl EvidenceEngine {
    pub fn new() -> Self {
        Self
    }

    pub fn create_record(
        &self,
        entity_id: Uuid,
        source_layer: &str,
        evidence_type: &str,
        evidence_data: Value,
        score: f64,
    ) -> EvidenceRecord {
        EvidenceRecord {
            id: Uuid::new_v4(),
            entity_id,
            source_layer: source_layer.to_string(),
            evidence_type: evidence_type.to_string(),
            evidence_data,
            score: score.clamp(0.0, 1.0),
            timestamp: Utc::now(),
        }
    }

    pub fn create_batch(
        &self,
        entity_id: Uuid,
        items: &[(&str, &str, Value, f64)],
    ) -> Vec<EvidenceRecord> {
        items
            .iter()
            .map(|(layer, etype, data, score)| {
                self.create_record(entity_id, layer, etype, data.clone(), *score)
            })
            .collect()
    }

    pub fn summarize(&self, records: &[EvidenceRecord]) -> EvidenceSummary {
        if records.is_empty() {
            return EvidenceSummary {
                total_count: 0,
                layers: vec![],
                avg_score: 0.0,
                max_score: 0.0,
                time_span_secs: 0.0,
            };
        }

        let mut layer_counts: std::collections::HashMap<String, usize> =
            std::collections::HashMap::new();
        let mut total_score = 0.0;
        let mut max_score: f64 = 0.0;
        let mut earliest = records[0].timestamp;
        let mut latest = records[0].timestamp;

        for record in records {
            *layer_counts.entry(record.source_layer.clone()).or_insert(0) += 1;
            total_score += record.score;
            max_score = max_score.max(record.score);
            if record.timestamp < earliest {
                earliest = record.timestamp;
            }
            if record.timestamp > latest {
                latest = record.timestamp;
            }
        }

        let mut layers: Vec<(String, usize)> = layer_counts.into_iter().collect();
        layers.sort_by_key(|b| std::cmp::Reverse(b.1));

        EvidenceSummary {
            total_count: records.len(),
            layers,
            avg_score: total_score / records.len() as f64,
            max_score,
            time_span_secs: (latest - earliest).num_seconds() as f64,
        }
    }

    pub fn filter_by_layer<'a>(
        &self,
        records: &'a [EvidenceRecord],
        layer: &str,
    ) -> Vec<&'a EvidenceRecord> {
        records.iter().filter(|r| r.source_layer == layer).collect()
    }

    pub fn filter_by_min_score<'a>(
        &self,
        records: &'a [EvidenceRecord],
        min_score: f64,
    ) -> Vec<&'a EvidenceRecord> {
        records.iter().filter(|r| r.score >= min_score).collect()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvidenceSummary {
    pub total_count: usize,
    pub layers: Vec<(String, usize)>,
    pub avg_score: f64,
    pub max_score: f64,
    pub time_span_secs: f64,
}

impl Default for EvidenceEngine {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_record() {
        let engine = EvidenceEngine::new();
        let record = engine.create_record(
            Uuid::new_v4(),
            "identity",
            "fingerprint",
            serde_json::json!({"hash": "abc123"}),
            0.85,
        );
        assert_eq!(record.source_layer, "identity");
        assert_eq!(record.evidence_type, "fingerprint");
        assert!((record.score - 0.85).abs() < 1e-10);
    }

    #[test]
    fn test_create_batch() {
        let engine = EvidenceEngine::new();
        let records = engine.create_batch(
            Uuid::new_v4(),
            &[
                (
                    "identity",
                    "fingerprint",
                    serde_json::json!({"h": "a"}),
                    0.9,
                ),
                ("graph", "edge", serde_json::json!({"w": 0.5}), 0.7),
            ],
        );
        assert_eq!(records.len(), 2);
    }

    #[test]
    fn test_summarize_empty() {
        let engine = EvidenceEngine::new();
        let summary = engine.summarize(&[]);
        assert_eq!(summary.total_count, 0);
    }

    #[test]
    fn test_summarize() {
        let engine = EvidenceEngine::new();
        let records = engine.create_batch(
            Uuid::new_v4(),
            &[
                ("identity", "a", serde_json::json!({}), 0.8),
                ("graph", "b", serde_json::json!({}), 0.6),
                ("identity", "c", serde_json::json!({}), 0.9),
            ],
        );
        let summary = engine.summarize(&records);
        assert_eq!(summary.total_count, 3);
        assert_eq!(summary.layers.len(), 2);
        assert!((summary.avg_score - 0.767).abs() < 0.01);
        assert!((summary.max_score - 0.9).abs() < 1e-10);
    }

    #[test]
    fn test_filter_by_layer() {
        let engine = EvidenceEngine::new();
        let records = engine.create_batch(
            Uuid::new_v4(),
            &[
                ("identity", "a", serde_json::json!({}), 0.8),
                ("graph", "b", serde_json::json!({}), 0.6),
            ],
        );
        let filtered = engine.filter_by_layer(&records, "identity");
        assert_eq!(filtered.len(), 1);
    }

    #[test]
    fn test_filter_by_min_score() {
        let engine = EvidenceEngine::new();
        let records = engine.create_batch(
            Uuid::new_v4(),
            &[
                ("identity", "a", serde_json::json!({}), 0.8),
                ("graph", "b", serde_json::json!({}), 0.4),
            ],
        );
        let filtered = engine.filter_by_min_score(&records, 0.6);
        assert_eq!(filtered.len(), 1);
    }
}
