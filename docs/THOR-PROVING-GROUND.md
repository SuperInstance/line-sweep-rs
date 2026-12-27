# Thor proving ground — line-sweep-rs 0.2.0

Measured 2026-12-26 (AKST) on two boxes, `CARGO_BUILD_JOBS=2`, sequential:
ProArt (WSL, x86_64, cargo 1.93.1) and Jetson AGX Thor (aarch64, cargo 1.100.1).
Reproduce: `cargo run --example proving_ground` (deterministic, seeded/fixed inputs).

| check | ProArt | Thor |
|---|---|---|
| tests passed | 46 | 46 |
| test exit | 0 | 0 |
| clippy --all-targets -D warnings exit | 0 | 0 |
| fmt --check exit | 0 | 0 |
| cargo test wall (incl. compile/contention) | 3s | 1s |

Proving-ground example output (parity: **MATCH**):

```
ProArt: PROVING line-sweep-rs intersections=1 x=1.000000000 y=1.000000000 checksum=2000000000
Thor:   PROVING line-sweep-rs intersections=1 x=1.000000000 y=1.000000000 checksum=2000000000
```

License: MIT (manifest + LICENSE file checked). Metadata: homepage,
documentation (docs.rs), readme, keywords, categories completed 2026-12-26.
