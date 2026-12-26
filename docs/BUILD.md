# Reproducible build / 可重現建置

Creator: HHHuang. License: MIT.

```bash
git clone https://github.com/thorughbred78ai-svg/taiwan-procurement-radar
cd taiwan-procurement-radar
cargo build --release --locked
./target/release/taiwan-procurement-radar   # http://127.0.0.1:8930
cargo test --locked
```

- Toolchain: stable Rust (built with cargo 1.100.1 on Omarchy/Arch Linux,
  x86_64). `Cargo.lock` is committed; `--locked` pins dependency versions.
- Features: `mimalloc` is on by default; `--no-default-features` reverts to
  the system allocator.
- Runtime needs the system `curl` binary for upstream fetching.
- Environment: `PORT` (default 8930), `IDLE_TIMEOUT_SECS` (default 600,
  0 = never exit), `DATA_DIR` (default `data/`), `LISTEN_FDS` for systemd
  socket activation. Recommended: `MIMALLOC_ARENA_EAGER_COMMIT=0` and
  `MIMALLOC_PURGE_DELAY=0` to keep resident memory low.
- No network access is needed to build beyond crates.io; no API key is
  needed to run.
