use line_sweep_rs::event::{Point, Segment};
use line_sweep_rs::segment::find_intersections;
fn main() -> Result<(), line_sweep_rs::SweepError> {
    let a = Segment::new(Point::new(0.0, 0.0), Point::new(2.0, 2.0), 0);
    let b = Segment::new(Point::new(0.0, 2.0), Point::new(2.0, 0.0), 1);
    let hits = find_intersections(&[a, b])?;
    assert_eq!(hits, vec![(Point::new(1.0, 1.0), vec![0, 1])]);
    println!(
        "PROVING line-sweep-rs intersections={} x={:.9} y={:.9} checksum={}",
        hits.len(),
        hits[0].0.x,
        hits[0].0.y,
        ((hits[0].0.x * 1e9).round() as i64) + ((hits[0].0.y * 1e9).round() as i64)
    );
    Ok(())
}
