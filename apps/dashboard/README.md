# Kohnex Sentinel — Dashboard

Next.js 16 / React 19 front end for the Kohnex Sentinel VX gateway.

## Running locally

The gateway must be reachable. Start it first:

```bash
# from the repository root
cargo run -p kohnex-api-gateway
```

Then:

```bash
npm install
npm run dev
```

Open http://localhost:3000.

## Environment

| Variable | Default | Description |
|---|---|---|
| `NEXT_PUBLIC_API_URL` | `http://localhost:8080` | Base URL of the API gateway |

Set it in `.env.local` for local overrides. Only `NEXT_PUBLIC_*` variables reach the browser —
never put a secret in one.

## Routes

| Route | Purpose |
|---|---|
| `/` | Overview — aggregate risk, recent decisions |
| `/live` | Live event stream over SSE |
| `/alerts` | Alert list and triage |
| `/entities` | Entity browser |
| `/entities/[id]` | Entity detail |
| `/search` | Cross-entity query |
| `/graph` | Entity relationship network (`vis-network`) |
| `/temporal` | Forecasting and attack-chain prediction |
| `/probability` | Bayesian risk scores and confidence |
| `/oracle` | Quorum decisions and their evidence |
| `/identity` | Fingerprints and threat DNA |
| `/campaigns` | Campaign clusters and history |
| `/evidence` | Preserved artefacts |
| `/threat-intel` | IOC management |
| `/habituation` | Noise-suppression patterns |
| `/vector` | Threat-vector graph |
| `/association` | Associative memory patterns |
| `/mitre` | MITRE ATT&CK technique mapping |
| `/cve` | CVE correlation |
| `/threats` | Combined threat view |
| `/audit` | Audit log |
| `/export` | Data export |
| `/webhooks` | Webhook registration |
| `/settings/data-retention` | Retention policy |
| `/llm` | LLM gateway activity |
| `/llm/rules` | Prompt-inspection rules |
| `/login` | Authentication |

## Scripts

| Command | Description |
|---|---|
| `npm run dev` | Development server with hot reload |
| `npm run build` | Production build |
| `npm run start` | Serve the production build |
| `npm run lint` | ESLint |

## Structure

```
src/
├── app/          # App Router pages and layouts
├── components/   # Shared UI
└── lib/          # API client, auth, formatting helpers
```

Data fetching lives in `src/lib/`. Components stay presentational where possible; server
components are the default and `"use client"` is used only where interactivity requires it.

## Building for production

```bash
npm run build
npm run start
```

Or build the container from the repository root:

```bash
docker compose up --build dashboard
```
