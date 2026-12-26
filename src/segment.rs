//! Line segment intersection detection.
//!
//! Implements a sweep-line algorithm for finding all intersections
//! among a set of line segments. Based on the Bentley-Ottmann approach.

use crate::event::{Point, Segment};
use crate::{SweepError, MAX_PAIRS};

/// Every point where segments meet, with the ids of the segments through it,
/// sorted by point.
///
/// A sweep over x skips pairs whose x ranges are apart and tests the rest, so
/// the worst case is quadratic. It is not Bentley-Ottmann.
pub fn find_intersections(segments: &[Segment]) -> Result<Vec<(Point, Vec<usize>)>, SweepError> {
    if !segments
        .iter()
        .all(|s| s.p.is_usable() && s.q.is_usable())
    {
        return Err(SweepError::BadCoordinate);
    }
    let left = |i: usize| segments[i].p.x.min(segments[i].q.x);
    let right = |i: usize| segments[i].p.x.max(segments[i].q.x);
    let slack = 1e-9
        * segments
            .iter()
            .fold(1.0_f64, |m, s| m.max(s.p.x.abs()).max(s.q.x.abs()));
    let mut order: Vec<usize> = (0..segments.len()).collect();
    order.sort_by(|&a, &b| left(a).total_cmp(&left(b)));

    let mut active: Vec<usize> = Vec::new();
    let mut hits: Vec<(Point, usize, usize)> = Vec::new();
    for &i in &order {
        active.retain(|&a| right(a) >= left(i) - slack);
        for &a in &active {
            if let Some(pt) = segments[a].intersection_point(&segments[i]) {
                if hits.len() == MAX_PAIRS {
                    return Err(SweepError::TooManyPairs);
                }
                hits.push((pt, a.min(i), a.max(i)));
            }
        }
        active.push(i);
    }
    hits.sort_by(|a, b| a.0.x.total_cmp(&b.0.x).then(a.0.y.total_cmp(&b.0.y)));

    // Hits closer than 1e-10 in both coordinates are one point.
    let mut groups: Vec<(Point, Vec<usize>)> = Vec::new();
    for (pt, i, j) in hits {
        let found = groups
            .iter()
            .rposition(|g| (g.0.y - pt.y).abs() < 1e-10 || pt.x - g.0.x >= 1e-10)
            .filter(|&k| pt.x - groups[k].0.x < 1e-10);
        match found {
            Some(k) => groups[k].1.extend([i, j]),
            None => groups.push((pt, vec![i, j])),
        }
    }
    for g in &mut groups {
        g.1.sort_unstable();
        g.1.dedup();
        for index in &mut g.1 {
            *index = segments[*index].id;
        }
    }
    Ok(groups)
}

/// Brute-force intersection check for all pairs. Used for testing.
pub fn find_intersections_brute(segments: &[Segment]) -> Vec<(Point, usize, usize)> {
    let mut results = Vec::new();
    for i in 0..segments.len() {
        for j in (i + 1)..segments.len() {
            if let Some(pt) = segments[i].intersection_point(&segments[j]) {
                results.push((pt, segments[i].id, segments[j].id));
            }
        }
    }
    results
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seg(p: (f64, f64), q: (f64, f64), id: usize) -> Segment {
        Segment::new(Point::new(p.0, p.1), Point::new(q.0, q.1), id)
    }

    #[test]
    fn test_no_intersections() {
        let segs = vec![
            seg((0.0, 0.0), (1.0, 1.0), 0),
            seg((2.0, 2.0), (3.0, 3.0), 1),
        ];
        let result = find_intersections(&segs).unwrap();
        assert!(result.is_empty());
    }

    #[test]
    fn test_single_intersection() {
        let segs = vec![
            seg((0.0, 0.0), (2.0, 2.0), 0),
            seg((0.0, 2.0), (2.0, 0.0), 1),
        ];
        let result = find_intersections(&segs).unwrap();
        assert_eq!(result.len(), 1);
        let (pt, ids) = &result[0];
        assert!((pt.x - 1.0).abs() < 1e-9);
        assert!((pt.y - 1.0).abs() < 1e-9);
        assert!(ids.contains(&0));
        assert!(ids.contains(&1));
    }

    #[test]
    fn test_empty_input() {
        let result = find_intersections(&[]).unwrap();
        assert!(result.is_empty());
    }

    #[test]
    fn test_parallel_segments() {
        let segs = vec![
            seg((0.0, 0.0), (2.0, 0.0), 0),
            seg((0.0, 1.0), (2.0, 1.0), 1),
        ];
        let result = find_intersections(&segs).unwrap();
        assert!(result.is_empty());
    }

    #[test]
    fn test_multiple_intersections() {
        let segs = vec![
            seg((-1.0, -1.0), (3.0, 3.0), 0),
            seg((-1.0, 3.0), (3.0, -1.0), 1),
            seg((0.0, 0.0), (0.0, 3.0), 2),
        ];
        let result = find_intersections(&segs).unwrap();
        assert!(result.len() >= 2);
    }

    #[test]
    fn test_brute_force_matches() {
        let segs = vec![
            seg((0.0, 0.0), (4.0, 4.0), 0),
            seg((0.0, 4.0), (4.0, 0.0), 1),
            seg((0.0, 2.0), (4.0, 2.0), 2),
        ];
        let sweep = find_intersections(&segs).unwrap();
        let brute = find_intersections_brute(&segs);
        // All three pass through (2, 2): one point, three ids, three pairs.
        assert_eq!(brute.len(), 3);
        assert_eq!(sweep, vec![(Point::new(2.0, 2.0), vec![0, 1, 2])]);
    }

    #[test]
    fn test_touching_segments() {
        let segs = vec![
            seg((0.0, 0.0), (1.0, 1.0), 0),
            seg((1.0, 1.0), (2.0, 0.0), 1),
        ];
        // Shared endpoint is an intersection
        let brute = find_intersections_brute(&segs);
        assert!(brute.len() >= 1);
    }

    #[test]
    fn test_many_segments() {
        let mut segs = Vec::new();
        for i in 0..10 {
            let y = i as f64;
            segs.push(seg((0.0, y), (10.0, y), i));
        }
        // Add vertical segments that cross all horizontals
        segs.push(seg((5.0, -1.0), (5.0, 11.0), 10));
        let result = find_intersections(&segs).unwrap();
        assert!(result.len() >= 10);
    }
}
