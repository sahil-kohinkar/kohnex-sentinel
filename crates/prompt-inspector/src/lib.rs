pub mod harmful;
pub mod injection;
pub mod models;
pub mod pii;

pub use harmful::HarmfulContentDetector;
pub use injection::InjectionDetector;
pub use pii::PiiDetector;

use models::{DetectionResult, RulePattern};

pub struct PromptInspector {
    injection: InjectionDetector,
    pii: PiiDetector,
    harmful: HarmfulContentDetector,
}

impl PromptInspector {
    pub fn new() -> Self {
        Self {
            injection: InjectionDetector::new(),
            pii: PiiDetector::new(),
            harmful: HarmfulContentDetector::new(),
        }
    }

    pub fn analyze(&self, text: &str) -> Vec<DetectionResult> {
        let mut results = Vec::new();

        let inj = self.injection.analyze(text);
        if inj.risk_score > 0.0 {
            results.push(inj);
        }

        let pii = self.pii.analyze(text);
        if pii.risk_score > 0.0 {
            results.push(pii);
        }

        let harmful = self.harmful.analyze(text);
        if harmful.risk_score > 0.0 {
            results.push(harmful);
        }

        results
    }

    pub fn analyze_all(&self, text: &str) -> Vec<DetectionResult> {
        vec![
            self.injection.analyze(text),
            self.pii.analyze(text),
            self.harmful.analyze(text),
        ]
    }

    pub fn reload_from_rules(
        &mut self,
        injection: Vec<RulePattern>,
        pii: Vec<RulePattern>,
        harmful: Vec<RulePattern>,
    ) {
        if !injection.is_empty() {
            self.injection.set_patterns(injection);
        }
        if !pii.is_empty() {
            self.pii.set_patterns(pii);
        }
        if !harmful.is_empty() {
            self.harmful.set_patterns(harmful);
        }
    }
}

impl Default for PromptInspector {
    fn default() -> Self {
        Self::new()
    }
}
