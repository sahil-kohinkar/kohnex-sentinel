-- Kohnex Sentinel VX - Seed Realistic Data
-- Run: wsl -d Ubuntu bash -c "PGPASSWORD=kohnex_dev psql -h 127.0.0.1 -U kohnex -d kohnex_sentinel -f /mnt/d/Kohnex~1/kohnex/seed.sql"

TRUNCATE entities, threat_dna, sessions, campaigns, risk_history, evidence, predictions, audit_logs, entity_history, decisions CASCADE;

-- ============================================================================
-- 1. High-risk entity: known malicious IP, multiple attack patterns
-- ============================================================================
INSERT INTO entities (id, ip_address, user_agent, risk_score, first_seen, last_seen, metadata)
VALUES
  ('05abe677-a468-449f-a853-465e94e10576', '192.168.1.1',
   'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36',
   0.85, now() - interval '14 days', now() - interval '1 hour',
   '{"source":"external","tags":["suspicious","port-scan"],"country":"RU","asn":"AS12345"}'::jsonb),
  ('706e3aed-b496-4e6e-be8d-98974d4fa8c5', '192.168.1.100',
   'python-requests/2.31.0',
   0.72, now() - interval '7 days', now() - interval '30 minutes',
   '{"source":"external","tags":["brute-force","api-abuse"],"country":"CN","asn":"AS67890"}'::jsonb),
  ('36bbf3eb-553b-41d8-90f3-a7a02b41ace4', '203.0.113.50',
   'curl/8.4.0',
   0.91, now() - interval '21 days', now() - interval '5 minutes',
   '{"source":"external","tags":["c2","malware","data-exfil"],"country":"KP","asn":"AS99999"}'::jsonb),
  ('2723a948-d464-4359-a9aa-95c2f0cce820', '10.0.1.200',
   'Mozilla/5.0 (iPhone; CPU iPhone OS 17_2 like Mac OS X)',
   0.35, now() - interval '30 days', now() - interval '2 hours',
   '{"source":"internal","tags":["compromised","phishing"],"department":"engineering","employee_id":"E-1024"}'::jsonb),
  ('0c255bda-3db6-4689-86d2-18f0a2aa95bc', '10.0.0.99',
   'Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36',
   0.18, now() - interval '60 days', now() - interval '1 day',
   '{"source":"internal","tags":["low-risk"],"department":"marketing","employee_id":"E-2048"}'::jsonb),
  ('a1a1d966-e653-4caf-8168-23f1dbb88c69', '192.168.50.10',
   'Go-http-client/2.0',
   0.62, now() - interval '10 days', now() - interval '4 hours',
   '{"source":"external","tags":["scanner","recon"],"country":"BR","asn":"AS45678"}'::jsonb),
  ('79db50ed-bdd8-4ce2-b15a-5b86712f3c44', '10.0.0.50',
   'Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7)',
   0.08, now() - interval '90 days', now() - interval '12 hours',
   '{"source":"internal","tags":["clean"],"department":"finance","employee_id":"E-3072"}'::jsonb);

-- ============================================================================
-- 2. Threat DNA (fingerprints for each entity)
-- ============================================================================
INSERT INTO threat_dna (entity_id, fingerprint_hash, behavior_hash, request_pattern_hash, tls_fingerprint, ja3_hash, timing_signature, risk_score)
VALUES
  ('05abe677-a468-449f-a853-465e94e10576', 'fp_portscan_001', 'bh_rapid_fire_001', 'rp_sequential_ports_001', 'tls_chrome_120', 'ja3_nginx_001', ARRAY[0.1,0.1,0.15,0.2,0.3,0.5,0.8,1.2,0.9,0.7], 0.82),
  ('05abe677-a468-449f-a853-465e94e10576', 'fp_sqli_002', 'bh_sql_pattern_001', 'rp_sql_keywords_001', 'tls_chrome_120', 'ja3_nginx_001', ARRAY[2.0,1.5,1.8,2.2,3.0,1.0,0.5], 0.88),
  ('706e3aed-b496-4e6e-be8d-98974d4fa8c5', 'fp_bruteforce_003', 'bh_auth_spray_001', 'rp_login_attempts_001', 'tls_python_requests', 'ja3_python_001', ARRAY[0.3,0.3,0.3,0.3,0.3,0.5,1.0,1.5], 0.75),
  ('36bbf3eb-553b-41d8-90f3-a7a02b41ace4', 'fp_c2_beacon_004', 'bh_beacon_001', 'rp_encrypted_payload_001', 'tls_custom_001', 'ja3_cobalt_001', ARRAY[60.0,60.0,60.0,60.0,60.0,60.0], 0.95),
  ('36bbf3eb-553b-41d8-90f3-a7a02b41ace4', 'fp_data_exfil_005', 'bh_large_egress_001', 'rp_base64_blobs_001', 'tls_custom_001', 'ja3_cobalt_001', ARRAY[120.0,30.0,90.0,45.0,180.0,60.0], 0.93),
  ('2723a948-d464-4359-a9aa-95c2f0cce820', 'fp_phish_006', 'bh_cred_submit_001', 'rp_fake_login_001', 'tls_safari_ios', 'ja3_ios_001', ARRAY[5.0,8.0,3.0,6.0,10.0], 0.55),
  ('a1a1d966-e653-4caf-8168-23f1dbb88c69', 'fp_recon_007', 'bh_dir_brute_001', 'rp_common_paths_001', 'tls_go_http', 'ja3_go_001', ARRAY[0.5,0.5,0.5,1.0,1.0,2.0], 0.68),
  ('0c255bda-3db6-4689-86d2-18f0a2aa95bc', 'fp_normal_008', 'bh_routine_001', 'rp_standard_web_001', 'tls_chrome_linux', 'ja3_linux_001', ARRAY[10.0,12.0,8.0,15.0,9.0], 0.15),
  ('79db50ed-bdd8-4ce2-b15a-5b86712f3c44', 'fp_clean_009', 'bh_office_001', 'rp_saas_apps_001', 'tls_safari_mac', 'ja3_mac_001', ARRAY[30.0,45.0,60.0,20.0,35.0], 0.05);

-- ============================================================================
-- 3. Sessions
-- ============================================================================
INSERT INTO sessions (entity_id, ip_address, user_agent, started_at, last_activity, is_active, metadata)
VALUES
  ('05abe677-a468-449f-a853-465e94e10576', '192.168.1.1', 'Mozilla/5.0 (Windows NT 10.0; Win64; x64)', now() - interval '2 days', now() - interval '1 hour', false, '{"page_views":142,"failed_auth":23,"endpoint_hits":["/api/login","/api/admin","/api/config"]}'::jsonb),
  ('05abe677-a468-449f-a853-465e94e10576', '10.0.1.50', 'Mozilla/5.0 (Windows NT 10.0; Win64; x64)', now() - interval '1 day', now() - interval '3 hours', false, '{"page_views":89,"failed_auth":5,"endpoint_hits":["/api/search","/api/users"]}'::jsonb),
  ('706e3aed-b496-4e6e-be8d-98974d4fa8c5', '192.168.1.100', 'python-requests/2.31.0', now() - interval '6 hours', now() - interval '30 min', true, '{"page_views":3400,"failed_auth":412,"endpoint_hits":["/api/login","/api/token","/api/refresh"]}'::jsonb),
  ('36bbf3eb-553b-41d8-90f3-a7a02b41ace4', '203.0.113.50', 'curl/8.4.0', now() - interval '12 hours', now() - interval '5 min', true, '{"page_views":56,"data_transfer_mb":2048,"endpoint_hits":["/api/data/export","/api/files/download"]}'::jsonb),
  ('2723a948-d464-4359-a9aa-95c2f0cce820', '10.0.1.200', 'Mozilla/5.0 (iPhone; CPU iPhone OS 17_2)', now() - interval '2 days', now() - interval '2 hours', true, '{"page_views":23,"failed_auth":1,"endpoint_hits":["/api/account","/api/payments"]}'::jsonb),
  ('a1a1d966-e653-4caf-8168-23f1dbb88c69', '192.168.50.10', 'Go-http-client/2.0', now() - interval '8 hours', now() - interval '4 hours', true, '{"page_views":560,"endpoint_hits":["/api/v1","/api/v2","/api/health","/api/.env","/api/admin"]}'::jsonb),
  ('0c255bda-3db6-4689-86d2-18f0a2aa95bc', '10.0.0.99', 'Mozilla/5.0 (X11; Linux x86_64)', now() - interval '1 day', now() - interval '1 day', false, '{"page_views":15,"endpoint_hits":["/api/dashboard","/api/reports"]}'::jsonb);

-- ============================================================================
-- 4. Risk History (time series of risk scores)
-- ============================================================================
INSERT INTO risk_history (entity_id, risk_score, confidence, components, recorded_at)
SELECT '05abe677-a468-449f-a853-465e94e10576', v, 0.85, '{"identity":0.8,"graph":0.75,"temporal":0.82,"behavioral":0.88}'::jsonb, now() - (i || ' days')::interval
FROM (VALUES (0.45),(0.50),(0.48),(0.55),(0.60),(0.58),(0.65),(0.70),(0.75),(0.80),(0.82),(0.85),(0.83),(0.85)) AS t(v)
CROSS JOIN (SELECT generate_series(0, 0) AS i) seq;

INSERT INTO risk_history (entity_id, risk_score, confidence, components, recorded_at)
SELECT '36bbf3eb-553b-41d8-90f3-a7a02b41ace4', v, 0.92, '{"identity":0.9,"graph":0.88,"temporal":0.91,"behavioral":0.95}'::jsonb, now() - (i || ' days')::interval
FROM (VALUES (0.30),(0.35),(0.40),(0.50),(0.55),(0.60),(0.70),(0.75),(0.80),(0.85),(0.88),(0.90),(0.91),(0.91)) AS t(v)
CROSS JOIN (SELECT generate_series(0, 0) AS i) seq;

-- ============================================================================
-- 5. Campaigns
-- ============================================================================
INSERT INTO campaigns (id, name, campaign_type, risk_score, entity_count, first_detected, last_detected, is_active, metadata)
VALUES
  ('b1a1d966-aaaa-4caf-8168-23f1dbb88c00', 'Operation SilentScan', 'reconnaissance', 0.78, 2, now() - interval '10 days', now() - interval '2 hours', true,
   '{"techniques":["T1595","T1046"],"target_ports":[22,80,443,8080,8443],"tools":["nmap","masscan"]}'::jsonb),
  ('b1a1d966-bbbb-4caf-8168-23f1dbb88c01', 'Credential Harvest Alpha', 'credential_theft', 0.85, 3, now() - interval '5 days', now() - interval '30 min', true,
   '{"techniques":["T1110","T1078"],"target_apps":["webmail","vpn","okta"],"success_rate":0.12}'::jsonb),
  ('b1a1d966-cccc-4caf-8168-23f1dbb88c02', 'Beacon Night', 'c2_communication', 0.91, 1, now() - interval '14 days', now() - interval '5 min', true,
   '{"techniques":["T1071","T1572"],"c2_protocol":"https","beacon_interval_sec":60,"data_exfil_estimated_gb":2.5}'::jsonb);

-- ============================================================================
-- 6. Evidence records
-- ============================================================================
INSERT INTO evidence (entity_id, source_layer, evidence_type, score, evidence_data, timestamp)
VALUES
  ('05abe677-a468-449f-a853-465e94e10576', 'identity', 'port_scan_detected', 0.82, '{"ports":[22,80,443,3389],"scan_duration_sec":120,"is_sequential":true}'::jsonb, now() - interval '3 days'),
  ('05abe677-a468-449f-a853-465e94e10576', 'temporal', 'velocity_anomaly', 0.75, '{"requests_per_min":340,"baseline_avg":45,"z_score":8.2}'::jsonb, now() - interval '1 day'),
  ('706e3aed-b496-4e6e-be8d-98974d4fa8c5', 'graph', 'known_bad_ip', 0.72, '{"threat_intel_feeds":["alienvault","abuseipdb"],"reports":3,"first_reported":"2024-01-15"}'::jsonb, now() - interval '2 days'),
  ('36bbf3eb-553b-41d8-90f3-a7a02b41ace4', 'identity', 'c2_beacon_pattern', 0.95, '{"beacon_interval_sec":60,"jitter":0.05,"dst_port":443,"ssl_ja3":"ja3_cobalt_001"}'::jsonb, now() - interval '6 hours'),
  ('36bbf3eb-553b-41d8-90f3-a7a02b41ace4', 'probability', 'data_exfil_probable', 0.91, '{"bytes_egress_mb":2048,"time_window_min":30,"dest_asn":"AS99999"}'::jsonb, now() - interval '12 hours'),
  ('2723a948-d464-4359-a9aa-95c2f0cce820', 'identity', 'phishing_page_access', 0.55, '{"url":"http://phish.internal/login","redirect_chain":2,"credential_capture":true}'::jsonb, now() - interval '4 days'),
  ('a1a1d966-e653-4caf-8168-23f1dbb88c69', 'oracle', 'recon_active', 0.62, '{"directories_probed":["/admin","/api","/.env","/backup","/config"],"http_verbs":["GET","POST","PUT","DELETE","OPTIONS"]}'::jsonb, now() - interval '1 day'),
  ('05abe677-a468-449f-a853-465e94e10576', 'probability', 'sql_injection_attempt', 0.88, '{"patterns":["union select","or 1=1","admin--"],"endpoint":"/api/search","blocked":true}'::jsonb, now() - interval '2 days');

-- ============================================================================
-- 7. Link entities to campaigns
-- ============================================================================
INSERT INTO campaign_history (campaign_id, event_type, risk_score, details, recorded_at)
VALUES
  ('b1a1d966-aaaa-4caf-8168-23f1dbb88c00', 'entity_joined', 0.78, '{"entity_id":"05abe677-a468-449f-a853-465e94e10576","ip":"192.168.1.1"}'::jsonb, now() - interval '10 days'),
  ('b1a1d966-aaaa-4caf-8168-23f1dbb88c00', 'entity_joined', 0.72, '{"entity_id":"706e3aed-b496-4e6e-be8d-98974d4fa8c5","ip":"192.168.1.100"}'::jsonb, now() - interval '8 days'),
  ('b1a1d966-bbbb-4caf-8168-23f1dbb88c01', 'entity_joined', 0.85, '{"entity_id":"05abe677-a468-449f-a853-465e94e10576","ip":"192.168.1.1"}'::jsonb, now() - interval '5 days'),
  ('b1a1d966-bbbb-4caf-8168-23f1dbb88c01', 'entity_joined', 0.72, '{"entity_id":"706e3aed-b496-4e6e-be8d-98974d4fa8c5","ip":"192.168.1.100"}'::jsonb, now() - interval '4 days'),
  ('b1a1d966-bbbb-4caf-8168-23f1dbb88c01', 'entity_joined', 0.55, '{"entity_id":"2723a948-d464-4359-a9aa-95c2f0cce820","ip":"10.0.1.200"}'::jsonb, now() - interval '3 days'),
  ('b1a1d966-cccc-4caf-8168-23f1dbb88c02', 'entity_joined', 0.91, '{"entity_id":"36bbf3eb-553b-41d8-90f3-a7a02b41ace4","ip":"203.0.113.50"}'::jsonb, now() - interval '14 days');

-- ============================================================================
-- 8. Update entity risk scores
-- ============================================================================
UPDATE entities SET
  risk_score = 0.85,
  last_seen = now() - interval '1 hour'
WHERE id = '05abe677-a468-449f-a853-465e94e10576';

UPDATE entities SET
  risk_score = 0.91,
  last_seen = now() - interval '5 minutes'
WHERE id = '36bbf3eb-553b-41d8-90f3-a7a02b41ace4';

UPDATE entities SET
  risk_score = 0.72,
  last_seen = now() - interval '30 minutes'
WHERE id = '706e3aed-b496-4e6e-be8d-98974d4fa8c5';

SELECT 'Seed complete!' AS status;
SELECT id, ip_address, risk_score FROM entities ORDER BY risk_score DESC;
