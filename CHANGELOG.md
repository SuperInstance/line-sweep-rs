# Changelog

## 0.2.0

- `closest_pair` could return a pair that was not the closest (the middle strip was not sorted by y).
- Intersections missed segments that meet end to start, collinear overlaps and very short crossing segments.
- Points where several segments meet now list every id.
- `find_overlapping` was wrong when ids repeated.
- `find_intersections` and `find_overlapping` now return `Result`: non-finite coordinates and more than 2^20 pairs are errors.
- The README no longer says Bentley-Ottmann. Licence is MIT.
