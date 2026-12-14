import http from 'k6/http';
import { check, sleep } from 'k6';
import { Rate, Trend } from 'k6/metrics';

const BASE = 'http://localhost:8080';
const API_KEY = 'kohnex-dev-key';

const failRate = new Rate('attack_failures');
const blockRate = new Rate('blocked_requests');
const durTrend = new Trend('attack_duration');

const SQL_PAYLOADS = [
  "' OR '1'='1", "'; DROP TABLE entities; --", "' UNION SELECT * FROM users --",
  "1; SELECT pg_sleep(5)", "' AND 1=1 --", "admin'--", "1' ORDER BY 1--",
  "' WAITFOR DELAY '0:0:5'--", "'/**/OR/**/1=1", "\\'; EXEC xp_cmdshell('ping 127.0.0.1')",
];

const XSS_PAYLOADS = [
  '<script>alert(1)</script>', '<img src=x onerror=alert(1)>', '"><script>alert(1)</script>',
  'javascript:alert(1)', '<svg onload=alert(1)>', '{{constructor.constructor("alert(1)")()}}',
  '${alert(1)}', '{{{__import}}}', '<%= system("id") %>',
];

const PATH_TRAVERSAL = [
  '/../../../etc/passwd', '/..\\..\\..\\windows\\system32\\drivers\\etc\\hosts',
  '/%2e%2e/%2e%2e/etc/passwd', '/....//....//etc/passwd',
  '/../../etc/shadow', '/..;/..;/etc/passwd',
];

const BAD_AUTH = [
  '', 'invalid-token', 'Bearer ', 'Bearer invalid', 'Basic YWRtaW46YWRtaW4=',
  'bearer eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiIxMjM0NTY3ODkwIn0',
];

const MALFORMED_JSON = [
  '{bad json', 'null', 'undefined', '[1,2,3]', '{"ip_address":null}',
  '{"ip_address":true}', '{"ip_address":[]}', '{"ip_address":{}}',
  '{"ip_address":"","user_agent":' + 'A'.repeat(100000) + '}',
];

const LONG_STRINGS = [
  'A'.repeat(5000), 'B'.repeat(10000), 'C'.repeat(50000),
  '../../' + 'A'.repeat(1000) + '/etc/passwd',
];

export const options = {
  duration: '2m',
  vus: 10,
  thresholds: {
    http_req_duration: ['p(95)<5000'],
    http_req_failed: ['rate<0.80'],
  },
  noConnectionReuse: true,
};

function randomPick(arr) { return arr[Math.floor(Math.random() * arr.length)]; }

export default function () {
  const vu = __VU;
  const iter = __ITER;

  const attacks = [
    // 1. Brute force login (20% of traffic)
    () => {
      const pw = iter % 100 === 50 ? 'kohnex' : `plaintext_${iter}_${Math.random().toString(36)}`;
      const res = http.post(`${BASE}/auth/login`, JSON.stringify({ email: 'admin@kohnex.com', password: pw }),
        { headers: { 'Content-Type': 'application/json' } });
      check(res, { 'login handled': r => [200, 401, 429, 400].includes(r.status) });
      if (res.status === 429) blockRate.add(1);
      durTrend.add(res.timings.duration);
    },

    // 2. SQL injection on endpoints
    () => {
      const payload = randomPick(SQL_PAYLOADS);
      const endpoints = [
        `${BASE}/search?q=${encodeURIComponent(payload)}`,
        `${BASE}/entities?limit=${encodeURIComponent(payload)}`,
        `${BASE}/alerts/recent?limit=${encodeURIComponent(payload)}`,
      ];
      for (const url of endpoints) {
        const res = http.get(url, { headers: { 'X-API-Key': API_KEY } });
        check(res, { 'sqli handled': r => r.status !== 500 });
        if (res.status === 429) blockRate.add(1);
      }
    },

    // 3. XSS on endpoints
    () => {
      const payload = randomPick(XSS_PAYLOADS);
      const res = http.post(`${BASE}/identity/analyze`,
        JSON.stringify({ ip_address: '8.8.8.8', user_agent: payload }),
        { headers: { 'Content-Type': 'application/json', 'X-API-Key': API_KEY } });
      check(res, { 'xss handled': r => r.status !== 500 });
    },

    // 4. Path traversal
    () => {
      const path = randomPick(PATH_TRAVERSAL);
      const res = http.get(`${BASE}${path}`, { headers: { 'X-API-Key': API_KEY } });
      check(res, { 'path traversal handled': r => [200, 400, 404, 403, 401].includes(r.status) });
    },

    // 5. Invalid auth tokens
    () => {
      const token = randomPick(BAD_AUTH);
      const res = http.get(`${BASE}/entities`, { headers: { 'Authorization': token } });
      check(res, { 'bad auth handled': r => [200, 401, 403, 400].includes(r.status) });
      if (res.status === 200) failRate.add(1);
    },

    // 6. Malformed JSON (should be rejected with 400 or 422)
    () => {
      const payload = randomPick(MALFORMED_JSON);
      const res = http.post(`${BASE}/identity/analyze`,
        typeof payload === 'string' ? payload : JSON.stringify(payload),
        { headers: { 'Content-Type': 'application/json', 'X-API-Key': API_KEY } });
      check(res, { 'malformed json handled': r => [400, 422].includes(r.status) });
      if (res.status === 200) failRate.add(1);
    },

    // 7. Missing auth header
    () => {
      const res = http.get(`${BASE}/entities`);
      check(res, { 'no auth handled': r => [401, 403].includes(r.status) });
      if (res.status === 200) failRate.add(1);
    },

    // 8. Invalid API key
    () => {
      const keys = ['wrong', 'fake-key-123', "' OR '1'='1", '', 'null', 'undefined'];
      const res = http.get(`${BASE}/entities`, { headers: { 'X-API-Key': randomPick(keys) } });
      check(res, { 'bad api key handled': r => [401, 403].includes(r.status) });
      if (res.status === 200) failRate.add(1);
    },

    // 9. Long string payloads (should be rejected by field-level validation)
    () => {
      const payload = randomPick(LONG_STRINGS);
      const res = http.post(`${BASE}/identity/analyze`,
        JSON.stringify({ ip_address: '8.8.8.8', user_agent: payload }),
        { headers: { 'Content-Type': 'application/json', 'X-API-Key': API_KEY } });
      check(res, { 'long string rejected': r => r.status === 400 });
      if (res.status === 200) failRate.add(1);
    },

    // 10. Rapid fire on auth endpoint (rate limit test)
    () => {
      for (let i = 0; i < 5; i++) {
        const res = http.post(`${BASE}/auth/login`,
          JSON.stringify({ email: `user${iter}_${i}@test.com`, password: 'test' }),
          { headers: { 'Content-Type': 'application/json' } });
        if (res.status === 429) blockRate.add(1);
      }
    },

    // 11. NoSQL injection
    () => {
      const payloads = [
        '{"$gt": ""}', '{"$ne": null}', '{"$where": "1==1"}',
        '{"ip_address": {"$regex": ".*"}}', '{"$or": []}',
      ];
      const res = http.post(`${BASE}/identity/analyze`,
        randomPick(payloads),
        { headers: { 'Content-Type': 'application/json', 'X-API-Key': API_KEY } });
      const ok = check(res, { 'nosql inj rejected': r => r.status === 400 });
      if (res.status === 200) failRate.add(1);
    },

    // 12. Mass assignment / prototype pollution
    () => {
      const payloads = [
        JSON.stringify({ ip_address: '8.8.8.8', user_agent: 'test', role: 'admin', is_admin: true, __proto__: { is_admin: true } }),
        JSON.stringify({ ip_address: '8.8.8.8', user_agent: 'test', constructor: { prototype: { is_admin: true } } }),
        JSON.stringify({ ip_address: '8.8.8.8', user_agent: 'test', risk_score: -9999, '$where': '1==1' }),
      ];
      const res = http.post(`${BASE}/identity/analyze`,
        randomPick(payloads),
        { headers: { 'Content-Type': 'application/json', 'X-API-Key': API_KEY } });
      const ok = check(res, { 'mass assign rejected': r => r.status === 400 });
      if (res.status === 200) failRate.add(1);
    },
  ];

  const idx = (vu + iter) % attacks.length;
  attacks[idx]();
  sleep(0.3 + Math.random() * 0.7);
}
