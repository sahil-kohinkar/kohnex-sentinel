use criterion::{black_box, criterion_group, criterion_main, Criterion};
use kohnex_identity::{BehaviorSpaceEngine, FingerprintEngine, SimilarityEngine};
use kohnex_models::fingerprint::FingerprintInput;
use std::collections::HashMap;

fn bench_fingerprint(c: &mut Criterion) {
    let engine = FingerprintEngine::new();
    let input = FingerprintInput {
        ip_address: "192.168.1.100".into(),
        user_agent: Some("Mozilla/5.0 Chrome/120".into()),
        tls_fingerprint: None,
        accept_language: Some("en-US,en;q=0.9".into()),
        accept_encoding: Some("gzip, deflate, br".into()),
        sec_ch_ua: Some("\"Chromium\";v=\"120\"".into()),
        sec_ch_ua_platform: Some("\"Windows\"".into()),
        device_memory: None,
        hardware_concurrency: None,
    };
    c.bench_function("fingerprint_generate", |b| {
        b.iter(|| {
            let fp = engine.generate(black_box(&input));
            engine.hash_fingerprint(&fp)
        })
    });
}

fn bench_similarity(c: &mut Criterion) {
    let engine = SimilarityEngine::new();
    let v1 = vec![0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8];
    let v2 = vec![0.8, 0.7, 0.6, 0.5, 0.4, 0.3, 0.2, 0.1];

    let mut group = c.benchmark_group("similarity");
    group.bench_function("cosine_8d", |b| {
        b.iter(|| engine.cosine_similarity(&v1, &v2))
    });
    group.bench_function("overall", |b| {
        b.iter(|| engine.overall_similarity(&v1, &v2, &HashMap::new(), &HashMap::new()))
    });
    group.finish();
}

fn bench_behavior_vector(c: &mut Criterion) {
    let engine = BehaviorSpaceEngine::new();
    let input = FingerprintInput {
        ip_address: "192.168.1.100".into(),
        user_agent: Some("curl/7.68".into()),
        tls_fingerprint: None,
        accept_language: None,
        accept_encoding: None,
        sec_ch_ua: None,
        sec_ch_ua_platform: None,
        device_memory: None,
        hardware_concurrency: None,
    };
    let patterns: Vec<String> = vec![
        "POST /api/login".into(),
        "GET /api/data".into(),
        "POST /api/login".into(),
        "GET /api/logout".into(),
    ];
    let timing = vec![150.0, 200.0, 180.0, 300.0];
    c.bench_function("behavior_vector_4_patterns", |b| {
        b.iter(|| engine.build_vector(&input, &patterns, &timing))
    });
}

criterion_group!(
    benches,
    bench_fingerprint,
    bench_similarity,
    bench_behavior_vector
);
criterion_main!(benches);
