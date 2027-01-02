# Dependency audit / 依賴稽核

Creator: HHHuang. License: MIT OR Apache-2.0.

```bash
cargo install cargo-audit   # once
cargo audit                 # checks Cargo.lock against RustSec advisories
```

- Run `cargo audit` before each release and after dependency updates.
- The dependency surface is intentionally small (axum, tokio, serde,
  serde_json, mimalloc) to keep audit scope narrow.
- Dependabot alerts on GitHub should be reviewed and merged promptly;
  do not ignore advisories without recording the reason here.
- v1.0.0 (2026-12-26): built from the committed `Cargo.lock`; secret scan
  of the repository found 0 hits before publication.
