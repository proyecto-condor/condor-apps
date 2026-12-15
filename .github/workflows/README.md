# `.github/workflows`

Continuous integration on GitHub Actions. The repository is public, so it consumes no minutes.

| Workflow | When it runs | What it checks |
|---|---|---|
| [`rust.yml`](rust.yml) | Every PR and push to `main` (no path filter: they are required checks) | `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test` (including the Android core without HTTP) and `cargo deny check bans licenses sources` |
| [`android.yml`](android.yml) | Every PR and push to `main` | Android lint, native boundary tests and three-ABI AAR build |
| [`ios.yml`](ios.yml) | PRs and pushes to `main` that touch `ios/`, `crates/` or the build script | Builds `CondorCore.xcframework` and the app for the iOS Simulator, unsigned (macOS runner) |
| [`security.yml`](security.yml) | Every PR and push to `main` | Secrets in history with gitleaks |
| [`security.yml`](security.yml) | Mondays at 11:17 UTC and manually | New vulnerabilities in dependencies (`cargo deny check advisories`) |

## Rules

- Each action is pinned by commit SHA, with the version in a comment. Never `@v4` or `@main`.
- Minimal permissions: `contents: read`, no credentials persisted in the checkout.
- The Rust version is pinned in `rust-toolchain.toml`; bumping it goes in its own PR.
- Only old runs of the same PR are cancelled, never those of `main`.
- What runs in CI can be run the same way locally; the "done" command is in `CLAUDE.md`.
- The benchmark doesn't run here: shared runners give timings that are useless for comparison.
