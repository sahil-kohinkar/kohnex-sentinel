use criterion::{criterion_group, criterion_main, Criterion};
use kohnex_temporal::montecarlo::SequentialMonteCarlo;
use kohnex_temporal::prediction::PredictionEngine;
use std::collections::HashMap;

fn bench_montecarlo(c: &mut Criterion) {
    let smc = SequentialMonteCarlo::with_params(500, 0.5);
    let mut initial = HashMap::new();
    initial.insert("risk".into(), 0.5);
    initial.insert("velocity".into(), 0.3);
    let particles = smc.initialize_particles(&initial);
    c.bench_function("montecarlo_estimate_500_particles", |b| {
        b.iter(|| smc.estimate(&particles))
    });
}

fn bench_prediction(c: &mut Criterion) {
    let engine = PredictionEngine::new();
    let behaviors: Vec<String> = (0..20)
        .map(|i| {
            if i < 8 {
                "recon".into()
            } else {
                "enumeration".into()
            }
        })
        .collect();
    c.bench_function("prediction_identify_stage_20_behaviors", |b| {
        b.iter(|| engine.identify_current_stage(&behaviors))
    });
}

criterion_group!(benches, bench_montecarlo, bench_prediction);
criterion_main!(benches);
