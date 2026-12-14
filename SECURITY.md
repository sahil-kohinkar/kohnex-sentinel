# Security Policy

Kohnex Sentinel is a security product. We take reports about it seriously and we will not
penalise anyone who reports a vulnerability in good faith.

## Reporting a vulnerability

**Do not open a public issue, pull request, or discussion for a security vulnerability.**

Report privately through either channel:

1. **GitHub Private Vulnerability Reporting** — the *Security* tab of this repository →
   *Report a vulnerability*. This is preferred; it keeps the thread, the fix, and the advisory
   in one place.
2. **Email** — `security@kohnex.com` with `[SECURITY]` in the subject line.

Include:

- A description of the issue and the component affected (crate, route, migration, dashboard).
- Reproduction steps or a proof of concept.
- The version or commit you tested against.
- Your assessment of impact, and any conditions required to exploit it.
- Whether you intend to publish, and on what timeline.

If you need to send something encrypted, say so in a first plaintext message and we will
exchange keys.

## What to expect

| Stage | Target |
|---|---|
| Acknowledgement of your report | 3 business days |
| Initial triage and severity assessment | 10 business days |
| Fix or mitigation plan communicated | 30 days |
| Coordinated disclosure | by agreement, default 90 days |

We will keep you informed if a timeline slips, and we will credit you in the advisory unless
you ask us not to.

## Scope

**In scope**

- The Rust workspace: `crates/`, `apps/api-gateway/`, `enhancements/`
- The dashboard: `apps/dashboard/`
- Database migrations and schema in `infra/postgres/`
- Container and Compose configuration
- Authentication, authorization, and session handling in the gateway

**Out of scope**

- Vulnerabilities in third-party dependencies — report those upstream. If a dependency issue
  is exploitable through Kohnex specifically, that *is* in scope; tell us.
- Findings that require a already-compromised host, physical access, or a malicious
  administrator.
- Missing hardening headers with no demonstrated impact.
- Automated scanner output with no working proof of concept.
- Denial of service through raw traffic volume against a deployment you do not own.
- Social engineering of maintainers or contributors.

## Safe harbour

We will not pursue legal action against researchers who:

- Test against their own deployment of this software, not against infrastructure they do not own.
- Avoid accessing, modifying, or exfiltrating data that is not theirs.
- Avoid degrading service for other users.
- Give us reasonable time to fix the issue before publishing.
- Act in good faith throughout.

If you are unsure whether your testing falls inside this policy, ask first at
`security@kohnex.com`. We would rather answer a question than receive a report about a test we
did not sanction.

## Supported versions

The project is pre-1.0. Security fixes land on `main` and are released as patch versions.
There are no maintained backport branches yet; this section will be updated at 1.0.
