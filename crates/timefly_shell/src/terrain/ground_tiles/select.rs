//! Which tiles of ground a camera needs, and at which level ([`select`]).

use std::collections::HashMap;
use std::sync::Arc;

use bevy::math::{DVec2, DVec3};
use bevy::prelude::*;
use timefly_core::terrain::LodSettings;

/// The finest level (`ground.wesl`'s `FINEST`): a texel is 2^k finest cells (0.286 m), so 9 mm.
pub(super) const FINEST: i32 = -5;
/// The finest however fast the camera flies ([`finest_at`]).
const FINEST_FLYING: i32 = -2;
/// How long the camera takes to cross a tile of the levels finer than that, at least (s): sooner,
/// it would be gone about when it is drawn.
const CROSSED: f64 = 0.25;
/// The coarsest: nine tiles of 295 km a side hold the region.
pub(super) const COARSEST: i32 = 12;
/// A page's side in texels, and the part of it that is its tile's own (the rest is a border the
/// filter reads).
pub(super) const PAGE: u32 = 256;
pub(super) const OWN: i32 = 248;
pub(super) const BORDER: i32 = 4;
/// How many levels coarser the ground out of view is kept, so a turn finds it.
const UNSEEN: f64 = 2.0;
/// How much more than its texel's own size a pixel must cover to take it: half a level finer,
/// which keeps the edges that a filter between two levels softens.
pub(super) const BIAS: f64 = -0.5;
/// How many times longer than a texel a pixel's stretch of ground may be, seen aslant: the filter
/// reads along it, so the ground stays sharp across it. Less where that takes too many tiles.
pub(super) const MOST_STRETCH: f64 = 4.0;

/// Base `(bias, stretch)` for ground-tile selection.
///
/// WebGL2 trades sharpness for fewer tile bakes and lower VRAM, matching the lowered
/// `anisotropy_clamp` in `ground_tiles::page_anisotropy` (`2` on mobile, `4` on desktop).
pub(super) fn base_detail(webgl: bool, mobile: bool) -> (f64, f64) {
    match (webgl, mobile) {
        (true, true) => (0.5, 1.0),
        (true, false) => (0.0, 2.0),
        (false, _) => (BIAS, MOST_STRETCH),
    }
}

/// A square of ground: `OWN` texels a side at `level`, `at` tiles from the root's corner.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub(super) struct Tile {
    pub level: i32,
    pub at: IVec2,
}

impl Tile {
    /// Its side in finest cells.
    pub fn span(level: i32) -> f64 {
        f64::from(OWN) * f64::from(level).exp2()
    }

    /// The ground it shows, its border too (region-local x, z; m).
    pub fn area(&self) -> Rect {
        let settings = LodSettings::region();
        let side = Self::span(self.level) * settings.finest_quad_m();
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
    /// The finest level it takes ([`finest_at`]), and the first [`Detail::step`] ([`first_step`]).
    pub finest: i32,
    pub first: i32,
}

/// The finest level for a camera that flies at `speed` (m/s).
pub(super) fn finest_at(speed: f64) -> i32 {
    let crossed = speed * CROSSED / (f64::from(OWN) * quad_m());
    (crossed.log2().ceil() as i32).clamp(FINEST, FINEST_FLYING)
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
    let span = Tile::span(tile.level);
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

/// The first [`Detail::step`] for a camera over whose view the ground passes at `turn` radians a
/// second (its speed over its height): the eye can't follow what the fast ground gives up, and new
/// tiles are drawn in time.
pub(super) fn first_step_for(turn: f64, webgl: bool, mobile: bool) -> i32 {
    let (_, base_stretch) = base_detail(webgl, mobile);
    let stretch = f64::from(Detail::unstretched(base_stretch)) * (turn / 0.5).min(1.0);
    let bias = 2.0 * turn.max(1.0).log2();
    ((stretch + bias).round() as i32).min(Detail::LAST)
}

#[cfg(test)]
pub(super) fn first_step(turn: f64) -> i32 {
    first_step_for(turn, false, false)
}

/// How a camera sees a tile.
#[derive(Copy, Clone, Debug)]
struct Look {
    /// The nearest pixel's side of ground across the slant (m), and how many times that its other
    /// side is.
    across: f64,
    along: f64,
    seen: bool,
}

impl Look {
    /// The level (a fraction) its nearest pixel needs, `UNSEEN` more where the camera doesn't see
    /// it.
    fn need(&self, detail: Detail) -> f64 {
        let texel = self.across * 1.0_f64.hypot(self.along / detail.stretch);
        let unseen = if self.seen { 0.0 } else { UNSEEN };
        (texel / quad_m()).log2() + unseen + detail.bias
    }
}

/// How `eye` sees `tile`; `None` where it is under the horizon.
fn look(eye: &Eye, tile: Tile, samples: &[Sample]) -> Option<Look> {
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
    let corners: [DVec3; 8] = std::array::from_fn(|i| {
        let pick = |bit: usize, a: f64, b: f64| if i >> bit & 1 == 0 { a } else { b };
        let p = DVec3::new(
            pick(0, lo.x, hi.x),
            pick(1, lo.y, hi.y),
            pick(2, lo.z, hi.z),
        ) - eye.at;
        DVec3::new(p.dot(eye.right), p.dot(eye.up), p.dot(eye.forward))
    });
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
    // One way a pixel covers `depth * pixel`; the other way, that over the ground's tilt as the
    // image plane sees it.
    let along = depth / (distance * facing);
    Some(Look {
        across: depth * eye.pixel,
        along,
        seen,
    })
}

/// The tiles a camera wants, no more than the pages.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Wanted {
    /// Those in view and coarse ones first.
    pub tiles: Vec<Tile>,
    /// How many of them, the first, are in view.
    pub seen: usize,
    /// The [`Detail::step`] they were chosen at.
    pub step: i32,
}

impl Wanted {
    #[cfg(test)]
    pub fn detail(&self) -> Detail {
        Detail::step(self.step)
    }
}

/// How fine the texels are that a view's pixels read.
#[derive(Copy, Clone, Debug)]
pub(super) struct Detail {
    /// The levels coarser than their size.
    pub bias: f64,
    /// Up to [`MOST_STRETCH`].
    pub stretch: f64,
}

impl Detail {
    /// The last: a bias of 6 or higher.
    const LAST: i32 = 34;

    /// Quarter-steps required to relax `base_stretch` down to `1.0`.
    fn unstretched(base_stretch: f64) -> i32 {
        (base_stretch.max(1.0).log2() * 4.0).round() as i32
    }

    /// Each takes fewer tiles than the one before: first the stretch gives way, from the
    /// platform's base stretch to 1, and then the texels' size, from its base bias.
    pub(super) fn step_for(i: i32, webgl: bool, mobile: bool) -> Detail {
        let (base_bias, base_stretch) = base_detail(webgl, mobile);
        let unstretched = Self::unstretched(base_stretch);
        let quarter = |i: i32| f64::from(i) / 4.0;
        Detail {
            bias: base_bias + quarter((i - unstretched).max(0)),
            stretch: (base_stretch * (-quarter(i.min(unstretched))).exp2()).max(1.0),
        }
    }

    #[cfg(test)]
    fn step(i: i32) -> Detail {
        Detail::step_for(i, false, false)
    }
}

/// The tiles wanted for `eye` at the finest [`Detail`] that takes no more than `most`. `last` is the
/// step of the frame before, which is seldom far off; `samples` gives a tile's places ([`sample`]).
pub(super) fn select_for(
    eye: &Eye,
    most: usize,
    last: i32,
    webgl: bool,
    mobile: bool,
    samples: &mut impl FnMut(Tile) -> Arc<Vec<Sample>>,
) -> Wanted {
    // The steps look at the same tiles.
    let mut looks = HashMap::new();
    let mut at = |step| {
        select_at(step, most, eye.finest, webgl, mobile, &mut |tile| {
            *looks
                .entry(tile)
                .or_insert_with(|| look(eye, tile, &samples(tile)))
        })
    };
    let start = last.max(eye.first);
    let mut step = start;
    let mut wanted = loop {
        match at(step) {
            Some(wanted) => break wanted,
            None => step += 1,
        }
    };
    while wanted.step > eye.first
        && wanted.step <= start
        && let Some(finer) = at(wanted.step - 1)
    {
        wanted = finer;
    }
    wanted
}

#[cfg(test)]
pub(super) fn select(
    eye: &Eye,
    most: usize,
    last: i32,
    samples: &mut impl FnMut(Tile) -> Arc<Vec<Sample>>,
) -> Wanted {
    select_for(eye, most, last, false, false, samples)
}

/// [`select_for`] at one step; `None` where that takes over `most` tiles and there is a next one.
fn select_at(
    step: i32,
    most: usize,
    finest: i32,
    webgl: bool,
    mobile: bool,
    look: &mut impl FnMut(Tile) -> Option<Look>,
) -> Option<Wanted> {
    let detail = Detail::step_for(step, webgl, mobile);
    let (mut tiles, mut unseen) = (Vec::new(), Vec::new());
    let mut level = roots();
    while !level.is_empty() && tiles.len() + unseen.len() <= most {
        let mut found: Vec<(f64, bool, Tile)> = level
            .drain(..)
            .filter_map(|tile| {
                let look = look(tile)?;
                let need = look.need(detail);
                (tile.level == COARSEST || need < f64::from(tile.level + 1))
                    .then_some((need, look.seen, tile))
            })
            .collect();
        found.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, seen, tile) in found {
            if seen { &mut tiles } else { &mut unseen }.push(tile);
            if tile.level > finest {
                level.extend(tile.children());
            }
        }
    }
    let seen = tiles.len().min(most);
    tiles.append(&mut unseen);
    if tiles.len() > most && step < Detail::LAST {
        return None;
    }
    tiles.truncate(most);
    Some(Wanted { tiles, seen, step })
}

/// The coarsest tiles, which hold the region.
fn roots() -> Vec<Tile> {
    let root = LodSettings::region().centre_cells() as i32 * 2;
    let side = (f64::from(root) / Tile::span(COARSEST)).ceil() as i32;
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
            finest: FINEST,
            first: 0,
        }
    }

    pub fn choose_flat(eye: &Eye, most: usize) -> Wanted {
        select(eye, most, 0, &mut |t| Arc::new(sample(t, &|_, _| 0.0)))
    }

    /// The tile of `level` at local `p`.
    pub fn tile_at(p: DVec2, level: i32) -> Tile {
        let cells = p / quad_m() + f64::from(LodSettings::region().centre_cells());
        let at = (cells / Tile::span(level)).floor().as_ivec2();
        Tile { level, at }
    }

    #[test]
    fn every_pixel_of_flat_ground_has_its_tile_and_all_fit() {
        for height in [2.0, 60.0, 300.0, 400.0, 3_000.0, 20_000.0] {
            for pitch in [0.0, 15.0, 45.0, 85.0] {
                let eye = eye(height, pitch);
                let wanted = choose_flat(&eye, 512);
                let detail = wanted.detail();
                let Wanted { tiles, seen, step } = wanted;
                // Wherever the search starts, it ends there.
                for last in [0, step, step + 5] {
                    let mut flat = |t| Arc::new(sample(t, &|_, _| 0.0));
                    assert_eq!(select(&eye, 512, last, &mut flat).step, step);
                }
                println!(
                    "{height} m, {pitch} deg: {} tiles, {seen} in view, {detail:?}",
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
                        // `ground.wesl`'s `pixel_ground`.
                        let (dx, dy) = (x - p, y - p);
                        let sum = dx.length_squared() + dy.length_squared();
                        let area = dx.perp_dot(dy).abs();
                        let long =
                            ((sum + (sum * sum - 4.0 * area * area).max(0.0).sqrt()) / 2.0).sqrt();
                        let texel = (area / long).hypot(long / detail.stretch);
                        let level = ((texel / quad_m()).log2() + detail.bias)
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
    fn a_fast_flight_takes_no_ground_it_leaves_at_once() {
        assert_eq!(finest_at(0.0), FINEST);
        assert_eq!(finest_at(1.5), FINEST);
        assert!((FINEST..FINEST_FLYING).contains(&finest_at(20.0)));
        assert_eq!(finest_at(1_280.0), FINEST_FLYING);
        let slow = Eye {
            finest: -3,
            ..eye(2.0, 15.0)
        };
        let finest = choose_flat(&slow, 512).tiles.iter().map(|t| t.level).min();
        assert_eq!(finest, Some(-3));
        // Hovering, cruising and at top speed.
        assert_eq!([0.02, 0.8, 3.2].map(first_step), [0, 8, 11]);
        let fast = Eye {
            first: 11,
            ..eye(300.0, 15.0)
        };
        let wanted = choose_flat(&fast, 512);
        let still = choose_flat(&eye(300.0, 15.0), 512);
        assert_eq!(wanted.step, 11);
        assert!(wanted.tiles.len() * 3 < still.tiles.len() * 2);
    }

    #[test]
    fn too_many_tiles_raise_the_bias() {
        let eye = eye(400.0, 20.0);
        let wanted = choose_flat(&eye, 64);
        assert!(wanted.tiles.len() <= 64, "{}", wanted.tiles.len());
        let detail = wanted.detail();
        assert!(detail.bias > BIAS && detail.stretch == 1.0, "{detail:?}");
        // The finest that fits: the step before takes too many.
        let finer = select_at(wanted.step - 1, 64, FINEST, false, false, &mut |t| {
            look(&eye, t, &sample(t, &|_, _| 0.0))
        });
        assert_eq!(finer, None);
    }

    #[test]
    fn webgl_uses_looser_bias_and_stretch() {
        assert_eq!(base_detail(false, false), (BIAS, MOST_STRETCH));
        assert_eq!(base_detail(false, true), (BIAS, MOST_STRETCH));
        assert_eq!(base_detail(true, false), (0.0, 2.0));
        assert_eq!(base_detail(true, true), (0.5, 1.0));

        let mobile_0 = Detail::step_for(0, true, true);
        let mobile_1 = Detail::step_for(1, true, true);
        assert_eq!((mobile_0.bias, mobile_0.stretch), (0.5, 1.0));
        assert_eq!((mobile_1.bias, mobile_1.stretch), (0.75, 1.0));

        let desktop_4 = Detail::step_for(4, true, false);
        assert_eq!((desktop_4.bias, desktop_4.stretch), (0.0, 1.0));
        assert_eq!(first_step_for(0.5, true, true), 0);
        assert_eq!(first_step_for(0.5, true, false), 4);

        let eye = eye(400.0, 20.0);
        let mut flat = |t| Arc::new(sample(t, &|_, _| 0.0));
        let native = select_for(&eye, 512, 0, false, false, &mut flat);
        let webgl_desktop = select_for(&eye, 512, 0, true, false, &mut flat);
        let webgl_mobile = select_for(&eye, 512, 0, true, true, &mut flat);
        assert!(webgl_desktop.tiles.len() < native.tiles.len());
        assert!(webgl_mobile.tiles.len() < webgl_desktop.tiles.len());
    }
}
