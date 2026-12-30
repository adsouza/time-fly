//! A park's waters that are dug as deep as they are, so that the nymph can dive into them and boats
//! float on them: Central Park's reservoir (Tony, 2026-12-23), its ponds with their ducks
//! ([`crate::fauna::ducks`]) and the lakes people row on. The park's model draws a water's surface over the ground,
//! far finer than the terrain's texels could hold it; a water whose outline gives a depth
//! ([`Outline::depth_m`]) also has a bed here, which slopes down from a shore of rocks
//! ([`rocks`]), where turtles sun themselves ([`crate::fauna::basking`]), or from low banks of
//! earth ([`bank_m`]), where Lumphini Park's water monitors walk in and out.

use bevy_math::{DVec2, Vec2};

use super::params::Params;
use super::params::modern::{Banks, Outline, Park};
use super::{Placed, for_region_in, standing_at, table};
use crate::deep_time::YearsBp;
use crate::region::grid::RegionSpec;

/// The bed falls this much (m) for each metre from the shore: loose rock lies no steeper.
const SHORE_SLOPE: f64 = 0.6;
/// Rocks lie about this far (m) apart along the shore, their middles this far (m) into the water,
/// and are this large (m, their half-width).
const ROCK_EVERY_M: f32 = 1.8;
const ROCK_IN_M: [f32; 2] = [-0.3, 1.0];
const ROCK_HALF_M: [f32; 2] = [0.35, 1.15];
/// How far (m) a rock a metre in half-width stands over the water.
const ROCK_SHOWS_M: [f32; 2] = [0.12, 0.42];

/// How high (m) a park's model draws a water's surface over the ground of its pad.
pub const SURFACE_M: f64 = 0.35;
/// The crown of an earth bank: how high (m) over the water it is, and how far (m) from the shore it
/// starts and ends. Beyond it the bank falls to the lawn, as far as `BANK_TO_M`.
pub const CROWN_M: f64 = 0.1;
pub const CROWN: [f64; 2] = [0.7, 1.8];
pub const BANK_TO_M: f64 = 3.8;
/// A quay's stone edge: how high (m) over the water its flat top is, and how wide.
pub const QUAY_M: [f64; 2] = [0.5, 2.5];

/// How high (m) over the water an earth bank is `out_m` from the shore, on the mainland or, where
/// it stays level behind the crown, on an island; the bed, where that is negative.
pub fn bank_m(out_m: f64, island: bool) -> f64 {
    if out_m <= 0.0 {
        return SHORE_SLOPE * out_m;
    }
    let up = CROWN_M * (out_m / CROWN[0]).min(1.0);
    if island {
        return up;
    }
    let down = ((out_m - CROWN[1]) / (BANK_TO_M - CROWN[1])).clamp(0.0, 1.0);
    up - (CROWN_M + SURFACE_M) * down
}

/// A water dug to its depth.
#[derive(Clone, Debug, PartialEq)]
pub struct Pool {
    /// Its shore in region-local metres, and those of its islands.
    ring: Vec<DVec2>,
    islands: Vec<Vec<DVec2>>,
    banks: Banks,
    lo: DVec2,
    hi: DVec2,
    depth_m: f64,
    /// The landmark it lies in, and its own name.
    of: (&'static str, &'static str),
}

/// The waters of `park` that are dug.
pub fn dug(park: &Park) -> impl Iterator<Item = (&Outline, f64)> {
    let outlines = park.water_outlines.iter();
    outlines.filter_map(|o| Some((o, o.depth_m.filter(|_| o.ring.len() >= 3)?)))
}

/// The pools of the region, as they stand at its age.
pub fn for_region(spec: &RegionSpec) -> Vec<Pool> {
    for_region_in(table::shipped(), spec)
        .iter()
        .flat_map(of_landmark)
        .collect()
}

/// The water called `water` of the park `landmark` in the region, as it stands at its age; dug or
/// only drawn.
pub fn of(spec: &RegionSpec, landmark: &str, water: &str) -> Option<Pool> {
    let placed = for_region_in(table::shipped(), spec);
    let placed = placed.iter().find(|p| p.entry.id == landmark)?;
    let Params::Park(park) = &placed.stage.params else {
        return None;
    };
    let named = |o: &&Outline| o.name.as_deref() == Some(water) && o.ring.len() >= 3;
    let outline = park.water_outlines.iter().find(named)?;
    Some(pool(placed, outline, outline.depth_m.unwrap_or_default()))
}

fn pool(placed: &Placed, outline: &'static Outline, depth_m: f64) -> Pool {
    let corner = |&[x, z]: &[f32; 2]| placed.point(f64::from(x), f64::from(z));
    let laid = |ring: &Vec<[f32; 2]>| ring.iter().map(corner).collect();
    let name = outline.name.as_deref().unwrap_or_default();
    Pool {
        islands: outline.islands.iter().map(laid).collect(),
        banks: outline.banks,
        ..Pool::new(laid(&outline.ring), depth_m, (&placed.entry.id, name))
    }
}

fn of_landmark(placed: &Placed) -> Vec<Pool> {
    let Params::Park(park) = &placed.stage.params else {
        return Vec::new();
    };
    dug(park)
        .map(|(outline, depth_m)| pool(placed, outline, depth_m))
        .collect()
}

impl Pool {
    pub(super) fn new(ring: Vec<DVec2>, depth_m: f64, of: (&'static str, &'static str)) -> Pool {
        let lo = ring.iter().copied().fold(DVec2::INFINITY, DVec2::min);
        let hi = ring.iter().copied().fold(DVec2::NEG_INFINITY, DVec2::max);
        Pool {
            ring,
            islands: Vec::new(),
            banks: Banks::default(),
            lo,
            hi,
            depth_m,
            of,
        }
    }

    /// The id of the landmark it lies in.
    pub fn landmark(&self) -> &'static str {
        self.of.0
    }

    /// Its own name.
    pub fn water(&self) -> &'static str {
        self.of.1
    }

    /// The corners of the box round it.
    pub fn bounds(&self) -> [DVec2; 2] {
        [self.lo, self.hi]
    }

    /// The length (m) of its shore.
    pub fn shore_m(&self) -> f64 {
        let next = self.ring.iter().cycle().skip(1);
        self.ring
            .iter()
            .zip(next)
            .map(|(a, b)| a.distance(*b))
            .sum()
    }

    /// How far (m) `p` is inside the water, negative on its shore; `None` farther than `reach_m`
    /// from it.
    pub fn inside_m(&self, p: DVec2, reach_m: f64) -> Option<f64> {
        if p.cmplt(self.lo - reach_m).any() || p.cmpgt(self.hi + reach_m).any() {
            return None;
        }
        let (mut within, mut nearest) = shore(&self.ring, p);
        for island in &self.islands {
            let (on, away) = shore(island, p);
            within &= !on;
            nearest = nearest.min(away);
        }
        let inside_m = if within { nearest } else { -nearest };
        (inside_m >= -reach_m).then_some(inside_m)
    }

    /// Whether `p` is on one of its islands.
    fn on_island(&self, p: DVec2) -> bool {
        self.islands.iter().any(|island| shore(island, p).0)
    }

    /// Whether animals can walk in and out of it.
    pub fn has_earth_banks(&self) -> bool {
        self.banks == Banks::Earth
    }

    /// Whether a stone edge lies round it.
    pub fn has_quay(&self) -> bool {
        self.banks == Banks::Quay
    }

    /// The ground at `p`, on a pad that lies at `pad_m`, and the water on it: its bed, its banks of
    /// earth or stone or the lawn round them (both heights, m).
    pub fn ground_and_water(&self, p: DVec2, pad_m: f64) -> (f64, Option<f64>) {
        let level_m = pad_m + SURFACE_M;
        let Some(inside_m) = self.inside_m(p, BANK_TO_M) else {
            let island = self.on_island(p);
            let ground_m = if island { level_m + CROWN_M } else { pad_m };
            return (ground_m, None);
        };
        if inside_m > 0.0 {
            return (level_m - self.depth_at(inside_m), Some(level_m));
        }
        let island = self.on_island(p);
        if self.has_quay() && !island {
            let [top_m, wide_m] = QUAY_M;
            let on_it = -inside_m <= wide_m;
            return (if on_it { level_m + top_m } else { pad_m }, None);
        }
        (level_m + bank_m(-inside_m, island), None)
    }

    /// Points about every `every_m` along its shores, and the ways from them onto the land.
    pub fn shore(&self, every_m: f64) -> Vec<(DVec2, DVec2)> {
        let mut out = Vec::new();
        for (ring, land) in std::iter::once((&self.ring, -1.0))
            .chain(self.islands.iter().map(|island| (island, 1.0)))
        {
            let n = ring.len();
            let twice: f64 = (0..n).map(|i| ring[i].perp_dot(ring[(i + 1) % n])).sum();
            let mut ahead = every_m / 2.0;
            for i in 0..n {
                let (a, b) = (ring[i], ring[(i + 1) % n]);
                let long = a.distance(b);
                let way = (b - a) / long.max(1e-9);
                while ahead < long {
                    out.push((a + way * ahead, way.perp() * twice.signum() * land));
                    ahead += every_m;
                }
                ahead -= long;
            }
        }
        out
    }

    /// How deep (m) it is `inside_m` from its shore.
    pub fn depth_at(&self, inside_m: f64) -> f64 {
        (SHORE_SLOPE * inside_m).clamp(0.0, self.depth_m)
    }

    /// Whether it is dug at the age `at` too.
    pub fn stands(&self, at: YearsBp) -> bool {
        let (id, name) = self.of;
        let entry = table::shipped().entries.iter().find(|e| e.id == id);
        let stage = entry.and_then(|e| standing_at(e, at));
        stage.is_some_and(|stage| match &stage.params {
            Params::Park(park) => dug(park).any(|(o, _)| o.name.as_deref() == Some(name)),
            _ => false,
        })
    }
}

/// Whether `p` is within `ring`, and how far (m) it is from it.
fn shore(ring: &[DVec2], p: DVec2) -> (bool, f64) {
    let n = ring.len();
    let mut nearest = f64::INFINITY;
    let mut within = false;
    for i in 0..n {
        let (a, b) = (ring[i], ring[(i + 1) % n]);
        let way = b - a;
        let t = ((p - a).dot(way) / way.length_squared().max(1e-9)).clamp(0.0, 1.0);
        nearest = nearest.min(p.distance_squared(a + way * t));
        if (a.y > p.y) != (b.y > p.y) && p.x < a.x + (p.y - a.y) / way.y * way.x {
            within = !within;
        }
    }
    (within, nearest.sqrt())
}

/// A rock at the water's edge, in the park's own coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rock {
    pub at: Vec2,
    /// Its half-width (m) and how far (m) its flat top is over the water.
    pub half_m: f32,
    pub top_m: f32,
    /// How far (m) its foot is under the water: in the bed.
    pub foot_m: f32,
    /// The way to the open water.
    pub toward: Vec2,
    /// Which way it lies (radians), and a number for its shape.
    pub yaw: f32,
    pub seed: u32,
}

fn unit(seed: u32, k: u32) -> f32 {
    let mut h = seed ^ k.wrapping_mul(0x9e37_79b9);
    for m in [0x2c1b_3c6d_u32, 0x297a_2d39] {
        h ^= h >> 15;
        h = h.wrapping_mul(m);
    }
    (h ^ (h >> 16)) as f32 / u32::MAX as f32
}

fn between([a, b]: [f32; 2], t: f32) -> f32 {
    a + (b - a) * t
}

/// Whether `ring` turns from `+x` toward `+z`.
fn turns_on(ring: &[Vec2]) -> bool {
    let n = ring.len();
    let twice: f32 = (0..n).map(|i| ring[i].perp_dot(ring[(i + 1) % n])).sum();
    twice > 0.0
}

/// The rocks along the shore of the water `outline`; none where it has banks of earth or a stone
/// edge.
pub fn rocks(outline: &Outline) -> Vec<Rock> {
    if outline.banks != Banks::Rocks {
        return Vec::new();
    }
    let ring: Vec<Vec2> = outline.ring.iter().copied().map(Vec2::from).collect();
    let n = ring.len();
    let side = if turns_on(&ring) { 1.0 } else { -1.0 };
    let mut out = Vec::new();
    // How far along the next side the next rock lies.
    let mut ahead = 0.0;
    for i in 0..n {
        let (a, b) = (ring[i], ring[(i + 1) % n]);
        let long = a.distance(b);
        let way = (b - a) / long.max(1e-6);
        while ahead < long {
            let seed = (out.len() as u32 + 1).wrapping_mul(0x85eb_ca6b);
            let half_m = between(ROCK_HALF_M, unit(seed, 0).powf(1.6));
            let in_m = between(ROCK_IN_M, unit(seed, 1));
            out.push(Rock {
                at: a + way * ahead + way.perp() * side * in_m,
                half_m,
                top_m: between(ROCK_SHOWS_M, unit(seed, 2)) * half_m.sqrt(),
                foot_m: SHORE_SLOPE as f32 * (in_m + 1.2 * half_m).max(0.0) + 0.4,
                toward: way.perp() * side,
                yaw: std::f32::consts::TAU * unit(seed, 3),
                seed,
            });
            ahead += ROCK_EVERY_M * (0.6 + 0.8 * unit(seed, 4));
        }
        ahead -= long;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::deep_time::CalendarYear;
    use crate::fauna::basking::BASKING_HALF_M;
    use crate::geo::{geo_to_render, latlon_to_geo};

    fn year_bp(year: i32) -> YearsBp {
        YearsBp(f64::from(CalendarYear::PRESENT.0 - year))
    }

    fn park(year: i32) -> RegionSpec {
        let centre = geo_to_render(latlon_to_geo(40.7857, -73.9632));
        let age = year_bp(year);
        RegionSpec::new(centre, age, 0)
    }

    #[test]
    fn central_parks_reservoir_is_deep_in_its_middle_and_slopes_to_its_shore() {
        let pools = for_region(&park(2025));
        assert_eq!(pools.len(), 7, "the reservoir, the lake and five ponds");
        let pool = pools.iter().find(|p| p.depth_m > 5.0).expect("dug");
        let inside = pool.inside_m(DVec2::ZERO, 8.0).expect("over the reservoir");
        assert!(inside > 100.0, "{inside}");
        assert_eq!(pool.depth_at(inside), 8.8);
        assert_eq!(pool.depth_at(0.0), 0.0);
        assert!((0.9..1.3).contains(&pool.depth_at(1.8)));
        assert_eq!(pool.inside_m(DVec2::new(3_000.0, 0.0), 8.0), None);
    }

    #[test]
    fn it_is_there_from_the_parks_first_years_on() {
        assert!(for_region(&park(1800)).is_empty());
        let pools = for_region(&park(1929));
        // All but Turtle Pond, which came with the Great Lawn, and the two basins of the old
        // Receiving Reservoir, which the lawn took the place of.
        assert_eq!(pools.len(), 8);
        let old = |p: &Pool| p.of.1.starts_with("Receiving Reservoir");
        assert_eq!(pools.iter().filter(|p| old(p)).count(), 2);
        for (year, there) in [(1800, false), (1929, true), (2025, true)] {
            let age = year_bp(year);
            for pool in &pools {
                let there = there && !(old(pool) && year == 2025);
                assert_eq!(pool.stands(age), there, "{year}: {:?}", pool.of);
            }
        }
    }

    #[test]
    fn a_ring_tells_its_inside_from_its_outside() {
        let ring = [
            [0.0, 0.0],
            [10.0, 0.0],
            [10.0, 10.0],
            [5.0, 4.0],
            [0.0, 10.0],
        ];
        let pool = Pool::new(ring.map(DVec2::from).to_vec(), 5.0, ("", ""));
        assert_eq!(pool.inside_m(DVec2::new(1.0, 2.0), 8.0), Some(1.0));
        let notch = pool.inside_m(DVec2::new(5.0, 6.0), 8.0).unwrap();
        assert!(notch < 0.0, "{notch}");
        assert_eq!(pool.inside_m(DVec2::new(-9.0, 2.0), 8.0), None);
    }

    fn lumphini(year: i32) -> Vec<Pool> {
        let centre = geo_to_render(latlon_to_geo(13.7309, 100.5414));
        for_region(&RegionSpec::new(centre, year_bp(year), 0))
    }

    #[test]
    fn lumphini_parks_lake_has_an_island_and_banks_of_earth() {
        assert!(lumphini(1900).is_empty());
        let pools = lumphini(2025);
        assert_eq!(pools.len(), 4);
        assert!(pools.iter().all(Pool::has_earth_banks));
        let lake = pools.iter().find(|p| !p.islands.is_empty()).unwrap();
        let pad_m = 1.5;
        let shores = lake.shore(5.0);
        assert!((1_000..1_400).contains(&shores.len()), "{}", shores.len());
        let mut on_the_island = 0;
        for (at, onto) in shores {
            let (bed_m, water_m) = lake.ground_and_water(at - onto, pad_m);
            // But where the shore bends sharply or a canal is narrow.
            let Some(inside_m) = lake.inside_m(at + onto, 8.0).filter(|m| *m < -0.95) else {
                continue;
            };
            let (bank_m, dry) = lake.ground_and_water(at + onto, pad_m);
            assert_eq!(dry, None);
            assert!((bank_m - pad_m - 0.45).abs() < 1e-6, "{bank_m}");
            let depth_m = water_m.map_or(0.0, |level_m| level_m - bed_m);
            assert!(depth_m <= 0.6 + 1e-6, "{depth_m} {inside_m}");
            let inland = lake.ground_and_water(at + 5.0 * onto, pad_m);
            if lake.on_island(at + onto) {
                on_the_island += 1;
            } else if lake.inside_m(at + 5.0 * onto, 4.9).is_none() {
                assert_eq!(inland, (pad_m, None));
            }
        }
        assert!(on_the_island > 80, "{on_the_island}");
    }

    #[test]
    fn a_bank_rises_from_the_water_to_its_crown_and_falls_to_the_lawn() {
        for island in [false, true] {
            assert!(bank_m(-1.0, island) < -0.5);
            assert_eq!(bank_m(0.0, island), 0.0);
            assert!((bank_m(1.0, island) - CROWN_M).abs() < 1e-9);
        }
        assert!((bank_m(BANK_TO_M, false) + SURFACE_M).abs() < 1e-9);
        assert_eq!(bank_m(20.0, true), CROWN_M);
        // Nowhere too steep to walk.
        for i in 0..80 {
            let d = -1.0 + 0.1 * f64::from(i);
            assert!((bank_m(d + 0.1, false) - bank_m(d, false)).abs() <= 0.0601);
        }
    }

    #[test]
    fn rocks_line_the_whole_shore_and_many_are_broad_enough_for_turtles() {
        let pools = for_region_in(table::shipped(), &park(2025));
        let parks = pools.iter().filter_map(|p| match &p.stage.params {
            Params::Park(park) => Some(park),
            _ => None,
        });
        let deepest = parks.flat_map(dug).max_by(|a, b| a.1.total_cmp(&b.1));
        let outline = deepest.expect("the reservoir").0;
        let rocks = rocks(outline);
        assert!((900..2_200).contains(&rocks.len()), "{}", rocks.len());
        let ring = outline
            .ring
            .iter()
            .map(|&p| Vec2::from(p).as_dvec2())
            .collect();
        let pool = Pool::new(ring, 8.8, ("", ""));
        let mut facing = 0;
        for rock in &rocks {
            let inside = pool.inside_m(rock.at.as_dvec2(), 8.0).unwrap();
            assert!((-1.0..1.2).contains(&inside), "{rock:?}: {inside}");
            let out = (rock.at + 3.0 * rock.toward).as_dvec2();
            // But for those in the shore's sharpest corners.
            facing += usize::from(pool.inside_m(out, 8.0).is_some_and(|m| m > inside + 2.0));
        }
        assert!(
            20 * facing > 19 * rocks.len(),
            "{facing} of {}",
            rocks.len()
        );
        let broad = rocks.iter().filter(|r| r.half_m >= BASKING_HALF_M);
        assert!(broad.count() > 100);
    }
}
