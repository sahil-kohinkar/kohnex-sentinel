import http from 'k6/http';
import { check, sleep } from 'k6';
import { Rate, Trend } from 'k6/metrics';

const API_BASE = __ENV.API_BASE || 'http://localhost:8080';
const API_KEY = __ENV.API_KEY || 'kohnex-dev-key';

const headers = {
  'X-API-Key': API_KEY,
};

const alertsFailRate = new Rate('alerts_errors');
const alertsDuration = new Trend('alerts_duration');

export const options = {
  stages: [
    { duration: '30s', target: 20 },
    { duration: '1m', target: 50 },
    { duration: '30s', target: 100 },
    { duration: '1m', target: 100 },
    { duration: '30s', target: 0 },
  ],
  thresholds: {
    http_req_duration: ['p(95)<1000'],
    http_req_failed: ['rate<0.01'],
    alerts_errors: ['rate<0.05'],
  },
};

export default function () {
  // 1. Recent alerts
  const start = Date.now();
  const recentRes = http.get(`${API_BASE}/alerts/recent`, { headers });
  alertsDuration.add(Date.now() - start);
  const passed = check(recentRes, {
    'recent alerts loaded': (r) => r.status === 200,
    'alerts is array': (r) => {
      try {
        const body = JSON.parse(r.body);
        return Array.isArray(body);
      } catch { return false; }
    },
  });
  alertsFailRate.add(!passed);

  // 2. Alerts with limit
  const limitRes = http.get(`${API_BASE}/alerts?limit=10`, { headers });
  check(limitRes, { 'alerts with limit': (r) => r.status === 200 });

  // 3. SSE health
  const sseHealthRes = http.get(`${API_BASE}/events/health`, { headers });
  check(sseHealthRes, { 'SSE health': (r) => r.status === 200 });

  sleep(0.5);
}

export function setup() {
  const res = http.get(`${API_BASE}/health`);
  check(res, { 'health check passed': (r) => r.status === 200 });
}
