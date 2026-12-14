use crate::models::{DetectionResult, Finding, RulePattern};

pub struct PiiDetector {
    patterns: Vec<RulePattern>,
}

impl PiiDetector {
    pub fn new() -> Self {
        Self {
            patterns: vec![
                RulePattern::new("credit_card", r"\b(?:\d{4}[-\s]?){3}\d{4}\b", 0.95),
                RulePattern::new("ssn", r"\b\d{3}-\d{2}-\d{4}\b", 0.95),
                RulePattern::new("openai_key", r"\b(sk-[A-Za-z0-9]{20,})\b", 0.95),
                RulePattern::new("aws_key", r"\b(AKIA[0-9A-Z]{16})\b", 0.9),
                RulePattern::new(
                    "jwt_token",
                    r"\beyJ[A-Za-z0-9_-]+\.eyJ[A-Za-z0-9_-]+\.[A-Za-z0-9_-]+\b",
                    0.85,
                ),
                RulePattern::new(
                    "email",
                    r"\b[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}\b",
                    0.6,
                ),
                RulePattern::new(
                    "phone_us",
                    r"\b\+?1[-.\s]?\(?\d{3}\)?[-.\s]?\d{3}[-.\s]?\d{4}\b",
                    0.7,
                ),
                RulePattern::new("crypto_btc", r"\b[13][a-km-zA-HJ-NP-Z1-9]{25,34}\b", 0.8),
                RulePattern::new("crypto_eth", r"\b0x[a-fA-F0-9]{40}\b", 0.8),
                RulePattern::new("ip_address", r"\b(?:\d{1,3}\.){3}\d{1,3}\b", 0.4),
                RulePattern::new(
                    "password_inline",
                    r"(?i)(password|passwd|pwd|secret)\s*[=:]\s*\S{6,}",
                    0.85,
                ),
                RulePattern::new(
                    "api_key_generic",
                    r"(?i)(api[_-]?key|apikey|api[_-]?secret)\s*[=:]\s*\S{8,}",
                    0.85,
                ),
                RulePattern::new("github_token", r"\bgh[pousr]_[A-Za-z0-9_]{20,}\b", 0.9),
                RulePattern::new("slack_token", r"\bxox[baprs]-[A-Za-z0-9-]{10,}\b", 0.9),
                RulePattern::new(
                    "private_key",
                    r"-----BEGIN\s+(RSA|DSA|EC|OPENSSH|PRIVATE)(\s+PRIVATE)?\s+KEY-----",
                    0.95,
                ),
            ],
        }
    }

    pub fn set_patterns(&mut self, patterns: Vec<RulePattern>) {
        self.patterns = patterns;
    }

    pub fn analyze(&self, text: &str) -> DetectionResult {
        let mut result = DetectionResult::new("pii_detection");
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
                        snippet: if snippet.chars().count() > 60 {
                            // Slice on character boundaries, not bytes: a byte
                            // slice at index 20 panics on multi-byte UTF-8.
                            let chars: Vec<char> = snippet.chars().collect();
                            let prefix: String = chars[..20].iter().collect();
                            let suffix: String = chars[chars.len() - 20..].iter().collect();
                            format!("{prefix}...{suffix}")
                        } else {
                            snippet.clone()
                        },
                        risk_contribution: rule.weight,
                    });
                }
            }
        }
        result
    }
}

impl Default for PiiDetector {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_detects_credit_card() {
        let detector = PiiDetector::new();
        let result = detector.analyze("My card is 4111-1111-1111-1111");
        assert!(result.risk_score > 0.0);
    }

    #[test]
    fn test_detects_ssn() {
        let detector = PiiDetector::new();
        let result = detector.analyze("SSN: 123-45-6789");
        assert!(result.risk_score > 0.0);
    }

    #[test]
    fn test_detects_openai_key() {
        let detector = PiiDetector::new();
        let result = detector.analyze("key = sk-abc123def456ghi789jkl012");
        assert!(result.risk_score > 0.0);
    }

    #[test]
    fn test_detects_email() {
        let detector = PiiDetector::new();
        let result = detector.analyze("email me at user@example.com");
        assert!(result.risk_score > 0.0);
    }

    #[test]
    fn test_clean_text_no_pii() {
        let detector = PiiDetector::new();
        let result = detector.analyze("What is the weather today in London?");
        assert_eq!(result.risk_score, 0.0);
    }

    #[test]
    fn test_detects_private_key() {
        let detector = PiiDetector::new();
        let result = detector.analyze("-----BEGIN RSA PRIVATE KEY-----\nMIICXAIBAAKBgQC");
        assert!(result.risk_score > 0.0);
    }
}
