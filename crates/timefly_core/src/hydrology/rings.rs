//! Distances to shorelines drawn as rings of `[lat, lon]` points (made land, historical lakes).

/// Metres in a degree of latitude.
pub(super) const METRES_PER_DEG: f64 = 111_195.0;

/// Whether `(lat, lon)` lies inside `rings` by the even-odd rule (inside a hole is outside),
/// and the distance (m) to their nearest edge. Rings are `[lat, lon]` degrees, not closed.
pub(super) fn inside_and_edge_m<'a>(
    rings: impl IntoIterator<Item = &'a Vec<[f64; 2]>>,
    lat: f64,
    lon: f64,
) -> (bool, f64) {
    // Local metres about the point: x east, y north.
    let k = lat.to_radians().cos().max(1e-4) * METRES_PER_DEG;
    let at = |[a, b]: [f64; 2]| ((b - lon) * k, (a - lat) * METRES_PER_DEG);
    let mut inside = false;
    let mut nearest = f64::INFINITY;
    for ring in rings {
        let n = ring.len();
        for i in 0..n {
            let (x0, y0) = at(ring[i]);
            let (x1, y1) = at(ring[(i + 1) % n]);
            if (y0 > 0.0) != (y1 > 0.0) && x0 + (0.0 - y0) * (x1 - x0) / (y1 - y0) > 0.0 {
                inside = !inside;
            }
            let (dx, dy) = (x1 - x0, y1 - y0);
            let t = (-(x0 * dx + y0 * dy) / (dx * dx + dy * dy).max(f64::EPSILON)).clamp(0.0, 1.0);
            nearest = nearest.min((x0 + dx * t).hypot(y0 + dy * t));
        }
    }
    (inside, nearest)
}
