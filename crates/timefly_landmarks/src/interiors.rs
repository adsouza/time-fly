//! Shared parts for the Phase G "Great Interiors" (issue 821): hollow, enterable halls whose
//! walls, vaults, drums and decks are closed solids with inward-facing interior faces and
//! colliders that hug the shell, so the fly (`FLY_RADIUS_M = 0.1 m`) can enter through open
//! portals and rise through the central volume.
//!
//! Everything here is axis-aligned in model space (`+y` up); a landmark composes these pieces
//! in its own frame.

use crate::prelude::*;

use super::models::{Collider, Model};
use super::parts::{block, face, lathe, prism, prism_colliders_in_rows, shell_seg};

/// Floor top clearance above `GROUND_TOP_M` (0.55 m) so pad clearing checks stay happy.
pub(super) const FLOOR_Y: f32 = 0.65;
/// How far (m) a floor slab reaches below the graded pad.
pub(super) const FOOTING_M: f32 = 1.0;
/// Longest collider (m) along a wall or a vault, so a long nave keeps its boxes tight.
const CHUNK_M: f32 = 12.0;

/// The three colours of a thick shell: its outer face, its inner (interior) face and the cut
/// edges across its thickness.
#[derive(Clone, Copy)]
pub(super) struct Shell {
    pub outer: [u8; 3],
    pub inner: [u8; 3],
    pub edge: [u8; 3],
}

/// A box from `lo` to `hi` that the fly bounces off.
pub(super) fn solid_box(m: &mut Model, colour: [u8; 3], lo: Vec3, hi: Vec3) {
    block(m.part(colour), lo, hi);
    m.collide((lo + hi) * 0.5, hi - lo);
}

/// A box drawn without a collider (fittings the fly may pass through, or glass it should see).
pub(super) fn deco_box(m: &mut Model, colour: [u8; 3], lo: Vec3, hi: Vec3) {
    block(m.part(colour), lo, hi);
}

/// A floor slab from the footing up to [`FLOOR_Y`] over `[lo, hi]` in `(x, z)`.
pub(super) fn floor(m: &mut Model, colour: [u8; 3], lo: Vec2, hi: Vec2) {
    solid_box(
        m,
        colour,
        Vec3::new(lo.x, -FOOTING_M, lo.y),
        Vec3::new(hi.x, FLOOR_Y, hi.y),
    );
}

/// A straight wall from `along[0]` to `along[1]` (on `x` when `on_x`, else on `z`), between
/// `across` on the other axis and `y` in height, with rectangular openings `[u0, u1, top]`
/// along it rising from `y[0]` to `top`. Each solid piece is its own box and collider.
pub(super) fn wall(
    m: &mut Model,
    colour: [u8; 3],
    on_x: bool,
    along: [f32; 2],
    across: [f32; 2],
    y: [f32; 2],
    openings: &[[f32; 3]],
) {
    let put = |m: &mut Model, a0: f32, a1: f32, y0: f32, y1: f32| {
        if a1 - a0 < 1e-3 || y1 - y0 < 1e-3 {
            return;
        }
        let (lo, hi) = if on_x {
            (Vec3::new(a0, y0, across[0]), Vec3::new(a1, y1, across[1]))
        } else {
            (Vec3::new(across[0], y0, a0), Vec3::new(across[1], y1, a1))
        };
        // Long walls collide in chunks so a corner of a box never pokes into a portal.
        let n = ((a1 - a0) / CHUNK_M).ceil().max(1.0) as usize;
        block(m.part(colour), lo, hi);
        for i in 0..n {
            let (s0, s1) = (i as f32 / n as f32, (i + 1) as f32 / n as f32);
            let (l, h) = if on_x {
                (
                    lo.with_x(a0 + (a1 - a0) * s0),
                    hi.with_x(a0 + (a1 - a0) * s1),
                )
            } else {
                (
                    lo.with_z(a0 + (a1 - a0) * s0),
                    hi.with_z(a0 + (a1 - a0) * s1),
                )
            };
            m.collide((l + h) * 0.5, h - l);
        }
    };
    let mut gaps: Vec<[f32; 3]> = openings
        .iter()
        .map(|&[u0, u1, t]| [u0.max(along[0]), u1.min(along[1]), t.min(y[1])])
        .filter(|g| g[1] > g[0])
        .collect();
    gaps.sort_by(|a, b| a[0].total_cmp(&b[0]));
    let mut at = along[0];
    for [u0, u1, top] in gaps {
        put(m, at, u0, y[0], y[1]);
        put(m, u0, u1, top, y[1]);
        at = u1;
    }
    put(m, at, along[1], y[0], y[1]);
}

/// A round column of radius `r` from `y0` to `y1` at `c`, swelling to a capital under its top,
/// with one box collider round its shaft.
pub(super) fn column(m: &mut Model, colour: [u8; 3], c: Vec2, r: f32, y: [f32; 2], n: usize) {
    let [y0, y1] = y;
    let cap = (0.12 * (y1 - y0)).min(2.5 * r);
    lathe(
        m.part(colour),
        c,
        &[
            (1.25 * r, y0),
            (r, y0 + 0.4 * r),
            (r, y1 - cap),
            (1.6 * r, y1),
        ],
        n,
        0.0,
    );
    m.collide(
        Vec3::new(c.x, (y0 + y1) * 0.5, c.y),
        Vec3::new(2.0 * r, y1 - y0, 2.0 * r),
    );
}

/// A pointed (`point > 0`) or round (`point = 0`) arch section: inner points from one springing
/// to the other, as `(across, rise)` about the arch's centre line. `point` is the offset of each
/// arc's centre past the axis as a fraction of the half span (1 is the equilateral Gothic arch).
pub(super) fn arch_section(half: f32, point: f32, segs: usize) -> Vec<Vec2> {
    let k = point.max(0.0);
    let r = half * (1.0 + k);
    let c = half * k;
    // Left arc centred at (+c, 0) through (-half, 0) up to the crown on the axis.
    let top = (-c / r).clamp(-1.0, 1.0).acos();
    let n = segs.max(2);
    (0..=n)
        .map(|i| {
            let t = i as f32 / n as f32;
            if t <= 0.5 {
                let a = std::f32::consts::PI + (top - std::f32::consts::PI) * (2.0 * t);
                Vec2::new(c + r * a.cos(), r * a.sin())
            } else {
                let a = std::f32::consts::PI + (top - std::f32::consts::PI) * (2.0 * (1.0 - t));
                Vec2::new(-(c + r * a.cos()), r * a.sin())
            }
        })
        .collect()
}

/// The inner crown (m above the springing) of [`arch_section`].
pub(super) fn arch_rise(half: f32, point: f32) -> f32 {
    let k = point.max(0.0);
    half * (1.0 + 2.0 * k).sqrt()
}

/// A thick vault along `x` (when `on_x`, else `z`) from `along[0]` to `along[1]`, centred on
/// `centre` across, inner half span `half`, springing at `spring`, `thick` through its shell.
/// Each voussoir course is a closed solid; colliders follow each course in chunks.
#[allow(clippy::too_many_arguments)]
pub(super) fn vault(
    m: &mut Model,
    s: Shell,
    on_x: bool,
    along: [f32; 2],
    centre: f32,
    half: f32,
    thick: f32,
    spring: f32,
    point: f32,
    segs: usize,
) {
    let inner = arch_section(half, point, segs);
    let outer = arch_section(half + thick, point * half / (half + thick), segs);
    let v = |a: f32, p: Vec2| {
        if on_x {
            Vec3::new(a, spring + p.y, centre + p.x)
        } else {
            Vec3::new(centre + p.x, spring + p.y, a)
        }
    };
    let [a0, a1] = along;
    let chunks = ((a1 - a0) / CHUNK_M).ceil().max(1.0) as usize;
    for i in 0..inner.len() - 1 {
        let q = [inner[i], inner[i + 1], outer[i + 1], outer[i]];
        let cell: Vec<Vec3> = q
            .iter()
            .map(|&p| v(a0, p))
            .chain(q.iter().map(|&p| v(a1, p)))
            .collect();
        let mid = cell.iter().copied().sum::<Vec3>() / 8.0;
        let quad = |ids: [usize; 4]| ids.map(|k| cell[k]);
        let mut put = |c: [u8; 3], pts: [Vec3; 4]| {
            let out = pts.iter().copied().sum::<Vec3>() / 4.0 - mid;
            face(m.part(c), &pts, out);
        };
        put(s.inner, quad([0, 1, 5, 4]));
        put(s.outer, quad([3, 2, 6, 7]));
        put(s.edge, quad([0, 1, 2, 3]));
        put(s.edge, quad([4, 5, 6, 7]));
        if i == 0 {
            put(s.edge, quad([0, 3, 7, 4]));
        }
        if i + 2 == inner.len() {
            put(s.edge, quad([1, 2, 6, 5]));
        }
        for k in 0..chunks {
            let (s0, s1) = (k as f32 / chunks as f32, (k + 1) as f32 / chunks as f32);
            let (b0, b1) = (a0 + (a1 - a0) * s0, a0 + (a1 - a0) * s1);
            // Three boxes per course keep a slanting course's boxes out of the space under it.
            for j in 0..3 {
                let (t0, t1) = (j as f32 / 3.0, (j + 1) as f32 / 3.0);
                let sub = [
                    q[0].lerp(q[1], t0),
                    q[0].lerp(q[1], t1),
                    q[3].lerp(q[2], t1),
                    q[3].lerp(q[2], t0),
                ];
                let pts: Vec<Vec3> = sub.iter().flat_map(|&p| [v(b0, p), v(b1, p)]).collect();
                let lo = pts.iter().copied().reduce(Vec3::min).expect("corners");
                let hi = pts.iter().copied().reduce(Vec3::max).expect("corners");
                m.collide((lo + hi) * 0.5, (hi - lo).max(Vec3::splat(0.3)));
            }
        }
    }
}

/// A flat deck (ceiling or terrace) over the simple polygon `outline` from `y0` to `y1`.
pub(super) fn deck(m: &mut Model, colour: [u8; 3], outline: &[Vec2], y: [f32; 2]) {
    prism(m.part(colour), outline, y[0], y[1], true);
    prism_colliders_in_rows(m, outline, y[0], y[1], 6);
}

/// The corners of a regular `n`-gon of apothem `apothem` about `c`, its first flat facing
/// `phase + PI / n`.
pub(super) fn polygon(c: Vec2, n: usize, apothem: f32, phase: f32) -> Vec<Vec2> {
    let r = apothem / (std::f32::consts::PI / n as f32).cos();
    (0..n)
        .map(|k| c + Vec2::from_angle(phase + std::f32::consts::TAU * k as f32 / n as f32) * r)
        .collect()
}

/// A deck filling the rectangle `[lo, hi]` round a regular `n`-gon hole (the foot of a drum),
/// as one piece per side of the hole.
#[allow(clippy::too_many_arguments)]
pub(super) fn ring_deck(
    m: &mut Model,
    colour: [u8; 3],
    c: Vec2,
    n: usize,
    apothem: f32,
    phase: f32,
    [lo, hi]: [Vec2; 2],
    y: [f32; 2],
) {
    let hole = polygon(c, n, apothem, phase);
    // Where the ray from `c` through `p` meets the rectangle.
    let hit = |p: Vec2| {
        let d = p - c;
        let tx = if d.x > 0.0 {
            (hi.x - c.x) / d.x
        } else if d.x < 0.0 {
            (lo.x - c.x) / d.x
        } else {
            f32::INFINITY
        };
        let tz = if d.y > 0.0 {
            (hi.y - c.y) / d.y
        } else if d.y < 0.0 {
            (lo.y - c.y) / d.y
        } else {
            f32::INFINITY
        };
        c + d * tx.min(tz)
    };
    let corners = [lo, Vec2::new(hi.x, lo.y), hi, Vec2::new(lo.x, hi.y)];
    for k in 0..n {
        let (p, q) = (hole[k], hole[(k + 1) % n]);
        let (ap, aq) = ((p - c).to_angle(), (q - c).to_angle());
        let mut outline = vec![p, q, hit(q)];
        // A rectangle corner whose bearing falls between the two rays belongs to this piece.
        let span = (aq - ap).rem_euclid(std::f32::consts::TAU);
        let mut inside: Vec<(f32, Vec2)> = corners
            .iter()
            .map(|&k| ((k - c).to_angle() - ap).rem_euclid(std::f32::consts::TAU))
            .zip(corners)
            .filter(|(a, _)| *a > 0.0 && *a < span)
            .collect();
        inside.sort_by(|a, b| b.0.total_cmp(&a.0));
        outline.extend(inside.into_iter().map(|(_, k)| k));
        outline.push(hit(p));
        deck(m, colour, &outline, y);
    }
}

/// A thick drum of `n` flat sides (`n` large for a round one) about `c`, apothem `r_in` to
/// `r_out`, from `y0` to `y1`, with openings `[side, top]` (a whole side open from `y0` to `top`).
#[allow(clippy::too_many_arguments)]
pub(super) fn drum(
    m: &mut Model,
    s: Shell,
    c: Vec2,
    n: usize,
    phase: f32,
    [r_in, r_out]: [f32; 2],
    [y0, y1]: [f32; 2],
    openings: &[[f32; 2]],
) {
    let step = std::f32::consts::TAU / n as f32;
    let k = 1.0 / (std::f32::consts::PI / n as f32).cos();
    for i in 0..n {
        let a = phase + i as f32 * step;
        let b = a + step;
        let open = openings
            .iter()
            .find(|o| o[0] as usize == i)
            .map(|o| o[1].clamp(y0, y1));
        let lo = open.unwrap_or(y0);
        if y1 - lo < 1e-3 {
            continue;
        }
        let sec0 = (r_in * k, r_out * k, lo);
        let sec1 = (r_in * k, r_out * k, y1);
        let gap = open.is_some();
        shell_seg(
            m,
            c,
            [a, b],
            sec0,
            sec1,
            s.outer,
            s.inner,
            s.edge,
            gap,
            gap,
            true,
            true,
        );
        // One box along the flat side, its thickness across it.
        let mid = a + step * 0.5;
        let r_mid = (r_in + r_out) * 0.5;
        let side = 2.0 * r_out * (std::f32::consts::PI / n as f32).tan();
        m.colliders.push(Collider {
            yaw: -mid,
            centre: Vec3::new(
                c.x + r_mid * mid.cos(),
                (lo + y1) * 0.5,
                c.y + r_mid * mid.sin(),
            ),
            half: Vec3::new((r_out - r_in) * 0.5, (y1 - lo) * 0.5, side * 0.5),
        });
    }
}

/// Lid colliders for the upper half of a [`super::parts::hollow_dome`] over the full circle
/// (radii `r`, from `base` with `rise`), whose own colliders stand upright and leave its flat
/// top open: `slices` flat rings from 45° up to the crown, each cut in `segs` boxes.
pub(super) fn dome_lid(m: &mut Model, c: Vec2, r: [f32; 2], base: f32, rise: f32, slices: usize) {
    let rise_in = (rise - (r[1] - r[0]) * 0.7).max(0.5);
    let ring = |phi: f32| {
        let y = if phi >= std::f32::consts::FRAC_PI_2 - 1e-4 {
            base + rise
        } else {
            base + 0.5 * (rise + rise_in) * phi.sin()
        };
        (r[1] * phi.cos(), y)
    };
    let segs = 16;
    let step = std::f32::consts::TAU / segs as f32;
    for i in 0..slices {
        let phi0 = std::f32::consts::FRAC_PI_4 * (1.0 + i as f32 / slices as f32);
        let phi1 = std::f32::consts::FRAC_PI_4 * (1.0 + (i + 1) as f32 / slices as f32);
        let ((r0, y0), (r1, y1)) = (ring(phi0), ring(phi1));
        // Half way between the slice's low and high edges, so the box barely dips under it.
        let bottom = 0.5 * (y0 + y1);
        let top = y1 + 0.6;
        for k in 0..segs {
            let t = (k as f32 + 0.5) * step;
            let mid = 0.5 * (r0 + r1);
            m.colliders.push(Collider {
                yaw: -t,
                centre: Vec3::new(
                    c.x + mid * t.cos(),
                    0.5 * (bottom + top),
                    c.y + mid * t.sin(),
                ),
                half: Vec3::new(
                    0.5 * (r0 - r1).max(0.3),
                    0.5 * (top - bottom),
                    r0 * (0.5 * step).tan(),
                ),
            });
        }
    }
}

/// Boxes behind a round lining `at(u, v)` (`u` once round `c`, `v` up it) in `cells`, `thick`
/// through, away from the axis where it is steep and over it where it is shallow; or, when
/// `thick` is below 0, on its near side, for a skin seen from without.
pub(super) fn guard(
    m: &mut Model,
    c: Vec2,
    cells: [usize; 2],
    thick: f32,
    at: &dyn Fn(f32, f32) -> Vec3,
) {
    let [n, rows] = cells;
    let part = |k: usize, of: usize| k as f32 / of as f32;
    for i in 0..n {
        for j in 0..rows {
            let p = |i: usize, j: usize| {
                let p = at(part(i, n), part(j, rows));
                (p.xz() - c, p.y)
            };
            let ((a, y0), (b, y1)) = (p(i, j), p(i, j + 1));
            let ((a1, _), (b1, _)) = (p(i + 1, j), p(i + 1, j + 1));
            let way = (a + a1).normalize_or(Vec2::X);
            // How far out the flat between two corners lies, low and high.
            let (r0, r1) = (a.dot(way), b.dot(way));
            let half_side = 0.5 * (a - a1).length().max((b - b1).length()).max(0.3);
            let span = |from: f32| [from.min(from + thick), from.max(from + thick)];
            let (r, y) = if (y1 - y0).abs() > (r0 - r1).abs() {
                // On past the end that leans out of the box's way, to meet a shallow neighbour.
                let more = 0.5 * (y1 - y0);
                let y = if (r1 < r0) == (thick > 0.0) {
                    [y0, y1 + more]
                } else {
                    [y0 - more, y1]
                };
                (span(0.5 * (r0 + r1)), [y[0].min(y[1]), y[0].max(y[1])])
            } else {
                // Out behind the steep one below it, likewise.
                let more = if thick > 0.0 {
                    0.5 * (r0 - r1).abs()
                } else {
                    0.0
                };
                let r = [r0.min(r1), r0.max(r1) + more];
                (r, span(0.5 * (y0 + y1)))
            };
            let mid = c + way * (0.5 * (r[0] + r[1]));
            m.colliders.push(Collider {
                yaw: -way.to_angle(),
                centre: Vec3::new(mid.x, 0.5 * (y[0] + y[1]), mid.y),
                half: Vec3::new(
                    (0.5 * (r[1] - r[0])).max(0.1),
                    (0.5 * (y[1] - y[0])).max(0.1),
                    half_side,
                ),
            });
        }
    }
}

#[cfg(test)]
pub(crate) mod probe {
    //! Checks shared by the interiors' tests.
    use super::*;

    /// Whether a ball of `radius` at `p` touches any collider.
    pub(crate) fn hits(colliders: &[Collider], p: Vec3, radius: f32) -> bool {
        colliders.iter().any(|c| {
            let d = p - c.centre;
            let (sin, cos) = (-c.yaw).sin_cos();
            let u = Vec2::new(cos, sin);
            let v = Vec2::new(-sin, cos);
            let d2 = Vec2::new(d.x, d.z);
            let dx = (d2.dot(u).abs() - c.half.x).max(0.0);
            let dy = (d.y.abs() - c.half.y).max(0.0);
            let dz = (d2.dot(v).abs() - c.half.z).max(0.0);
            dx * dx + dy * dy + dz * dz < radius * radius
        })
    }

    /// The first blocked point on the straight flight from `a` to `b` (sampled every 0.5 m).
    pub(crate) fn blocked(m: &Model, a: Vec3, b: Vec3) -> Option<Vec3> {
        let n = ((b - a).length() / 0.5).ceil().max(1.0) as usize;
        (0..=n)
            .map(|i| a.lerp(b, i as f32 / n as f32))
            .find(|&p| hits(&m.colliders, p, 0.1))
    }

    /// The signed volume the model's triangles enclose.
    pub(crate) fn volume(m: &Model) -> f32 {
        m.triangles().map(|[a, b, c]| a.dot(b.cross(c)) / 6.0).sum()
    }

    /// The highest vertex within `r` of `(x, z)`.
    pub(crate) fn top_near(m: &Model, x: f32, z: f32, r: f32) -> f32 {
        m.triangles()
            .flatten()
            .filter(|p| Vec2::new(p.x - x, p.z - z).length() < r)
            .map(|p| p.y)
            .fold(f32::MIN, f32::max)
    }
}

#[cfg(test)]
mod tests {
    use super::probe::*;
    use super::*;

    const S: Shell = Shell {
        outer: [1, 2, 3],
        inner: [4, 5, 6],
        edge: [7, 8, 9],
    };

    #[test]
    fn a_wall_leaves_its_openings_clear_and_blocks_elsewhere() {
        let mut m = Model::default();
        wall(
            &mut m,
            [9, 9, 9],
            true,
            [0.0, 30.0],
            [-1.0, 1.0],
            [0.0, 20.0],
            &[[10.0, 14.0, 8.0]],
        );
        assert!(blocked(&m, Vec3::new(12.0, 4.0, -5.0), Vec3::new(12.0, 4.0, 5.0)).is_none());
        assert!(blocked(&m, Vec3::new(5.0, 4.0, -5.0), Vec3::new(5.0, 4.0, 5.0)).is_some());
        assert!(blocked(&m, Vec3::new(12.0, 12.0, -5.0), Vec3::new(12.0, 12.0, 5.0)).is_some());
        assert!(volume(&m) > 0.0);
    }

    #[test]
    fn a_vault_is_a_closed_shell_clear_underneath() {
        for point in [0.0, 0.5, 1.0] {
            let mut m = Model::default();
            vault(&mut m, S, true, [0.0, 40.0], 0.0, 6.0, 1.0, 10.0, point, 8);
            let crown = 10.0 + arch_rise(6.0, point);
            assert!(volume(&m) > 0.0, "{point}");
            let below = Vec3::new(20.0, crown - 1.2, 0.0);
            assert!(!hits(&m.colliders, below, 0.1), "{point}: {below}");
            assert!(hits(&m.colliders, Vec3::new(20.0, crown + 0.5, 0.0), 0.1));
            let top = top_near(&m, 0.0, 0.0, 0.5);
            assert!(
                (top - (crown + 1.0)).abs() < 0.4,
                "{point}: {top} vs {crown}"
            );
        }
    }

    #[test]
    fn a_guard_closes_a_dome_and_keeps_out_of_it() {
        let c = Vec2::new(3.0, -2.0);
        let dome = |scale: f32| {
            move |u: f32, w: f32| {
                let phi = std::f32::consts::FRAC_PI_2 * w;
                let r =
                    c + Vec2::from_angle(std::f32::consts::TAU * u) * (10.0 * scale * phi.cos());
                Vec3::new(r.x, 5.0 + 12.0 * scale * phi.sin(), r.y)
            }
        };
        let mut m = Model::default();
        guard(&mut m, c, [24, 8], 1.5, &dome(1.0));
        for i in 0..200 {
            // Straight out from the middle, every way but down.
            let (turn, up) = (i as f32 * 2.4, (i as f32 / 200.0).asin());
            let way = Vec3::new(up.cos() * turn.cos(), up.sin(), up.cos() * turn.sin());
            let from = Vec3::new(c.x, 5.1, c.y);
            let out = blocked(&m, from, from + way * 14.5).expect("a way out");
            let q = (out - from) / Vec3::new(10.0, 12.0, 10.0);
            assert!(q.length() > 0.87, "{way}: {out}");
        }
        // As a skin, it stops the fly where it is seen.
        let mut skin = Model::default();
        guard(&mut skin, c, [24, 8], -1.0, &dome(1.0));
        assert!(blocked(&skin, Vec3::new(c.x, 30.0, c.y), Vec3::new(c.x, 16.5, c.y)).is_some());
        assert!(!hits(&skin.colliders, Vec3::new(c.x + 11.0, 7.0, c.y), 0.1));
    }

    #[test]
    fn a_ring_deck_covers_its_rectangle_round_the_hole() {
        let mut m = Model::default();
        let r = [Vec2::new(-20.0, -21.0), Vec2::new(20.0, 21.0)];
        ring_deck(&mut m, [9, 9, 9], Vec2::ZERO, 8, 10.0, 0.0, r, [30.0, 32.0]);
        assert!(volume(&m) > 0.0);
        assert!(!hits(&m.colliders, Vec3::new(0.0, 31.0, 0.0), 0.1));
        assert!(!hits(&m.colliders, Vec3::new(9.0, 31.0, 0.0), 0.1));
        for p in [
            (15.0, 0.0),
            (19.0, 20.0),
            (-19.0, -20.0),
            (0.0, -18.0),
            (-15.0, 3.0),
        ] {
            assert!(
                hits(&m.colliders, Vec3::new(p.0, 31.0, p.1), 0.1),
                "{p:?} uncovered"
            );
        }
        // The pieces' tops add up to the rectangle less the hole.
        let area: f32 = m
            .triangles()
            .filter(|t| t.iter().all(|p| (p.y - 32.0).abs() < 1e-4))
            .map(|[a, b, c]| (b - a).cross(c - a).length() / 2.0)
            .sum();
        let hole = 8.0 * 10.0 * 10.0 * (std::f32::consts::PI / 8.0).tan();
        assert!((area - (40.0 * 42.0 - hole)).abs() < 1.0, "{area}");
    }

    #[test]
    fn a_drum_is_open_only_where_asked() {
        let mut m = Model::default();
        drum(
            &mut m,
            S,
            Vec2::ZERO,
            8,
            -std::f32::consts::PI / 8.0,
            [10.0, 12.0],
            [0.0, 20.0],
            &[[0.0, 8.0]],
        );
        assert!(volume(&m) > 0.0);
        // Side 0 faces +x.
        assert!(blocked(&m, Vec3::new(0.0, 4.0, 0.0), Vec3::new(20.0, 4.0, 0.0)).is_none());
        assert!(blocked(&m, Vec3::new(0.0, 4.0, 0.0), Vec3::new(-20.0, 4.0, 0.0)).is_some());
        assert!(blocked(&m, Vec3::new(0.0, 12.0, 0.0), Vec3::new(20.0, 12.0, 0.0)).is_some());
        assert!(blocked(&m, Vec3::new(0.0, 1.0, 0.0), Vec3::new(0.0, 19.0, 0.0)).is_none());
    }
}
