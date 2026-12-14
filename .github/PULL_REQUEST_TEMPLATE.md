## What this changes

<!-- One or two sentences. What behaviour is different after this merges? -->

## Why

<!-- The problem this solves. Link the issue if there is one: Closes #123 -->

## How

<!-- The approach, and anything a reviewer should look at closely. -->

## Verification

<!-- What you actually ran. Paste the commands and their result. -->

```
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --lib
cargo test --workspace --test integration
```

## Checklist

- [ ] One logical change — no unrelated refactors bundled in
- [ ] Tests added or updated, and they fail without this change
- [ ] `ARCHITECTURE.md` updated if a crate, table, route, or layer vote was added
- [ ] `README.md` updated if configuration, ports, or setup changed
- [ ] No secrets, tokens, or credentials in the diff
- [ ] No new `unwrap()` / `expect()` on a fallible path
- [ ] Migration added rather than an existing one edited (if schema changed)
