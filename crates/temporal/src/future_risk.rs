use crate::models::{FutureRiskScore, RiskFactor};
use crate::montecarlo::SequentialMonteCarlo;
use std::collections::HashMap;

#[derive(Clone)]
pub struct FutureRiskEngine {
    montecarlo: SequentialMonteCarlo,
}

impl FutureRiskEngine {
    pub fn new(montecarlo: SequentialMonteCarlo) -> Self {
        Self { montecarlo }
    }

    pub fn assess(
        &self,
        current_risk: f64,
        risk_trajectory: &[(f64, f64)],
        time_window_secs: f64,
    ) -> FutureRiskScore {
        let mut initial_state = HashMap::new();
        initial_state.insert("risk".to_string(), current_risk);

        if let Some((_, last_score)) = risk_trajectory.last() {
            initial_state.insert("momentum".to_string(), *last_score);
        } else {
            initial_state.insert("momentum".to_string(), current_risk);
        }

        let mut particles = self.montecarlo.initialize_particles(&initial_state);
        let num_steps = (time_window_secs / 300.0).ceil() as usize;
        let step_size = 300.0;

        for _ in 0..num_steps.min(100) {
            self.montecarlo.predict(&mut particles, step_size, 0.03);
        }

        let estimate = self.montecarlo.estimate(&particles);
        let predicted_risk = estimate.get("risk").copied().unwrap_or(current_risk);

        let confidence_map = self.montecarlo.estimate_with_confidence(&particles);
        let confidence = confidence_map
            .get("risk")
            .map(|(_, c)| *c)
            .unwrap_or(0.5);

        let volatility = self.calculate_volatility(risk_trajectory);

        let mut driving_factors = vec![
            RiskFactor {
                name: "current_risk".into(),
                contribution: current_risk * 0.4,
                description: "Current risk level".into(),
            },
            RiskFactor {
                name: "momentum".into(),
                contribution: estimate.get("momentum").copied().unwrap_or(0.0) * 0.3,
                description: "Recent risk trend momentum".into(),
            },
            RiskFactor {
                name: "volatility".into(),
                contribution: volatility * 0.2,
                description: "Behavioral volatility".into(),
            },
            RiskFactor {
                name: "history_depth".into(),
                contribution: (risk_trajectory.len() as f64 / 100.0).min(0.5) * 0.1,
                description: "Amount of historical data".into(),
            },
        ];

        let total_contribution: f64 = driving_factors.iter().map(|f| f.contribution).sum();
        if total_contribution > 0.0 {
            for factor in &mut driving_factors {
                factor.contribution /= total_contribution;
            }
        }

        let predicted_attacks = if predicted_risk > 0.7 {
            vec![
                "credential_stuffing".into(),
                "privilege_escalation".into(),
            ]
        } else if predicted_risk > 0.4 {
            vec!["enumeration".into()]
        } else {
            vec!["reconnaissance".into()]
        };

        FutureRiskScore {
            risk_score: predicted_risk.clamp(0.0, 1.0),
            confidence: confidence.clamp(0.0, 1.0),
            time_window_secs,
            predicted_attacks,
            driving_factors,
        }
    }

    fn calculate_volatility(&self, trajectory: &[(f64, f64)]) -> f64 {
        if trajectory.len() < 3 {
            return 0.0;
        }

        let diffs: Vec<f64> = trajectory
            .windows(2)
            .map(|w| (w[1].1 - w[0].1).abs())
            .collect();

        let avg_diff: f64 = diffs.iter().sum::<f64>() / diffs.len() as f64;
        (avg_diff * 5.0).clamp(0.0, 1.0)
    }
}
