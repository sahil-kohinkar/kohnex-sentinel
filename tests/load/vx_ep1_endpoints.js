import http from 'k6/http';
import { check, sleep } from 'k6';
import { Rate } from 'k6/metrics';

const API_BASE = __ENV.API_BASE || 'http://localhost:8080';
const API_KEY = __ENV.API_KEY || 'kohnex-dev-key';

const headers = {
  'X-API-Key': API_KEY,
  'Content-Type': 'application/json',
};

const habituationFail = new Rate('habituation_errors');
const vectorFail = new Rate('vector_errors');
const associationFail = new Rate('association_errors');

export const options = {
  stages: [
    { duration: '1m', target: 10 },
    { duration: '2m', target: 30 },
    { duration: '1m', target: 10 },
    { duration: '1m', target: 0 },
  ],
  thresholds: {
    http_req_duration: ['p(95)<3000'],
    http_req_failed: ['rate<0.05'],
    habituation_errors: ['rate<0.1'],
    vector_errors: ['rate<0.1'],
    association_errors: ['rate<0.1'],
  },
};

function randomEntityId() {
  const ids = [
    '00000000-0000-0000-0000-000000000001',
    '00000000-0000-0000-0000-000000000002',
    '00000000-0000-0000-0000-000000000003',
    '00000000-0000-0000-0000-000000000004',
    '00000000-0000-0000-0000-000000000005',
  ];
  return ids[Math.floor(Math.random() * ids.length)];
}

export default function () {
  const entityId = randomEntityId();

  // Habituation endpoints
  const h1 = http.post(`${API_BASE}/habituation/train`, JSON.stringify({
    entity_id: entityId,
    features: { login_rate: Math.random() * 10, api_call_rate: Math.random() * 50 },
  }), { headers });
  habituationFail.add(!h1.status === 200);

  const h2 = http.get(`${API_BASE}/habituation/score/${entityId}`, { headers });
  habituationFail.add(!h2.status === 200);
  check(h2, { 'habituation score loaded': (r) => r.status === 200 });

  // Threat Vector endpoints
  const v1 = http.post(`${API_BASE}/vector/ingest`, JSON.stringify({
    entity_id: entityId,
    signals: [
      { type: 'login_anomaly', value: Math.random(), weight: 0.8 },
      { type: 'data_exfil', value: Math.random(), weight: 0.6 },
    ],
  }), { headers });
  vectorFail.add(!v1.status === 200);

  const v2 = http.get(`${API_BASE}/vector/profile/${entityId}`, { headers });
  vectorFail.add(!v2.status === 200);
  check(v2, { 'threat vector profile loaded': (r) => r.status === 200 });

  // Associative Memory endpoints
  const a1 = http.post(`${API_BASE}/association/link`, JSON.stringify({
    source_id: entityId,
    target_id: randomEntityId(),
    relation_type: 'co_access',
    strength: Math.random(),
  }), { headers });
  associationFail.add(!a1.status === 200);

  const a2 = http.get(`${API_BASE}/association/network/${entityId}?depth=2`, { headers });
  associationFail.add(!a2.status === 200);
  check(a2, { 'association network loaded': (r) => r.status === 200 });

  sleep(1);
}

export function setup() {
  const res = http.get(`${API_BASE}/health`);
  check(res, { 'health check passed': (r) => r.status === 200 });
}
