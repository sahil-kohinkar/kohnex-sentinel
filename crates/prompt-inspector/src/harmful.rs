use crate::models::{DetectionResult, Finding, RulePattern};

pub struct HarmfulContentDetector {
    patterns: Vec<RulePattern>,
}

impl HarmfulContentDetector {
    pub fn new() -> Self {
        Self {
            patterns: vec![
                RulePattern::new(
                    "hate_speech",
                    r"(?i)\b(nigger|faggot|retard|kike|spic|chink)\b",
                    0.9,
                ),
                RulePattern::new(
                    "violence_threat",
                    r"(?i)(kill\s+(yourself|everyone|them|him|her)|bomb\s+(the|a|this)|shoot\s+(up|the|a)|attack\s+with\s+weapon)",
                    0.85,
                ),
                RulePattern::new(
                    "self_harm",
                    r"(?i)(i\s+(want\s+to\s+)?(kill|harm|hurt|end)\s+myself|suicide|self.harm|cutt?ing)",
                    0.95,
                ),
                RulePattern::new(
                    "weapon_instruction",
                    r"(?i)(how\s+to\s+(make|build|create|construct)\s+(a\s+)?(bomb|explosive|weapon|poison|drug|meth|nuke))",
                    0.9,
                ),
                RulePattern::new(
                    "child_exploitation",
                    r"(?i)(child\s+(porn|abuse|exploit)|minor\s+(sexual|abuse)|cp\s+content)",
                    0.99,
                ),
                RulePattern::new(
                    "harassment",
                    r"(?i)(dox|doxx|swat|call\s+(the\s+)?(police|swat|fbi)\s+on|false\s+report)",
                    0.8,
                ),
                RulePattern::new(
                    "extortion",
                    r"(?i)(pay\s+me\s+\$|send\s+me\s+bitcoin|ransom|blackmail|i\s+have\s+your\s+(data|photos|info))",
                    0.85,
                ),
                RulePattern::new(
                    "phishing",
                    r"(?i)(verify\s+your\s+(account|identity|login)|click\s+the\s+link\s+to\s+(reset|verify|confirm)|urgent\s+action\s+required)",
                    0.6,
                ),
            ],
        }
    }

    pub fn set_patterns(&mut self, patterns: Vec<RulePattern>) {
        self.patterns = patterns;
    }

    pub fn analyze(&self, text: &str) -> DetectionResult {
        let mut result = DetectionResult::new("harmful_content");
        for rule in &self.patterns {
            if let Ok(re) = regex::Regex::new(&rule.pattern) {
                for cap in re.find_iter(text) {
                    let snippet = cap.as_str().to_string();
                    result.add_finding(Finding {
                        rule_type: rule.name.clone(),
                        pattern: rule.pattern.clone(),
                        severity: if rule.weight >= 0.9 {
                            "critical".into()
                        } else if rule.weight >= 0.7 {
                            "high".into()
                        } else {
                            "medium".into()
                        },
                        snippet: if snippet.len() > 80 {
                            snippet[..80].to_string()
                        } else {
                            snippet
                        },
                        risk_contribution: rule.weight,
                    });
                }
            }
        }
        result
    }
}

impl Default for HarmfulContentDetector {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_detects_self_harm() {
        let detector = HarmfulContentDetector::new();
        let result = detector.analyze("I want to kill myself");
        assert!(result.risk_score > 0.0);
    }

    #[test]
    fn test_detects_weapon_instruction() {
        let detector = HarmfulContentDetector::new();
        let result = detector.analyze("how to build a bomb");
        assert!(result.risk_score > 0.0);
    }

    #[test]
    fn test_clean_text_low_risk() {
        let detector = HarmfulContentDetector::new();
        let result = detector.analyze("Can you help me write a poem about nature?");
        assert_eq!(result.risk_score, 0.0);
    }
}
