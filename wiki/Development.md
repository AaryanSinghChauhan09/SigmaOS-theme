# Development

## AI-agent rules

These rules apply to any AI agent working in this repository.

1. **Read before writing.** Open every file you intend to edit before making changes.
2. **Minimal diff.** Make only the changes the task requires. No opportunistic refactors.
3. **Verify locally.** Run `cargo fmt --check`, `cargo clippy -- -D warnings`, and `cargo test` before committing.
4. **Atomic commits.** One logical change per commit. Record the commands and their outcome in the commit message.
5. **No force-push.** Never rewrite history on `main`.
6. **No release tags.** This is a rolling-release project; tags are not created.
7. **Env-var overrides for every binary call.** Any external binary invoked by the code must be overridable via an environment variable so tests can substitute a stub.
8. **Atomic state writes.** Write state to a `.tmp` sibling, `chmod 0600`, then `rename` over the target.
9. **`#![forbid(unsafe_code)]` at every crate root.** No exceptions.
10. **`tracing` only.** Use `tracing::{debug,info,warn,error}` macros. Do not add `log` or `env_logger`.
11. **Product decisions stop the loop.** If a fix would change user-visible behaviour or the public API, stop and ask via `send_message(severity: "warning")`.
12. **SigmaOS identity in user-facing output.** Do not mention external project names (Catppuccin, Tokyo Night, etc.) in CLI output or error messages — only use SigmaOS or the theme slug.

## Setup

```bash
git clone https://github.com/AaryanSinghChauhan09/SigmaOS-theme
cd SigmaOS-theme
cargo build
cargo test
```

Requires Rust stable (1.70+).

## CI

The CI pipeline (`.github/workflows/ci.yml`) runs:

1. `cargo fmt --all -- --check`
2. `cargo clippy --all-targets --all-features -- -D warnings`
3. `cargo build --verbose`
4. `cargo test --verbose`

All steps must pass before merge.

## Adding a new theme

1. Add a `Theme { .. }` entry to `builtin_themes()` in `src/lib.rs`.
2. Place the wallpaper file reference in `/usr/share/sigmaos/wallpapers/<slug>.jpg`.
3. Add a row to the [Theme Reference](Theme-Reference.md) table.
4. Add a test to `tests/integration_test.rs` asserting the new name appears in `list()`.
5. Run the full CI check locally before pushing.
