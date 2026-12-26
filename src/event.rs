//! Sweep event types for the line sweep algorithm.
//!
//! Defines the events that drive the sweep: segment start, end, and intersection.

/// A 2D point.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    /// x-coordinate.
    pub x: f64,
    /// y-coordinate.
    pub y: f64,
}

impl Point {
    /// Create a new point.
    pub fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    /// Squared distance to another point.
    pub fn dist_sq(&self, other: &Point) -> f64 {
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        dx * dx + dy * dy
    }

    /// Euclidean distance to another point.
    pub fn distance(&self, other: &Point) -> f64 {
        (self.x - other.x).hypot(self.y - other.y)
    }

    pub(crate) fn is_usable(&self) -> bool {
        // Larger magnitudes overflow the cross products below.
        self.x.abs() <= crate::MAX_COORD && self.y.abs() <= crate::MAX_COORD
    }
}

impl std::fmt::Display for Point {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({:.4}, {:.4})", self.x, self.y)
    }
}

impl PartialOrd for Point {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Eq for Point {}

impl Ord for Point {
    /// Lexicographic ordering: x first, then y.
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        match self.x.partial_cmp(&other.x) {
            Some(std::cmp::Ordering::Equal) | None => {}
            Some(ord) => return ord,
        }
        self.y
            .partial_cmp(&other.y)
            .unwrap_or(std::cmp::Ordering::Equal)
    }
}

/// A line segment defined by two endpoints.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Segment {
    /// Start point (leftmost, or bottommost if vertical).
    pub p: Point,
    /// End point.
    pub q: Point,
    /// Segment ID for tracking.
    pub id: usize,
}

impl Segment {
    /// Create a new segment, automatically ordering endpoints.
    pub fn new(p: Point, q: Point, id: usize) -> Self {
        if (p.x, p.y) <= (q.x, q.y) {
            Self { p, q, id }
        } else {
            Self { p: q, q: p, id }
        }
    }

    /// Check if this segment intersects another using parametric intersection.
    pub fn intersects(&self, other: &Segment) -> bool {
        self.intersection_point(other).is_some()
    }

    /// A point shared with `other`. Collinear segments that overlap give the
    /// lexicographically smallest end of the shared part.
    ///
    /// `None` also for coordinates that are not finite or exceed
    /// [`crate::MAX_COORD`] in magnitude, where the answer is not known.
    pub fn intersection_point(&self, other: &Segment) -> Option<Point> {
        if ![self.p, self.q, other.p, other.q]
            .iter()
            .all(Point::is_usable)
        {
            return None;
        }
        let (d1x, d1y) = (self.q.x - self.p.x, self.q.y - self.p.y);
        let (d2x, d2y) = (other.q.x - other.p.x, other.q.y - other.p.y);
        let (len1, len2) = (d1x.hypot(d1y), d2x.hypot(d2y));
        if len1 == 0.0 {
            return if len2 == 0.0 {
                (self.p == other.p).then_some(self.p)
            } else {
                other.collinear_overlap(self)
            };
        }
        let cross = d1x * d2y - d1y * d2x;
        if len2 == 0.0 || cross.abs() <= 1e-12 * len1 * len2 {
            return self.collinear_overlap(other);
        }
        let (dx, dy) = (other.p.x - self.p.x, other.p.y - self.p.y);
        let t = (dx * d2y - dy * d2x) / cross;
        let u = (dx * d1y - dy * d1x) / cross;
        let range = -1e-12..=1.0 + 1e-12;
        (range.contains(&t) && range.contains(&u))
            .then(|| Point::new(self.p.x + t * d1x, self.p.y + t * d1y))
    }

    /// Shared point of `self` (of non-zero length) and a segment parallel to it
    /// or of zero length.
    fn collinear_overlap(&self, other: &Segment) -> Option<Point> {
        let (dx, dy) = (self.q.x - self.p.x, self.q.y - self.p.y);
        let len = dx.hypot(dy);
        let off_line = |p: Point| {
            let (px, py) = (p.x - self.p.x, p.y - self.p.y);
            (dx * py - dy * px).abs() > 1e-12 * len * px.hypot(py)
        };
        if off_line(other.p) || off_line(other.q) {
            return None;
        }
        let along =
            |p: Point| ((p.x - self.p.x) * dx + (p.y - self.p.y) * dy) / (dx * dx + dy * dy);
        let (a, b) = (along(other.p), along(other.q));
        let (lo, hi) = (a.min(b).max(0.0), a.max(b).min(1.0));
        if lo > hi + 1e-12 {
            return None;
        }
        let at = |t: f64| Point::new(self.p.x + t * dx, self.p.y + t * dy);
        let (first, last) = (at(lo), at(hi));
        Some(if (first.x, first.y) <= (last.x, last.y) {
            first
        } else {
            last
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventType {
    /// Segment begins at this point.
    Start,
    /// Segment ends at this point.
    End,
    /// Two segments intersect at this point.
    Intersection,
}

/// A sweep event at a given point.
#[derive(Debug, Clone)]
pub struct SweepEvent {
    /// Location of the event.
    pub point: Point,
    /// Type of event.
    pub event_type: EventType,
    /// Segment ID(s) involved.
    pub segment_ids: Vec<usize>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_point_ordering() {
        let a = Point::new(1.0, 2.0);
        let b = Point::new(2.0, 1.0);
        assert!(a < b);
    }

    #[test]
    fn test_segment_creation_orders_endpoints() {
        let s = Segment::new(Point::new(5.0, 5.0), Point::new(1.0, 1.0), 0);
        assert!(s.p.x <= s.q.x);
    }

    #[test]
    fn test_segment_intersect_cross() {
        let s1 = Segment::new(Point::new(0.0, 0.0), Point::new(2.0, 2.0), 0);
        let s2 = Segment::new(Point::new(0.0, 2.0), Point::new(2.0, 0.0), 1);
        assert!(s1.intersects(&s2));
    }

    #[test]
    fn test_segment_no_intersect() {
        let s1 = Segment::new(Point::new(0.0, 0.0), Point::new(1.0, 1.0), 0);
        let s2 = Segment::new(Point::new(3.0, 3.0), Point::new(4.0, 4.0), 1);
        assert!(!s1.intersects(&s2));
    }

    #[test]
    fn test_intersection_point() {
        let s1 = Segment::new(Point::new(0.0, 0.0), Point::new(2.0, 2.0), 0);
        let s2 = Segment::new(Point::new(0.0, 2.0), Point::new(2.0, 0.0), 1);
        let pt = s1.intersection_point(&s2).unwrap();
        assert!((pt.x - 1.0).abs() < 1e-9);
        assert!((pt.y - 1.0).abs() < 1e-9);
    }

    #[test]
    fn test_parallel_no_intersect() {
        let s1 = Segment::new(Point::new(0.0, 0.0), Point::new(1.0, 0.0), 0);
        let s2 = Segment::new(Point::new(0.0, 1.0), Point::new(1.0, 1.0), 1);
        assert!(!s1.intersects(&s2));
    }

    #[test]
    fn test_shared_endpoint() {
        let s1 = Segment::new(Point::new(0.0, 0.0), Point::new(1.0, 1.0), 0);
        let s2 = Segment::new(Point::new(1.0, 1.0), Point::new(2.0, 0.0), 1);
        assert!(s1.intersects(&s2));
    }
}
