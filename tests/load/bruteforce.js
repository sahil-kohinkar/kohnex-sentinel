import http from 'k6/http';
import { check, sleep } from 'k6';

export const options = {
  thresholds: {
    http_req_duration: ['avg<500', 'p(95)<2000'],
  },
};

const BASE_URL = 'http://localhost:8080';
const EMAIL = 'admin@kohnex.com';
const RIGHT_PW = 'kohnex';

export default function () {
  const idx = __VU * 100 + __ITER;
  const pw = idx === 500 ? RIGHT_PW : `wrongpass_${idx}`;
  const payload = JSON.stringify({ email: EMAIL, password: pw });
  const params = { headers: { 'Content-Type': 'application/json' } };
  const res = http.post(`${BASE_URL}/auth/login`, payload, params);
  check(res, {
    'status is 200, 401, or 429': (r) => [200, 401, 429].includes(r.status),
  });
}
