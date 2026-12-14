use criterion::{criterion_group, criterion_main, Criterion};
use tokio::runtime::Runtime;

use kohnex_habituation::engine::{DefaultHabituationEngine, HabituationEngine};
use kohnex_habituation::models::HabituationInput;

fn bench_evaluate_noise(c: &mut Criterion) {
    let rt = Runtime::new().unwrap();
    let engine = DefaultHabituationEngine::new();

    c.bench_function("habituation_evaluate_safe", |b| {
        b.iter(|| {
            rt.block_on(async {
                let input = HabituationInput {
                    pattern_hash: "bench_pattern".into(),
                    risk_score: 0.05,
                    event_count: 5000,
                };
                engine.evaluate_noise(input).await.unwrap();
            })
        })
    });

    c.bench_function("habituation_evaluate_high_risk", |b| {
        b.iter(|| {
            rt.block_on(async {
                let input = HabituationInput {
                    pattern_hash: "bench_high_risk".into(),
                    risk_score: 0.95,
                    event_count: 5000,
                };
                engine.evaluate_noise(input).await.unwrap();
            })
        })
    });
}

criterion_group!(benches, bench_evaluate_noise);
criterion_main!(benches);
