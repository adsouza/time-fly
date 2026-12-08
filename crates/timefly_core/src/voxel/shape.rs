//! A rock feature's shape: its signed distance, in its own frame (voxel plan, Task 1).
//!
//! Each kind has an analytic body ([`body`]): a tapered, squashed column (stack), a ring of
//! two ellipses extruded through its thickness (arch), a rounded slab (overhang), a few
//! rounded shelves (ledges), or a bulging, fluted column with a rounded top (karst tower).
//! Stacks and arches carry faint horizontal bedding. The body is displaced by two octaves of
//! the shared gradient noise ([`crate::region::noise::gradient_noise3`]) sampled at the
//! feature-local point: a broad lump at about two thirds of the feature's size and a fine one
//! every [`FINE_CELL_M`]. Only the cell's seed and the local point go in, so the shape is the
//! same in every region that lists the feature. The foot is cut flat [`RockFeature::foot_m`]
//! below the seat, so the rock is closed and its mesh is too.
//!
//! **A bound, not an exact distance.** The ellipse and taper formulas are first-order
//! estimates and the noise bends the field, so `|∇d|` can exceed 1. [`LIPSCHITZ`] bounds it
//! (`distance_gradient_stays_within_the_bound` samples every kind): a sphere tracer that steps
//! `d / LIPSCHITZ` never steps through rock, and a contact's depth reads `d / |∇d|`.

use bevy_math::{Vec2, Vec3, Vec3Swizzles};

use super::{RockFeature, RockKind};
use crate::region::noise::{gradient_noise3, lattice_split};

/// The distance's gradient never exceeds this (module docs).
pub const LIPSCHITZ: f32 = 2.5;
/// The fine noise octave's cell (m) and amplitude (m).
pub const FINE_CELL_M: f32 = 1.7;
pub const FINE_AMP_M: f32 = 0.3;
/// The broad octave's amplitude is this share of the feature's size, within
/// [`BROAD_AMP_RANGE_M`]...
pub const BROAD_AMP_SHARE: f32 = 0.06;
pub const BROAD_AMP_RANGE_M: [f32; 2] = [0.2, 1.2];
/// ...and its cell this share of it, within [`BROAD_CELL_RANGE_M`].
pub const BROAD_CELL_SHARE: f32 = 0.7;
pub const BROAD_CELL_RANGE_M: [f32; 2] = [2.5, 12.0];
/// The noise lies within this share of its amplitudes (`gradient_noise3` stays within ±0.88).
const NOISE_PEAK: f32 = 0.88;
/// Stacks' and arches' bedding: grooves this deep (m)...
pub const BEDDING_AMP_M: f32 = 0.15;
/// ...repeating every this many metres up, plus up to [`BEDDING_SPREAD_M`] by the seed.
pub const BEDDING_PERIOD_M: f32 = 2.0;
pub const BEDDING_SPREAD_M: f32 = 1.5;
/// Karst towers bulge by this share of their radius at mid-height...
pub const TOWER_BULGE: f32 = 0.1;
/// ...and their flutes are this share of it deep.
pub const TOWER_FLUTE: f32 = 0.05;
/// An overhang's slab drops this much per metre out from its seat.
pub const OVERHANG_SAG: f32 = 0.08;
/// A ledge reaches back into the slope this many times its reach.
pub const LEDGE_BACK: f32 = 1.5;
/// Seeds of the two noise octaves and the bedding, mixed with the feature's.
const BROAD_SALT: u32 = 0x5A17_0C1D;
const FINE_SALT: u32 = 0x0B5E_DD3A;

/// The feature's size for its noise (m): about its half extent.
pub fn size_m(f: &RockFeature) -> f32 {
    let d = f.dims;
    match f.kind {
        RockKind::SeaStack => d[0].max(d[2] / 3.0),
        RockKind::Arch => d[0].max(d[1]) / 2.0,
        RockKind::Overhang => d[0].max(d[1]) / 2.0,
        RockKind::Ledges => d[0] / 2.0,
        RockKind::KarstTower => d[0].max(d[2] / 3.0),
    }
}

/// The broad octave's `(amplitude, cell)` (m).
fn broad(f: &RockFeature) -> (f32, f32) {
    let s = size_m(f);
    (
        (BROAD_AMP_SHARE * s).clamp(BROAD_AMP_RANGE_M[0], BROAD_AMP_RANGE_M[1]),
        (BROAD_CELL_SHARE * s).clamp(BROAD_CELL_RANGE_M[0], BROAD_CELL_RANGE_M[1]),
    )
}

/// How far (m) the noise (and the bedding) can move the surface from the body's.
pub fn noise_reach_m(f: &RockFeature) -> f32 {
    let bedding = match f.kind {
        RockKind::SeaStack | RockKind::Arch => BEDDING_AMP_M,
        _ => 0.0,
    };
    NOISE_PEAK * (broad(f).0 + FINE_AMP_M) + bedding
}

/// The noise's displacement at local `q` (m).
fn noise(f: &RockFeature, q: Vec3) -> f32 {
    let (amp, cell) = broad(f);
    let at = |cell_m: f32, salt: u32| {
        let (c, frac) = lattice_split(q.as_dvec3(), f64::from(cell_m));
        gradient_noise3(c, frac, f.seed ^ salt)
    };
    amp * at(cell, BROAD_SALT) + FINE_AMP_M * at(FINE_CELL_M, FINE_SALT)
}

/// Horizontal bedding grooves at height `y` (m): `BEDDING_AMP_M × sin` of the height over the
/// seed's period.
fn bedding(f: &RockFeature, y: f32) -> f32 {
    let period = BEDDING_PERIOD_M + BEDDING_SPREAD_M * (f.seed & 0xFF) as f32 / 255.0;
    BEDDING_AMP_M * (std::f32::consts::TAU * y / period).sin()
}

fn round_box(p: Vec3, half: Vec3, r: f32) -> f32 {
    let q = p.abs() - half + Vec3::splat(r);
    q.max(Vec3::ZERO).length() + q.max_element().min(0.0) - r
}

/// An ellipse's signed distance, bounded: `(|p / r| − 1) × min(r)`. Its zero set is the
/// ellipse and its gradient never exceeds 1, so it never overstates the true distance.
fn ellipse(p: Vec2, r: Vec2) -> f32 {
    ((p / r).length() - 1.0) * r.min_element()
}

/// A capped cone along `y`, its bottom at 0 with radius `r1` and its top at `h` with radius
/// `r2` (Quílez's exact form, shifted).
fn capped_cone(p: Vec3, h: f32, r1: f32, r2: f32) -> f32 {
    let hh = h / 2.0;
    let q = Vec2::new(p.xz().length(), p.y - hh);
    let k1 = Vec2::new(r2, hh);
    let k2 = Vec2::new(r2 - r1, 2.0 * hh);
    let ca = Vec2::new(
        q.x - q.x.min(if q.y < 0.0 { r1 } else { r2 }),
        q.y.abs() - hh,
    );
    let cb = q - k1 + k2 * ((k1 - q).dot(k2) / k2.length_squared()).clamp(0.0, 1.0);
    let s = if cb.x < 0.0 && ca.y < 0.0 { -1.0 } else { 1.0 };
    s * ca.length_squared().min(cb.length_squared()).sqrt()
}

/// The smooth maximum of `a` and `b` over a band `k` (m).
fn smax(a: f32, b: f32, k: f32) -> f32 {
    let h = (0.5 - 0.5 * (b - a) / k).clamp(0.0, 1.0);
    b + (a - b) * h + k * h * (1.0 - h)
}

/// The kind's analytic body at local `q` (module docs), before the noise and the foot cut.
pub fn body(f: &RockFeature, q: Vec3) -> f32 {
    let d = f.dims;
    match f.kind {
        RockKind::SeaStack => {
            let [rb, rt, h, squash] = [d[0], d[1], d[2], d[3]];
            let r = 0.6f32.min(rt * 0.5);
            let p = Vec3::new(q.x / squash, q.y, q.z);
            squash * (capped_cone(p, h - r, rb - r, rt - r) - r) + bedding(f, q.y)
        }
        RockKind::Arch => {
            let [l, h, a, b, t] = [d[0], d[1], d[2], d[3], d[4]];
            let p = q.xy();
            let ring = ellipse(p, Vec2::new(l, h)).max(-ellipse(p, Vec2::new(a, b)));
            let r = (t * 0.5).min(1.0);
            let w = Vec2::new(ring + r, q.z.abs() - (t - r));
            w.max_element().min(0.0) + w.max(Vec2::ZERO).length() - r + bedding(f, q.y)
        }
        RockKind::Overhang => {
            let [w, reach, th, under] = [d[0], d[1], d[2], d[3]];
            let r = (th * 0.45).min(0.8);
            let sag = OVERHANG_SAG * q.z.max(0.0);
            let p = Vec3::new(q.x, q.y + sag - (under + th / 2.0), q.z);
            round_box(p, Vec3::new(w, th / 2.0, reach), r)
        }
        RockKind::Ledges => {
            let [w, reach, th, rise] = [d[0], d[1], d[2], d[3]];
            let n = (d[4] as usize).clamp(1, 4);
            let r = (th * 0.45).min(0.4);
            let back = LEDGE_BACK * reach;
            (0..n)
                .map(|k| {
                    let zk = d[5 + k];
                    let centre =
                        Vec3::new(0.0, k as f32 * rise + th / 2.0, zk + (reach - back) / 2.0);
                    let half =
                        Vec3::new(w * (1.0 - 0.12 * k as f32), th / 2.0, (reach + back) / 2.0);
                    round_box(q - centre, half, r)
                })
                .fold(f32::INFINITY, f32::min)
        }
        RockKind::KarstTower => {
            let [rb, rt, h, flutes, phase] = [d[0], d[1], d[2], d[3], d[4]];
            let t = (q.y / h).clamp(0.0, 1.0);
            let theta = q.z.atan2(q.x);
            let r = (rt + (rb - rt) * (1.0 - t).powf(0.8))
                * (1.0 + TOWER_BULGE * (std::f32::consts::PI * t).sin());
            // The flutes, faded toward the axis so their pull round it stays bounded there.
            let rho = q.xz().length();
            let flute = TOWER_FLUTE * r * (flutes * theta + phase).cos() * (rho / r).min(1.0);
            // The side's distance, over the taper's steepest slope (the power's pull near the top).
            let slope = 1.6 * (rb - rt) / h;
            let side = (rho - r - flute) / (1.0 + slope * slope).sqrt();
            smax(side, q.y - h, 0.8 * rt)
        }
    }
}

/// The signed distance (m) at local `q`: the body, displaced by the noise, cut at the foot.
pub fn distance(f: &RockFeature, q: Vec3) -> f32 {
    (body(f, q) + noise(f, q)).max(-(q.y + f.foot_m))
}

/// [`distance`], but where the body alone is farther than the noise's reach plus `band_m` from
/// its surface, the body's (with the foot cut): the same sign, without the noise's cost. A
/// mesher whose cells are at most `band_m / 2` across reads exact values at both ends of every
/// edge the surface crosses.
pub fn distance_banded(f: &RockFeature, q: Vec3, band_m: f32) -> f32 {
    let b = body(f, q);
    let foot = -(q.y + f.foot_m);
    if b.abs() > noise_reach_m(f) + band_m {
        b.max(foot)
    } else {
        (b + noise(f, q)).max(foot)
    }
}

/// The gradient of [`distance`] at local `q`, normalised (`+y` where it vanishes), by central
/// differences `eps_m` either side.
pub fn gradient(f: &RockFeature, q: Vec3, eps_m: f32) -> Vec3 {
    raw_gradient(f, q, eps_m).try_normalize().unwrap_or(Vec3::Y)
}

/// The gradient of [`distance`] at local `q`, unnormalised.
pub fn raw_gradient(f: &RockFeature, q: Vec3, eps_m: f32) -> Vec3 {
    let e = eps_m;
    let g = |o: Vec3| distance(f, q + o) - distance(f, q - o);
    Vec3::new(g(Vec3::X * e), g(Vec3::Y * e), g(Vec3::Z * e)) / (2.0 * e)
}

/// The local box `(min, max)` that holds every point where [`distance`] is negative: the
/// body's extent, widened by the noise's reach.
pub fn bounds(f: &RockFeature) -> (Vec3, Vec3) {
    let d = f.dims;
    let (lo, hi) = match f.kind {
        RockKind::SeaStack => (
            Vec3::new(-d[0], -f.foot_m, -d[0]),
            Vec3::new(d[0], d[2], d[0]),
        ),
        RockKind::Arch => (
            Vec3::new(-d[0], -f.foot_m, -d[4]),
            Vec3::new(d[0], d[1], d[4]),
        ),
        RockKind::Overhang => (
            Vec3::new(-d[0], d[3] - OVERHANG_SAG * d[1], -d[1]),
            Vec3::new(d[0], d[3] + d[2], d[1]),
        ),
        RockKind::Ledges => {
            let n = (d[4] as usize).clamp(1, 4);
            let zs = &d[5..5 + n];
            let z_lo = zs.iter().copied().fold(f32::INFINITY, f32::min) - LEDGE_BACK * d[1];
            let z_hi = zs.iter().copied().fold(f32::NEG_INFINITY, f32::max) + d[1];
            (
                Vec3::new(-d[0], 0.0, z_lo),
                Vec3::new(d[0], (n - 1) as f32 * d[3] + d[2], z_hi),
            )
        }
        RockKind::KarstTower => {
            let r = d[0] * (1.0 + TOWER_BULGE) * (1.0 + TOWER_FLUTE);
            (Vec3::new(-r, -f.foot_m, -r), Vec3::new(r, d[2], r))
        }
    };
    let m = Vec3::splat(noise_reach_m(f) + 0.05);
    let lo = (lo - m).max(Vec3::new(f32::MIN, -f.foot_m, f32::MIN));
    (lo, hi + m)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::voxel::testkit::{every_kind, sample_points};

    #[test]
    fn every_kind_is_solid_inside_and_empty_outside_its_bounds() {
        for f in every_kind() {
            let (lo, hi) = bounds(&f);
            // Its middle near the base is rock for the solid kinds.
            let inside = match f.kind {
                RockKind::SeaStack | RockKind::KarstTower => Vec3::new(0.0, 1.0, 0.0),
                RockKind::Arch => Vec3::new(0.0, f.dims[1] - 0.5 * (f.dims[1] - f.dims[3]), 0.0),
                RockKind::Overhang => Vec3::new(0.0, f.dims[3] + f.dims[2] / 2.0, 0.0),
                RockKind::Ledges => Vec3::new(0.0, f.dims[2] / 2.0, f.dims[5]),
            };
            assert!(
                distance(&f, inside) < 0.0,
                "{:?} hollow at {inside}",
                f.kind
            );
            // Every point outside the box is clear of the rock.
            for q in sample_points(lo - Vec3::splat(4.0), hi + Vec3::splat(4.0), 24) {
                let outside = q.cmplt(lo).any() || q.cmpgt(hi).any();
                if outside {
                    assert!(
                        distance(&f, q) > 0.0,
                        "{:?} solid outside its box at {q}",
                        f.kind
                    );
                }
            }
        }
    }

    #[test]
    fn an_arch_has_a_hole_through_it_and_a_stack_stands_proud_of_the_water() {
        for f in every_kind() {
            match f.kind {
                RockKind::Arch => {
                    // Straight through the middle of the hole, along its axis: clear.
                    let y = 0.5 * f.dims[3];
                    for k in -10..=10 {
                        let q = Vec3::new(0.0, y, k as f32);
                        assert!(distance(&f, q) > 0.0, "arch hole blocked at {q}");
                    }
                }
                RockKind::SeaStack => {
                    let top = Vec3::new(0.0, f.dims[2] - 1.5, 0.0);
                    assert!(distance(&f, top) < 0.0);
                }
                _ => {}
            }
        }
    }

    #[test]
    fn distance_gradient_stays_within_the_bound() {
        let mut worst: (f32, Option<(RockKind, Vec3, f32)>) = (0.0, None);
        for f in every_kind() {
            let (lo, hi) = bounds(&f);
            for q in sample_points(lo, hi, 28) {
                let g = raw_gradient(&f, q, 0.01).length();
                if g > worst.0 {
                    worst = (g, Some((f.kind, q, distance(&f, q))));
                }
            }
        }
        assert!(
            worst.0 <= LIPSCHITZ,
            "steepest |∇d| {worst:?} over {LIPSCHITZ}"
        );
    }

    #[test]
    fn the_banded_distance_keeps_the_sign_and_is_exact_near_the_surface() {
        for f in every_kind() {
            let (lo, hi) = bounds(&f);
            for q in sample_points(lo - Vec3::ONE, hi + Vec3::ONE, 20) {
                let (exact, banded) = (distance(&f, q), distance_banded(&f, q, 1.0));
                assert_eq!(exact < 0.0, banded < 0.0, "{:?} at {q}", f.kind);
                if exact.abs() < 1.0 {
                    assert_eq!(exact, banded);
                }
            }
        }
    }

    #[test]
    fn the_foot_is_cut_flat() {
        for f in every_kind() {
            let below = Vec3::new(0.0, -f.foot_m - 0.01, 0.0);
            assert!(
                distance(&f, below) > 0.0,
                "{:?} reaches below its foot",
                f.kind
            );
        }
    }
}
