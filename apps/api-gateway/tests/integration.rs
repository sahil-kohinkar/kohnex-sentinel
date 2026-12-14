use kohnex_associative_memory::{
    models::{LearnPatternRequest, QueryPatternRequest},
    AssociativeMemoryAnalyzer,
};
use kohnex_common::AppConfig;
use kohnex_graph::GraphAnalyzer;
use kohnex_habituation::{
    models::{HabituationInput, RegisterPatternRequest},
    HabituationAnalyzer,
};
use kohnex_identity::{models::IdentityAnalysisRequest, IdentityAnalyzer};
use kohnex_messaging::NatsPublisher;
use kohnex_oracle::{models::DecisionRequest, OracleAnalyzer};
use kohnex_probability::{models::ProbabilityAnalysisRequest, ProbabilisticAnalyzer};
use kohnex_storage::postgres;
use kohnex_storage::repository::*;
use kohnex_temporal::TemporalAnalyzer;
use kohnex_threat_vector::{models::VectorPredictRequest, ThreatVectorAnalyzer};

fn should_run() -> Option<String> {
    let enabled = std::env::var("KOHNEX_INTEGRATION_TEST").ok()?;
    if enabled != "1" {
        return None;
    }
    let url = std::env::var("KOHNEX_TEST_DATABASE_URL")
        .or_else(|_| {
            let cfg = AppConfig::from_env();
            Ok::<String, std::env::VarError>(cfg.database_url)
        })
        .ok()?;
    Some(url)
}

#[tokio::test]
async fn test_full_pipeline_identity_to_decision() {
    let db_url = match should_run() {
        Some(url) => url,
        None => {
            eprintln!("SKIP: set KOHNEX_INTEGRATION_TEST=1 and KOHNEX_TEST_DATABASE_URL to run");
            return;
        }
    };

    let pool = postgres::create_pool(&db_url, 5)
        .await
        .expect("Failed to connect to test database");

    let migrations_path =
        std::env::var("MIGRATIONS_PATH").unwrap_or_else(|_| "infra/postgres/migrations".into());
    let _ = postgres::run_migrations(&pool, &migrations_path).await;

    let entity_repo = EntityRepository::new(pool.clone());
    let dna_repo = ThreatDnaRepository::new(pool.clone());
    let campaign_repo = CampaignRepository::new(pool.clone());
    let temporal_repo = TemporalRepository::new(pool.clone());

    let entity = entity_repo
        .create(&kohnex_models::CreateEntity {
            ip_address: "192.168.1.100".into(),
            user_agent: Some("Mozilla/5.0".into()),
            request_pattern_hash: None,
            device_fingerprint: None,
            metadata: None,
        })
        .await
        .expect("Create entity");

    for i in 0..3 {
        let _ = dna_repo
            .create(&kohnex_models::CreateThreatDna {
                entity_id: entity.id,
                fingerprint_hash: format!("fp_{i}"),
                behavior_hash: format!("bv_{i}"),
                request_pattern_hash: Some(format!("rp_{i}")),
                tls_fingerprint: Some("tls1".into()),
                ja3_hash: Some("ja3:abc".into()),
                headers_hash: Some("hh1".into()),
                timing_signature: Some(vec![150.0, 200.0]),
            })
            .await;
    }

    // Phase 1: Identity
    let mut identity_analyzer = IdentityAnalyzer::new(
        entity_repo.clone(),
        dna_repo.clone(),
        campaign_repo.clone(),
        None::<NatsPublisher>,
    );
    let identity_result = identity_analyzer
        .analyze(IdentityAnalysisRequest {
            ip_address: "192.168.1.100".into(),
            user_agent: Some("Mozilla/5.0".into()),
            tls_fingerprint: None,
            ja3_hash: None,
            accept_language: None,
            accept_encoding: None,
            sec_ch_ua: None,
            sec_ch_ua_platform: None,
            request_path: Some("/api/login".into()),
            request_method: Some("POST".into()),
            headers: None,
        })
        .await
        .expect("Identity analysis");
    assert!(!identity_result.entity_id.is_empty());
    eprintln!("Phase 1: identity_score={}", identity_result.identity_score);

    // Phase 2: Graph
    let graph_analyzer = GraphAnalyzer::new(
        entity_repo.clone(),
        dna_repo.clone(),
        campaign_repo.clone(),
        None::<NatsPublisher>,
    );
    let graph_result = graph_analyzer
        .analyze(kohnex_graph::models::GraphBuildRequest {
            entity_id: Some(entity.id),
            session_id: None,
            campaign_id: None,
            depth: Some(3),
        })
        .await
        .expect("Graph analysis");
    eprintln!("Phase 2: graph_score={}", graph_result.graph_score);

    // Seed risk history for temporal
    for i in 0..10 {
        let _ = temporal_repo
            .save_risk_history(
                entity.id,
                0.3 + (i as f64 * 0.05),
                0.5,
                &serde_json::json!({"source": "test"}),
            )
            .await;
    }

    // Phase 3: Temporal
    let temporal_analyzer = TemporalAnalyzer::new(
        entity_repo.clone(),
        dna_repo.clone(),
        campaign_repo.clone(),
        None::<NatsPublisher>,
    );
    let temporal_result = temporal_analyzer
        .analyze(kohnex_temporal::models::TemporalAnalysisRequest {
            entity_id: entity.id,
            lookback_hours: Some(24.0),
            forecast_horizon_hours: Some(48.0),
        })
        .await
        .expect("Temporal analysis");
    eprintln!(
        "Phase 3: temporal_score={}, predicted={}",
        temporal_result.temporal_score, temporal_result.prediction.next_attack
    );

    // Phase 4: Probability
    let probability_analyzer = ProbabilisticAnalyzer::new(
        entity_repo.clone(),
        dna_repo.clone(),
        temporal_repo.clone(),
        None::<NatsPublisher>,
    );
    let prob_result = probability_analyzer
        .analyze(ProbabilityAnalysisRequest {
            entity_id: entity.id,
            lookback_hours: Some(24.0),
        })
        .await
        .expect("Probability analysis");
    eprintln!(
        "Phase 4: risk_score={}, recommendation={}",
        prob_result.risk_assessment.risk_score, prob_result.risk_assessment.recommendation
    );

    // Phase 5: Oracle
    let oracle_analyzer =
        OracleAnalyzer::new(entity_repo, dna_repo, temporal_repo, None::<NatsPublisher>);
    let decision_result = oracle_analyzer
        .generate_decision(DecisionRequest {
            entity_id: entity.id,
            identity_score: Some(identity_result.identity_score),
            graph_score: Some(graph_result.graph_score),
            temporal_score: Some(temporal_result.temporal_score),
            probability_score: Some(prob_result.risk_assessment.risk_score),
            noise_score: None,
            threat_vector_confidence: None,
            association_strength: None,
            ioc_score: None,
        })
        .await
        .expect("Oracle decision");
    assert!(!decision_result.reason.is_empty());
    eprintln!(
        "Phase 5: decision={}, confidence={}",
        decision_result.decision.as_str(),
        decision_result.confidence
    );

    eprintln!(
        "\n=== FULL PIPELINE PASSED ===\n\
         Identity: {:.3}\n\
         Graph:    {:.3}\n\
         Temporal: {:.3}\n\
         Risk:     {:.3}\n\
         Decision: {} (conf: {:.3})",
        identity_result.identity_score,
        graph_result.graph_score,
        temporal_result.temporal_score,
        prob_result.risk_assessment.risk_score,
        decision_result.decision.as_str(),
        decision_result.confidence,
    );
}

#[tokio::test]
async fn test_pipeline_with_default_server() {
    let db_url = match should_run() {
        Some(url) => url,
        None => {
            eprintln!("SKIP: set KOHNEX_INTEGRATION_TEST=1 to run");
            return;
        }
    };

    let pool = postgres::create_pool(&db_url, 5)
        .await
        .expect("Failed to connect");

    let migrations_path =
        std::env::var("MIGRATIONS_PATH").unwrap_or_else(|_| "infra/postgres/migrations".into());
    let _ = postgres::run_migrations(&pool, &migrations_path).await;

    let entity_repo = EntityRepository::new(pool.clone());
    let dna_repo = ThreatDnaRepository::new(pool.clone());
    let campaign_repo = CampaignRepository::new(pool.clone());
    let temporal_repo = TemporalRepository::new(pool.clone());

    let entity = entity_repo
        .create(&kohnex_models::CreateEntity {
            ip_address: "10.0.0.50".into(),
            user_agent: Some("curl/7.68".into()),
            request_pattern_hash: None,
            device_fingerprint: None,
            metadata: None,
        })
        .await
        .expect("Create entity");

    let _ = dna_repo
        .create(&kohnex_models::CreateThreatDna {
            entity_id: entity.id,
            fingerprint_hash: "fp_test".into(),
            behavior_hash: "bv_test".into(),
            request_pattern_hash: Some("rp_test".into()),
            tls_fingerprint: None,
            ja3_hash: None,
            headers_hash: None,
            timing_signature: None,
        })
        .await;

    for i in 0..5 {
        let _ = temporal_repo
            .save_risk_history(
                entity.id,
                0.4 + (i as f64 * 0.1),
                0.6,
                &serde_json::json!({"step": i}),
            )
            .await;
    }

    let mut identity = IdentityAnalyzer::new(
        entity_repo.clone(),
        dna_repo.clone(),
        campaign_repo.clone(),
        None::<NatsPublisher>,
    );
    let graph = GraphAnalyzer::new(
        entity_repo.clone(),
        dna_repo.clone(),
        campaign_repo.clone(),
        None::<NatsPublisher>,
    );
    let temporal = TemporalAnalyzer::new(
        entity_repo.clone(),
        dna_repo.clone(),
        campaign_repo.clone(),
        None::<NatsPublisher>,
    );
    let probability = ProbabilisticAnalyzer::new(
        entity_repo.clone(),
        dna_repo.clone(),
        temporal_repo.clone(),
        None::<NatsPublisher>,
    );
    let oracle = OracleAnalyzer::new(entity_repo, dna_repo, temporal_repo, None::<NatsPublisher>);

    let identity_r = identity
        .analyze(IdentityAnalysisRequest {
            ip_address: "10.0.0.50".into(),
            user_agent: Some("curl/7.68".into()),
            tls_fingerprint: None,
            ja3_hash: None,
            accept_language: None,
            accept_encoding: None,
            sec_ch_ua: None,
            sec_ch_ua_platform: None,
            request_path: None,
            request_method: None,
            headers: None,
        })
        .await
        .expect("Identity");

    let graph_r = graph
        .analyze(kohnex_graph::models::GraphBuildRequest {
            entity_id: Some(entity.id),
            session_id: None,
            campaign_id: None,
            depth: Some(3),
        })
        .await
        .expect("Graph");

    let temporal_r = temporal
        .analyze(kohnex_temporal::models::TemporalAnalysisRequest {
            entity_id: entity.id,
            lookback_hours: Some(24.0),
            forecast_horizon_hours: Some(48.0),
        })
        .await
        .expect("Temporal");

    let prob_r = probability
        .analyze(ProbabilityAnalysisRequest {
            entity_id: entity.id,
            lookback_hours: Some(24.0),
        })
        .await
        .expect("Probability");

    let decision = oracle
        .generate_decision(DecisionRequest {
            entity_id: entity.id,
            identity_score: Some(identity_r.identity_score),
            graph_score: Some(graph_r.graph_score),
            temporal_score: Some(temporal_r.temporal_score),
            probability_score: Some(prob_r.risk_assessment.risk_score),
            noise_score: None,
            threat_vector_confidence: None,
            association_strength: None,
            ioc_score: None,
        })
        .await
        .expect("Decision");

    assert!(decision.evidence_count > 0);
    eprintln!(
        "Pipeline: id={:.3} gr={:.3} tm={:.3} pr={:.3} -> {}",
        identity_r.identity_score,
        graph_r.graph_score,
        temporal_r.temporal_score,
        prob_r.risk_assessment.risk_score,
        decision.decision.as_str(),
    );
}

#[tokio::test]
async fn test_habituation_integration() {
    let db_url = match should_run() {
        Some(url) => url,
        None => return,
    };
    let pool = postgres::create_pool(&db_url, 5)
        .await
        .expect("Failed to connect");
    let migrations_path =
        std::env::var("MIGRATIONS_PATH").unwrap_or_else(|_| "infra/postgres/migrations".into());
    let _ = postgres::run_migrations(&pool, &migrations_path).await;

    let repo = HabituationRepository::new(pool);
    let analyzer = HabituationAnalyzer::new(repo);

    let eval = analyzer
        .evaluate(HabituationInput {
            pattern_hash: "int_hab_eval".into(),
            risk_score: 0.1,
            event_count: 500,
        })
        .await
        .expect("Habituation evaluate");
    assert!(eval.noise_score > 0.0);
    eprintln!(
        "Habituation evaluate: noise={:.3} suppress={} conf={:.3}",
        eval.noise_score, eval.suppress, eval.confidence
    );

    let reg = analyzer
        .register(RegisterPatternRequest {
            pattern_hash: "int_hab_reg".into(),
            risk_score: 0.2,
        })
        .await
        .expect("Habituation register");
    assert_eq!(reg.status, "stored");

    let stats = analyzer.get_stats("int_hab_eval").await.expect("Get stats");
    assert!(stats.occurrence_count > 0);
    assert!(stats.suppression_score >= 0.0);

    eprintln!(
        "Habituation stats: count={} score={:.3} conf={:.3}",
        stats.occurrence_count, stats.suppression_score, stats.confidence
    );
}

#[tokio::test]
async fn test_threat_vector_integration() {
    let db_url = match should_run() {
        Some(url) => url,
        None => return,
    };
    let pool = postgres::create_pool(&db_url, 5)
        .await
        .expect("Failed to connect");
    let migrations_path =
        std::env::var("MIGRATIONS_PATH").unwrap_or_else(|_| "infra/postgres/migrations".into());
    let _ = postgres::run_migrations(&pool, &migrations_path).await;

    let repo = ThreatVectorRepository::new(pool);
    let analyzer = ThreatVectorAnalyzer::new(repo);

    let node_a = uuid::Uuid::new_v4();
    let node_b = uuid::Uuid::new_v4();
    let node_c = uuid::Uuid::new_v4();

    let _ = analyzer
        .repo
        .upsert_node(node_a, "recon", 0.7, &serde_json::json!({}))
        .await;
    let _ = analyzer
        .repo
        .upsert_node(node_b, "login", 0.8, &serde_json::json!({}))
        .await;
    let _ = analyzer
        .repo
        .upsert_node(node_c, "admin", 0.9, &serde_json::json!({}))
        .await;
    let _ = analyzer
        .repo
        .upsert_edge(uuid::Uuid::new_v4(), node_a, node_b, 0.85)
        .await;
    let _ = analyzer
        .repo
        .upsert_edge(uuid::Uuid::new_v4(), node_b, node_c, 0.75)
        .await;

    let pred = analyzer
        .predict(VectorPredictRequest {
            current_node: node_a,
            depth: 5,
        })
        .await
        .expect("Vector predict");
    assert!(pred.confidence > 0.0);
    eprintln!(
        "Vector predict: target={} conf={:.3} len={}",
        pred.predicted_target, pred.confidence, pred.path_length
    );

    let path = analyzer.get_path(node_a).await.expect("Get path");
    assert!(!path.nodes.is_empty());
    eprintln!("Vector path: {:?}", path.nodes);

    let neighbors = analyzer.get_neighbors(node_b).await.expect("Get neighbors");
    assert!(!neighbors.neighbors.is_empty());
    eprintln!(
        "Vector neighbors of B: {:?}",
        neighbors
            .neighbors
            .iter()
            .map(|n| (n.node, n.weight))
            .collect::<Vec<_>>()
    );
}

#[tokio::test]
async fn test_associative_memory_integration() {
    let db_url = match should_run() {
        Some(url) => url,
        None => return,
    };
    let pool = postgres::create_pool(&db_url, 5)
        .await
        .expect("Failed to connect");
    let migrations_path =
        std::env::var("MIGRATIONS_PATH").unwrap_or_else(|_| "infra/postgres/migrations".into());
    let _ = postgres::run_migrations(&pool, &migrations_path).await;

    let repo = AssociationRepository::new(pool);
    let analyzer = AssociativeMemoryAnalyzer::new(repo);

    let learn = analyzer
        .learn(LearnPatternRequest {
            attack_type: "credential_stuffing".into(),
            event_sequence: vec![
                "new_device".into(),
                "api_enumeration".into(),
                "rate_spike".into(),
            ],
        })
        .await
        .expect("Learn pattern");
    assert_eq!(learn.status, "learned");
    eprintln!("Memory learn: pattern_id={}", learn.pattern_id);

    let query = analyzer
        .query(QueryPatternRequest {
            event_sequence: vec!["new_device".into(), "api_enumeration".into()],
        })
        .await
        .expect("Query pattern");
    eprintln!(
        "Memory query: attack={} strength={:.3} conf={:.3}",
        query.attack_type, query.association_strength, query.confidence
    );
    assert_eq!(query.attack_type, "credential_stuffing");
    assert!(query.association_strength > 0.0);

    let stats = analyzer
        .get_stats(learn.pattern_id)
        .await
        .expect("Get stats");
    assert!(stats.frequency > 0);
    eprintln!(
        "Memory stats: freq={} strength={:.3} conf={:.3}",
        stats.frequency, stats.association_strength, stats.confidence
    );
}

#[tokio::test]
async fn test_extended_pipeline_with_enhancements() {
    let db_url = match should_run() {
        Some(url) => url,
        None => return,
    };
    let pool = postgres::create_pool(&db_url, 5)
        .await
        .expect("Failed to connect");
    let migrations_path =
        std::env::var("MIGRATIONS_PATH").unwrap_or_else(|_| "infra/postgres/migrations".into());
    let _ = postgres::run_migrations(&pool, &migrations_path).await;

    let entity_repo = EntityRepository::new(pool.clone());
    let dna_repo = ThreatDnaRepository::new(pool.clone());
    let campaign_repo = CampaignRepository::new(pool.clone());
    let temporal_repo = TemporalRepository::new(pool.clone());
    let habituation_repo = HabituationRepository::new(pool.clone());
    let vector_repo = ThreatVectorRepository::new(pool.clone());
    let association_repo = AssociationRepository::new(pool.clone());

    // Create entity + DNA
    let entity = entity_repo
        .create(&kohnex_models::CreateEntity {
            ip_address: "10.0.0.99".into(),
            user_agent: Some("attack-sim".into()),
            request_pattern_hash: None,
            device_fingerprint: None,
            metadata: None,
        })
        .await
        .expect("Create entity");
    let _ = dna_repo
        .create(&kohnex_models::CreateThreatDna {
            entity_id: entity.id,
            fingerprint_hash: "fp_ep".into(),
            behavior_hash: "bv_ep".into(),
            request_pattern_hash: Some("rp_ep".into()),
            tls_fingerprint: None,
            ja3_hash: None,
            headers_hash: None,
            timing_signature: None,
        })
        .await;

    // Phase 1: Identity
    let mut identity = IdentityAnalyzer::new(
        entity_repo.clone(),
        dna_repo.clone(),
        campaign_repo.clone(),
        None::<NatsPublisher>,
    );
    let identity_r = identity
        .analyze(IdentityAnalysisRequest {
            ip_address: "10.0.0.99".into(),
            user_agent: Some("attack-sim".into()),
            tls_fingerprint: None,
            ja3_hash: None,
            accept_language: None,
            accept_encoding: None,
            sec_ch_ua: None,
            sec_ch_ua_platform: None,
            request_path: Some("/api/admin".into()),
            request_method: Some("POST".into()),
            headers: None,
        })
        .await
        .expect("Identity");
    eprintln!("Phase 1: identity_score={:.3}", identity_r.identity_score);

    // Phase 2: Graph + Threat Vector
    let graph = GraphAnalyzer::new(
        entity_repo.clone(),
        dna_repo.clone(),
        campaign_repo.clone(),
        None::<NatsPublisher>,
    );
    let graph_r = graph
        .analyze(kohnex_graph::models::GraphBuildRequest {
            entity_id: Some(entity.id),
            session_id: None,
            campaign_id: None,
            depth: Some(3),
        })
        .await
        .expect("Graph");
    eprintln!("Phase 2: graph_score={:.3}", graph_r.graph_score);

    // Seed threat nodes for vector prediction
    let node_a = entity.id;
    let node_b = uuid::Uuid::new_v4();
    let _ = vector_repo
        .upsert_node(
            node_a,
            "entity",
            identity_r.identity_score,
            &serde_json::json!({}),
        )
        .await;
    let _ = vector_repo
        .upsert_node(node_b, "target", 0.9, &serde_json::json!({}))
        .await;
    let _ = vector_repo
        .upsert_edge(uuid::Uuid::new_v4(), node_a, node_b, 0.8)
        .await;

    let vector = ThreatVectorAnalyzer::new(vector_repo);
    let vector_r = vector
        .predict(VectorPredictRequest {
            current_node: node_a,
            depth: 5,
        })
        .await
        .expect("Vector");
    eprintln!(
        "Phase 2b: vector_target={} conf={:.3}",
        vector_r.predicted_target, vector_r.confidence
    );

    // Phase 3: Temporal + Associative Memory
    for i in 0..8 {
        let _ = temporal_repo
            .save_risk_history(
                entity.id,
                0.3 + (i as f64 * 0.08),
                0.5,
                &serde_json::json!({"step": i}),
            )
            .await;
    }
    let temporal = TemporalAnalyzer::new(
        entity_repo.clone(),
        dna_repo.clone(),
        campaign_repo.clone(),
        None::<NatsPublisher>,
    );
    let temporal_r = temporal
        .analyze(kohnex_temporal::models::TemporalAnalysisRequest {
            entity_id: entity.id,
            lookback_hours: Some(24.0),
            forecast_horizon_hours: Some(48.0),
        })
        .await
        .expect("Temporal");
    eprintln!("Phase 3: temporal_score={:.3}", temporal_r.temporal_score);

    // Learn attack pattern
    let memory = AssociativeMemoryAnalyzer::new(association_repo);
    let _ = memory
        .learn(LearnPatternRequest {
            attack_type: "privilege_escalation".into(),
            event_sequence: vec![
                "recon".into(),
                "api_enumeration".into(),
                "admin_access".into(),
            ],
        })
        .await;
    let memory_r = memory
        .query(QueryPatternRequest {
            event_sequence: vec!["recon".into(), "api_enumeration".into()],
        })
        .await
        .expect("Memory query");
    eprintln!(
        "Phase 3b: memory_attack={} strength={:.3}",
        memory_r.attack_type, memory_r.association_strength
    );

    // Phase 4: Probability + Habituation
    let probability = ProbabilisticAnalyzer::new(
        entity_repo.clone(),
        dna_repo.clone(),
        temporal_repo.clone(),
        None::<NatsPublisher>,
    );
    let prob_r = probability
        .analyze(kohnex_probability::models::ProbabilityAnalysisRequest {
            entity_id: entity.id,
            lookback_hours: Some(24.0),
        })
        .await
        .expect("Probability");
    eprintln!(
        "Phase 4: risk_score={:.3}",
        prob_r.risk_assessment.risk_score
    );

    // Evaluate habituation
    let habituation = HabituationAnalyzer::new(habituation_repo);
    let hab_r = habituation
        .evaluate(HabituationInput {
            pattern_hash: format!("pipeline_{}", entity.id),
            risk_score: prob_r.risk_assessment.risk_score,
            event_count: 100,
        })
        .await
        .expect("Habituation");
    eprintln!(
        "Phase 4b: noise_score={:.3} suppress={}",
        hab_r.noise_score, hab_r.suppress
    );

    // Phase 5: Oracle
    let oracle = OracleAnalyzer::new(entity_repo, dna_repo, temporal_repo, None::<NatsPublisher>);
    let decision = oracle
        .generate_decision(DecisionRequest {
            entity_id: entity.id,
            identity_score: Some(identity_r.identity_score),
            graph_score: Some(graph_r.graph_score),
            temporal_score: Some(temporal_r.temporal_score),
            probability_score: Some(prob_r.risk_assessment.risk_score),
            noise_score: Some(hab_r.noise_score),
            threat_vector_confidence: Some(vector_r.confidence),
            association_strength: Some(memory_r.association_strength),
            ioc_score: None,
        })
        .await
        .expect("Decision");
    assert!(!decision.reason.is_empty());
    assert!(
        decision.quorum_summary.votes.len() >= 7,
        "Should have 7+ layer votes with VX-EP1"
    );
    eprintln!(
        "Phase 5: decision={} conf={:.3}\n\
         votes={} noise={:.3} vector_conf={:.3} memory_strength={:.3}",
        decision.decision.as_str(),
        decision.confidence,
        decision.quorum_summary.votes.len(),
        hab_r.noise_score,
        vector_r.confidence,
        memory_r.association_strength,
    );
    eprintln!("\n=== EXTENDED PIPELINE (Identity→Graph→Vector→Temporal→Memory→Probability→Habituation→Oracle) PASSED ===");
}

#[tokio::test]
async fn simulation_credential_stuffing() {
    let db_url = match should_run() {
        Some(url) => url,
        None => return,
    };
    let pool = postgres::create_pool(&db_url, 5)
        .await
        .expect("Failed to connect");
    let migrations_path =
        std::env::var("MIGRATIONS_PATH").unwrap_or_else(|_| "infra/postgres/migrations".into());
    let _ = postgres::run_migrations(&pool, &migrations_path).await;

    let entity_repo = EntityRepository::new(pool.clone());
    let dna_repo = ThreatDnaRepository::new(pool.clone());
    let temporal_repo = TemporalRepository::new(pool.clone());
    let vector_repo = ThreatVectorRepository::new(pool.clone());
    let association_repo = AssociationRepository::new(pool.clone());

    let entity = entity_repo
        .create(&kohnex_models::CreateEntity {
            ip_address: "192.168.50.10".into(),
            user_agent: Some("python-requests/2.31".into()),
            request_pattern_hash: None,
            device_fingerprint: None,
            metadata: None,
        })
        .await
        .expect("Create entity");

    for i in 0..5 {
        let _ = dna_repo
            .create(&kohnex_models::CreateThreatDna {
                entity_id: entity.id,
                fingerprint_hash: format!("cred_fp_{i}"),
                behavior_hash: format!("cred_bv_{i}"),
                request_pattern_hash: Some("login_attempt".into()),
                tls_fingerprint: None,
                ja3_hash: None,
                headers_hash: Some("automated_tool".into()),
                timing_signature: Some(vec![50.0 + (i as f64 * 5.0)]),
            })
            .await;
    }

    // Build threat vector graph: recon → login_portal → admin_console
    let login_node = uuid::Uuid::new_v4();
    let admin_node = uuid::Uuid::new_v4();
    let _ = vector_repo
        .upsert_node(
            entity.id,
            "source",
            0.85,
            &serde_json::json!({"entity_type": "credential_stuffing"}),
        )
        .await;
    let _ = vector_repo
        .upsert_node(
            login_node,
            "login_portal",
            0.8,
            &serde_json::json!({"path": "/api/login"}),
        )
        .await;
    let _ = vector_repo
        .upsert_node(
            admin_node,
            "admin_console",
            0.95,
            &serde_json::json!({"path": "/api/admin"}),
        )
        .await;
    let _ = vector_repo
        .upsert_edge(uuid::Uuid::new_v4(), entity.id, login_node, 0.9)
        .await;
    let _ = vector_repo
        .upsert_edge(uuid::Uuid::new_v4(), login_node, admin_node, 0.85)
        .await;

    // Threat vector should predict path to admin
    let vector = ThreatVectorAnalyzer::new(vector_repo);
    let vector_r = vector
        .predict(VectorPredictRequest {
            current_node: entity.id,
            depth: 5,
        })
        .await
        .expect("Vector predict");
    eprintln!(
        "Credential Stuffing: vector_target={} conf={:.3}",
        vector_r.predicted_target, vector_r.confidence
    );
    assert!(
        vector_r.confidence > 0.0,
        "Threat vector should detect movement"
    );

    // Learn the attack pattern
    let memory = AssociativeMemoryAnalyzer::new(association_repo);
    let learn_r = memory
        .learn(LearnPatternRequest {
            attack_type: "credential_stuffing".into(),
            event_sequence: vec![
                "new_device".into(),
                "automated_login".into(),
                "rate_increase".into(),
                "admin_access_attempt".into(),
            ],
        })
        .await
        .expect("Learn pattern");
    assert_eq!(learn_r.status, "learned");
    eprintln!(
        "Credential Stuffing: pattern learned id={}",
        learn_r.pattern_id
    );

    let query_r = memory
        .query(QueryPatternRequest {
            event_sequence: vec![
                "new_device".into(),
                "automated_login".into(),
                "rate_increase".into(),
            ],
        })
        .await
        .expect("Query pattern");
    eprintln!(
        "Credential Stuffing: memory_match={} strength={:.3}",
        query_r.attack_type, query_r.association_strength
    );
    assert_eq!(
        query_r.attack_type, "credential_stuffing",
        "Should recognize credential stuffing pattern"
    );

    // Seed risk history to trigger oracle block
    for i in 0..10 {
        let _ = temporal_repo
            .save_risk_history(
                entity.id,
                0.7 + (i as f64 * 0.03),
                0.8,
                &serde_json::json!({"type": "credential_stuffing"}),
            )
            .await;
    }

    let probability = ProbabilisticAnalyzer::new(
        entity_repo.clone(),
        dna_repo.clone(),
        temporal_repo.clone(),
        None::<NatsPublisher>,
    );
    let prob_r = probability
        .analyze(kohnex_probability::models::ProbabilityAnalysisRequest {
            entity_id: entity.id,
            lookback_hours: Some(1.0),
        })
        .await
        .expect("Probability");

    let oracle = OracleAnalyzer::new(entity_repo, dna_repo, temporal_repo, None::<NatsPublisher>);
    let decision = oracle
        .generate_decision(DecisionRequest {
            entity_id: entity.id,
            identity_score: Some(0.8),
            graph_score: Some(0.7),
            temporal_score: Some(0.85),
            probability_score: Some(prob_r.risk_assessment.risk_score),
            noise_score: None,
            threat_vector_confidence: Some(vector_r.confidence),
            association_strength: Some(query_r.association_strength),
            ioc_score: None,
        })
        .await
        .expect("Oracle decision");

    eprintln!(
        "Credential Stuffing: decision={} conf={:.3}",
        decision.decision.as_str(),
        decision.confidence
    );
    eprintln!("=== CREDENTIAL STUFFING SIMULATION PASSED ===");
}

#[tokio::test]
async fn simulation_api_enumeration() {
    let db_url = match should_run() {
        Some(url) => url,
        None => return,
    };
    let pool = postgres::create_pool(&db_url, 5)
        .await
        .expect("Failed to connect");
    let migrations_path =
        std::env::var("MIGRATIONS_PATH").unwrap_or_else(|_| "infra/postgres/migrations".into());
    let _ = postgres::run_migrations(&pool, &migrations_path).await;

    let entity_repo = EntityRepository::new(pool.clone());
    let dna_repo = ThreatDnaRepository::new(pool.clone());
    let campaign_repo = CampaignRepository::new(pool.clone());
    let vector_repo = ThreatVectorRepository::new(pool.clone());

    let entity = entity_repo
        .create(&kohnex_models::CreateEntity {
            ip_address: "10.0.1.200".into(),
            user_agent: Some("Go-http-client/2.0".into()),
            request_pattern_hash: None,
            device_fingerprint: None,
            metadata: None,
        })
        .await
        .expect("Create entity");

    for i in 0..8 {
        let _ = dna_repo
            .create(&kohnex_models::CreateThreatDna {
                entity_id: entity.id,
                fingerprint_hash: format!("enum_fp_{i}"),
                behavior_hash: format!("enum_bv_{i}"),
                request_pattern_hash: Some(format!("endpoint_{i}")),
                tls_fingerprint: None,
                ja3_hash: None,
                headers_hash: Some("enumeration_tool".into()),
                timing_signature: Some(vec![10.0, 15.0, 20.0]),
            })
            .await;
    }

    // Build graph of discovered endpoints
    let mut endpoint_nodes = Vec::new();
    for i in 0..5 {
        let nid = uuid::Uuid::new_v4();
        let _ = vector_repo
            .upsert_node(
                nid,
                &format!("endpoint_{i}"),
                0.6 + (i as f64 * 0.05),
                &serde_json::json!({"path": format!("/api/v1/resource_{}", i)}),
            )
            .await;
        endpoint_nodes.push(nid);
    }

    // Connect entity to first endpoint, then chain them
    let _ = vector_repo
        .upsert_edge(uuid::Uuid::new_v4(), entity.id, endpoint_nodes[0], 0.7)
        .await;
    for i in 0..endpoint_nodes.len() - 1 {
        let _ = vector_repo
            .upsert_edge(
                uuid::Uuid::new_v4(),
                endpoint_nodes[i],
                endpoint_nodes[i + 1],
                0.6,
            )
            .await;
    }

    // Also create graph via graph API
    let graph = GraphAnalyzer::new(
        entity_repo.clone(),
        dna_repo.clone(),
        campaign_repo.clone(),
        None::<NatsPublisher>,
    );
    let graph_r = graph
        .analyze(kohnex_graph::models::GraphBuildRequest {
            entity_id: Some(entity.id),
            session_id: None,
            campaign_id: None,
            depth: Some(5),
        })
        .await
        .expect("Graph analysis");
    eprintln!("API Enumeration: graph_score={:.3}", graph_r.graph_score);

    // Threat vector should predict next target
    let vector = ThreatVectorAnalyzer::new(vector_repo);
    let vector_r = vector
        .predict(VectorPredictRequest {
            current_node: entity.id,
            depth: 5,
        })
        .await
        .expect("Vector predict");
    eprintln!(
        "API Enumeration: vector_target={} conf={:.3} path_len={}",
        vector_r.predicted_target, vector_r.confidence, vector_r.path_length
    );
    assert!(
        vector_r.confidence > 0.0,
        "Threat vector should predict next target during enumeration"
    );

    // Graph correlation should be positive
    assert!(
        graph_r.graph_score > 0.0,
        "Graph should correlate enumeration activity"
    );
    eprintln!("=== API ENUMERATION SIMULATION PASSED ===");
}

#[tokio::test]
async fn simulation_recon_attack() {
    let db_url = match should_run() {
        Some(url) => url,
        None => return,
    };
    let pool = postgres::create_pool(&db_url, 5)
        .await
        .expect("Failed to connect");
    let migrations_path =
        std::env::var("MIGRATIONS_PATH").unwrap_or_else(|_| "infra/postgres/migrations".into());
    let _ = postgres::run_migrations(&pool, &migrations_path).await;

    let entity_repo = EntityRepository::new(pool.clone());
    let dna_repo = ThreatDnaRepository::new(pool.clone());
    let vector_repo = ThreatVectorRepository::new(pool.clone());
    // Create entity simulating recon
    let entity = entity_repo
        .create(&kohnex_models::CreateEntity {
            ip_address: "203.0.113.50".into(),
            user_agent: Some("nmap/7.95".into()),
            request_pattern_hash: None,
            device_fingerprint: None,
            metadata: None,
        })
        .await
        .expect("Create entity");

    for i in 0..3 {
        let _ = dna_repo
            .create(&kohnex_models::CreateThreatDna {
                entity_id: entity.id,
                fingerprint_hash: format!("recon_fp_{i}"),
                behavior_hash: format!("recon_bv_{i}"),
                request_pattern_hash: Some("port_scan".into()),
                tls_fingerprint: None,
                ja3_hash: None,
                headers_hash: Some("nmap".into()),
                timing_signature: Some(vec![5.0, 5.0, 5.0]),
            })
            .await;
    }

    // Build attack path: recon → login_endpoint → privilege_escalation → data_exfil
    let recon_node = uuid::Uuid::new_v4();
    let login_node = uuid::Uuid::new_v4();
    let priv_node = uuid::Uuid::new_v4();
    let exfil_node = uuid::Uuid::new_v4();

    let _ = vector_repo
        .upsert_node(
            entity.id,
            "attacker",
            0.6,
            &serde_json::json!({"phase": "recon"}),
        )
        .await;
    let _ = vector_repo
        .upsert_node(
            recon_node,
            "recon_scan",
            0.7,
            &serde_json::json!({"type": "port_scan"}),
        )
        .await;
    let _ = vector_repo
        .upsert_node(
            login_node,
            "login_endpoint",
            0.8,
            &serde_json::json!({"path": "/api/login"}),
        )
        .await;
    let _ = vector_repo
        .upsert_node(
            priv_node,
            "privilege_escalation",
            0.9,
            &serde_json::json!({"path": "/api/admin/Users"}),
        )
        .await;
    let _ = vector_repo
        .upsert_node(
            exfil_node,
            "data_exfiltration",
            0.95,
            &serde_json::json!({"path": "/api/export"}),
        )
        .await;

    let _ = vector_repo
        .upsert_edge(uuid::Uuid::new_v4(), entity.id, recon_node, 0.8)
        .await;
    let _ = vector_repo
        .upsert_edge(uuid::Uuid::new_v4(), recon_node, login_node, 0.85)
        .await;
    let _ = vector_repo
        .upsert_edge(uuid::Uuid::new_v4(), login_node, priv_node, 0.75)
        .await;
    let _ = vector_repo
        .upsert_edge(uuid::Uuid::new_v4(), priv_node, exfil_node, 0.9)
        .await;

    // Predict from recon → should see escalation/exfil as targets
    let vector = ThreatVectorAnalyzer::new(vector_repo);
    let from_recon = vector
        .predict(VectorPredictRequest {
            current_node: recon_node,
            depth: 5,
        })
        .await
        .expect("Predict from recon");
    eprintln!(
        "Recon Attack: from_recon target={} conf={:.3} len={}",
        from_recon.predicted_target, from_recon.confidence, from_recon.path_length
    );
    assert!(
        from_recon.confidence > 0.0,
        "Should predict next stage from recon"
    );

    // Predict from login → should see privilege escalation
    let from_login = vector
        .predict(VectorPredictRequest {
            current_node: login_node,
            depth: 5,
        })
        .await
        .expect("Predict from login");
    eprintln!(
        "Recon Attack: from_login target={} conf={:.3} len={}",
        from_login.predicted_target, from_login.confidence, from_login.path_length
    );
    assert!(
        from_login.confidence > 0.0,
        "Should predict escalation from login"
    );

    // Path from entity should include multiple nodes
    let path = vector.get_path(entity.id).await.expect("Get attack path");
    eprintln!("Recon Attack: path_nodes={:?}", path.nodes);
    assert!(
        path.nodes.len() >= 2,
        "Attack path should have multiple nodes"
    );

    eprintln!("=== RECON ATTACK SIMULATION PASSED ===");
}

#[tokio::test]
async fn test_threat_intel_ioc_integration() {
    let db_url = match should_run() {
        Some(url) => url,
        None => return,
    };
    let pool = postgres::create_pool(&db_url, 5)
        .await
        .expect("Failed to connect");
    let migrations_path =
        std::env::var("MIGRATIONS_PATH").unwrap_or_else(|_| "infra/postgres/migrations".into());
    let _ = postgres::run_migrations(&pool, &migrations_path).await;

    use kohnex_storage::repository::CreateIoc;

    let repo = IocRepository::new(pool);

    // Upsert an IOC
    let created = repo
        .upsert(&CreateIoc {
            indicator_type: "ip".into(),
            indicator_value: "203.0.113.99".into(),
            confidence: Some(0.95),
            severity: Some("critical".into()),
            source: Some("threat_intel_test".into()),
            description: Some("integration test IOC".into()),
            tags: Some(vec!["test".into(), "integration".into()]),
            expires_at: None,
        })
        .await
        .expect("Upsert IOC");
    eprintln!(
        "IOC created: id={} type={} value={}",
        created.id, created.indicator_type, created.indicator_value
    );
    assert_eq!(created.indicator_type, "ip");
    assert_eq!(created.indicator_value, "203.0.113.99");
    assert_eq!(created.severity, "critical");
    assert!(created.active);

    // Lookup exact match
    let lookup = repo.lookup("ip", "203.0.113.99").await.expect("Lookup IOC");
    assert!(lookup.is_some(), "Should find exact match");
    let found = lookup.unwrap();
    assert_eq!(found.id, created.id);
    assert_eq!(found.severity, "critical");
    eprintln!(
        "IOC lookup: id={} severity={} confidence={}",
        found.id, found.severity, found.confidence
    );

    // Upsert again (update)
    let updated = repo
        .upsert(&CreateIoc {
            indicator_type: "ip".into(),
            indicator_value: "203.0.113.99".into(),
            confidence: Some(0.8),
            severity: Some("high".into()),
            source: Some("updated_source".into()),
            description: Some("updated IOC".into()),
            tags: Some(vec!["updated".into()]),
            expires_at: None,
        })
        .await
        .expect("Upsert updated IOC");
    assert_eq!(updated.severity, "high");
    assert_eq!(updated.confidence, 0.8);
    eprintln!(
        "IOC updated: severity={} confidence={}",
        updated.severity, updated.confidence
    );

    // List IOCs (should include ours)
    let all = repo.list_active(100, 0).await.expect("List IOCs");
    let ours: Vec<_> = all
        .iter()
        .filter(|i| i.indicator_value == "203.0.113.99")
        .collect();
    assert!(!ours.is_empty(), "Should find our IOC in list");
    eprintln!("IOCs in DB: {}, ours: {}", all.len(), ours.len());

    // Deactivate
    repo.deactivate(created.id).await.expect("Deactivate IOC");
    let after_deactivate = repo
        .list_active(100, 0)
        .await
        .expect("List after deactivate");
    let still_active: Vec<_> = after_deactivate
        .iter()
        .filter(|i| i.id == created.id)
        .collect();
    assert!(
        still_active.is_empty(),
        "IOC should not appear in active list"
    );
    eprintln!("IOC deactivated (not in active list)");

    // Log a match
    let match_row = repo
        .log_match(
            created.id,
            Some(created.id),
            "ioc_match",
            "203.0.113.99",
            None,
        )
        .await
        .expect("Log match");
    eprintln!("IOC match logged: id={}", match_row.id);

    // Verify match exists
    let matches = repo.recent_matches(100).await.expect("List matches");
    let our_match: Vec<_> = matches.iter().filter(|m| m.ioc_id == created.id).collect();
    assert!(!our_match.is_empty(), "Should find our match in list");
    assert_eq!(our_match[0].match_value, "203.0.113.99");
    eprintln!(
        "Matches in DB: {}, ours: {}",
        matches.len(),
        our_match.len()
    );

    eprintln!("=== THREAT INTEL IOC INTEGRATION PASSED ===");
}

// ─── CVE Integration Tests ───────────────────────────────────────────────

#[tokio::test]
async fn test_cve_mapping_crud() {
    let db_url = match should_run() {
        Some(url) => url,
        None => {
            eprintln!("SKIP: set KOHNEX_INTEGRATION_TEST=1 to run");
            return;
        }
    };
    let pool = postgres::create_pool(&db_url, 5)
        .await
        .expect("Failed to connect");
    let migrations_path =
        std::env::var("MIGRATIONS_PATH").unwrap_or_else(|_| "infra/postgres/migrations".into());
    let _ = postgres::run_migrations(&pool, &migrations_path).await;

    let repo = CveRepository::new(pool.clone());

    // Create mapping
    let created = repo
        .create(
            None,
            "CVE-2024-0001",
            Some("test desc"),
            Some(7.5),
            Some("high"),
            Some("product_x"),
        )
        .await
        .expect("Create CVE mapping");
    eprintln!(
        "CVE mapping created: id={} cve_id={}",
        created.id, created.cve_id
    );
    assert_eq!(created.cve_id, "CVE-2024-0001");
    assert_eq!(created.cvss_score, Some(7.5));
    assert!(!created.id.to_string().is_empty());

    // List all
    let all = repo.list_all(100, 0).await.expect("List CVE mappings");
    let ours: Vec<_> = all.iter().filter(|m| m.cve_id == "CVE-2024-0001").collect();
    assert!(!ours.is_empty(), "Should find our mapping in list");
    eprintln!("CVE mappings in DB: {}, ours: {}", all.len(), ours.len());

    // Delete
    repo.delete(created.id).await.expect("Delete CVE mapping");
    let after = repo.list_all(100, 0).await.expect("List after delete");
    let deleted: Vec<_> = after.iter().filter(|m| m.id == created.id).collect();
    assert!(deleted.is_empty(), "Mapping should be gone after delete");
    eprintln!("CVE mapping deleted");

    eprintln!("=== CVE MAPPING CRUD PASSED ===");
}

// ─── Search Integration Tests ────────────────────────────────────────────

#[tokio::test]
async fn test_search_repository_methods() {
    let db_url = match should_run() {
        Some(url) => url,
        None => {
            eprintln!("SKIP: set KOHNEX_INTEGRATION_TEST=1 to run");
            return;
        }
    };
    let pool = postgres::create_pool(&db_url, 5)
        .await
        .expect("Failed to connect");
    let migrations_path =
        std::env::var("MIGRATIONS_PATH").unwrap_or_else(|_| "infra/postgres/migrations".into());
    let _ = postgres::run_migrations(&pool, &migrations_path).await;

    let entity_repo = EntityRepository::new(pool.clone());
    let ioc_repo = IocRepository::new(pool.clone());
    let campaign_repo = CampaignRepository::new(pool.clone());

    // Create a test entity for search
    let entity = entity_repo
        .create(&kohnex_models::CreateEntity {
            ip_address: "10.0.0.99".into(),
            user_agent: Some("search_test_browser".into()),
            request_pattern_hash: None,
            device_fingerprint: None,
            metadata: None,
        })
        .await
        .expect("Create entity for search");
    eprintln!("Entity created: id={} ip={}", entity.id, entity.ip_address);

    // Search entity by IP
    let found = entity_repo
        .search("10.0.0.99", 10, 0)
        .await
        .expect("Search entities by IP");
    assert!(!found.is_empty(), "Should find entity by IP");
    eprintln!("Entity search (by IP): {} results", found.len());

    // Search entity by user_agent
    let found_ua = entity_repo
        .search("search_test_browser", 10, 0)
        .await
        .expect("Search entities by UA");
    eprintln!("Entity search (by UA): {} results", found_ua.len());

    // Create an IOC for search
    let ioc = ioc_repo
        .upsert(&CreateIoc {
            indicator_type: "domain".into(),
            indicator_value: "malware-test.example.com".into(),
            confidence: Some(0.9),
            severity: Some("high".into()),
            source: Some("search_test".into()),
            description: Some("searchable IOC".into()),
            tags: Some(vec!["searchtest".into()]),
            expires_at: None,
        })
        .await
        .expect("Create IOC for search");
    eprintln!("IOC created: id={} value={}", ioc.id, ioc.indicator_value);

    // Search IOC by value
    let found_ioc = ioc_repo
        .search("malware-test.example.com", 10, 0)
        .await
        .expect("Search IOCs");
    assert!(!found_ioc.is_empty(), "Should find IOC by value");
    eprintln!("IOC search: {} results", found_ioc.len());

    // Search IOC by description
    let found_ioc_desc = ioc_repo
        .search("searchable", 10, 0)
        .await
        .expect("Search IOCs by desc");
    eprintln!("IOC search (by desc): {} results", found_ioc_desc.len());

    // Create a campaign for search
    let campaign = campaign_repo
        .create(&kohnex_models::CreateCampaign {
            name: Some("search-campaign".into()),
            campaign_type: Some("search_test_type".into()),
            signature: None,
        })
        .await
        .expect("Create campaign for search");
    eprintln!(
        "Campaign created: id={} name={}",
        campaign.id,
        campaign.name.as_deref().unwrap_or("")
    );

    // Search campaign by name
    let found_camp = campaign_repo
        .search("search-campaign", 10, 0)
        .await
        .expect("Search campaigns");
    assert!(!found_camp.is_empty(), "Should find campaign by name");
    eprintln!("Campaign search: {} results", found_camp.len());

    eprintln!("=== SEARCH REPOSITORY METHODS PASSED ===");
}

// ─── Auth Integration Tests ──────────────────────────────────────────────

#[tokio::test]
async fn test_auth_user_crud() {
    let db_url = match should_run() {
        Some(url) => url,
        None => {
            eprintln!("SKIP: set KOHNEX_INTEGRATION_TEST=1 to run");
            return;
        }
    };
    let pool = postgres::create_pool(&db_url, 5)
        .await
        .expect("Failed to connect");
    let migrations_path =
        std::env::var("MIGRATIONS_PATH").unwrap_or_else(|_| "infra/postgres/migrations".into());
    let _ = postgres::run_migrations(&pool, &migrations_path).await;

    let repo = UserRepository::new(pool.clone());
    let email = format!(
        "test_{}@integration.test",
        uuid::Uuid::new_v4().to_string().split('-').next().unwrap()
    );

    // Create user
    let user = repo
        .create(&CreateUser {
            email: email.clone(),
            password_hash: "$2b$06$testhash".into(),
            display_name: "Test User".into(),
            role: "analyst".into(),
        })
        .await
        .expect("Create user");
    eprintln!(
        "User created: id={} email={} role={}",
        user.id, user.email, user.role
    );
    assert_eq!(user.email, email);
    assert_eq!(user.role, "analyst");
    assert_eq!(user.display_name, "Test User");

    // Find by email
    let found = repo
        .find_by_email(&email)
        .await
        .expect("Find user by email");
    assert!(found.is_some(), "Should find user by email");
    let found = found.unwrap();
    assert_eq!(found.id, user.id);
    eprintln!("User found by email: id={}", found.id);

    // Find by ID
    let by_id = repo.find_by_id(user.id).await.expect("Find user by ID");
    assert!(by_id.is_some(), "Should find user by ID");
    assert_eq!(by_id.unwrap().email, email);
    eprintln!("User found by ID");

    // Attempt duplicate email
    let dup = repo
        .create(&CreateUser {
            email: email.clone(),
            password_hash: "another_hash".into(),
            display_name: "Duplicate".into(),
            role: "viewer".into(),
        })
        .await;
    assert!(dup.is_err(), "Duplicate email should fail");
    eprintln!("Duplicate email correctly rejected");

    eprintln!("=== AUTH USER CRUD PASSED ===");
}

// ─── Geolocation / Entity Metadata Integration Tests ─────────────────────

#[tokio::test]
async fn test_geolocation_update_metadata() {
    let db_url = match should_run() {
        Some(url) => url,
        None => {
            eprintln!("SKIP: set KOHNEX_INTEGRATION_TEST=1 to run");
            return;
        }
    };
    let pool = postgres::create_pool(&db_url, 5)
        .await
        .expect("Failed to connect");
    let migrations_path =
        std::env::var("MIGRATIONS_PATH").unwrap_or_else(|_| "infra/postgres/migrations".into());
    let _ = postgres::run_migrations(&pool, &migrations_path).await;

    let repo = EntityRepository::new(pool.clone());

    let entity = repo
        .create(&kohnex_models::CreateEntity {
            ip_address: "8.8.8.8".into(),
            user_agent: Some("geo-test".into()),
            request_pattern_hash: None,
            device_fingerprint: None,
            metadata: None,
        })
        .await
        .expect("Create entity");
    eprintln!("Entity created: id={}", entity.id);

    // Update metadata with geo info
    let geo_meta = serde_json::json!({
        "country": "United States",
        "countryCode": "US",
        "city": "Mountain View",
        "asn": "AS15169",
        "isp": "Google LLC",
        "lat": 37.4056,
        "lon": -122.0775,
    });
    repo.update_metadata(entity.id, &geo_meta)
        .await
        .expect("Update entity metadata");
    eprintln!("Entity metadata updated with geolocation data");

    // Verify metadata was stored
    let updated = repo
        .find_by_id(entity.id)
        .await
        .expect("Find updated entity");
    let stored_meta = serde_json::to_value(&updated.metadata).unwrap_or_default();
    assert_eq!(stored_meta["country"], "United States");
    assert_eq!(stored_meta["city"], "Mountain View");
    assert_eq!(stored_meta["asn"], "AS15169");
    eprintln!(
        "Entity metadata verified: country={} city={} asn={}",
        stored_meta["country"], stored_meta["city"], stored_meta["asn"]
    );

    // List entities
    let all = repo.list(100, 0).await.expect("List entities");
    let found = all.iter().find(|e| e.id == entity.id);
    assert!(found.is_some(), "Entity should appear in list");
    eprintln!("Entity found in list ({} total)", all.len());

    eprintln!("=== GEOLOCATION METADATA UPDATE PASSED ===");
}

// ─── Export / CSV Integration Tests ───────────────────────────────────────

#[tokio::test]
async fn test_export_csv_repository_data() {
    let db_url = match should_run() {
        Some(url) => url,
        None => {
            eprintln!("SKIP: set KOHNEX_INTEGRATION_TEST=1 to run");
            return;
        }
    };
    let pool = postgres::create_pool(&db_url, 5)
        .await
        .expect("Failed to connect");
    let migrations_path =
        std::env::var("MIGRATIONS_PATH").unwrap_or_else(|_| "infra/postgres/migrations".into());
    let _ = postgres::run_migrations(&pool, &migrations_path).await;

    let entity_repo = EntityRepository::new(pool.clone());
    let audit_repo = AuditLogRepository::new(pool.clone());

    // Create entity to ensure there's data for export
    let entity = entity_repo
        .create(&kohnex_models::CreateEntity {
            ip_address: "10.0.0.77".into(),
            user_agent: Some("export-test".into()),
            request_pattern_hash: None,
            device_fingerprint: None,
            metadata: None,
        })
        .await
        .expect("Create entity for export");
    eprintln!("Entity created for export: id={}", entity.id);

    // Verify entity appears in list
    let entities = entity_repo
        .list(100, 0)
        .await
        .expect("List entities for export");
    assert!(!entities.is_empty(), "Should have at least one entity");
    let ours: Vec<_> = entities.iter().filter(|e| e.id == entity.id).collect();
    assert!(!ours.is_empty(), "Our entity should be in the list");
    eprintln!("Entities available for export: {}", entities.len());

    // Verify audit repo lists recent logs (may be empty, that's OK)
    let recent_logs = audit_repo
        .list_recent(100)
        .await
        .expect("List recent audit logs");
    eprintln!("Audit logs available for export: {}", recent_logs.len());

    // Test Campaign search (ensures data available for export)
    let campaign_repo = CampaignRepository::new(pool.clone());
    let campaigns = campaign_repo
        .find_active()
        .await
        .expect("Find active campaigns");
    eprintln!("Active campaigns available for export: {}", campaigns.len());

    eprintln!("=== EXPORT CSV DATA AVAILABILITY PASSED ===");
}

// ─── Data Retention SQL Integration Tests ─────────────────────────────────

#[tokio::test]
async fn test_retention_cleanup_sql() {
    let db_url = match should_run() {
        Some(url) => url,
        None => {
            eprintln!("SKIP: set KOHNEX_INTEGRATION_TEST=1 to run");
            return;
        }
    };
    let pool = postgres::create_pool(&db_url, 5)
        .await
        .expect("Failed to connect");
    let migrations_path =
        std::env::var("MIGRATIONS_PATH").unwrap_or_else(|_| "infra/postgres/migrations".into());
    let _ = postgres::run_migrations(&pool, &migrations_path).await;

    // Test that retention SQL queries can run without error
    // (they delete nothing in a fresh DB, but validate the SQL is correct)

    let audit_result =
        sqlx::query("DELETE FROM audit_logs WHERE created_at < NOW() - $1::interval")
            .bind("0 days")
            .execute(&pool)
            .await;
    assert!(audit_result.is_ok(), "Audit retention SQL should execute");
    let deleted = audit_result.unwrap().rows_affected();
    eprintln!("Audit retention query executed, rows affected: {deleted}");

    let risk_result =
        sqlx::query("DELETE FROM risk_history WHERE recorded_at < NOW() - $1::interval")
            .bind("0 days")
            .execute(&pool)
            .await;
    assert!(
        risk_result.is_ok(),
        "Risk history retention SQL should execute"
    );
    let deleted_risk = risk_result.unwrap().rows_affected();
    eprintln!("Risk history retention query executed, rows affected: {deleted_risk}");

    let ioc_result = sqlx::query(
        "UPDATE threat_intel_iocs SET active = FALSE WHERE expires_at IS NOT NULL AND expires_at < NOW() - $1::interval"
    )
        .bind("0 days")
        .execute(&pool)
        .await;
    assert!(ioc_result.is_ok(), "IOC retention SQL should execute");
    let deactivated = ioc_result.unwrap().rows_affected();
    eprintln!("IOC deactivation query executed, rows affected: {deactivated}");

    eprintln!("=== DATA RETENTION SQL QUERIES PASSED ===");
}

// ─── Hardening / Input Validation Integration Tests ────────────────────────

#[tokio::test]
async fn test_hardening_validate_body_nosql_injection() {
    let db_url = match should_run() {
        Some(url) => url,
        None => {
            eprintln!("SKIP: set KOHNEX_INTEGRATION_TEST=1 to run");
            return;
        }
    };
    let _pool = postgres::create_pool(&db_url, 5)
        .await
        .expect("Failed to connect");

    let payloads = vec![
        (r#"{"$gt":""}"#, "$gt"),
        (r#"{"$ne":null}"#, "$ne"),
        (r#"{"ip_address":{"$regex":".*"}}"#, "$regex"),
        (r#"{"$where":"1==1"}"#, "$where"),
        (r#"{"$or":[]}"#, "$or"),
        (
            r#"{"ip_address":"8.8.8.8","__proto__":{"is_admin":true}}"#,
            "__proto__",
        ),
        (
            r#"{"ip_address":"8.8.8.8","constructor":{"prototype":{"is_admin":true}}}"#,
            "constructor",
        ),
    ];

    // Validate that validate_body rejects all dangerous patterns by calling it directly
    for (body, pattern) in &payloads {
        let result = kohnex_identity::models::IdentityAnalysisRequest::validate_body(body);
        assert!(result.is_err(), "Should reject {pattern}");
        let err = result.unwrap_err();
        assert!(
            err.contains(pattern),
            "Error should mention {pattern}, got: {err}"
        );
        eprintln!("  PASS: validate_body rejects {pattern}");
    }
    eprintln!("=== HARDENING: NOSQL INJECTION REJECTION PASSED ===");
}

#[tokio::test]
async fn test_hardening_validate_body_long_strings() {
    let db_url = match should_run() {
        Some(url) => url,
        None => {
            eprintln!("SKIP: set KOHNEX_INTEGRATION_TEST=1 to run");
            return;
        }
    };
    let _pool = postgres::create_pool(&db_url, 5)
        .await
        .expect("Failed to connect");

    let long = "X".repeat(3000);
    let body = format!(r#"{{"ip_address":"8.8.8.8","user_agent":"{long}"}}"#);
    let result = kohnex_identity::models::IdentityAnalysisRequest::validate_body(&body);
    assert!(result.is_err(), "Should reject field > 2000 chars");
    let err = result.unwrap_err();
    assert!(
        err.contains("exceeds maximum length"),
        "Should mention length limit"
    );
    eprintln!("  PASS: validate_body rejects long string field");

    // Verify a valid body passes
    let ok_body = r#"{"ip_address":"8.8.8.8","user_agent":"normal browser"}"#;
    let ok_result = kohnex_identity::models::IdentityAnalysisRequest::validate_body(ok_body);
    assert!(ok_result.is_ok(), "Valid body should pass validation");
    eprintln!("  PASS: validate_body accepts valid body");

    eprintln!("=== HARDENING: LONG STRING REJECTION PASSED ===");
}

#[tokio::test]
async fn test_hardening_validate_body_deny_unknown_fields() {
    let db_url = match should_run() {
        Some(url) => url,
        None => {
            eprintln!("SKIP: set KOHNEX_INTEGRATION_TEST=1 to run");
            return;
        }
    };
    let _pool = postgres::create_pool(&db_url, 5)
        .await
        .expect("Failed to connect");

    // Test that deny_unknown_fields on the struct works correctly
    // Known valid:
    let valid = r#"{"ip_address":"1.2.3.4","user_agent":"test"}"#;
    let parsed: Result<kohnex_identity::models::IdentityAnalysisRequest, _> =
        serde_json::from_str(valid);
    assert!(parsed.is_ok(), "Known valid fields should deserialize");
    eprintln!("  PASS: deny_unknown_fields accepts known fields");

    // Unknown field should fail (after validate_body passes)
    let unknown = r#"{"ip_address":"1.2.3.4","user_agent":"test","role":"admin"}"#;
    // validate_body should reject because no dangerous patterns exist... but role is not in dangerous patterns.
    // Actually validate_body will pass because "role" isn't a dangerous pattern.
    // The deny_unknown_fields catches it at deserialization time.
    let vb_result = kohnex_identity::models::IdentityAnalysisRequest::validate_body(unknown);
    assert!(
        vb_result.is_ok(),
        "validate_body should pass for unknown field (no dangerous pattern)"
    );
    let parsed: Result<kohnex_identity::models::IdentityAnalysisRequest, _> =
        serde_json::from_str(unknown);
    assert!(
        parsed.is_err(),
        "deny_unknown_fields should reject unknown 'role' field"
    );
    eprintln!("  PASS: deny_unknown_fields rejects extra 'role' field");

    eprintln!("=== HARDENING: UNKNOWN FIELDS REJECTION PASSED ===");
}

#[tokio::test]
async fn test_llm_prompt_repository_log_and_list() {
    let db_url = match should_run() {
        Some(url) => url,
        None => {
            eprintln!("SKIP: set KOHNEX_INTEGRATION_TEST=1 to run");
            return;
        }
    };
    let pool = postgres::create_pool(&db_url, 5)
        .await
        .expect("Failed to connect");
    let repo = LlmPromptRepository::new(pool);

    let entry = CreateLlmPromptLog {
        user_id: None,
        prompt_hash: "testhash123".into(),
        prompt_preview: Some("hello world".into()),
        risk_score: 0.0,
        decision: "allow".into(),
        confidence: 1.0,
        findings: Some(serde_json::json!([])),
        latency_ms: 5,
        model: Some("gpt-4".into()),
        token_count: Some(10),
    };
    repo.log(&entry).await.expect("Failed to log prompt");
    eprintln!("  PASS: LlmPromptRepository::log");

    let logs = repo.list_recent(10, 0).await.expect("Failed to list logs");
    assert!(!logs.is_empty(), "Should have at least one log entry");
    assert_eq!(logs[0].prompt_hash, "testhash123");
    eprintln!("  PASS: LlmPromptRepository::list_recent");

    let stats = repo.stats().await.expect("Failed to get stats");
    assert!(stats.total > 0);
    eprintln!("  PASS: LlmPromptRepository::stats");
    eprintln!("=== LLM: PROMPT REPOSITORY PASSED ===");
}

#[tokio::test]
async fn test_llm_rule_repository_crud() {
    let db_url = match should_run() {
        Some(url) => url,
        None => {
            eprintln!("SKIP: set KOHNEX_INTEGRATION_TEST=1 to run");
            return;
        }
    };
    let pool = postgres::create_pool(&db_url, 5)
        .await
        .expect("Failed to connect");
    let repo = LlmRuleRepository::new(pool);

    let rule = repo
        .create(&CreateLlmSecurityRule {
            rule_type: "injection".into(),
            pattern: r"(?i)test\s+pattern".into(),
            action: "block".into(),
            severity: "high".into(),
            description: Some("integration test rule".into()),
        })
        .await
        .expect("Failed to create rule");
    eprintln!("  PASS: LlmRuleRepository::create, id={}", rule.id);

    let rules = repo.list_all().await.expect("Failed to list rules");
    assert!(rules.iter().any(|r| r.id == rule.id));
    eprintln!("  PASS: LlmRuleRepository::list_all");

    let toggled = repo.toggle(rule.id).await.expect("Failed to toggle rule");
    assert_eq!(toggled.enabled, !rule.enabled);
    eprintln!("  PASS: LlmRuleRepository::toggle");

    // The toggle disabled the rule, so it must not appear among active rules.
    let active = repo
        .find_active_by_type("injection")
        .await
        .expect("Failed to find active");
    assert!(
        !active.iter().any(|r| r.id == rule.id),
        "disabled rule must not be returned by find_active_by_type"
    );
    eprintln!("  PASS: LlmRuleRepository::find_active_by_type excludes disabled");

    // Re-enable it and confirm it is active again.
    let reenabled = repo
        .toggle(rule.id)
        .await
        .expect("Failed to re-enable rule");
    assert!(reenabled.enabled);
    let active = repo
        .find_active_by_type("injection")
        .await
        .expect("Failed to find active");
    assert!(
        active.iter().any(|r| r.id == rule.id),
        "enabled rule must be returned by find_active_by_type"
    );
    eprintln!("  PASS: LlmRuleRepository::find_active_by_type includes enabled");

    repo.delete(rule.id).await.expect("Failed to delete rule");
    let after = repo.list_all().await.expect("Failed to list after delete");
    assert!(!after.iter().any(|r| r.id == rule.id));
    eprintln!("  PASS: LlmRuleRepository::delete");

    eprintln!("=== LLM: RULE REPOSITORY PASSED ===");
}

#[tokio::test]
async fn test_llm_prompt_inspector_with_db_rules() {
    let db_url = match should_run() {
        Some(url) => url,
        None => {
            eprintln!("SKIP: set KOHNEX_INTEGRATION_TEST=1 to run");
            return;
        }
    };
    let pool = postgres::create_pool(&db_url, 5)
        .await
        .expect("Failed to connect");
    let rule_repo = LlmRuleRepository::new(pool.clone());
    let _prompt_repo = LlmPromptRepository::new(pool);

    let rule = rule_repo
        .create(&CreateLlmSecurityRule {
            rule_type: "injection".into(),
            pattern: r"(?i)mysecretpattern".into(),
            action: "block".into(),
            severity: "critical".into(),
            description: Some("test rule for prompt inspector".into()),
        })
        .await
        .expect("Failed to create rule");

    let db_rules = rule_repo.list_all().await.expect("Failed to list rules");
    let active: Vec<_> = db_rules.iter().filter(|r| r.enabled).collect();
    let to_patterns =
        |rules: &[&LlmSecurityRuleRow]| -> Vec<kohnex_prompt_inspector::models::RulePattern> {
            rules
                .iter()
                .map(|r| {
                    let weight = match r.severity.as_str() {
                        "critical" => 0.95,
                        "high" => 0.8,
                        "medium" => 0.6,
                        _ => 0.3,
                    };
                    kohnex_prompt_inspector::models::RulePattern::new(
                        &r.pattern, &r.pattern, weight,
                    )
                })
                .collect()
        };
    let injection_active: Vec<_> = active
        .iter()
        .filter(|r| r.rule_type == "injection")
        .copied()
        .collect();
    let patterns = to_patterns(&injection_active);

    let mut inspector = kohnex_prompt_inspector::PromptInspector::new();
    inspector.reload_from_rules(patterns, vec![], vec![]);

    let result = inspector.analyze("this contains mysecretpattern in the text");
    assert!(result.iter().any(|r| r.risk_score > 0.0));
    eprintln!("  PASS: PromptInspector detects DB-injected pattern");

    rule_repo
        .delete(rule.id)
        .await
        .expect("Failed to cleanup rule");
    eprintln!("  PASS: PromptInspector with DB rules works correctly");
    eprintln!("=== LLM: PROMPT INSPECTOR WITH DB RULES PASSED ===");
}
