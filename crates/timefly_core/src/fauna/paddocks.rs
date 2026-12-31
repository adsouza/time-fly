//! Paddocks: fenced meadows where a city keeps a herd of wild animals, such as the bison of
//! Golden Gate Park (`data/ecology/paddocks.json`).
//!
//! A paddock stands from the first row of its herd on, and each row sets how many animals it
//! holds. They graze in loose groups. Every animal's place is fixed on Earth, so that the herd is
//! where it was when the player comes back to a region laid out round another spot.

use std::sync::LazyLock;

use bevy_math::{DVec2, DVec3};
use serde::Deserialize;

use super::cenozoic::Species;
use crate::deep_time::YearCe;
use crate::geo::{EARTH_RADIUS_KM, geo_to_render, latlon_to_geo};
use crate::region::REGION_SIZE_M;
use crate::region::frame::FrameBasis;
use crate::region::grid::RegionGrid;
use crate::terrain::{LodSettings, blended_water, drawn_ground_m};

/// The least distance between two animals, and from one to a shed (m).
pub const APART_M: f64 = 5.6;
/// How far inside the fence they keep (m): more than half a bison's length.
pub const FENCE_GAP_M: f64 = 4.0;
/// How many graze together, and how far from the group's middle (m).
const GROUP: usize = 6;
const GROUP_REACH_M: f64 = 17.0;
/// Places tried for each group's middle and each animal before it is given up.
const TRIES: u32 = 64;
/// How far from an animal its ground must stay level (m), and by how much (m).
const LEVEL_REACH_M: f64 = 1.6;
const LEVEL_WITHIN_M: f32 = 0.3;
const EARTH_RADIUS_M: f64 = EARTH_RADIUS_KM * 1000.0;

/// How many animals a paddock holds from a calendar year on.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Herd {
    pub since_ce: YearCe,
    pub count: usize,
    /// Free text for reviewers.
    #[serde(default)]
    pub note: Option<String>,
}

/// A paddock (present-day degrees, each point a latitude and a longitude).
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Paddock {
    pub name: String,
    pub animal: Species,
    /// Oldest first.
    pub herd: Vec<Herd>,
    /// The fence's corners, in order.
    pub outline: Vec<[f64; 2]>,
    /// The outlines of the sheds inside, which the animals keep off.
    #[serde(default)]
    pub sheds: Vec<Vec<[f64; 2]>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Table {
    #[serde(rename = "about")]
    _about: String,
    paddocks: Vec<Paddock>,
}

/// Every paddock, of any date.
pub static PADDOCKS: LazyLock<Vec<Paddock>> = LazyLock::new(|| {
    let table: Table = serde_json::from_str(include_str!("../../../../data/ecology/paddocks.json"))
        .unwrap_or_else(|e| panic!("data/ecology/paddocks.json: {e}"));
    table.paddocks
});

/// Where an animal of the herd may stand (present-day degrees), its heading and its seed.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Place {
    at: [f64; 2],
    yaw: f32,
    seed: u32,
}

/// An animal of a herd in its paddock, standing on the drawn ground (region-local m).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Penned {
    pub animal: Species,
    pub at: DVec3,
    pub yaw: f32,
    pub seed: u32,
}

impl Paddock {
    /// How many animals it holds in `year`: none before it was fenced.
    pub fn head(&self, year: YearCe) -> usize {
        self.herd
            .iter()
            .rev()
            .find(|h| year >= h.since_ce)
            .map_or(0, |h| h.count)
    }

    /// The fence's corners in the region of `basis` (region-local m), or `None` when it lies
    /// outside the region.
    pub fn outline_in(&self, basis: &FrameBasis) -> Option<Vec<DVec2>> {
        let ring = (self.outline.iter())
            .map(|&at| local(basis, at))
            .collect::<Option<Vec<_>>>()?;
        ring.iter()
            .all(|p| p.abs().max_element() <= REGION_SIZE_M / 2.0)
            .then_some(ring)
    }

    /// Up to `count` places for its animals, group by group: the same ones on every visit.
    fn places(&self, count: usize) -> Vec<Place> {
        let plan = Plan::of(self);
        let mut roll = Roll::new(self.outline[0]);
        let mut stood: Vec<DVec2> = Vec::new();
        let mut out = Vec::new();
        while out.len() < count {
            let middle = (0..TRIES)
                .map(|_| plan.lo + (plan.hi - plan.lo) * DVec2::new(roll.unit(), roll.unit()))
                .find(|&p| plan.free(p, GROUP_REACH_M * 0.5));
            let Some(middle) = middle else {
                break;
            };
            let before = out.len();
            for _ in 0..GROUP.min(count - before) {
                let at = (0..TRIES)
                    .map(|_| {
                        let turn = DVec2::from_angle(roll.unit() * std::f64::consts::TAU);
                        middle + turn * GROUP_REACH_M * roll.unit().sqrt()
                    })
                    .find(|&p| {
                        plan.free(p, FENCE_GAP_M) && stood.iter().all(|q| q.distance(p) >= APART_M)
                    });
                let Some(at) = at else {
                    continue;
                };
                stood.push(at);
                out.push(Place {
                    at: plan.degrees(at),
                    yaw: (roll.unit() * std::f64::consts::TAU) as f32,
                    seed: roll.next(),
                });
            }
            if out.len() == before {
                break;
            }
        }
        out
    }
}

/// The paddocks that stand in `year` in the region of `basis`, with their fences' corners there.
pub fn standing(basis: &FrameBasis, year: YearCe) -> Vec<(&'static Paddock, Vec<DVec2>)> {
    PADDOCKS
        .iter()
        .filter(|p| p.head(year) > 0)
        .filter_map(|p| Some((p, p.outline_in(basis)?)))
        .collect()
}

/// Every animal in the paddocks of the region of `grid`, at its date.
pub fn penned(grid: &RegionGrid, settings: &LodSettings) -> Vec<Penned> {
    let basis = grid.spec.frame().basis();
    let year = grid.spec.snapshot.date();
    let mut out = Vec::new();
    for (paddock, _) in standing(&basis, year) {
        let head = paddock.head(year);
        // Spare places stand in for those on a slope or in water.
        let ground = (paddock.places(head * 2).into_iter()).filter_map(|place| {
            let at = local(&basis, place.at)?;
            Some(Penned {
                animal: paddock.animal,
                at: DVec3::new(at.x, f64::from(level_ground(grid, settings, at)?), at.y),
                yaw: place.yaw,
                seed: place.seed,
            })
        });
        out.extend(ground.take(head));
    }
    out
}

/// The drawn ground's height at `p`, where it is dry and fairly level.
fn level_ground(grid: &RegionGrid, settings: &LodSettings, p: DVec2) -> Option<f32> {
    let height = |p: DVec2| drawn_ground_m(grid, settings, p.x, p.y, 0);
    let at = height(p);
    let water = blended_water(grid, p.x, p.y);
    let dry = water.ribbon_m < 0.0 || at > water.level_m;
    let level = [DVec2::X, DVec2::NEG_X, DVec2::Y, DVec2::NEG_Y]
        .iter()
        .all(|d| (height(p + *d * LEVEL_REACH_M) - at).abs() <= LEVEL_WITHIN_M);
    (dry && level).then_some(at)
}

/// A present-day latitude and longitude in the region of `basis` (region-local m).
fn local(basis: &FrameBasis, [lat, lon]: [f64; 2]) -> Option<DVec2> {
    basis
        .dir_to_local(geo_to_render(latlon_to_geo(lat, lon)))
        .map(DVec2::from)
}

/// How far (m) `p` lies inside `ring`: its distance to the nearest side, negative outside.
fn inside_m(ring: &[DVec2], p: DVec2) -> f64 {
    let mut inside = false;
    let mut nearest = f64::INFINITY;
    for (&a, &b) in ring.iter().zip(ring.iter().cycle().skip(1)) {
        let run = b - a;
        if (a.y > p.y) != (b.y > p.y) && p.x < a.x + run.x * (p.y - a.y) / run.y {
            inside = !inside;
        }
        let t = (p - a).dot(run) / run.length_squared().max(1e-9);
        nearest = nearest.min(p.distance(a + run * t.clamp(0.0, 1.0)));
    }
    if inside { nearest } else { -nearest }
}

/// How far apart (m) the strips of a meadow's grass run: close, so that a slanting side has no
/// steps.
const STRIP_M: f64 = 6.0;
/// How far inside the fence they keep (m): half a strip and the soft edge its paint has.
const STRIP_GAP_M: f64 = 12.0;
/// Points this far apart (m) along a strip are held against the fence.
const STRIP_STEP_M: f64 = 2.0;

/// The middle lines of strips of grass that cover the meadow inside `ring`, [`STRIP_M`] from one
/// to the next and [`STRIP_GAP_M`] from the fence.
pub fn strips(ring: &[DVec2]) -> Vec<[DVec2; 2]> {
    let lo = ring.iter().copied().fold(DVec2::INFINITY, DVec2::min);
    let hi = ring.iter().copied().fold(DVec2::NEG_INFINITY, DVec2::max);
    let steps = |span: f64, step: f64| (0..=(span / step) as usize).map(move |k| k as f64 * step);
    let mut out: Vec<[DVec2; 2]> = Vec::new();
    for y in steps(hi.y - lo.y, STRIP_M) {
        let mut open = false;
        for x in steps(hi.x - lo.x, STRIP_STEP_M) {
            let p = lo + DVec2::new(x, y);
            let within = inside_m(ring, p) >= STRIP_GAP_M;
            match out.last_mut().filter(|_| open) {
                Some(strip) if within => strip[1] = p,
                _ if within => out.push([p; 2]),
                _ => {}
            }
            open = within;
        }
    }
    out
}

/// Triangles that fill `ring`, cut from it one corner at a time.
pub fn faces(ring: &[DVec2]) -> Vec<[DVec2; 3]> {
    let turn = |a: DVec2, b: DVec2, c: DVec2| (b - a).perp_dot(c - a);
    let area: f64 = (ring.iter().zip(ring.iter().cycle().skip(1)))
        .map(|(a, b)| a.perp_dot(*b))
        .sum();
    let mut left = ring.to_vec();
    if area < 0.0 {
        left.reverse();
    }
    let mut out = Vec::new();
    while left.len() >= 3 {
        let n = left.len();
        let around = |i: usize| [left[(i + n - 1) % n], left[i], left[(i + 1) % n]];
        let ear = (0..n).find(|&i| {
            let [a, b, c] = around(i);
            turn(a, b, c) > 0.0
                && left.iter().all(|&p| {
                    [a, b, c].contains(&p)
                        || turn(a, b, p) < 0.0
                        || turn(b, c, p) < 0.0
                        || turn(c, a, p) < 0.0
                })
        });
        let Some(i) = ear else {
            break;
        };
        out.push(around(i));
        left.remove(i);
    }
    out
}

/// A paddock laid flat on its own axes (m east and south of its first corner), which no region
/// moves.
struct Plan {
    origin: [f64; 2],
    /// Metres in a degree of longitude and of latitude, southward.
    per_degree: DVec2,
    outline: Vec<DVec2>,
    sheds: Vec<Vec<DVec2>>,
    lo: DVec2,
    hi: DVec2,
}

impl Plan {
    fn of(paddock: &Paddock) -> Plan {
        let origin = paddock.outline[0];
        let degree_m = EARTH_RADIUS_M.to_radians();
        let per_degree = DVec2::new(degree_m * origin[0].to_radians().cos(), -degree_m);
        let flat = |ring: &[[f64; 2]]| -> Vec<DVec2> {
            ring.iter()
                .map(|&[lat, lon]| DVec2::new(lon - origin[1], lat - origin[0]) * per_degree)
                .collect()
        };
        let outline = flat(&paddock.outline);
        let lo = outline.iter().copied().fold(DVec2::INFINITY, DVec2::min);
        let hi = (outline.iter().copied()).fold(DVec2::NEG_INFINITY, DVec2::max);
        Plan {
            origin,
            per_degree,
            sheds: paddock.sheds.iter().map(|s| flat(s)).collect(),
            outline,
            lo,
            hi,
        }
    }

    /// Whether `p` lies inside the fence, `gap_m` from it, and clear of the sheds.
    fn free(&self, p: DVec2, gap_m: f64) -> bool {
        inside_m(&self.outline, p) >= gap_m && self.sheds.iter().all(|s| inside_m(s, p) <= -APART_M)
    }

    fn degrees(&self, p: DVec2) -> [f64; 2] {
        let d = p / self.per_degree;
        [self.origin[0] + d.y, self.origin[1] + d.x]
    }
}

/// A run of rolls that starts from a place on Earth (SplitMix64).
struct Roll(u64);

impl Roll {
    fn new([lat, lon]: [f64; 2]) -> Roll {
        Roll(lat.to_bits() ^ lon.to_bits().rotate_left(32))
    }

    fn next(&mut self) -> u32 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut n = self.0;
        n = (n ^ (n >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        n = (n ^ (n >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((n ^ (n >> 31)) >> 32) as u32
    }

    /// From 0 up to 1.
    fn unit(&mut self) -> f64 {
        f64::from(self.next()) / 4_294_967_296.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::deep_time::YearsBp;
    use crate::region::grid::{Field, RegionSpec};

    fn bison() -> &'static Paddock {
        PADDOCKS
            .iter()
            .find(|p| p.name.contains("Golden Gate Park"))
            .unwrap()
    }

    /// A flat region round a spot `east_m` and `south_m` of the paddock, in calendar `year`.
    fn region(year: f64, east_m: f64, south_m: f64) -> RegionGrid {
        let at = Plan::of(bison()).degrees(DVec2::new(east_m, south_m));
        let field = || Field::dry(3, 30_000., vec![60.; 9], vec![[0; 4]; 9]);
        RegionGrid {
            spec: RegionSpec {
                inner_res: 3,
                apron_res: 3,
                ..RegionSpec::new(
                    geo_to_render(latlon_to_geo(at[0], at[1])),
                    YearsBp::of_date(year),
                    1,
                )
            },
            inner: field(),
            apron: field(),
            boulders: Vec::new(),
        }
    }

    fn herd(grid: &RegionGrid) -> Vec<Penned> {
        penned(grid, &LodSettings::region())
    }

    #[test]
    fn every_paddock_is_a_closed_field_with_a_dated_herd() {
        for p in PADDOCKS.iter() {
            assert!(p.outline.len() >= 3 && !p.herd.is_empty(), "{}", p.name);
            assert!(p.herd.windows(2).all(|h| h[0].since_ce < h[1].since_ce));
            let plan = Plan::of(p);
            for shed in &plan.sheds {
                assert!(
                    shed.iter().all(|c| inside_m(&plan.outline, *c) > 0.0),
                    "{}",
                    p.name
                );
            }
            // Room for the largest herd and its spare places.
            let most = p.herd.iter().map(|h| h.count).max().unwrap();
            assert_eq!(p.places(most * 2).len(), most * 2, "{}", p.name);
        }
    }

    #[test]
    fn its_faces_fill_its_outline() {
        let ring = Plan::of(bison()).outline;
        let area = |ring: &[DVec2]| {
            let sides = ring.iter().zip(ring.iter().cycle().skip(1));
            (sides.map(|(a, b)| a.perp_dot(*b)).sum::<f64>() * 0.5).abs()
        };
        let faces = faces(&ring);
        assert_eq!(faces.len(), ring.len() - 2);
        let filled: f64 = faces.iter().map(|f| area(f)).sum();
        assert!((filled - area(&ring)).abs() < 1.);
        // About 12 acres, as the park says.
        assert!((45_000. ..55_000.).contains(&filled), "{filled}");
    }

    #[test]
    fn strips_of_grass_cover_the_meadow_up_to_its_fence() {
        let plan = Plan::of(bison());
        let strips = strips(&plan.outline);
        assert!((25..50).contains(&strips.len()), "{}", strips.len());
        let from = |p: DVec2| {
            let away = |[a, b]: &[DVec2; 2]| {
                let run = *b - *a;
                let t = (p - *a).dot(run) / run.length_squared().max(1e-9);
                p.distance(*a + run * t.clamp(0.0, 1.0))
            };
            strips.iter().map(away).fold(f64::INFINITY, f64::min)
        };
        let mut roll = Roll::new([1.0, 2.0]);
        for _ in 0..2_000 {
            let p = plan.lo + (plan.hi - plan.lo) * DVec2::new(roll.unit(), roll.unit());
            let inside = inside_m(&plan.outline, p);
            if inside > 14.0 {
                assert!(from(p) < 9.0, "{p} {}", from(p));
            }
            assert!(from(p) >= STRIP_GAP_M - inside - 1e-6);
        }
    }

    #[test]
    fn golden_gate_parks_herd_follows_its_history() {
        let head = |year: f64| herd(&region(year, 0., 0.)).len();
        assert_eq!(head(1857.), 0);
        assert_eq!(head(1900.), 8);
        assert_eq!(head(1929.), 30);
        assert_eq!(head(1991.), 12);
        assert_eq!(head(2026.), 10);
    }

    #[test]
    fn the_herd_stays_inside_its_fence_and_apart() {
        let grid = region(1929., 900., -400.);
        let basis = grid.spec.frame().basis();
        let ring = bison().outline_in(&basis).unwrap();
        let shed: Vec<_> = (bison().sheds[0].iter())
            .map(|&c| local(&basis, c).unwrap())
            .collect();
        let at: Vec<_> = herd(&grid)
            .iter()
            .map(|b| DVec2::new(b.at.x, b.at.z))
            .collect();
        for (i, p) in at.iter().enumerate() {
            assert!(inside_m(&ring, *p) > FENCE_GAP_M - 0.1);
            assert!(inside_m(&shed, *p) < 0.1 - APART_M);
            assert!(at[..i].iter().all(|q| q.distance(*p) > APART_M - 0.1));
        }
    }

    #[test]
    fn the_herd_is_where_it_was_when_the_player_comes_back() {
        let (a, b) = (region(2026., 0., 0.), region(2026., 5_000., 3_000.));
        let dirs = |grid: &RegionGrid| -> Vec<DVec3> {
            let basis = grid.spec.frame().basis();
            (herd(grid).iter())
                .map(|b| basis.local_to_dir(b.at.x, b.at.z).0)
                .collect()
        };
        let (a, b) = (dirs(&a), dirs(&b));
        assert_eq!(a.len(), b.len());
        for (p, q) in a.iter().zip(&b) {
            assert!(p.distance(*q) * EARTH_RADIUS_M < 0.01);
        }
    }

    #[test]
    fn a_paddock_outside_the_region_holds_nothing_there() {
        let far = region(2026., REGION_SIZE_M, 0.);
        assert!(herd(&far).is_empty());
        assert!(standing(&far.spec.frame().basis(), YearCe(2026.)).is_empty());
    }

    #[test]
    fn no_animal_stands_on_a_steep_slope() {
        let mut grid = region(2026., 0., 0.);
        // Rising steeply eastward.
        grid.inner = Field::dry(
            3,
            30_000.,
            (0..9).map(|i| (i % 3) as f32 * 30_000.).collect(),
            vec![[0; 4]; 9],
        );
        assert!(herd(&grid).is_empty());
    }
}
