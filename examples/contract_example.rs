// Compile-verified copy of the CONTRACT.md example.
fn main() {
    use line_sweep_rs::{closest_pair, event::{Point, Segment}, segment};
    let segs = vec![Segment::new(Point::new(0.0, 0.0), Point::new(2.0, 2.0), 0), Segment::new(Point::new(0.0, 2.0), Point::new(2.0, 0.0), 1)];
    let hits = segment::find_intersections(&segs).unwrap();
    assert_eq!(hits.len(), 1);
    let pts = vec![Point::new(0.0, 0.0), Point::new(3.0, 4.0), Point::new(1.0, 0.0)];
    assert_eq!(closest_pair::closest_pair(&pts).unwrap().2, 1.0);
}
