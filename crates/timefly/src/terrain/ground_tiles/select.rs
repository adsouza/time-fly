//! Which tiles of ground a camera needs, and at which level ([`select`]).

use std::sync::Arc;

use bevy::math::{DVec2, DVec3};
use bevy::prelude::*;
use timefly_core::terrain::LodSettings;

/// The finest level (`ground.wesl`'s `FINEST`): a texel is 2^k finest cells (0.286 m).
pub(super) const FINEST: i32 = -2;
/// The coarsest: nine tiles of 295 km a side hold the region.
pub(super) const COARSEST: i32 = 12;
/// A page's side in texels, and the part of it that is its tile's own (the rest is a border the
/// filter reads). A multiple of 4, so a tile of any level is whole cells.
pub(super) const PAGE: u32 = 256;
pub(super) const OWN: i32 = 252;
pub(super) const BORDER: i32 = 2;
/// How many levels coarser the ground out of view is kept, so a turn finds it.
const UNSEEN: f64 = 2.0;
/// How much more than its texel's own size a pixel must cover to take it: half a level finer,
/// which keeps the edges that a filter between two levels softens.
pub(super) const BIAS: f64 = -0.5;
/// The bias past which [`select`] stops looking for one that fits.
const MOST_BIAS: f64 = 6.0;

/// A square of ground: `OWN` texels a side at `level`, `at` tiles from the root's corner.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub(super) struct Tile {
    pub level: i32,
    pub at: IVec2,
}

impl Tile {
    /// Its side in finest cells.
    pub fn span(level: i32) -> i32 {
        (OWN / 4) << (level - FINEST)
    }

    /// The ground it shows, its border too (region-local x, z; m).
    pub fn area(&self) -> Rect {
        let settings = LodSettings::region();
        let side = f64::from(Self::span(self.level)) * settings.finest_quad_m();
        let min = self.at.as_dvec2() * side
            - f64::from(settings.centre_cells()) * settings.finest_quad_m();
        let border = side * f64::from(BORDER) / f64::from(OWN);
        Rect::from_corners((min - border).as_vec2(), (min + side + border).as_vec2())
    }

    /// The four tiles of the next finer level that cover it.
    fn children(&self) -> [Tile; 4] {
        [IVec2::ZERO, IVec2::X, IVec2::Y, IVec2::ONE].map(|corner| Tile {
            level: self.level - 1,
            at: self.at * 2 + corner,
        })
    }
}

/// The camera, in region-local metres.
#[derive(Copy, Clone, Debug)]
pub(super) struct Eye {
    pub at: DVec3,
    pub right: DVec3,
    pub up: DVec3,
    pub forward: DVec3,
    /// The half angles' tangents.
    pub tan: DVec2,
    /// A pixel's side at a metre's depth.
    pub pixel: f64,
}

/// A place on a tile: its point (the height without the curvature) and unit normal.
pub(super) type Sample = (DVec3, DVec3);

const EARTH_M: f64 = super::super::EARTH_RADIUS_M as f64;

pub(super) fn quad_m() -> f64 {
    LodSettings::region().finest_quad_m()
}

/// A tile's places, from the ground's height at local `(x, z)`.
pub(super) fn sample(tile: Tile, height: &impl Fn(f64, f64) -> f64) -> Vec<Sample> {
    let settings = LodSettings::region();
    let quad = settings.finest_quad_m();
    let span = f64::from(Tile::span(tile.level));
    let side = span * quad;
    let min = (tile.at.as_dvec2() * span - f64::from(settings.centre_cells())) * quad;
    let n = if tile.level >= 3 { 4 } else { 2 };
    let step = side / f64::from(n) / 2.0;
    let mut out = Vec::new();
    for j in 0..=n {
        for i in 0..=n {
            let p = min + DVec2::new(f64::from(i), f64::from(j)) * side / f64::from(n);
            let slope = |d: DVec2| {
                let (a, b) = (p - d * step, p + d * step);
                (height(b.x, b.y) - height(a.x, a.y)) / (2.0 * step)
            };
            let normal = DVec3::new(-slope(DVec2::X), 1.0, -slope(DVec2::Y)).normalize();
            out.push((DVec3::new(p.x, height(p.x, p.y), p.y), normal));
        }
    }
    out
}

/// The level (a fraction, without the bias) the nearest pixel on `tile` needs, `UNSEEN` more
/// where the camera doesn't see it, and whether it does; `None` where it is under the horizon.
fn needed(eye: &Eye, tile: Tile, samples: &[Sample]) -> Option<(f64, bool)> {
    let (mut lo, mut hi) = (DVec3::INFINITY, DVec3::NEG_INFINITY);
    let mut facing = 0.0_f64;
    for (p, normal) in samples {
        let across = (p.xz() - eye.at.xz()).length_squared();
        let drop = across / (2.0 * EARTH_M);
        let p = DVec3::new(p.x, p.y - drop, p.z);
        lo = lo.min(p);
        hi = hi.max(p);
        // The drawn ground also turns away with the curvature.
        let normal = *normal + (p - eye.at).with_y(0.0) / EARTH_M;
        facing = facing.max(normal.dot((eye.at - p).normalize_or(DVec3::Y)));
    }
    let nearest = eye.at.clamp(lo, hi);
    let distance = nearest.distance(eye.at).max(0.5);
    // Beyond any ground's horizon (peaks of 5 km).
    let horizon = (2.0 * EARTH_M * eye.at.y.max(0.0)).sqrt() + (2.0 * EARTH_M * 5_000.0).sqrt();
    if distance > horizon {
        return None;
    }
    // Large tiles' samples miss slopes; the small ones under them see those.
    let slack = if tile.level >= 5 { 0.12 } else { 0.03 };
    let facing = (facing + slack).clamp(0.02, 1.0);
    let corners: Vec<DVec3> = (0..8)
        .map(|i| {
            let pick = |bit: i32, a: f64, b: f64| if i >> bit & 1 == 0 { a } else { b };
            let p = DVec3::new(
                pick(0, lo.x, hi.x),
                pick(1, lo.y, hi.y),
                pick(2, lo.z, hi.z),
            ) - eye.at;
            DVec3::new(p.dot(eye.right), p.dot(eye.up), p.dot(eye.forward))
        })
        .collect();
    let tan = eye.tan * 1.05;
    let seen = [
        |p: &DVec3, _: DVec2| p.z > 0.0,
        |p: &DVec3, t: DVec2| p.x < t.x * p.z,
        |p: &DVec3, t: DVec2| -p.x < t.x * p.z,
        |p: &DVec3, t: DVec2| p.y < t.y * p.z,
        |p: &DVec3, t: DVec2| -p.y < t.y * p.z,
    ]
    .iter()
    .all(|inside| corners.iter().any(|p| inside(p, tan)));
    // A pixel's side goes with its depth, which near the view's corners is less than its distance.
    let corner = 1.0 / (1.0 + eye.tan.length_squared()).sqrt();
    let depth = corners
        .iter()
        .map(|p| p.z)
        .fold(f64::INFINITY, f64::min)
        .clamp(corner * distance, distance);
    // Across the view a pixel covers `depth * pixel`; along it, that over the ground's tilt as
    // the image plane sees it.
    let along = depth / (distance * facing);
    let footprint = depth * eye.pixel * (1.0 + along * along).sqrt();
    let level = (footprint / quad_m()).log2();
    Some((if seen { level } else { level + UNSEEN }, seen))
}

/// The tiles a camera wants, no more than the pages.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Wanted {
    /// Those in view and coarse ones first.
    pub tiles: Vec<Tile>,
    /// How many of them, the first, are in view.
    pub seen: usize,
    /// The level bias they were chosen at.
    pub bias: f64,
}

/// The tiles wanted for `eye` at [`BIAS`], or at more where that takes over `most` tiles.
/// `samples` gives a tile's places ([`sample`]).
pub(super) fn select(
    eye: &Eye,
    most: usize,
    samples: &mut impl FnMut(Tile) -> Arc<Vec<Sample>>,
) -> Wanted {
    let mut bias = BIAS;
    loop {
        if let Some(wanted) = select_at(eye, bias, most, samples) {
            return wanted;
        }
        bias += 0.25;
    }
}

/// [`select`] at one bias; `None` where that takes over `most` tiles and a coarser one is left.
fn select_at(
    eye: &Eye,
    bias: f64,
    most: usize,
    samples: &mut impl FnMut(Tile) -> Arc<Vec<Sample>>,
) -> Option<Wanted> {
    let (mut tiles, mut unseen) = (Vec::new(), Vec::new());
    let mut level = roots();
    while !level.is_empty() && tiles.len() + unseen.len() <= most {
        let mut found: Vec<(f64, bool, Tile)> = level
            .drain(..)
            .filter_map(|tile| {
                let (need, seen) = needed(eye, tile, &samples(tile))?;
                let need = need + bias;
                (tile.level == COARSEST || need < f64::from(tile.level + 1))
                    .then_some((need, seen, tile))
            })
            .collect();
        found.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, seen, tile) in found {
            if seen { &mut tiles } else { &mut unseen }.push(tile);
            if tile.level > FINEST {
                level.extend(tile.children());
            }
        }
    }
    let seen = tiles.len().min(most);
    tiles.append(&mut unseen);
    if tiles.len() > most && bias <= MOST_BIAS {
        return None;
    }
    tiles.truncate(most);
    Some(Wanted { tiles, seen, bias })
}

/// The coarsest tiles, which hold the region.
fn roots() -> Vec<Tile> {
    let root = LodSettings::region().centre_cells() as i32 * 2;
    let side = (root + Tile::span(COARSEST) - 1) / Tile::span(COARSEST);
    let at = (0..side * side).map(|i| IVec2::new(i % side, i / side));
    at.map(|at| Tile {
        level: COARSEST,
        at,
    })
    .collect()
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;

    pub fn eye(height: f64, pitch_deg: f64) -> Eye {
        let (sin, cos) = pitch_deg.to_radians().sin_cos();
        let tan = (f64::from(crate::terrain::view::REGION_FOV_DEG) / 2.0)
            .to_radians()
            .tan();
        Eye {
            at: DVec3::new(1_234.5, height, -987.6),
            right: DVec3::X,
            up: DVec3::new(0.0, cos, -sin),
            forward: DVec3::new(0.0, -sin, -cos),
            tan: DVec2::new(tan * 16.0 / 9.0, tan),
            pixel: 2.0 * tan / 1440.0,
        }
    }

    pub fn choose_flat(eye: &Eye, most: usize) -> Wanted {
        select(eye, most, &mut |t| Arc::new(sample(t, &|_, _| 0.0)))
    }

    /// The tile of `level` at local `p`.
    pub fn tile_at(p: DVec2, level: i32) -> Tile {
        let cells = p / quad_m() + f64::from(LodSettings::region().centre_cells());
        let at = (cells / f64::from(Tile::span(level))).floor().as_ivec2();
        Tile { level, at }
    }

    #[test]
    fn every_pixel_of_flat_ground_has_its_tile_and_all_fit() {
        for height in [2.0, 60.0, 300.0, 400.0, 3_000.0, 20_000.0] {
            for pitch in [0.0, 15.0, 45.0, 85.0] {
                let eye = eye(height, pitch);
                let Wanted { tiles, seen, bias } = choose_flat(&eye, 256);
                println!(
                    "{height} m, {pitch} deg: {} tiles, {seen} in view, bias {bias}",
                    tiles.len()
                );
                let held: std::collections::HashSet<Tile> = tiles.iter().copied().collect();
                assert_eq!(held.len(), tiles.len());
                for sy in -20..=20 {
                    for sx in -20..=20 {
                        let s = DVec2::new(f64::from(sx), f64::from(sy)) / 20.0;
                        let ray = |s: DVec2| {
                            let d = eye.forward
                                + eye.right * s.x * eye.tan.x
                                + eye.up * s.y * eye.tan.y;
                            // Short of where the curvature matters.
                            (d.y < -1e-3).then(|| eye.at.xz() - d.xz() * height / d.y)
                        };
                        let step = eye.pixel / eye.tan.y;
                        let (Some(p), Some(x), Some(y)) = (
                            ray(s),
                            ray(s + DVec2::new(step * 9.0 / 16.0, 0.0)),
                            ray(s + DVec2::new(0.0, step)),
                        ) else {
                            continue;
                        };
                        if p.distance(eye.at.xz()) > 30_000.0 {
                            continue;
                        }
                        // The shader's footprint: `length(fwidth(cells))`.
                        let fwidth = (x - p).abs() + (y - p).abs();
                        let level = ((fwidth.length() / quad_m()).log2() + bias)
                            .clamp(f64::from(FINEST), f64::from(COARSEST))
                            .floor() as i32;
                        for k in level..=COARSEST {
                            assert!(held.contains(&tile_at(p, k)), "{height} {pitch} {s} {k}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn too_many_tiles_raise_the_bias() {
        let Wanted { tiles, bias, .. } = choose_flat(&eye(400.0, 20.0), 64);
        assert!(tiles.len() <= 64 && bias > -0.5, "{} {bias}", tiles.len());
    }
}
