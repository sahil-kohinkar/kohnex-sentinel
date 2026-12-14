use chrono::{DateTime, Duration, Utc};

use crate::models::ForecastPoint;
use crate::montecarlo::SequentialMonteCarlo;
use std::collections::HashMap;

#[derive(Clone)]
pub struct ForecastingEngine {
    montecarlo: SequentialMonteCarlo,
}

impl ForecastingEngine {
    pub fn new(montecarlo: SequentialMonteCarlo) -> Self {
        Self { montecarlo }
    }

    pub fn forecast(
        &self,
        history: &[(DateTime<Utc>, f64)],
        horizon_hours: f64,
        interval_minutes: f64,
    ) -> Vec<ForecastPoint> {
        if history.is_empty() {
            return Vec::new();
        }

        let sorted: Vec<(DateTime<Utc>, f64)> = {
            let mut h = history.to_vec();
            h.sort_by_key(|a| a.0);
            h
        };

        let current_value = sorted.last().map(|(_, v)| *v).unwrap_or(0.0);
        let mut initial_state = HashMap::new();
        initial_state.insert("value".to_string(), current_value);

        let trend = self.calculate_trend(&sorted);
        initial_state.insert("trend".to_string(), trend);
        initial_state.insert("seasonal".to_string(), 0.0);

        let mut particles = self.montecarlo.initialize_particles(&initial_state);
        let num_steps = (horizon_hours * 60.0 / interval_minutes).ceil() as usize;
        let step_size = interval_minutes * 60.0;

        let mut forecast = Vec::with_capacity(num_steps);
        let mut current_time = Utc::now();

        let confidence_interval = self.calculate_confidence_interval(&sorted);

        for step in 0..num_steps.min(500) {
            self.montecarlo
                .predict(&mut particles, step_size, 0.04 + trend.abs() * 0.02);
            let estimate = self.montecarlo.estimate(&particles);
            let value = estimate.get("value").copied().unwrap_or(current_value);

            current_time = if step == 0 {
                current_time
            } else {
                current_time + Duration::minutes(interval_minutes as i64)
            };

            let spread = confidence_interval * (1.0 + step as f64 * 0.02);

            forecast.push(ForecastPoint {
                timestamp: current_time,
                value: value.clamp(0.0, 1.0),
                lower_bound: (value - spread).clamp(0.0, 1.0),
                upper_bound: (value + spread).clamp(0.0, 1.0),
            });
        }

        forecast
    }

    fn calculate_trend(&self, history: &[(DateTime<Utc>, f64)]) -> f64 {
        if history.len() < 3 {
            return 0.0;
        }

        let n = history.len();
        let recent = &history[n - n.min(10)..];
        if recent.len() < 2 {
            return 0.0;
        }

        let first_val = recent[0].1;
        let last_val = recent[recent.len() - 1].1;
        let diff = last_val - first_val;
        (diff / recent.len() as f64).clamp(-0.1, 0.1)
    }

    fn calculate_confidence_interval(&self, history: &[(DateTime<Utc>, f64)]) -> f64 {
        if history.len() < 3 {
            return 0.2;
        }

        let vals: Vec<f64> = history.iter().map(|(_, v)| *v).collect();
        let mean: f64 = vals.iter().sum::<f64>() / vals.len() as f64;
        let variance: f64 =
            vals.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / vals.len() as f64;
        let std_dev = variance.sqrt();
        (std_dev * 0.5).clamp(0.05, 0.5)
    }
}
