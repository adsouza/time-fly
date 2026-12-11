//! Perimeter blocks, as Cerdà's Eixample builds them (a skyline plan's `perimeter`,
//! [`super::skyline`]): a block's corners cut off at 45° (the chamfers, *xamfrans*, that make
//! every crossing a little octagonal square), its houses wall to wall in a ring along all its
//! sides, a courtyard inside (built over with workshops in most blocks), and the old roads that
//! cross the grid at a slant (the Diagonal, Passeig de Gràcia) cutting blocks into pieces.
//!
//! Everything here is plain geometry in a plan's frame `(u, v)` (m), with `v` up: a block is a
//! convex polygon, counter-clockwise, its inside on the left of each edge.

/// A point in a plan's frame `(u, v)` (m).
pub type Pt = [f64; 2];

/// A house of a perimeter block: its footprint's centre, its half sizes (along its street, then
/// its depth) and its turn from the plan's `u` axis (radians, counter-clockwise).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Lot {
    pub centre: Pt,
    pub half: [f64; 2],
    pub yaw: f64,
}

impl Lot {
    /// Its footprint's corners.
    pub fn corners(&self) -> [Pt; 4] {
        corners(self.centre, self.half, self.yaw)
    }
}

/// The corners of a rectangle at `centre`, `half` along and across its axis turned `yaw`.
pub fn corners(centre: Pt, half: [f64; 2], yaw: f64) -> [Pt; 4] {
    let (s, c) = yaw.sin_cos();
    [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(a, b)| {
        let (x, y) = (a * half[0], b * half[1]);
        [centre[0] + x * c - y * s, centre[1] + x * s + y * c]
    })
}

/// The block between `u` and `v` (each `[low, high]`, m) with its corners cut back `chamfer`
/// (m) along both sides (no more than leaves a side 2 m long).
pub fn octagon(u: [f64; 2], v: [f64; 2], chamfer: f64) -> Vec<Pt> {
    let c = chamfer.min((u[1] - u[0]).min(v[1] - v[0]) / 2.0 - 1.0);
    if c <= 0.0 {
        return vec![[u[0], v[0]], [u[1], v[0]], [u[1], v[1]], [u[0], v[1]]];
    }
    vec![
        [u[0] + c, v[0]],
        [u[1] - c, v[0]],
        [u[1], v[0] + c],
        [u[1], v[1] - c],
        [u[1] - c, v[1]],
        [u[0] + c, v[1]],
        [u[0], v[1] - c],
        [u[0], v[0] + c],
    ]
}

/// A polygon's area (m², positive counter-clockwise).
pub fn area(poly: &[Pt]) -> f64 {
    let n = poly.len();
    (0..n)
        .map(|i| {
            let (a, b) = (poly[i], poly[(i + 1) % n]);
            a[0] * b[1] - b[0] * a[1]
        })
        .sum::<f64>()
        / 2.0
}

fn dot(a: Pt, b: Pt) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}

fn sub(a: Pt, b: Pt) -> Pt {
    [a[0] - b[0], a[1] - b[1]]
}

/// The part of convex `poly` where `(p − at) · normal ≥ offset`.
pub fn clip(poly: &[Pt], at: Pt, normal: Pt, offset: f64) -> Vec<Pt> {
    let side = |p: Pt| dot(sub(p, at), normal) - offset;
    let n = poly.len();
    let mut out = Vec::with_capacity(n + 2);
    for i in 0..n {
        let (a, b) = (poly[i], poly[(i + 1) % n]);
        let (sa, sb) = (side(a), side(b));
        if sa >= 0.0 {
            out.push(a);
        }
        if (sa >= 0.0) != (sb >= 0.0) {
            let t = sa / (sa - sb);
            out.push([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]);
        }
    }
    if out.len() < 3 { Vec::new() } else { out }
}

/// Whether point `p` lies in convex `poly`, or within `slack` (m) of it.
pub fn contains(poly: &[Pt], p: Pt, slack: f64) -> bool {
    let n = poly.len();
    (0..n).all(|i| {
        let (a, b) = (poly[i], poly[(i + 1) % n]);
        let d = sub(b, a);
        let len = d[0].hypot(d[1]);
        len == 0.0 || (d[0] * (p[1] - a[1]) - d[1] * (p[0] - a[0])) / len >= -slack
    })
}

/// `poly` with the road from `a` to `b`, `half` (m) to either side of its centre line, taken out:
/// the pieces left on either side (none, one or two), or `poly` itself where the road misses it.
/// The road runs `half` past either end, so the legs of a bent road meet without a gap.
pub fn split(poly: &[Pt], a: Pt, b: Pt, half: f64) -> Vec<Vec<Pt>> {
    let d = sub(b, a);
    let len = d[0].hypot(d[1]);
    if len == 0.0 {
        return vec![poly.to_vec()];
    }
    let dir = [d[0] / len, d[1] / len];
    let normal = [-dir[1], dir[0]];
    let (mut t0, mut t1, mut n0, mut n1) = (f64::MAX, f64::MIN, f64::MAX, f64::MIN);
    for &p in poly {
        let q = sub(p, a);
        let (t, n) = (dot(q, dir), dot(q, normal));
        (t0, t1, n0, n1) = (t0.min(t), t1.max(t), n0.min(n), n1.max(n));
    }
    if t1 < -half || t0 > len + half || n0 >= half || n1 <= -half {
        return vec![poly.to_vec()];
    }
    [
        clip(poly, a, normal, half),
        clip(poly, a, [-normal[0], -normal[1]], half),
    ]
    .into_iter()
    .filter(|p| !p.is_empty())
    .collect()
}

/// The ring of houses along every side of `poly`: each side's frontage cut into lots of
/// `lot_m` (m, the range each is drawn from by `unit(k)` in `[0, 1)`), `depth` (m) deep or half
/// the block's thickness behind that side if less, `gap` (m) between neighbours. A side's lots
/// run its whole length, so neighbouring sides' corner lots meet inside the block (round a
/// chamfer as well as at a square corner); a lot that would stick out across a sharp corner is
/// shortened from that end until it fits, or left out.
pub fn ring(
    poly: &[Pt],
    depth: f64,
    lot_m: [f64; 2],
    gap: f64,
    mut unit: impl FnMut(u64) -> f64,
) -> Vec<Lot> {
    let n = poly.len();
    let mut out = Vec::new();
    let mut k = 0u64;
    for i in 0..n {
        let (p, q) = (poly[i], poly[(i + 1) % n]);
        let d = sub(q, p);
        let len = d[0].hypot(d[1]);
        if len < MIN_FRONT_M {
            continue;
        }
        let dir = [d[0] / len, d[1] / len];
        let inward = [-dir[1], dir[0]];
        let thick = poly
            .iter()
            .map(|&v| dot(sub(v, p), inward))
            .fold(0.0, f64::max);
        let deep = depth.min(thick / 2.0);
        if deep < MIN_FRONT_M {
            continue;
        }
        let yaw = dir[1].atan2(dir[0]);
        let mut cursor = 0.0;
        while len - cursor >= MIN_FRONT_M {
            k += 1;
            let mut width = lot_m[0] + (lot_m[1] - lot_m[0]) * unit(k);
            if len - (cursor + width) < lot_m[0] {
                width = len - cursor;
            }
            let (mut s0, mut s1) = (cursor, cursor + width);
            cursor += width;
            let lot = |s0: f64, s1: f64| {
                let mid = (s0 + s1) / 2.0;
                Lot {
                    centre: [
                        p[0] + dir[0] * mid + inward[0] * deep / 2.0,
                        p[1] + dir[1] * mid + inward[1] * deep / 2.0,
                    ],
                    half: [(s1 - s0 - gap) / 2.0, (deep - gap) / 2.0],
                    yaw,
                }
            };
            let fits = |l: &Lot| l.corners().iter().all(|&c| contains(poly, c, 0.05));
            // Pull a lot in from the side that sticks out, a metre at a time.
            let mut l = lot(s0, s1);
            while !fits(&l) && s1 - s0 > MIN_FRONT_M {
                let [_, b, c, _] = l.corners();
                if !contains(poly, b, 0.05) || !contains(poly, c, 0.05) {
                    s1 -= 1.0;
                } else {
                    s0 += 1.0;
                }
                l = lot(s0, s1);
            }
            if fits(&l) {
                out.push(l);
            }
        }
    }
    out
}

/// The narrowest frontage or depth (m) a lot keeps.
pub const MIN_FRONT_M: f64 = 6.0;

/// The courtyard of `poly`: what lies more than `depth` (m) inside every side, as the
/// rectangle round it along the plan's axes (`[u range, v range]`), if anything does.
pub fn courtyard(poly: &[Pt], depth: f64) -> Option<[[f64; 2]; 2]> {
    let n = poly.len();
    let mut inner = poly.to_vec();
    for i in 0..n {
        let (p, q) = (poly[i], poly[(i + 1) % n]);
        let d = sub(q, p);
        let len = d[0].hypot(d[1]);
        if len == 0.0 {
            continue;
        }
        inner = clip(&inner, p, [-d[1] / len, d[0] / len], depth);
        if inner.is_empty() {
            return None;
        }
    }
    let lo = |k: usize| inner.iter().map(|p| p[k]).fold(f64::MAX, f64::min);
    let hi = |k: usize| inner.iter().map(|p| p[k]).fold(f64::MIN, f64::max);
    Some([[lo(0), hi(0)], [lo(1), hi(1)]])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn block() -> Vec<Pt> {
        octagon([0.0, 113.3], [0.0, 113.3], 14.1)
    }

    #[test]
    fn an_eixample_block_is_an_octagon_with_20_m_chamfers() {
        let b = block();
        assert_eq!(b.len(), 8);
        assert!(area(&b) > 0.0, "counter-clockwise");
        // Each chamfer is about as long as a street is wide.
        let chamfer = (b[1][0] - b[2][0]).hypot(b[1][1] - b[2][1]);
        assert!((chamfer - 19.94).abs() < 0.1, "{chamfer}");
        assert!((area(&b) - (113.3f64.powi(2) - 2.0 * 14.1 * 14.1)).abs() < 1e-6);
        // The corner itself is street; just inside the chamfer is block.
        assert!(!contains(&b, [2.0, 2.0], 0.0));
        assert!(contains(&b, [8.0, 8.0], 0.0));
    }

    #[test]
    fn the_ring_lines_every_side_and_never_reaches_the_street() {
        let b = block();
        let mut seed = 0.37;
        let lots = ring(&b, 26.0, [18.0, 34.0], 0.6, |_| {
            seed = (seed * 7.31) % 1.0;
            seed
        });
        assert!((16..=40).contains(&lots.len()), "{}", lots.len());
        for l in &lots {
            for c in l.corners() {
                assert!(contains(&b, c, 0.06), "{l:?}");
            }
            assert!(l.half[1] <= 13.0 + 1e-9 && l.half[0] >= 2.0, "{l:?}");
        }
        // Four of them face the chamfers, turned 45°.
        let turned = lots
            .iter()
            .filter(|l| {
                let a = l.yaw.rem_euclid(std::f64::consts::FRAC_PI_2);
                (a - std::f64::consts::FRAC_PI_4).abs() < 1e-6
            })
            .count();
        assert_eq!(turned, 4);
        // The street faces are built all along: each side's frontage sums to its length.
        let along_u: f64 = lots
            .iter()
            .filter(|l| l.yaw.abs() < 1e-6)
            .map(|l| 2.0 * l.half[0] + 0.6)
            .sum();
        assert!((along_u - (113.3 - 2.0 * 14.1)).abs() < 0.5, "{along_u}");
        // The courtyard stays open.
        assert!(lots.iter().all(|l| {
            let [u, v] = l.centre;
            (u - 56.65).abs() > 30.0 || (v - 56.65).abs() > 30.0
        }));
    }

    #[test]
    fn a_road_across_a_block_leaves_two_pieces_either_side_of_it() {
        let b = block();
        // A 50 m road along the block's diagonal.
        let pieces = split(&b, [-100.0, -100.0], [300.0, 300.0], 25.0);
        assert_eq!(pieces.len(), 2);
        for p in &pieces {
            assert!(area(p) > 0.0);
            for &q in p {
                let off = (q[1] - q[0]) / 2f64.sqrt();
                assert!(off.abs() >= 25.0 - 1e-9, "{q:?}");
            }
        }
        let kept: f64 = pieces.iter().map(|p| area(p)).sum();
        assert!(kept < area(&b) - 100.0 * 50.0);
        // A road that misses the block leaves it whole; one past its end too.
        assert_eq!(
            split(&b, [200.0, 0.0], [200.0, 100.0], 25.0),
            vec![b.clone()]
        );
        assert_eq!(
            split(&b, [56.0, 200.0], [56.0, 400.0], 25.0),
            vec![b.clone()]
        );
    }

    #[test]
    fn lots_across_a_sharp_corner_are_pulled_in() {
        // The triangle the Diagonal leaves at a block's corner.
        let tri = vec![[0.0, 0.0], [80.0, 0.0], [0.0, 40.0]];
        let mut k = 0.0;
        let lots = ring(&tri, 26.0, [18.0, 30.0], 0.6, |_| {
            k += 0.29;
            k % 1.0
        });
        assert!(!lots.is_empty());
        for l in &lots {
            for c in l.corners() {
                assert!(contains(&tri, c, 0.06), "{l:?}");
            }
        }
    }

    #[test]
    fn the_courtyard_lies_inside_the_ring() {
        let [u, v] = courtyard(&block(), 26.0).unwrap();
        assert!(
            (u[0] - 26.0).abs() < 1e-6 && (u[1] - 87.3).abs() < 1e-6,
            "{u:?}"
        );
        assert!(
            (v[0] - 26.0).abs() < 1e-6 && (v[1] - 87.3).abs() < 1e-6,
            "{v:?}"
        );
        assert!(courtyard(&octagon([0.0, 40.0], [0.0, 40.0], 5.0), 26.0).is_none());
    }
}
