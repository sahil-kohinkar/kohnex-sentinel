use criterion::{black_box, criterion_group, criterion_main, Criterion};
use kohnex_graph::{DijkstraEngine, PageRankEngine, CentralityEngine};
use kohnex_graph::models::{EntityGraph, GraphNode, GraphEdge, NodeType};
use uuid::Uuid;

fn build_large_graph(size: usize) -> EntityGraph {
    let mut graph = EntityGraph::new();
    let ids: Vec<Uuid> = (0..size).map(|_| Uuid::new_v4()).collect();
    for &id in &ids {
        graph.add_node(GraphNode {
            id,
            node_type: NodeType::Ip,
            external_id: format!("node_{id}"),
            label: format!("Node {id}"),
            risk_score: 0.6,
            properties: serde_json::json!({}),
        });
    }
    for i in 1..ids.len() {
        graph.add_edge(GraphEdge {
            id: Uuid::new_v4(),
            source_id: ids[i - 1],
            target_id: ids[i],
            relationship: "connected".into(),
            weight: 0.5,
            metadata: serde_json::json!({}),
        });
    }
    graph
}

fn bench_dijkstra(c: &mut Criterion) {
    let engine = DijkstraEngine::new();
    let graph = build_large_graph(100);
    let from = graph.nodes[0].id;
    c.bench_function("dijkstra_100_nodes", |b| {
        b.iter(|| engine.find_attack_paths(black_box(&graph), from, 5))
    });
}

fn bench_pagerank(c: &mut Criterion) {
    let engine = PageRankEngine::new();
    let graph = build_large_graph(50);
    c.bench_function("pagerank_50_nodes", |b| {
        b.iter(|| engine.compute(black_box(&graph)))
    });
}

fn bench_centrality(c: &mut Criterion) {
    let engine = CentralityEngine::new();
    let graph = build_large_graph(50);
    c.bench_function("centrality_degree_50_nodes", |b| {
        b.iter(|| engine.degree_centrality(black_box(&graph)))
    });
}

criterion_group!(benches, bench_dijkstra, bench_pagerank, bench_centrality);
criterion_main!(benches);
