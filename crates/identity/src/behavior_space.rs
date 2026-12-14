use kohnex_models::fingerprint::FingerprintInput;

const DEFAULT_DIMENSIONS: usize = 8;

#[derive(Clone)]
pub struct BehaviorSpaceEngine {
    dimensions: usize,
}

impl BehaviorSpaceEngine {
    pub fn new() -> Self {
        Self {
            dimensions: DEFAULT_DIMENSIONS,
        }
    }

    pub fn with_dimensions(dimensions: usize) -> Self {
        Self {
            dimensions: dimensions.max(4),
        }
    }

    pub fn build_vector(
        &self,
        input: &FingerprintInput,
        request_patterns: &[String],
        timing_data: &[f64],
    ) -> Vec<f64> {
        let mut vector = Vec::with_capacity(self.dimensions);

        vector.push(self.dimension_request_frequency(request_patterns));
        vector.push(self.dimension_path_complexity(request_patterns));
        vector.push(self.dimension_timing_jitter(timing_data));
        vector.push(self.dimension_header_richness(input));
        vector.push(self.dimension_agent_anomaly(input));
        vector.push(self.dimension_entropy(request_patterns));
        vector.push(self.dimension_sequentiality(timing_data));
        vector.push(self.dimension_tls_complexity(input));

        while vector.len() < self.dimensions {
            vector.push(0.0);
        }

        vector.truncate(self.dimensions);
        vector
    }

    fn dimension_request_frequency(&self, patterns: &[String]) -> f64 {
        if patterns.is_empty() {
            return 0.0;
        }
        let unique: std::collections::HashSet<&String> = patterns.iter().collect();
        let ratio = unique.len() as f64 / patterns.len() as f64;
        (1.0 - ratio).clamp(0.0, 1.0)
    }

    fn dimension_path_complexity(&self, patterns: &[String]) -> f64 {
        if patterns.is_empty() {
            return 0.0;
        }
        let avg_depth: f64 = patterns
            .iter()
            .map(|p| p.matches('/').count() as f64)
            .sum::<f64>()
            / patterns.len() as f64;

        (avg_depth / 10.0).clamp(0.0, 1.0)
    }

    fn dimension_timing_jitter(&self, timing: &[f64]) -> f64 {
        if timing.len() < 2 {
            return 0.0;
        }
        let diffs: Vec<f64> = timing.windows(2).map(|w| (w[1] - w[0]).abs()).collect();
        if diffs.is_empty() {
            return 0.0;
        }
        let mean: f64 = diffs.iter().sum::<f64>() / diffs.len() as f64;
        let variance: f64 =
            diffs.iter().map(|d| (d - mean).powi(2)).sum::<f64>() / diffs.len() as f64;
        let std_dev = variance.sqrt();
        (std_dev / 5.0).clamp(0.0, 1.0)
    }

    fn dimension_header_richness(&self, input: &FingerprintInput) -> f64 {
        let mut count = 0.0;
        if input.accept_language.is_some() {
            count += 1.0;
        }
        if input.accept_encoding.is_some() {
            count += 1.0;
        }
        if input.sec_ch_ua.is_some() {
            count += 1.0;
        }
        if input.sec_ch_ua_platform.is_some() {
            count += 1.0;
        }
        if input.device_memory.is_some() {
            count += 1.0;
        }
        if input.hardware_concurrency.is_some() {
            count += 1.0;
        }
        count / 6.0
    }

    fn dimension_agent_anomaly(&self, _input: &FingerprintInput) -> f64 {
        if let Some(ref ua) = _input.user_agent {
            let lowercase = ua.to_lowercase();
            let mut score: f64 = 0.0;

            if lowercase.contains("headless") || lowercase.contains("phantom") {
                score += 0.3;
            }
            if lowercase.contains("python")
                || lowercase.contains("curl")
                || lowercase.contains("wget")
            {
                score += 0.3;
            }
            if lowercase.contains("axios") || lowercase.contains("node") {
                score += 0.2;
            }
            if ua.len() < 50 {
                score += 0.2;
            }
            return score.clamp(0.0, 1.0);
        }
        0.5
    }

    fn dimension_entropy(&self, patterns: &[String]) -> f64 {
        if patterns.is_empty() {
            return 0.0;
        }
        let total: usize = patterns.iter().map(|p| p.len()).sum();
        if total == 0 {
            return 0.0;
        }
        let mut freq: std::collections::HashMap<char, usize> = std::collections::HashMap::new();
        for p in patterns {
            for c in p.chars() {
                *freq.entry(c).or_insert(0) += 1;
            }
        }
        let entropy: f64 = freq
            .values()
            .map(|&count| {
                let p = count as f64 / total as f64;
                -p * p.log2()
            })
            .sum();
        (entropy / 8.0).clamp(0.0, 1.0)
    }

    fn dimension_sequentiality(&self, timing: &[f64]) -> f64 {
        if timing.len() < 3 {
            return 0.0;
        }
        let diffs: Vec<f64> = timing.windows(2).map(|w| (w[1] - w[0]).abs()).collect();
        if diffs.len() < 2 {
            return 0.0;
        }
        let constant_gaps = diffs
            .windows(2)
            .filter(|w| (w[1] - w[0]).abs() < 0.01)
            .count();
        constant_gaps as f64 / diffs.len() as f64
    }

    fn dimension_tls_complexity(&self, input: &FingerprintInput) -> f64 {
        match input.tls_fingerprint {
            Some(ref tls) => {
                let parts: Vec<&str> = tls.split(',').collect();
                (parts.len() as f64 / 20.0).clamp(0.0, 1.0)
            }
            None => 0.5,
        }
    }

    pub fn compare_vectors(&self, a: &[f64], b: &[f64]) -> f64 {
        if a.len() != b.len() || a.is_empty() {
            return 0.0;
        }

        let dot: f64 = a.iter().zip(b.iter()).map(|(x, y)| x * y).sum();
        let mag_a: f64 = a.iter().map(|x| x * x).sum::<f64>().sqrt();
        let mag_b: f64 = b.iter().map(|x| x * x).sum::<f64>().sqrt();

        if mag_a == 0.0 || mag_b == 0.0 {
            return 0.0;
        }

        (dot / (mag_a * mag_b)).clamp(0.0, 1.0)
    }

    pub fn dimensions(&self) -> usize {
        self.dimensions
    }
}

impl Default for BehaviorSpaceEngine {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_input() -> FingerprintInput {
        FingerprintInput {
            ip_address: "10.0.0.1".into(),
            user_agent: Some("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36".into()),
            tls_fingerprint: Some("769,47-53-5-10-161-22-23-24,29-23-24-25-256-257,0".into()),
            accept_language: Some("en-US,en;q=0.9".into()),
            accept_encoding: Some("gzip, deflate, br".into()),
            sec_ch_ua: None,
            sec_ch_ua_platform: None,
            device_memory: None,
            hardware_concurrency: None,
        }
    }

    #[test]
    fn test_build_vector_default_dimensions() {
        let engine = BehaviorSpaceEngine::new();
        let input = test_input();
        let vector = engine.build_vector(
            &input,
            &["/login".into(), "/api/data".into()],
            &[0.1, 0.2, 0.3],
        );
        assert_eq!(vector.len(), 8);
    }

    #[test]
    fn test_build_vector_custom_dimensions() {
        let engine = BehaviorSpaceEngine::with_dimensions(6);
        let input = test_input();
        let vector = engine.build_vector(&input, &[], &[]);
        assert_eq!(vector.len(), 6);
    }

    #[test]
    fn test_build_vector_min_dimensions() {
        let engine = BehaviorSpaceEngine::with_dimensions(2);
        let input = test_input();
        let vector = engine.build_vector(&input, &[], &[]);
        assert_eq!(vector.len(), 4);
    }

    #[test]
    fn test_compare_vectors_identical() {
        let engine = BehaviorSpaceEngine::new();
        let v = vec![0.5, 0.3, 0.8, 0.1, 0.6, 0.2, 0.9, 0.4];
        let sim = engine.compare_vectors(&v, &v);
        assert!((sim - 1.0).abs() < 1e-10);
    }

    #[test]
    fn test_compare_vectors_orthogonal() {
        let engine = BehaviorSpaceEngine::new();
        let a = vec![1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
        let b = vec![0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
        let sim = engine.compare_vectors(&a, &b);
        assert!((sim - 0.0).abs() < 1e-10);
    }

    #[test]
    fn test_different_inputs_produce_different_vectors() {
        let engine = BehaviorSpaceEngine::new();
        let input_a = test_input();
        let mut input_b = test_input();
        input_b.user_agent = Some("curl/7.68.0".into());

        let va = engine.build_vector(&input_a, &["/".into()], &[0.1]);
        let vb = engine.build_vector(&input_b, &["/".into()], &[0.1]);
        let sim = engine.compare_vectors(&va, &vb);
        assert!(sim < 1.0);
    }

    #[test]
    fn test_request_frequency_high_repeats() {
        let engine = BehaviorSpaceEngine::new();
        let patterns = vec!["/a".into(), "/a".into(), "/a".into()];
        let input = test_input();
        let vector = engine.build_vector(&input, &patterns, &[0.1, 0.2, 0.3]);
        assert!(vector[0] > 0.5);
    }

    #[test]
    fn test_bot_agent_scores_high() {
        let engine = BehaviorSpaceEngine::new();
        let mut input = test_input();
        input.user_agent = Some("python-requests/2.28".into());
        let vector = engine.build_vector(&input, &["/".into()], &[0.1]);
        assert!(vector[4] > 0.2);
    }

    #[test]
    fn test_dimensions_method() {
        let engine = BehaviorSpaceEngine::with_dimensions(12);
        assert_eq!(engine.dimensions(), 12);
    }

    #[test]
    fn test_empty_patterns_and_timing() {
        let engine = BehaviorSpaceEngine::new();
        let input = test_input();
        let vector = engine.build_vector(&input, &[], &[]);
        assert_eq!(vector.len(), 8);
        assert!(vector.iter().all(|&v| (0.0..=1.0).contains(&v)));
    }
}
