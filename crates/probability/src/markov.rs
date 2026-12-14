use std::collections::HashMap;

const ATTACK_STATES: &[&str] = &[
    "safe",
    "reconnaissance",
    "enumeration",
    "credential_stuffing",
    "privilege_escalation",
    "lateral_movement",
    "exfiltration",
    "compromised",
];

#[derive(Clone)]
pub struct MarkovChain {
    transition_matrix: HashMap<(usize, usize), f64>,
}

impl MarkovChain {
    pub fn new() -> Self {
        let mut matrix = HashMap::new();

        // safe -> reconnaissance (initial attack)
        matrix.insert((0, 1), 0.30);
        matrix.insert((0, 0), 0.70);

        // reconnaissance -> enumeration
        matrix.insert((1, 2), 0.45);
        matrix.insert((1, 1), 0.50);
        matrix.insert((1, 0), 0.05);

        // enumeration -> credential_stuffing
        matrix.insert((2, 3), 0.50);
        matrix.insert((2, 2), 0.40);
        matrix.insert((2, 1), 0.10);

        // credential_stuffing -> privilege_escalation
        matrix.insert((3, 4), 0.55);
        matrix.insert((3, 3), 0.35);
        matrix.insert((3, 2), 0.10);

        // privilege_escalation -> lateral_movement
        matrix.insert((4, 5), 0.60);
        matrix.insert((4, 4), 0.30);
        matrix.insert((4, 3), 0.10);

        // lateral_movement -> exfiltration
        matrix.insert((5, 6), 0.65);
        matrix.insert((5, 5), 0.25);
        matrix.insert((5, 4), 0.10);

        // exfiltration -> compromised
        matrix.insert((6, 7), 0.70);
        matrix.insert((6, 6), 0.20);
        matrix.insert((6, 5), 0.10);

        // compromised -> remains compromised
        matrix.insert((7, 7), 1.00);

        Self {
            transition_matrix: matrix,
        }
    }

    pub fn state_index(&self, state: &str) -> Option<usize> {
        ATTACK_STATES.iter().position(|&s| s == state)
    }

    pub fn state_name(&self, index: usize) -> Option<&str> {
        ATTACK_STATES.get(index).copied()
    }

    pub fn transition_probability(&self, from: &str, to: &str) -> f64 {
        let from_idx = self.state_index(from);
        let to_idx = self.state_index(to);
        match (from_idx, to_idx) {
            (Some(f), Some(t)) => {
                self.transition_matrix
                    .get(&(f, t))
                    .copied()
                    .unwrap_or(0.0)
            }
            _ => 0.0,
        }
    }

    pub fn next_state_distribution(&self, current_state: &str) -> Vec<(String, f64)> {
        let current_idx = match self.state_index(current_state) {
            Some(idx) => idx,
            None => return vec![(current_state.to_string(), 1.0)],
        };

        let mut distribution = Vec::new();
        for (i, state) in ATTACK_STATES.iter().enumerate() {
            let prob = self
                .transition_matrix
                .get(&(current_idx, i))
                .copied()
                .unwrap_or(0.0);
            if prob > 0.0 {
                distribution.push((state.to_string(), prob));
            }
        }
        distribution.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        distribution
    }

    pub fn next_state(&self, current_state: &str) -> String {
        let distribution = self.next_state_distribution(current_state);
        distribution
            .first()
            .map(|(state, _)| state.clone())
            .unwrap_or_else(|| current_state.to_string())
    }

    pub fn steady_state(&self, steps: usize) -> Vec<(String, f64)> {
        let n = ATTACK_STATES.len();
        let mut state_probs = vec![0.0_f64; n];
        state_probs[0] = 1.0;

        for _ in 0..steps {
            let mut next_probs = vec![0.0_f64; n];
            for (i, &state_prob) in state_probs.iter().enumerate().take(n) {
                for (j, next_prob) in next_probs.iter_mut().enumerate().take(n) {
                    if let Some(&prob) = self.transition_matrix.get(&(i, j)) {
                        *next_prob += state_prob * prob;
                    }
                }
            }
            state_probs = next_probs;
        }

        let mut result: Vec<(String, f64)> = ATTACK_STATES
            .iter()
            .enumerate()
            .map(|(i, &state)| (state.to_string(), state_probs[i]))
            .filter(|(_, prob)| *prob > 0.001)
            .collect();
        result.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        result
    }

    pub fn path_probability(&self, states: &[&str]) -> f64 {
        if states.len() < 2 {
            return 1.0;
        }
        let mut prob = 1.0;
        for window in states.windows(2) {
            let from = window[0];
            let to = window[1];
            prob *= self.transition_probability(from, to);
            if prob == 0.0 {
                return 0.0;
            }
        }
        prob
    }

    pub fn states(&self) -> &[&str] {
        ATTACK_STATES
    }
}

impl Default for MarkovChain {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_safe_to_reconnaissance() {
        let chain = MarkovChain::new();
        let prob = chain.transition_probability("safe", "reconnaissance");
        assert!((prob - 0.30).abs() < 1e-10);
    }

    #[test]
    fn test_next_state_from_safe() {
        let chain = MarkovChain::new();
        let dist = chain.next_state_distribution("safe");
        assert_eq!(dist.first().unwrap().0, "safe");
        assert_eq!(dist[1].0, "reconnaissance");
    }

    #[test]
    fn test_invalid_state_returns_self() {
        let chain = MarkovChain::new();
        let state = chain.next_state("unknown");
        assert_eq!(state, "unknown");
    }

    #[test]
    fn test_compromised_is_absorbing() {
        let chain = MarkovChain::new();
        let prob = chain.transition_probability("compromised", "compromised");
        assert!((prob - 1.0).abs() < 1e-10);
    }

    #[test]
    fn test_path_probability_simple() {
        let chain = MarkovChain::new();
        let prob = chain.path_probability(&["safe", "reconnaissance", "enumeration"]);
        let expected = 0.30 * 0.45;
        assert!((prob - expected).abs() < 1e-10);
    }

    #[test]
    fn test_steady_state_converges() {
        let chain = MarkovChain::new();
        let steady = chain.steady_state(100);
        assert!(!steady.is_empty());
        let total: f64 = steady.iter().map(|(_, p)| p).sum();
        assert!((total - 1.0).abs() < 0.01);
    }

    #[test]
    fn test_next_state_distribution_sorted() {
        let chain = MarkovChain::new();
        let dist = chain.next_state_distribution("reconnaissance");
        for w in dist.windows(2) {
            assert!(w[0].1 >= w[1].1);
        }
    }

    #[test]
    fn test_path_probability_impossible() {
        let chain = MarkovChain::new();
        let prob = chain.path_probability(&["safe", "exfiltration"]);
        assert!((prob - 0.0).abs() < 1e-10);
    }
}
