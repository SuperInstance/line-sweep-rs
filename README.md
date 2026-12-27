# line-sweep-rs

## Install

```sh
cargo add line-sweep-rs
```

Or in `Cargo.toml`:

```toml
[dependencies]
line-sweep-rs = "0.2.1"
```

Docs: https://docs.rs/line-sweep-rs · crates.io: https://crates.io/crates/line-sweep-rs

Computational geometry via line sweep in pure Rust.

## Features

- **Line Segment Intersection** — sweep over x, then pairwise tests (quadratic in the worst case; not Bentley-Ottmann)
- **Closest Pair of Points** — O(n log² n) divide-and-conquer
- **Rectangle Intersection** — Sweep-based overlap detection

No external dependencies. Pure `std` Rust.

```rust
use line_sweep_rs::event::{Point, Segment};
use line_sweep_rs::segment::find_intersections;

# fn main() -> Result<(), line_sweep_rs::SweepError> {
let a = Segment::new(Point::new(0.0, 0.0), Point::new(2.0, 2.0), 0);
let b = Segment::new(Point::new(0.0, 2.0), Point::new(2.0, 0.0), 1);
assert_eq!(find_intersections(&[a, b])?, vec![(Point::new(1.0, 1.0), vec![0, 1])]);
# Ok(())
# }
```

Coordinates must be finite and no larger than 1e150. One call reports at most 2^20 pairs.

## Related crates

- [convex-rs](https://crates.io/crates/convex-rs) — Convex optimization in Rust — linear programming, quadratic programming, interior point methods, proximal operators
- [difftop-rs](https://crates.io/crates/difftop-rs) — Differential topology in Rust — smooth manifolds, tangent bundles, differential forms, Stokes' theorem, degree theory

## License

MIT
