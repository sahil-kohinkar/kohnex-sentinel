use criterion::{criterion_group, criterion_main, Criterion};
use tokio::runtime::Runtime;
use uuid::Uuid;

use kohnex_threat_vector::engine::{DefaultThreatVectorEngine, ThreatVectorEngine};

fn bench_predict(c: &mut Criterion) {
    let rt = Runtime::new().unwrap();
    let engine = DefaultThreatVectorEngine::new();

    let mut nodes = Vec::new();
    for _ in 0..100 {
        nodes.push(Uuid::new_v4());
    }
    let mut edges = Vec::new();
    for i in 0..99 {
        edges.push((nodes[i], nodes[i + 1], 0.8));
    }
    for _ in 0..50 {
        let a = nodes[rand::random::<usize>() % 100];
        let b = nodes[rand::random::<usize>() % 100];
        if a != b {
            edges.push((a, b, 0.5));
        }
    }

    c.bench_function("threat_vector_predict_linear_100", |b| {
        b.iter(|| {
            rt.block_on(async { engine.predict(nodes[0], 10, &edges).await.unwrap() });
        })
    });
}

criterion_group!(benches, bench_predict);
criterion_main!(benches);
