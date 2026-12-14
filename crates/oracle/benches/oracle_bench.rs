use chrono::Utc;
use criterion::{black_box, criterion_group, criterion_main, Criterion};
use kohnex_oracle::models::{DecisionAction, DecisionRequest, EvidenceRecord, LayerVote};
use kohnex_oracle::{EvidenceEngine, HoneybeeQuorum, OracleEngine, ResponseEngine};
use uuid::Uuid;

fn bench_oracle_decision(c: &mut Criterion) {
    let engine = OracleEngine::new();
    let request = DecisionRequest {
        entity_id: Uuid::new_v4(),
        identity_score: Some(0.9),
        graph_score: Some(0.7),
        temporal_score: Some(0.5),
        probability_score: Some(0.3),
        noise_score: None,
        threat_vector_confidence: None,
        association_strength: None,
        ioc_score: None,
    };
    c.bench_function("oracle_decision_mixed_scores", |b| {
        b.iter(|| engine.decide(black_box(request.clone())))
    });
}

fn bench_quorum(c: &mut Criterion) {
    let quorum = HoneybeeQuorum::new();
    let votes = vec![
        LayerVote {
            layer: "identity".into(),
            action: DecisionAction::Block,
            confidence: 0.9,
            score: 0.85,
            reasoning: "High identity risk".into(),
        },
        LayerVote {
            layer: "graph".into(),
            action: DecisionAction::Block,
            confidence: 0.7,
            score: 0.75,
            reasoning: "Connected to known attackers".into(),
        },
        LayerVote {
            layer: "temporal".into(),
            action: DecisionAction::Monitor,
            confidence: 0.5,
            score: 0.6,
            reasoning: "Slight trend up".into(),
        },
        LayerVote {
            layer: "probability".into(),
            action: DecisionAction::RateLimit,
            confidence: 0.65,
            score: 0.7,
            reasoning: "Moderate risk".into(),
        },
    ];
    c.bench_function("quorum_resolve_4_votes", |b| {
        b.iter(|| quorum.resolve(black_box(votes.clone())))
    });
}

fn bench_evidence(c: &mut Criterion) {
    let engine = EvidenceEngine::new();
    let records: Vec<EvidenceRecord> = vec![
        EvidenceRecord {
            id: Uuid::new_v4(),
            entity_id: Uuid::new_v4(),
            source_layer: "identity".into(),
            evidence_type: "fingerprint".into(),
            evidence_data: serde_json::json!({"hash": "abc"}),
            score: 0.9,
            timestamp: Utc::now(),
        },
        EvidenceRecord {
            id: Uuid::new_v4(),
            entity_id: Uuid::new_v4(),
            source_layer: "graph".into(),
            evidence_type: "centrality".into(),
            evidence_data: serde_json::json!({"score": 0.7}),
            score: 0.7,
            timestamp: Utc::now(),
        },
        EvidenceRecord {
            id: Uuid::new_v4(),
            entity_id: Uuid::new_v4(),
            source_layer: "temporal".into(),
            evidence_type: "prediction".into(),
            evidence_data: serde_json::json!({"next": "attack"}),
            score: 0.5,
            timestamp: Utc::now(),
        },
    ];
    let mut group = c.benchmark_group("evidence");
    group.bench_function("summarize_3_records", |b| {
        b.iter(|| engine.summarize(black_box(&records)))
    });
    group.bench_function("filter_by_min_score_0.6", |b| {
        b.iter(|| engine.filter_by_min_score(black_box(&records), black_box(0.6)))
    });
    group.finish();
}

fn bench_response(c: &mut Criterion) {
    let engine = ResponseEngine::new();
    let mut group = c.benchmark_group("response");
    group.bench_function("describe_action_block", |b| {
        b.iter(|| engine.describe_action(black_box(&DecisionAction::Block)))
    });
    group.bench_function("suggested_ttl_block", |b| {
        b.iter(|| engine.suggested_ttl_secs(black_box(&DecisionAction::Block)))
    });
    group.bench_function("requires_immediate_block", |b| {
        b.iter(|| engine.requires_immediate_action(black_box(&DecisionAction::Block)))
    });
    group.finish();
}

criterion_group!(
    benches,
    bench_oracle_decision,
    bench_quorum,
    bench_evidence,
    bench_response
);
criterion_main!(benches);
