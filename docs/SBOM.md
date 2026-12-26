# SBOM / 軟體物料清單

Creator: HHHuang. License: MIT.

Direct dependencies (see `Cargo.lock` for the full pinned graph):

| Crate | Version req | License | Purpose |
|---|---|---|---|
| axum | 0.8 | MIT | HTTP server / routing |
| tokio | 1 | MIT | async runtime |
| serde | 1 | MIT OR Apache-2.0 | serialization |
| serde_json | 1 | MIT OR Apache-2.0 | JSON |
| mimalloc | 3 (optional, default on) | MIT | allocator |

System dependency: `curl` (MIT/X11-style license) invoked as a subprocess
for upstream HTTPS fetching. No other runtime dependencies. Generate a
machine-readable SBOM with `cargo cyclonedx` or `cargo sbom` if needed;
`Cargo.lock` in this repo is the authoritative pinned list.
