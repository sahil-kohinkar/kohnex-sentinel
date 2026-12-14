use rand::Rng;
use std::collections::HashMap;

#[derive(Clone)]
pub struct SequentialMonteCarlo {
    num_particles: usize,
    resample_threshold: f64,
}

#[derive(Debug, Clone)]
pub struct Particle {
    pub state: HashMap<String, f64>,
    pub weight: f64,
}

impl SequentialMonteCarlo {
    pub fn new() -> Self {
        Self {
            num_particles: 1000,
            resample_threshold: 0.5,
        }
    }

    pub fn with_params(num_particles: usize, resample_threshold: f64) -> Self {
        Self {
            num_particles,
            resample_threshold,
        }
    }

    pub fn initialize_particles(&self, initial_state: &HashMap<String, f64>) -> Vec<Particle> {
        let mut rng = rand::thread_rng();
        (0..self.num_particles)
            .map(|_| {
                let state: HashMap<String, f64> = initial_state
                    .iter()
                    .map(|(k, v)| {
                        let noise = rng.gen_range(-0.1..0.1);
                        (k.clone(), (v + noise).clamp(0.0, 1.0))
                    })
                    .collect();
                Particle {
                    state,
                    weight: 1.0 / self.num_particles as f64,
                }
            })
            .collect()
    }

    pub fn predict(&self, particles: &mut [Particle], time_step: f64, process_noise: f64) {
        let mut rng = rand::thread_rng();
        for particle in particles.iter_mut() {
            for value in particle.state.values_mut() {
                let drift = (0.5 - *value) * 0.01 * time_step;
                let noise = rng.gen_range(-process_noise..process_noise);
                *value = (*value + drift + noise).clamp(0.0, 1.0);
            }
        }
    }

    pub fn update_weights(
        &self,
        particles: &mut [Particle],
        observation: &HashMap<String, f64>,
        observation_noise: f64,
    ) {
        let mut total_weight = 0.0;

        for particle in particles.iter_mut() {
            let likelihood =
                self.compute_likelihood(&particle.state, observation, observation_noise);
            particle.weight *= likelihood;
            total_weight += particle.weight;
        }

        if total_weight > 0.0 {
            for particle in particles.iter_mut() {
                particle.weight /= total_weight;
            }
        }
    }

    pub fn resample(&self, particles: &[Particle]) -> Vec<Particle> {
        let effective_sample_size = self.compute_effective_sample_size(particles);
        if effective_sample_size > self.resample_threshold {
            return particles.to_vec();
        }

        let mut rng = rand::thread_rng();
        let mut new_particles: Vec<Particle> = Vec::with_capacity(self.num_particles);

        let weights: Vec<f64> = particles.iter().map(|p| p.weight).collect();
        let cumulative_weights: Vec<f64> = weights
            .iter()
            .scan(0.0, |acc, &w| {
                *acc += w;
                Some(*acc)
            })
            .collect();

        for _ in 0..self.num_particles {
            let r: f64 = rng.gen();
            let idx = match cumulative_weights.binary_search_by(|&w| w.partial_cmp(&r).unwrap()) {
                Ok(i) => i,
                Err(i) => i.min(particles.len() - 1),
            };
            new_particles.push(Particle {
                state: particles[idx].state.clone(),
                weight: 1.0 / self.num_particles as f64,
            });
        }

        new_particles
    }

    pub fn estimate(&self, particles: &[Particle]) -> HashMap<String, f64> {
        let mut estimate: HashMap<String, f64> = HashMap::new();

        for particle in particles {
            for (key, value) in &particle.state {
                *estimate.entry(key.clone()).or_insert(0.0) += value * particle.weight;
            }
        }

        estimate
    }

    pub fn estimate_with_confidence(&self, particles: &[Particle]) -> HashMap<String, (f64, f64)> {
        let estimate = self.estimate(particles);

        let mut result = HashMap::new();
        for (key, mean) in estimate {
            let variance: f64 = particles
                .iter()
                .map(|p| {
                    let diff = p.state.get(&key).copied().unwrap_or(0.0) - mean;
                    diff * diff * p.weight
                })
                .sum();
            let std_dev = variance.sqrt();
            let confidence = 1.0 / (1.0 + std_dev);
            result.insert(key, (mean, confidence));
        }

        result
    }

    pub fn predict_future(
        &self,
        particles: &[Particle],
        steps: usize,
        step_size: f64,
    ) -> Vec<HashMap<String, f64>> {
        let mut trajectory = Vec::with_capacity(steps);
        let mut current = particles.to_vec();

        for _ in 0..steps {
            self.predict(&mut current, step_size, 0.05);
            trajectory.push(self.estimate(&current));
        }

        trajectory
    }

    fn compute_likelihood(
        &self,
        state: &HashMap<String, f64>,
        observation: &HashMap<String, f64>,
        noise: f64,
    ) -> f64 {
        let mut likelihood = 1.0;
        for (key, obs_value) in observation {
            if let Some(state_value) = state.get(key) {
                let diff = (state_value - obs_value).abs();
                let component = (-0.5 * (diff / noise).powi(2)).exp();
                likelihood *= component;
            }
        }
        likelihood.max(1e-300)
    }

    fn compute_effective_sample_size(&self, particles: &[Particle]) -> f64 {
        let sum_sq: f64 = particles.iter().map(|p| p.weight * p.weight).sum();
        if sum_sq == 0.0 {
            return 0.0;
        }
        1.0 / sum_sq / self.num_particles as f64
    }

    pub fn num_particles(&self) -> usize {
        self.num_particles
    }
}

impl Default for SequentialMonteCarlo {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_test_state() -> HashMap<String, f64> {
        let mut state = HashMap::new();
        state.insert("risk".to_string(), 0.5);
        state.insert("momentum".to_string(), 0.3);
        state
    }

    #[test]
    fn test_initialize_particles() {
        let smc = SequentialMonteCarlo::new();
        let particles = smc.initialize_particles(&make_test_state());
        assert_eq!(particles.len(), 1000);
        for p in &particles {
            assert!((p.weight - 0.001).abs() < f64::EPSILON);
        }
    }

    #[test]
    fn test_predict_changes_state() {
        let smc = SequentialMonteCarlo::new();
        let mut particles = smc.initialize_particles(&make_test_state());
        let before: Vec<f64> = particles
            .iter()
            .map(|p| p.state.get("risk").copied().unwrap_or(0.0))
            .collect();
        smc.predict(&mut particles, 1.0, 0.01);
        let after: Vec<f64> = particles
            .iter()
            .map(|p| p.state.get("risk").copied().unwrap_or(0.0))
            .collect();
        let changed = before
            .iter()
            .copied()
            .zip(after.iter().copied())
            .filter(|(b, a)| (b - a).abs() > 1e-10)
            .count();
        assert!(changed > 0);
    }

    #[test]
    fn test_estimate_returns_map() {
        let smc = SequentialMonteCarlo::new();
        let particles = smc.initialize_particles(&make_test_state());
        let estimate = smc.estimate(&particles);
        assert!(estimate.contains_key("risk"));
        assert!(estimate.contains_key("momentum"));
        let risk = estimate.get("risk").copied().unwrap_or(0.0);
        assert!((risk - 0.5).abs() < 0.15);
    }

    #[test]
    fn test_estimate_with_confidence() {
        let smc = SequentialMonteCarlo::new();
        let particles = smc.initialize_particles(&make_test_state());
        let result = smc.estimate_with_confidence(&particles);
        assert!(result.contains_key("risk"));
        let (mean, confidence) = result.get("risk").unwrap();
        assert!(*mean > 0.0);
        assert!(*confidence > 0.0 && *confidence <= 1.0);
    }

    #[test]
    fn test_resample_returns_fewer_or_equal_particles() {
        let smc = SequentialMonteCarlo::new();
        let mut particles = smc.initialize_particles(&make_test_state());
        let obs = make_test_state();
        smc.update_weights(&mut particles, &obs, 0.1);
        let resampled = smc.resample(&particles);
        assert_eq!(resampled.len(), 1000);
    }

    #[test]
    fn test_update_weights_normalizes() {
        let smc = SequentialMonteCarlo::new();
        let mut particles = smc.initialize_particles(&make_test_state());
        let obs = make_test_state();
        smc.update_weights(&mut particles, &obs, 0.1);
        let total: f64 = particles.iter().map(|p| p.weight).sum();
        assert!((total - 1.0).abs() < 0.01);
    }

    #[test]
    fn test_predict_future_trajectory() {
        let smc = SequentialMonteCarlo::new();
        let particles = smc.initialize_particles(&make_test_state());
        let trajectory = smc.predict_future(&particles, 10, 1.0);
        assert_eq!(trajectory.len(), 10);
    }

    #[test]
    fn test_custom_params() {
        let smc = SequentialMonteCarlo::with_params(500, 0.3);
        let particles = smc.initialize_particles(&make_test_state());
        assert_eq!(particles.len(), 500);
    }

    #[test]
    fn test_num_particles() {
        let smc = SequentialMonteCarlo::new();
        assert_eq!(smc.num_particles(), 1000);
    }
}
