# Kohnex Sentinel - k6 Load Tests

## Prerequisites

Install k6:

```powershell
winget install k6
# or
choco install k6
```

## Scripts

| Script | Description |
|--------|-------------|
| `decision_flow.js` | Entity listing, detail view, decision generation, risk history |
| `alerts_sse.js` | Alerts listing, SSE health, high-concurrency endpoint stress |
| `vx_ep1_endpoints.js` | VX-EP1 endpoints: habituation, threat vector, associative memory |

## Usage

### Quick run (10 virtual users, 30s)

```powershell
k6 run tests\load\decision_flow.js
```

### Custom API base/key

```powershell
$env:API_BASE = "http://localhost:8080"
$env:API_KEY = "kohnex-dev-key"
k6 run tests\load\alerts_sse.js
```

### Full soak test (all three in sequence)

```powershell
k6 run tests\load\decision_flow.js --summary-export=results_decision.json
k6 run tests\load\alerts_sse.js --summary-export=results_alerts.json
k6 run tests\load\vx_ep1_endpoints.js --summary-export=results_vxep1.json
```

### HTML report

```powershell
k6 run tests\load\decision_flow.js --out json=k6-report.json
# Then use k6-reporter or https://github.com/benc-uk/k6-reporter
```
