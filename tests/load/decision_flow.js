import http from 'k6/http';
import { check, sleep } from 'k6';
import { Rate, Trend } from 'k6/metrics';

const API_BASE = __ENV.API_BASE || 'http://localhost:8080';
const API_KEY = __ENV.API_KEY || 'kohnex-dev-key';

const headers = {
  'X-API-Key': API_KEY,
  'Content-Type': 'application/json',
};

const decisionFailRate = new Rate('decision_errors');
const decisionDuration = new Trend('decision_duration');
const entityLoadDuration = new Trend('entity_load_duration');

export const options = {
  stages: [
    { duration: '30s', target: 10 },
    { duration: '1m', target: 25 },
    { duration: '30s', target: 50 },
    { duration: '1m', target: 50 },
    { duration: '30s', target: 0 },
  ],
  thresholds: {
    http_req_duration: ['p(95)<2000'],
    http_req_failed: ['rate<0.05'],
    decision_errors: ['rate<0.1'],
  },
};

export function setup() {
  const res = http.get(`${API_BASE}/health`);
  check(res, { 'health check passed': (r) => r.status === 200 });
  return {};
}

export default function () {
  // 1. List entities
  const entitiesRes = http.get(`${API_BASE}/entities?limit=20`, { headers });
  check(entitiesRes, { 'entities listed': (r) => r.status === 200 });

  let entities = [];
  try {
    entities = JSON.parse(entitiesRes.body);
  } catch { /* ignore */ }

  if (entities.length > 0) {
    const entity = entities[Math.floor(Math.random() * entities.length)];
    const entityId = entity.id || entity.entity_id;

    // 2. Get entity detail
    const detailStart = Date.now();
    const detailRes = http.get(`${API_BASE}/entities/${entityId}`, { headers });
    entityLoadDuration.add(Date.now() - detailStart);
    check(detailRes, { 'entity detail loaded': (r) => r.status === 200 });

    // 3. Generate a decision
    const decisionPayload = JSON.stringify({
      entity_id: entityId,
      features: {
        login_attempts: Math.floor(Math.random() * 10),
        data_access_count: Math.floor(Math.random() * 100),
        ip_reputation: Math.random(),
        geolocation_risk: Math.random(),
        device_trust_score: Math.random(),
        behavioral_anomaly: Math.random(),
      },
    });

    const decisionStart = Date.now();
    const decisionRes = http.post(`${API_BASE}/decision/generate`, decisionPayload, { headers });
    decisionDuration.add(Date.now() - decisionStart);

    const passed = check(decisionRes, {
      'decision generated': (r) => r.status === 200,
      'decision has action': (r) => {
        try { return JSON.parse(r.body).action !== undefined; }
        catch { return false; }
      },
    });
    decisionFailRate.add(!passed);

    // 4. Get risk history
    const riskRes = http.get(`${API_BASE}/entities/${entityId}/risk-history?days=7`, { headers });
    check(riskRes, { 'risk history loaded': (r) => r.status === 200 });
  }

  // 5. Oracle health check
  const oracleRes = http.get(`${API_BASE}/oracle/health`, { headers });
  check(oracleRes, { 'oracle health': (r) => r.status === 200 });

  sleep(1);
}

export function teardown() {
  // no-op
}
