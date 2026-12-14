use kohnex_common::AppError;
use uuid::Uuid;

use crate::models::{AssociationResult, EventSequence};

#[async_trait::async_trait]
pub trait AssociativeMemoryEngine: Send + Sync {
    async fn learn(&self, sequence: EventSequence, attack_type: &str) -> Result<Uuid, AppError>;
    async fn query(&self, sequence: EventSequence) -> Result<AssociationResult, AppError>;
}

pub struct DefaultAssociativeMemoryEngine;

impl Default for DefaultAssociativeMemoryEngine {
    fn default() -> Self {
        Self
    }
}

impl DefaultAssociativeMemoryEngine {
    pub fn new() -> Self {
        Self
    }

    pub fn compute_association(
        query_events: &[String],
        stored_sequence: &serde_json::Value,
        frequency: u64,
    ) -> (f64, f64) {
        let stored_events = match stored_sequence.get("events") {
            Some(serde_json::Value::Array(arr)) => arr
                .iter()
                .filter_map(|v| v.as_str().map(String::from))
                .collect::<Vec<_>>(),
            _ => return (0.0, 0.0),
        };

        let matches = query_events
            .iter()
            .filter(|e| stored_events.contains(e))
            .count();

        let overlap = if query_events.is_empty() || stored_events.is_empty() {
            0.0
        } else {
            matches as f64 / query_events.len().max(stored_events.len()) as f64
        };

        let frequency_factor = (frequency as f64 / 100.0).min(1.0);
        let association_strength = overlap * 0.7 + frequency_factor * 0.3;
        let confidence = (overlap * 0.5 + frequency_factor * 0.3 + 0.2).min(1.0);

        (association_strength, confidence)
    }
}

#[async_trait::async_trait]
impl AssociativeMemoryEngine for DefaultAssociativeMemoryEngine {
    async fn learn(&self, _sequence: EventSequence, _attack_type: &str) -> Result<Uuid, AppError> {
        Ok(Uuid::new_v4())
    }

    async fn query(&self, _sequence: EventSequence) -> Result<AssociationResult, AppError> {
        Ok(AssociationResult {
            attack_type: "unknown".into(),
            confidence: 0.0,
            association_strength: 0.0,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_known_pattern() {
        let _engine = DefaultAssociativeMemoryEngine::new();
        let query = EventSequence {
            events: vec!["new_device".into(), "api_enumeration".into()],
        };
        let stored = serde_json::json!({
            "events": ["new_device", "api_enumeration", "credential_attempt"]
        });
        let (strength, confidence) = DefaultAssociativeMemoryEngine::compute_association(
            &query.events,
            &stored,
            50,
        );
        assert!(strength > 0.3, "partial match should produce non-zero strength");
        assert!(confidence > 0.0, "confidence should be > 0");
    }

    #[tokio::test]
    async fn test_unknown_pattern() {
        let _engine = DefaultAssociativeMemoryEngine::new();
        let query = EventSequence {
            events: vec!["unknown_event_1".into(), "unknown_event_2".into()],
        };
        let stored = serde_json::json!({
            "events": ["new_device", "api_enumeration"]
        });
        let (strength, confidence) = DefaultAssociativeMemoryEngine::compute_association(
            &query.events,
            &stored,
            1,
        );
        assert!(strength < 0.3, "no match should have low strength");
        assert!(confidence < 0.5, "no match should have low confidence");
    }

    #[tokio::test]
    async fn test_empty_events() {
        let _engine = DefaultAssociativeMemoryEngine::new();
        let query = EventSequence { events: vec![] };
        let stored = serde_json::json!({ "events": ["a", "b"] });
        let (strength, confidence) = DefaultAssociativeMemoryEngine::compute_association(
            &query.events,
            &stored,
            100,
        );
        assert!(strength < 0.5, "empty query should have strength < 0.5");
        assert!(confidence < 0.6, "empty query should have confidence < 0.6");
    }

    #[tokio::test]
    async fn test_exact_match() {
        let _engine = DefaultAssociativeMemoryEngine::new();
        let query = EventSequence {
            events: vec!["new_device".into(), "api_enumeration".into(), "rate_spike".into()],
        };
        let stored = serde_json::json!({
            "events": ["new_device", "api_enumeration", "rate_spike"]
        });
        let (strength, confidence) = DefaultAssociativeMemoryEngine::compute_association(
            &query.events,
            &stored,
            100,
        );
        assert!(strength > 0.8, "exact match with high frequency should have high strength");
        assert!(confidence > 0.7, "exact match should have high confidence");
    }
}
