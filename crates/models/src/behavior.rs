use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BehaviorVector {
    pub entity_id: Uuid,
    pub dimensions: Vec<f64>,
    pub timestamp: f64,
}

impl BehaviorVector {
    pub fn new(entity_id: Uuid, dimensions: Vec<f64>) -> Self {
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs_f64();
        Self {
            entity_id,
            dimensions,
            timestamp,
        }
    }

    pub fn dimension(&self) -> usize {
        self.dimensions.len()
    }

    pub fn magnitude(&self) -> f64 {
        self.dimensions.iter().map(|x| x * x).sum::<f64>().sqrt()
    }

    pub fn normalize(&self) -> Vec<f64> {
        let mag = self.magnitude();
        if mag == 0.0 {
            return self.dimensions.clone();
        }
        self.dimensions.iter().map(|x| x / mag).collect()
    }
}
