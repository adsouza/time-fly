//! The great bison herds of the plains: thousands of animals, standing in bands over several
//! kilometres of grass, with the trails they walk and the wallows they roll in.
//!
//! Colonel Dodge drove 25 miles through one along the Arkansas in May 1871: at rest no more than
//! 15 or 20 to the acre, and seen from a height "an agglomeration of innumerable small herds, of
//! from fifty to two hundred animals" (Hornaday, *The Extermination of the American Bison*, 1889).
//! His held about half a million, more than can be drawn, so these are a sample of such a herd's
//! size on the ground: kilometres, not tens of them.
//!
//! Wallows are as measured in the Flint Hills of Kansas in 2020: 3.5 by 2.7 m on average, up to
//! ten to the hectare.
//!
//! Every herd, band and animal has its place on Earth from its cell's roll alone, so that a herd
//! is where it was when the player comes back to a region laid out round another spot.

use bevy_math::{DVec2, DVec3};

use super::paddocks::Penned;
use crate::deep_time::YearCe;
use crate::fauna::cenozoic::Species;
use crate::geo::{EARTH_RADIUS_KM, geo_to_latlon, geo_to_render, latlon_to_geo, render_to_geo};
use crate::region::REGION_SIZE_M;
use crate::region::biome::BiomeClass;
use crate::region::frame::FrameBasis;
use crate::region::grid::RegionGrid;
use crate::terrain::{LodSettings, blended_height_m, blended_water, drawn_ground_m};
use crate::vegetation::place::survey_habitat;

/// Where the great herds grazed from a year on: degrees south to north and west to east.
struct Range {
    since: YearCe,
    lat: [f64; 2],
    lon: [f64; 2],
}

/// The herds drew back from the settled edge of the plains. The eastern edges are estimates: the
/// prairie's own until 1820, then the longitude the Kansas settlements were pushing toward.
const RANGES: [Range; 2] = [
    Range {
        since: YearCe(1500.0),
        lat: [31.0, 53.0],
        lon: [-111.0, -96.5],
    },
    Range {
        since: YearCe(1830.0),
        lat: [32.0, 53.0],
        lon: [-111.0, -98.0],
    },
];
/// The southern herd was gone by 1875 and the northern by 1883; no herd is drawn from here on.
const UNTIL: YearCe = YearCe(1875.0);

/// A cell of the lattice of herds (degrees of latitude and of longitude): some 22 km a side.
const CELL: [f64; 2] = [0.2, 0.26];
/// The share of cells with a herd in them.
const SHARE: f64 = 0.65;
/// Half a herd's length and half its width (m), least and most.
const HALF_LENGTH_M: [f64; 2] = [2_200.0, 3_800.0];
const HALF_WIDTH_M: [f64; 2] = [1_300.0, 2_100.0];
/// How far apart (m) the bands stand, and how far each strays from that.
const BAND_GAP_M: f64 = 235.0;
const BAND_STRAY_M: f64 = 55.0;
/// How many animals a band holds, least and most.
const BAND: [usize; 2] = [50, 200];
/// The ground each has (m2): 12 to the acre.
const ROOM_M2: f64 = 337.0;
/// How far (m) each stands from its even place: they never come within [`APART_M`].
const STRAY_M: f64 = 4.6;
/// The least distance (m) between two animals of a band.
pub const APART_M: f64 = 5.0;
/// How far (m) an animal's ground must stay level, and by how much (m).
const LEVEL_REACH_M: f64 = 1.6;
const LEVEL_WITHIN_M: f32 = 0.6;

/// A herd's trails: how many, how far apart (m), how far past the herd they run (m), and the
/// length of a piece (m).
const TRAILS: usize = 9;
const TRAIL_GAP_M: f64 = 170.0;
const TRAIL_PAST_M: f64 = 2_500.0;
const TRAIL_STEP_M: f64 = 160.0;
/// Half a trail's width (m): one animal behind the other.
const TRAIL_HALF_M: f64 = 0.45;
/// How many wallows lie about a band, least and most.
const WALLOWS: [usize; 2] = [3, 8];

/// A great herd, laid out flat round its middle (m east and south).
#[derive(Clone, Debug, PartialEq)]
pub struct Herd {
    /// Its middle, present-day latitude and longitude.
    at: [f64; 2],
    /// The way it is walking.
    along: DVec2,
    half: DVec2,
    seed: u32,
}

/// Animals that keep together, standing round `at` (region-local m).
#[derive(Clone, Debug, PartialEq)]
pub struct Band {
    pub at: DVec2,
    pub count: usize,
    /// The way most of them face.
    pub yaw: f32,
    pub seed: u32,
}

/// Where an animal of a band stands (region-local m) and how it is turned.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    pub at: DVec2,
    pub yaw: f32,
    pub seed: u32,
}

fn range(year: YearCe) -> Option<&'static Range> {
    if year >= UNTIL {
        return None;
    }
    RANGES.iter().rev().find(|r| year >= r.since)
}

/// Whether great herds grazed at a present-day `lat`, `lon` in `year`.
pub fn ranged(year: YearCe, lat: f64, lon: f64) -> bool {
    range(year).is_some_and(|r| {
        (r.lat[0]..=r.lat[1]).contains(&lat) && (r.lon[0]..=r.lon[1]).contains(&lon)
    })
}

/// The herd of the lattice's cell `i` north and `j` east, if it has one.
fn herd_of(i: i64, j: i64) -> Option<Herd> {
    let mut roll = Roll(mix((i as u64) << 32
        ^ (j as u64 & 0xffff_ffff)
        ^ 0xb150_0000_0000));
    if roll.unit() >= SHARE {
        return None;
    }
    // Clear of the cell's edges, so that no two herds run into each other.
    let mut within = |k: i64, step: f64| (k as f64 + 0.3 + 0.4 * roll.unit()) * step;
    let at = [within(i, CELL[0]), within(j, CELL[1])];
    Some(Herd {
        at,
        along: DVec2::from_angle(roll.unit() * std::f64::consts::TAU),
        half: DVec2::new(roll.between(HALF_LENGTH_M), roll.between(HALF_WIDTH_M)),
        seed: roll.next(),
    })
}

/// The great herds with any part in the region of `basis` in `year`.
pub fn herds(basis: &FrameBasis, year: YearCe) -> Vec<Herd> {
    let middle = geo_to_latlon(render_to_geo(basis.local_to_dir(0.0, 0.0)));
    if range(year).is_none() || middle.0.abs() > 70.0 {
        return Vec::new();
    }
    let reach_m = REGION_SIZE_M / 2.0 * std::f64::consts::SQRT_2 + HALF_LENGTH_M[1];
    let reach = (reach_m / metres_per_degree(middle.0)).abs();
    let cells = |middle: f64, reach: f64, step: f64| {
        ((middle - reach) / step).floor() as i64..=((middle + reach) / step).floor() as i64
    };
    let mut out = Vec::new();
    for i in cells(middle.0, reach.y, CELL[0]) {
        for j in cells(middle.1, reach.x, CELL[1]) {
            out.extend(herd_of(i, j).filter(|h| ranged(year, h.at[0], h.at[1])));
        }
    }
    out
}

/// Metres east and south in a degree of longitude and of latitude at `lat`.
fn metres_per_degree(lat: f64) -> DVec2 {
    let degree_m = (EARTH_RADIUS_KM * 1000.0).to_radians();
    DVec2::new(degree_m * lat.to_radians().cos(), -degree_m)
}

impl Herd {
    /// A point `p` metres from its middle, region-local (m): `None` far outside the region.
    fn local(&self, basis: &FrameBasis, p: DVec2) -> Option<DVec2> {
        let d = p / metres_per_degree(self.at[0]);
        let dir = geo_to_render(latlon_to_geo(self.at[0] + d.y, self.at[1] + d.x));
        basis.dir_to_local(dir).map(DVec2::from)
    }

    /// How far out `p` lies: 0 in the middle, 1 on the edge, which wanders in and out.
    fn out(&self, p: DVec2) -> f64 {
        let across = self.along.perp();
        let q = DVec2::new(p.dot(self.along), p.dot(across)) / self.half;
        let turn = q.to_angle();
        let phase = f64::from(self.seed % 628) * 0.01;
        q.length() * (1.0 + 0.16 * (3.0 * turn + phase).sin() + 0.09 * (7.0 * turn - phase).sin())
    }

    /// Its bands in the region of `basis`: fewer and smaller toward the edge.
    pub fn bands(&self, basis: &FrameBasis) -> Vec<Band> {
        let steps = (self.half.max_element() * 1.3 / BAND_GAP_M).ceil() as i64;
        let mut out = Vec::new();
        for i in -steps..=steps {
            for j in -steps..=steps {
                let key = (i as u64) << 32 ^ (j as u64 & 0xffff_ffff);
                let mut roll = Roll(mix(key ^ u64::from(self.seed) << 17));
                let stray = DVec2::new(roll.unit() - 0.5, roll.unit() - 0.5) * 2.0 * BAND_STRAY_M;
                let p = DVec2::new(i as f64, j as f64) * BAND_GAP_M + stray;
                let edge = self.out(p);
                if edge > 1.0 || roll.unit() < 0.7 * (edge - 0.55) / 0.45 {
                    continue;
                }
                let full = roll.unit() * (1.0 - 0.6 * edge * edge);
                let count = BAND[0] + ((BAND[1] - BAND[0]) as f64 * full) as usize;
                // Most graze the way the herd is going.
                let turn = self.along.to_angle() + (roll.unit() - 0.5) * 1.8;
                let seed = roll.next();
                out.extend(self.local(basis, p).map(|at| Band {
                    at,
                    count,
                    yaw: -turn as f32,
                    seed,
                }));
            }
        }
        out
    }

    /// Its trails in the region of `basis`, piece by piece: side by side, the way it walks,
    /// wandering a little and running on past it.
    fn trails(&self, basis: &FrameBasis) -> Vec<[DVec2; 2]> {
        let across = self.along.perp();
        let reach = self.half.x + TRAIL_PAST_M;
        let steps = (2.0 * reach / TRAIL_STEP_M) as usize;
        let mut roll = Roll(mix(u64::from(self.seed) ^ 0x7a11));
        let mut out = Vec::new();
        for k in 0..TRAILS {
            let side = (k as f64 - (TRAILS - 1) as f64 / 2.0 + roll.unit() - 0.5) * TRAIL_GAP_M;
            let (a, b) = (roll.unit() * 6.3, roll.unit() * 6.3);
            let at = |i: usize| {
                let x = -reach + i as f64 * TRAIL_STEP_M;
                let wander = 60.0 * (x / 900.0 + a).sin() + 22.0 * (x / 310.0 + b).sin();
                self.local(basis, self.along * x + across * (side + wander))
            };
            out.extend((0..steps).filter_map(|i| Some([at(i)?, at(i + 1)?])));
        }
        out
    }
}

impl Band {
    /// How far (m) from its middle its animals stand at most.
    pub fn reach_m(&self) -> f64 {
        (self.count as f64 * ROOM_M2 / std::f64::consts::PI).sqrt() * LONG + STRAY_M * 1.5
    }

    /// Where its animals stand.
    pub fn places(&self) -> Vec<Place> {
        /// The turn from one seed of a sunflower to the next, which spaces them evenly.
        const GOLDEN: f64 = 2.399_963_229_728_653;
        let mut roll = Roll(mix(u64::from(self.seed) ^ 0xba2d));
        let along = DVec2::from_angle(-f64::from(self.yaw));
        let step = (ROOM_M2 / std::f64::consts::PI).sqrt();
        (0..self.count)
            .map(|i| {
                let p = DVec2::from_angle(i as f64 * GOLDEN) * step * (i as f64 + 0.5).sqrt();
                let stray = DVec2::new(roll.unit() - 0.5, roll.unit() - 0.5) * 2.0 * STRAY_M;
                let p = p * DVec2::new(LONG, 1.0 / LONG);
                let turn = roll.unit() - 0.5;
                // One in six stands any way it likes.
                let turn = turn
                    * if roll.unit() < 0.17 {
                        std::f64::consts::TAU
                    } else {
                        1.3
                    };
                Place {
                    at: self.at + along.rotate(p) + stray,
                    yaw: self.yaw + turn as f32,
                    seed: roll.next(),
                }
            })
            .collect()
    }

    /// The wallows about it: where each lies and half its long and short sides (m).
    fn wallows(&self) -> Vec<[DVec2; 3]> {
        let mut roll = Roll(mix(u64::from(self.seed) ^ 0x003a_110e));
        let count = WALLOWS[0] + (roll.unit() * (WALLOWS[1] - WALLOWS[0] + 1) as f64) as usize;
        (0..count)
            .map(|_| {
                let turn = DVec2::from_angle(roll.unit() * std::f64::consts::TAU);
                let at = self.at + turn * BAND_GAP_M * 0.6 * roll.unit().sqrt();
                let size = 0.7 + 0.8 * roll.unit();
                let long = DVec2::from_angle(roll.unit() * std::f64::consts::TAU);
                [at, long, DVec2::new(1.75, 1.35) * size]
            })
            .collect()
    }
}

/// How much longer than round a band stands, the way it faces.
const LONG: f64 = 1.25;

/// The bands of every great herd in the region of `grid` that stand on open grass: none in a
/// town, a field, a wood or water.
pub fn bands(grid: &RegionGrid) -> Vec<Band> {
    let basis = grid.spec.frame().basis();
    let mut out: Vec<Band> = (herds(&basis, grid.spec.snapshot.date()).iter())
        .flat_map(|h| h.bands(&basis))
        .filter(|b| b.at.abs().max_element() < REGION_SIZE_M / 2.0 - BAND_GAP_M)
        .collect();
    // Grass in the middle and on every side, or half a band would stand among trees.
    let round = [DVec2::ZERO, DVec2::X, DVec2::Y, DVec2::NEG_X, DVec2::NEG_Y];
    out.retain(|b| {
        (round.iter().zip(0..))
            .all(|(d, i): (_, u32)| grassy(grid, b.at + *d * b.reach_m(), b.seed ^ i))
    });
    out
}

fn grassy(grid: &RegionGrid, p: DVec2, seed: u32) -> bool {
    let dir = grid.spec.frame().local_to_dir(p.x, p.y);
    survey_habitat(grid, p.x, p.y, dir, seed)
        .is_some_and(|(biome, _, snowy)| biome == BiomeClass::Steppe && !snowy)
        && dry(grid, p, blended_height_m(grid, p.x, p.y))
}

fn dry(grid: &RegionGrid, p: DVec2, height_m: f32) -> bool {
    let water = blended_water(grid, p.x, p.y);
    water.ribbon_m < 0.0 || height_m > water.level_m
}

/// The animals of `band` that `keeps` lets stand, on the drawn ground: none in water or on a
/// steep bank.
pub fn standing(
    grid: &RegionGrid,
    settings: &LodSettings,
    band: &Band,
    keeps: impl Fn(DVec2) -> bool,
) -> Vec<Penned> {
    let height = |p: DVec2| drawn_ground_m(grid, settings, p.x, p.y, 0);
    (band.places().into_iter())
        .filter(|p| keeps(p.at))
        .filter_map(|p| {
            let at = height(p.at);
            let ahead = DVec2::from_angle(-f64::from(p.yaw)) * LEVEL_REACH_M;
            let level = [ahead, -ahead]
                .iter()
                .all(|d| (height(p.at + *d) - at).abs() <= LEVEL_WITHIN_M);
            (level && dry(grid, p.at, at)).then_some(Penned {
                animal: Species::Bison,
                at: DVec3::new(p.at.x, f64::from(at), p.at.y),
                yaw: p.yaw,
                seed: p.seed,
            })
        })
        .collect()
}

/// Bare earth from `a` to `b` (region-local m), `half_m` either side of the line and round its ends.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Track {
    pub a: DVec2,
    pub b: DVec2,
    pub half_m: f64,
}

/// The bare earth the herds leave in the region of `grid`: their trails and their wallows.
pub fn tracks(grid: &RegionGrid) -> Vec<Track> {
    let basis = grid.spec.frame().basis();
    let half_m = REGION_SIZE_M / 2.0;
    let herds = herds(&basis, grid.spec.snapshot.date());
    let trails = (herds.iter())
        .flat_map(|h| h.trails(&basis).into_iter().map(|t| (t, h.seed)))
        .filter(|([a, b], _)| a.abs().max(b.abs()).max_element() < half_m)
        .filter(|([a, b], seed)| grassy(grid, (*a + *b) / 2.0, *seed))
        .map(|([a, b], _)| Track {
            a,
            b,
            half_m: TRAIL_HALF_M,
        });
    let wallows = (bands(grid).iter())
        .flat_map(Band::wallows)
        .map(|[at, long, half]| Track {
            a: at - long * (half.x - half.y),
            b: at + long * (half.x - half.y),
            half_m: half.y,
        })
        .collect::<Vec<_>>();
    trails.chain(wallows).collect()
}

fn mix(mut n: u64) -> u64 {
    n = (n ^ (n >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    n = (n ^ (n >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    n ^ (n >> 31)
}

/// A run of rolls (SplitMix64).
struct Roll(u64);

impl Roll {
    fn next(&mut self) -> u32 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        (mix(self.0) >> 32) as u32
    }

    /// From 0 up to 1.
    fn unit(&mut self) -> f64 {
        f64::from(self.next()) / 4_294_967_296.0
    }

    fn between(&mut self, [least, most]: [f64; 2]) -> f64 {
        least + (most - least) * self.unit()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::deep_time::YearsBp;
    use crate::region::grid::{ECOLOGY_CONTINENT, Field, RegionSpec};
    use crate::vegetation::continent::Continent;

    /// A flat, dry, grassy region round a point of western Kansas.
    fn plains(year: f64, lat: f64, lon: f64) -> RegionGrid {
        let steppe = [BiomeClass::Steppe as u8, 0, 0, 0];
        let field = || {
            let mut f = Field::dry(3, 30_000., vec![600.; 9], vec![steppe; 9]);
            for e in f.ecology_mut().iter_mut() {
                e[ECOLOGY_CONTINENT] = Continent::Americas as u8;
            }
            f
        };
        RegionGrid {
            spec: RegionSpec {
                inner_res: 3,
                apron_res: 3,
                ..RegionSpec::new(
                    geo_to_render(latlon_to_geo(lat, lon)),
                    YearsBp::of_date(year),
                    1,
                )
            },
            inner: field(),
            apron: field(),
            boulders: Vec::new(),
        }
    }

    #[test]
    fn the_herds_drew_back_and_were_gone() {
        let at = |year: f64, lon| ranged(YearCe(year), 38.5, lon);
        // Along the lower Kansas River, then only farther out.
        assert!(at(1776.0, -97.0) && at(1820.0, -97.0));
        assert!(!at(1857.0, -97.0) && at(1857.0, -99.5));
        assert!(!at(1900.0, -99.5) && !at(1229.0, -99.5));
        // Neither east of the prairie nor across the Rockies.
        assert!(!at(1776.0, -90.0) && !at(1857.0, -114.0));
    }

    #[test]
    fn a_herd_is_thousands_in_bands_of_fifty_to_two_hundred() {
        let grid = plains(1857.0, 38.4, -99.6);
        let basis = grid.spec.frame().basis();
        let herds = herds(&basis, YearCe(1857.0));
        assert!(herds.len() > 3, "{}", herds.len());
        for h in &herds {
            let bands = h.bands(&basis);
            let head: usize = bands.iter().map(|b| b.count).sum();
            assert!((4_000..40_000).contains(&head), "{head}");
            assert!(bands.iter().all(|b| (50..=200).contains(&b.count)));
        }
        assert!(bands(&grid).len() > 150, "{}", bands(&grid).len());
    }

    #[test]
    fn no_two_of_a_band_stand_on_one_another_nor_closer_than_dodge_saw() {
        for (count, seed) in [(50, 1), (120, 2), (200, 3)] {
            let band = Band {
                at: DVec2::new(400.0, -900.0),
                count,
                yaw: 0.7,
                seed,
            };
            let places = band.places();
            assert_eq!(places.len(), count);
            for (i, a) in places.iter().enumerate() {
                assert!(a.at.distance(band.at) <= band.reach_m());
                let near = places[..i].iter().map(|b| a.at.distance(b.at));
                let near = near.fold(f64::INFINITY, f64::min);
                assert!(near >= APART_M, "{near}");
            }
        }
        // At most 20 to the acre.
        const { assert!(ROOM_M2 >= 4_046.9 / 20.0) };
    }

    #[test]
    fn a_herd_keeps_its_ground_whatever_region_shows_it() {
        let year = YearCe(1857.0);
        let bands = |lat, lon| {
            let grid = plains(1857.0, lat, lon);
            let basis = grid.spec.frame().basis();
            let mut out: Vec<_> = (bands(&grid).iter())
                .map(|b| {
                    let dir = basis.local_to_dir(b.at.x, b.at.y);
                    (b.seed, geo_to_latlon(render_to_geo(dir)))
                })
                .collect();
            out.sort_by_key(|(seed, _)| *seed);
            (out, herds(&basis, year))
        };
        let ((here, _), (there, _)) = (bands(38.4, -99.6), bands(38.45, -99.5));
        let mut shared = 0;
        for (seed, a) in &here {
            if let Ok(i) = there.binary_search_by_key(seed, |(s, _)| *s) {
                let b = there[i].1;
                assert!((a.0 - b.0).abs() < 1e-6 && (a.1 - b.1).abs() < 1e-6);
                shared += 1;
            }
        }
        assert!(shared > 50, "{shared}");
    }

    #[test]
    fn they_stand_on_dry_level_grass_and_keep_off_what_is_taken() {
        let settings = LodSettings::region();
        let grid = plains(1857.0, 38.4, -99.6);
        let band = &bands(&grid)[0];
        let all = standing(&grid, &settings, band, |_| true);
        assert_eq!(all.len(), band.count);
        assert!(all.iter().all(|a| (a.at.y - 600.0).abs() < 1.0));
        assert!(standing(&grid, &settings, band, |_| false).is_empty());
        // In a forest there is none, and no track either.
        let mut wood = plains(1857.0, 38.4, -99.6);
        for f in [&mut wood.inner, &mut wood.apron] {
            for s in f.surface.iter_mut() {
                s[0] = BiomeClass::Boreal as u8;
            }
        }
        assert!(bands(&wood).is_empty() && tracks(&wood).is_empty());
    }

    #[test]
    fn trails_and_wallows_mark_the_grass() {
        let grid = plains(1857.0, 38.4, -99.6);
        let tracks = tracks(&grid);
        let (mut trail_m, mut wallows) = (0.0, 0);
        for t in &tracks {
            let long = t.a.distance(t.b);
            if t.half_m == TRAIL_HALF_M {
                trail_m += long;
            } else {
                wallows += 1;
                let (long, short) = (long + 2.0 * t.half_m, 2.0 * t.half_m);
                assert!((1.8..5.6).contains(&long) && (1.5..4.5).contains(&short));
            }
        }
        assert!(trail_m > 50_000.0 && wallows > 500, "{trail_m} {wallows}");
        assert!(tracks_of(1900.0).is_empty());
    }

    fn tracks_of(year: f64) -> Vec<Track> {
        tracks(&plains(year, 38.4, -99.6))
    }
}
