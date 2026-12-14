use criterion::{criterion_group, criterion_main, Criterion};

use kohnex_associative_memory::engine::DefaultAssociativeMemoryEngine;

fn bench_query(c: &mut Criterion) {
    let query_events = vec![
        "new_device".into(),
        "api_enumeration".into(),
        "rate_spike".into(),
        "credential_attempt".into(),
    ];
    let stored = serde_json::json!({
        "events": ["new_device", "api_enumeration", "rate_spike", "credential_attempt", "admin_access"]
    });

    c.bench_function("associative_memory_query_exact", |b| {
        b.iter(|| {
            DefaultAssociativeMemoryEngine::compute_association(
                &query_events,
                &stored,
                50,
            );
        })
    });

    let partial_query = vec!["new_device".into(), "unknown_event".into()];

    c.bench_function("associative_memory_query_partial", |b| {
        b.iter(|| {
            DefaultAssociativeMemoryEngine::compute_association(
                &partial_query,
                &stored,
                1,
            );
        })
    });
}

criterion_group!(benches, bench_query);
criterion_main!(benches);
