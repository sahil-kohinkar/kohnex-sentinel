use criterion::{criterion_group, criterion_main, Criterion};
use kohnex_probability::{
    BayesianEngine, ConfidenceScorer, InferenceEngine, MarkovChain, RiskEngine,
};

fn bench_bayes(c: &mut Criterion) {
    let engine = BayesianEngine::new();
    let mut group = c.benchmark_group("bayes");
    group.bench_function("posterior", |b| b.iter(|| engine.posterior(0.5, 0.8, 0.1)));
    group.bench_function("combine_independent_10", |b| {
        let probs = vec![0.9, 0.8, 0.7, 0.6, 0.5, 0.4, 0.3, 0.2, 0.1, 0.0];
        b.iter(|| engine.combine_independent(&probs))
    });
    group.finish();
}

fn bench_markov(c: &mut Criterion) {
    let mc = MarkovChain::new();
    let mut group = c.benchmark_group("markov");
    group.bench_function("next_state", |b| b.iter(|| mc.next_state("safe")));
    group.bench_function("steady_state_100", |b| b.iter(|| mc.steady_state(100)));
    group.finish();
}

fn bench_inference(c: &mut Criterion) {
    let engine = InferenceEngine::new();
    let mut group = c.benchmark_group("inference");
    group.bench_function("fuse_scores", |b| {
        b.iter(|| engine.fuse_scores(Some(0.9), Some(0.7), Some(0.5)))
    });
    group.bench_function("agreement_score_4", |b| {
        let scores = vec![0.9, 0.7, 0.5, 0.3];
        b.iter(|| engine.agreement_score(&scores))
    });
    group.finish();
}

fn bench_confidence(c: &mut Criterion) {
    let scorer = ConfidenceScorer::new();
    c.bench_function("confidence_score", |b| {
        b.iter(|| scorer.score(5, 0.95, 0.8, 0.9))
    });
}

fn bench_risk(c: &mut Criterion) {
    let engine = RiskEngine::new();
    c.bench_function("calculate_risk", |b| {
        b.iter(|| engine.calculate(0.9, 0.7, 0.5, 0.3))
    });
}

criterion_group!(
    benches,
    bench_bayes,
    bench_markov,
    bench_inference,
    bench_confidence,
    bench_risk
);
criterion_main!(benches);
