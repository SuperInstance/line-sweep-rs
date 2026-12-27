#![forbid(unsafe_code)]
//! # line-sweep-rs
//!
//! Computational geometry algorithms based on the line sweep paradigm.
//!
//! # Modules
//!
//! - [`segment`] — Line segment intersection detection
//! - [`closest_pair`] — Closest pair of points (divide-and-conquer)
//! - [`rectangle`] — Axis-aligned rectangle intersection
//! - [`event`] — Sweep event types
//! - [`status`] — Status structure for sweep line

pub mod closest_pair;
pub mod event;
pub mod rectangle;
pub mod segment;
pub mod status;

/// Largest coordinate magnitude the intersection tests accept.
pub const MAX_COORD: f64 = 1e150;
/// Most intersecting pairs one call will report.
pub const MAX_PAIRS: usize = 1 << 20;

/// Why a whole-set query was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SweepError {
    /// A coordinate is not finite or exceeds [`MAX_COORD`].
    BadCoordinate,
    /// More than [`MAX_PAIRS`] pairs intersect.
    TooManyPairs,
}

impl std::fmt::Display for SweepError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SweepError::BadCoordinate => write!(f, "coordinate is not finite or is too large"),
            SweepError::TooManyPairs => write!(f, "more than {MAX_PAIRS} intersecting pairs"),
        }
    }
}

impl std::error::Error for SweepError {}

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct Readme;
