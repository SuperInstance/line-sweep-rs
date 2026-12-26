use line_sweep_rs::closest_pair::{closest_pair, closest_pair_brute};
use line_sweep_rs::event::{Point, Segment};
use line_sweep_rs::rectangle::{find_overlapping, Rect};
use line_sweep_rs::segment::find_intersections;
use std::collections::BTreeSet;

struct Rng(u64);
impl Rng {
    fn below(&mut self, n: u64) -> f64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1);
        ((self.0 >> 33) % n) as f64
    }
}

#[test]
fn closest_pair_matches_brute_force() {
    let mut r = Rng(1);
    for case in 0..3000 {
        let n = 2 + r.below(30) as usize;
        let pts: Vec<Point> = (0..n)
            .map(|_| Point::new(r.below(100), r.below(1000)))
            .collect();
        let got = closest_pair(&pts).unwrap().2;
        assert_eq!(
            got,
            closest_pair_brute(&pts).unwrap().2,
            "case {case} {pts:?}"
        );
    }
}

/// Exact test on integer coordinates.
fn meet(a: &Segment, b: &Segment) -> bool {
    let o = |p: Point, q: Point, r: Point| {
        ((q.x - p.x) * (r.y - p.y) - (q.y - p.y) * (r.x - p.x))
            .partial_cmp(&0.0)
            .unwrap() as i32
    };
    let on = |s: &Segment, p: Point| {
        o(s.p, s.q, p) == 0
            && p.x >= s.p.x.min(s.q.x)
            && p.x <= s.p.x.max(s.q.x)
            && p.y >= s.p.y.min(s.q.y)
            && p.y <= s.p.y.max(s.q.y)
    };
    (o(a.p, a.q, b.p) * o(a.p, a.q, b.q) < 0 && o(b.p, b.q, a.p) * o(b.p, b.q, a.q) < 0)
        || on(a, b.p)
        || on(a, b.q)
        || on(b, a.p)
        || on(b, a.q)
}

#[test]
fn intersections_match_an_exact_test() {
    let mut r = Rng(2);
    for case in 0..5000 {
        let n = 2 + r.below(7) as usize;
        let segs: Vec<Segment> = (0..n)
            .map(|id| {
                Segment::new(
                    Point::new(r.below(6), r.below(6)),
                    Point::new(r.below(6), r.below(6)),
                    id,
                )
            })
            .collect();
        let mut want = BTreeSet::new();
        for i in 0..n {
            for j in i + 1..n {
                assert_eq!(
                    segs[i].intersects(&segs[j]),
                    meet(&segs[i], &segs[j]),
                    "case {case} {:?} {:?}",
                    segs[i],
                    segs[j]
                );
                if meet(&segs[i], &segs[j]) {
                    want.insert((i, j));
                }
            }
        }
        let mut got = BTreeSet::new();
        for (_, ids) in find_intersections(&segs).unwrap() {
            for &i in &ids {
                for &j in &ids {
                    if i < j {
                        got.insert((i, j));
                    }
                }
            }
        }
        assert_eq!(got, want, "case {case} {segs:?}");
    }
}

#[test]
fn tiny_crossing_segments_are_found() {
    let s =
        |a: f64, b: f64, c: f64, d: f64, id| Segment::new(Point::new(a, b), Point::new(c, d), id);
    assert!(s(0.0, 0.0, 1e-7, 1e-7, 0).intersects(&s(0.0, 1e-7, 1e-7, 0.0, 1)));
}

#[test]
fn rectangles_match_brute_force_even_with_shared_ids() {
    let mut r = Rng(3);
    for case in 0..2000 {
        let n = 2 + r.below(8) as usize;
        let rects: Vec<Rect> = (0..n)
            .map(|i| Rect::new(r.below(10), r.below(10), r.below(10), r.below(10), i / 2))
            .collect();
        let mut want = Vec::new();
        for i in 0..n {
            for j in i + 1..n {
                if rects[i].overlaps(&rects[j]) {
                    want.push((rects[i].id.min(rects[j].id), rects[i].id.max(rects[j].id)));
                }
            }
        }
        want.sort_unstable();
        assert_eq!(find_overlapping(&rects).unwrap(), want, "case {case}");
    }
}

#[test]
fn unusable_coordinates_are_refused() {
    let p = Point::new(0.0, 0.0);
    for bad in [f64::NAN, f64::INFINITY, 1e200] {
        let seg = Segment::new(p, Point::new(bad, 1.0), 0);
        assert!(find_intersections(&[seg]).is_err(), "{bad}");
        assert!(
            find_overlapping(&[Rect::new(0.0, 0.0, bad, 1.0, 0)]).is_err(),
            "{bad}"
        );
    }
    assert!(closest_pair(&[p, Point::new(f64::NAN, 0.0)]).is_none());
}
