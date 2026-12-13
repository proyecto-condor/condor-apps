# Workflows

CI runs on pull requests and pushes to `main` without path filters, so required
checks always report. The public repository uses GitHub-hosted runners.

| Workflow | Checks |
| --- | --- |
| `rust.yml` | Rust formatting, clippy, tests and dependency license/source checks. |
| `android.yml` | Android network/core lint, native boundary tests and three-ABI core AAR build. |
| `security.yml` | Gitleaks on PRs and pushes; dependency advisories weekly and manually. |

Actions are pinned to commit SHAs. Permissions are minimal (`contents: read`) and
checkout does not persist credentials. Only superseded PR runs are cancelled.
Rust is pinned in `rust-toolchain.toml`; changing it needs its own PR. Android
versions and local commands are documented in `android/README.md`.

The gitleaks binary is downloaded and checksum-verified without the paid
organization action. Benchmarks run outside shared CI runners. No signing keys,
release publishing or store credentials are involved in the Android library check.
