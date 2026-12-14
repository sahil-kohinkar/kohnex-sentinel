import http from 'k6/http';
import { check, sleep } from 'k6';
import { Rate } from 'k6/metrics';

const API_BASE = __ENV.API_BASE || 'http://localhost:8080';
const API_KEY = __ENV.API_KEY || 'kohnex-dev-key';

const headers = {
  'X-API-Key': API_KEY,
  'Content-Type': 'application/json',
};

const cveFail = new Rate('cve_errors');
const searchFail = new Rate('search_errors');

export const options = {
  stages: [
    { duration: '30s', target: 5 },
    { duration: '1m', target: 15 },
    { duration: '30s', target: 5 },
    { duration: '30s', target: 0 },
  ],
  thresholds: {
    http_req_duration: ['p(95)<5000'],
    http_req_failed: ['rate<0.05'],
    cve_errors: ['rate<0.1'],
    search_errors: ['rate<0.1'],
  },
};

export default function () {
  // Search endpoint
  const searchRes = http.get(`${API_BASE}/search?q=test`, { headers });
  const searchOk = check(searchRes, {
    'search status 200': (r) => r.status === 200,
    'search has body': (r) => r.body.length > 0,
  });
  searchFail.add(!searchOk);
  sleep(0.5);

  // CVE list mappings
  const cveListRes = http.get(`${API_BASE}/cve/mappings?limit=20`, { headers });
  const cveListOk = check(cveListRes, {
    'cve list status 200': (r) => r.status === 200,
  });
  cveFail.add(!cveListOk);
  sleep(0.5);

  // Export endpoints
  const exportEntitiesRes = http.get(`${API_BASE}/export/entities`, { headers });
  check(exportEntitiesRes, {
    'export entities status 200': (r) => r.status === 200,
    'export entities is csv': (r) => (r.headers['Content-Type'] || '').includes('text/csv'),
  });

  const exportIocsRes = http.get(`${API_BASE}/export/iocs`, { headers });
  check(exportIocsRes, {
    'export iocs status 200': (r) => r.status === 200,
  });

  const exportCampaignsRes = http.get(`${API_BASE}/export/campaigns`, { headers });
  check(exportCampaignsRes, {
    'export campaigns status 200': (r) => r.status === 200,
  });

  const exportAuditRes = http.get(`${API_BASE}/export/audit-logs`, { headers });
  check(exportAuditRes, {
    'export audit-logs status 200': (r) => r.status === 200,
  });

  sleep(1);
}
