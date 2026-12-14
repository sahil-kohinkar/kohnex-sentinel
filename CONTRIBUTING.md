# Contributing to Kohnex Sentinel

Thanks for taking the time to contribute. This document covers what you need to get a change
merged.

## Before you start

- **Bugs and small fixes** — open a pull request directly.
- **New features or architectural changes** — open an issue first so we can agree on the shape
  before you write code. This avoids wasted work on both sides.
- **Security issues** — do **not** open an issue. Follow [SECURITY.md](SECURITY.md).

## Development setup

**Requirements:** Rust 1.75+, Node 20+, Docker with Compose v2.

```bash
git clone https://github.com/sahil-kohinkar/kohnex-sentinel.git
cd kohnex-sentinel

cp .env.example .env
# Fill in JWT_SECRET and API_KEY

docker compose up -d postgres redis nats
cargo build --workspace
```

Frontend:

```bash
cd apps/dashboard
npm install
npm run dev
```

### Windows without Visual Studio

The default Windows Rust target is `x86_64-pc-windows-msvc`, which needs the MSVC
linker from Visual Studio Build Tools. If you do not have those installed, use the GNU
target instead — it links against mingw-w64, which ships with MSYS2:

```powershell
rustup toolchain install 1.100.1-x86_64-pc-windows-gnu
$env:Path = "C:\msys64\mingw64\bin;$env:Path"
cargo +1.100.1-x86_64-pc-windows-gnu check --workspace --all-targets
```

`ring` (pulled in by `async-nats`) compiles C, so a working `gcc` must be on `PATH`.
The `+toolchain` argument overrides `rust-toolchain.toml` for that invocation only.

To keep build output off a small system drive, set `CARGO_TARGET_DIR` to a roomier
location before building.

## Before you open a pull request

Run the same checks CI runs. A pull request that fails these will not be reviewed.

```bash
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --lib
cargo test --workspace --test integration
```

Frontend:

```bash
cd apps/dashboard
npm run lint
npm run build
```

Integration tests need live Postgres, Redis, and NATS. `docker compose up -d postgres redis nats`
is enough.

## Code standards

**Rust**

- No `unwrap()` or `expect()` on anything that can fail at runtime. Return a typed error.
- Errors are `thiserror` enums in the crate that owns them; `anyhow` is not used in library code.
- All I/O is async. Do not block the runtime.
- New public items get a doc comment explaining *why*, not restating the signature.
- Every new crate goes in the workspace `members` list and gets a row in `ARCHITECTURE.md`.

**TypeScript / React**

- Strict mode is on. No `any` without a comment justifying it.
- Server components by default; `"use client"` only where interactivity requires it.
- Data fetching goes through `src/lib/`, not inline in components.

**SQL**

- Migrations are numbered sequentially and never edited after merge. Add a new one.
- Every migration is reversible in principle — document the rollback in a comment if it is not.
- Indexes are added with the query they serve in a comment.

## Commit messages

Conventional Commits:

```
feat(oracle): add threat-intel layer to quorum vote
fix(identity): handle missing user-agent without panicking
docs(readme): correct migration count
refactor(storage): extract pool retry into helper
test(graph): cover cyclic relationship traversal
chore(ci): pin postgres service image
```

Scope is the crate or area. Keep the subject under 72 characters, imperative mood, no trailing
period. Explain *why* in the body when the change is not self-evident.

## Pull request expectations

- One logical change per pull request. Unrelated refactors get their own PR.
- Include a test that fails before your change and passes after, for bug fixes.
- Update `ARCHITECTURE.md` if you add a crate, table, route, or layer vote.
- Update `README.md` if you change configuration, ports, or the quick-start flow.
- Describe what you verified, not what you assume. "Ran `cargo test --workspace`, all green" is
  useful; "should work" is not.

## Review

A maintainer reviews every pull request. Expect comments on error handling, test coverage, and
whether the change belongs in the layer it was placed in. Reviews are direct — that is not
hostility, it is the standard the codebase is held to.

## License

By contributing, you agree that your contributions are licensed under the
[Apache License, Version 2.0](LICENSE), and you confirm you have the right to submit them.
