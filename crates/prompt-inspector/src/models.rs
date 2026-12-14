use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Finding {
    pub rule_type: String,
    pub pattern: String,
    pub severity: String,
    pub snippet: String,
    pub risk_contribution: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DetectionResult {
    pub layer: String,
    pub risk_score: f64,
    pub confidence: f64,
    pub findings: Vec<Finding>,
}

#[derive(Debug, Clone)]
pub struct RulePattern {
    pub name: String,
    pub pattern: String,
    pub weight: f64,
}

impl RulePattern {
    pub fn new(name: &str, pattern: &str, weight: f64) -> Self {
        Self {
            name: name.to_string(),
            pattern: pattern.to_string(),
            weight,
        }
    }
}

impl DetectionResult {
    pub fn new(layer: &str) -> Self {
        Self {
            layer: layer.to_string(),
            risk_score: 0.0,
            confidence: 0.0,
            findings: Vec::new(),
        }
    }

    pub fn add_finding(&mut self, finding: Finding) {
        self.risk_score = (self.risk_score + finding.risk_contribution).min(1.0);
        self.confidence = (self.confidence + finding.risk_contribution * 0.8).min(1.0);
        self.findings.push(finding);
    }
}
