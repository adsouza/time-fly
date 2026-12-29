//! The ducks of ponds, lakes, slow rivers and canals: which kind lives where and when, where a
//! party of them keeps, and how each one swims, dabbles and rests. Pure rules; the shell draws
//! them.
//!
//! Where each kind lives is in `data/ecology/animals.json`; the sources are in
//! `data/ecology/README.md`. A party has its home in a tile fixed on the ground ([`party`]) and
//! wanders round it. Where a duck is depends on nothing but the clock ([`Party::pose`]).

use bevy_math::{DVec2, DVec3, IVec2};
use serde::Deserialize;

use super::ranges::{RANGES, Spot};
use crate::flight::dive::Water;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize)]
pub enum Duck {
    Mallard,
    BlackDuck,
    WoodDuck,
    Mandarin,
    SpotBilled,
    PacificBlack,
    YellowBilled,
    Whistling,
    Muscovy,
    Pintail,
    /// The ducks of the Oligocene to the Pliocene, whose colours nobody knows.
    Early,
}

impl Duck {
    pub const ALL: [Duck; 11] = [
        Duck::Mallard,
        Duck::BlackDuck,
        Duck::WoodDuck,
        Duck::Mandarin,
        Duck::SpotBilled,
        Duck::PacificBlack,
        Duck::YellowBilled,
        Duck::Whistling,
        Duck::Muscovy,
        Duck::Pintail,
        Duck::Early,
    ];

    /// From bill to tail (m).
    pub fn length_m(self) -> f32 {
        match self {
            Duck::Mallard | Duck::BlackDuck | Duck::PacificBlack => 0.57,
            Duck::SpotBilled => 0.59,
            Duck::YellowBilled | Duck::Pintail => 0.54,
            Duck::WoodDuck => 0.5,
            Duck::Mandarin => 0.45,
            Duck::Whistling => 0.46,
            Duck::Muscovy => 0.78,
            Duck::Early => 0.42,
        }
    }

    /// Whether a drake looks unlike a hen.
    pub fn has_showy_drakes(self) -> bool {
        matches!(self, Duck::Mallard | Duck::WoodDuck | Duck::Mandarin)
    }

    /// The fewest and the most in a party.
    fn party(self) -> [u32; 2] {
        match self {
            Duck::Whistling => [4, 9],
            Duck::Muscovy => [1, 3],
            _ => [2, 7],
        }
    }
}

/// The kinds that live at `spot`, one named more often the commoner it is.
pub fn kinds_at(spot: Spot) -> Vec<Duck> {
    let rows = RANGES.ducks.iter().filter(|r| r.holds(spot));
    rows.flat_map(|r| r.animals.iter().copied()).collect()
}

/// The water at a place, as ducks know it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wet {
    pub water: Water,
    pub level_m: f64,
    pub depth_m: f64,
    /// Whether it is a park's pond, where people feed them.
    pub park: bool,
    /// Whether a flat edge of stone lies round it ([`crate::landmarks::pools::QUAY_M`]).
    pub quay: bool,
}

/// One party at most keeps in each tile of this side (m).
pub const TILE_M: f64 = 36.0;
/// How far (m) a party may wander from its home, the farthest there is room for.
const ROAM_M: [f64; 5] = [9.0, 6.5, 4.5, 3.0, 1.8];
/// Places in its tile a party tries for a home.
const TRIES: u32 = 6;
/// The shallowest water (m) they swim in.
const SWIM_M: f64 = 0.12;
/// They keep clear of the shore and its rocks by this much (m).
const OFF_SHORE_M: f64 = 1.3;
/// The water falls less than this (m) across a party's round: no rapids.
const FALL_M: f64 = 0.04;
/// On a lake or a river they keep within this far (m) of the shore.
const SHORE_M: f64 = 45.0;
/// How far apart (m) ducks 0.57 m long keep in a party.
const APART_M: f64 = 0.62;

/// The share of the tiles of `wet` with a party.
fn share(wet: Wet) -> f64 {
    match wet.water {
        Water::Sea => 0.0,
        Water::Lake if wet.park => 0.65,
        Water::Lake => 0.3,
        Water::River { half_width_m } if half_width_m < 4.0 => 0.12,
        Water::River { .. } => 0.2,
        Water::Canal => 0.14,
    }
}

/// The largest of any [`share`]: most tiles are passed over without a look at their water.
const MOST: f64 = 0.65;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Role {
    Drake,
    Hen,
    Duckling,
}

/// A duck that rests on the bank.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rest {
    pub at: DVec3,
    pub yaw: f64,
    pub asleep: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Member {
    pub role: Role,
    /// Its place in the party (m).
    offset: DVec2,
    /// How far (m) behind the first it follows, for a duckling.
    behind_m: f64,
    /// A number (0 to 1) of its own.
    pub own: f64,
    pub rests: Option<Rest>,
}

/// Ducks that keep together.
#[derive(Clone, Debug, PartialEq)]
pub struct Party {
    pub kind: Duck,
    /// The middle of its round, on the water.
    pub home: DVec3,
    pub wet: Wet,
    roam_m: f64,
    seed: u32,
    pub members: Vec<Member>,
}

/// How a duck is at a moment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    /// At the waterline, or under its feet on the bank.
    pub at: DVec3,
    /// The way it faces (radians about +y from +x).
    pub yaw: f64,
    /// How far (0 to 1) it is tipped up, its head under the water.
    pub tip: f64,
    /// How far (0 to 1) its bill is tucked into its back.
    pub tucked: f64,
}

fn unit(seed: u32, k: u32) -> f64 {
    let mut h = seed.wrapping_add(k.wrapping_add(1).wrapping_mul(0x9e37_79b9));
    h = (h ^ (h >> 16)).wrapping_mul(0x85eb_ca6b);
    h = (h ^ (h >> 13)).wrapping_mul(0xc2b2_ae35);
    f64::from(h ^ (h >> 16)) / f64::from(u32::MAX)
}

fn ease(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn round(ways: u32) -> impl Iterator<Item = DVec2> + Clone {
    let turn = std::f64::consts::TAU / f64::from(ways);
    (0..ways).map(move |k| DVec2::from_angle(turn * f64::from(k)))
}

/// How far (m) the party's own `count` ducks reach from its middle.
fn spread_m(kind: Duck, count: usize) -> f64 {
    apart_m(kind) * (count as f64).sqrt() + 0.5 * f64::from(kind.length_m())
}

fn apart_m(kind: Duck) -> f64 {
    APART_M * f64::from(kind.length_m()) / 0.57
}

/// What a party looks at to find its home: the place and its climate, the water there and the
/// height of the ground.
pub struct Land<'a> {
    pub spot: &'a dyn Fn(DVec2) -> Spot,
    pub water: &'a dyn Fn(DVec2) -> Option<Wet>,
    pub ground_m: &'a dyn Fn(DVec2) -> f64,
}

impl Land<'_> {
    /// Whether ducks can swim everywhere within `reach_m` of `home`, on water as level as `wet`.
    fn open(&self, home: DVec2, wet: Wet, reach_m: f64) -> bool {
        let swims = |p: DVec2| {
            (self.water)(p).is_some_and(|w| {
                w.water != Water::Sea
                    && w.depth_m >= SWIM_M
                    && (w.level_m - wet.level_m).abs() <= FALL_M
            })
        };
        let rings = [(1.0, 16), (0.5, 8)];
        rings
            .into_iter()
            .all(|(k, ways)| round(ways).all(|way| swims(home + way * k * reach_m)))
    }

    /// How far (m) along `way` from `home` the shore is, within `most_m`.
    fn shore(&self, home: DVec2, way: DVec2, most_m: f64) -> Option<f64> {
        const STEP_M: f64 = 3.0;
        let dry = |m: f64| (self.water)(home + way * m).is_none();
        let steps = (most_m / STEP_M) as u32;
        let first = (1..=steps)
            .map(|k| f64::from(k) * STEP_M)
            .find(|m| dry(*m))?;
        let (mut wet, mut land) = (first - STEP_M, first);
        for _ in 0..5 {
            let middle = 0.5 * (wet + land);
            if dry(middle) {
                land = middle;
            } else {
                wet = middle;
            }
        }
        Some(land)
    }

    /// Places on the bank for `count` ducks to rest, side by side: flat dry ground just over the
    /// water.
    fn bank(&self, home: DVec2, wet: Wet, seed: u32, count: usize) -> Vec<Rest> {
        let level_m = wet.level_m;
        // How far (m) from the shore, how much that varies, and the least they keep from any water:
        // on top of a stone edge, or behind the rocks along a pond's.
        let [in_m, varies_m, clear_m] = if wet.quay {
            [1.0, 0.5, 0.55]
        } else {
            [2.5, 0.7, 1.9]
        };
        let first = (unit(seed, 20) * 8.0) as usize;
        for way in round(8).cycle().skip(first).take(8) {
            let Some(shore) = self.shore(home, way, 24.0) else {
                continue;
            };
            let rests = (0..count).map(|k| {
                let own = seed ^ (k as u32 + 1).wrapping_mul(0xc2b2_ae3d);
                let along = 0.95 * (k as f64 - 0.5 * (count as f64 - 1.0));
                let inland = shore + in_m + varies_m * unit(own, 1);
                let p = home + way * inland + way.perp() * along;
                let up = |p: DVec2| {
                    let y = (self.ground_m)(p);
                    // A park's pond is drawn a little over the lawn round it.
                    let over = (-0.8..0.7).contains(&(y - level_m));
                    (over && (self.water)(p).is_none()).then_some(y)
                };
                let y = up(p)?;
                if round(8).any(|w| (self.water)(p + clear_m * w).is_some()) {
                    return None;
                }
                let flat = round(4).all(|w| up(p + 0.4 * w).is_some_and(|o| (o - y).abs() < 0.1));
                flat.then(|| Rest {
                    at: DVec3::new(p.x, y, p.y),
                    // Out over the water, more or less.
                    yaw: way.y.atan2(-way.x) + 2.0 * (unit(own, 2) - 0.5),
                    asleep: unit(own, 3) < 0.5,
                })
            });
            if let Some(rests) = rests.collect::<Option<Vec<_>>>() {
                return rests;
            }
        }
        Vec::new()
    }
}

/// The party that keeps in `tile` of [`TILE_M`], if one does: the same each time.
pub fn party(tile: IVec2, land: &Land) -> Option<Party> {
    let mixed = (tile.x as u32).wrapping_mul(0x85eb_ca6b) ^ (tile.y as u32).rotate_left(16);
    let seed = (unit(mixed, 9) * f64::from(u32::MAX)) as u32;
    let dice = unit(seed, 0);
    if dice >= MOST {
        return None;
    }
    (0..TRIES).find_map(|k| {
        let in_tile = DVec2::new(unit(seed, 30 + 2 * k), unit(seed, 31 + 2 * k));
        let home = (tile.as_dvec2() + in_tile) * TILE_M;
        let wet = (land.water)(home).filter(|w| w.depth_m >= SWIM_M && dice < share(*w))?;
        settle(home, wet, seed, land)
    })
}

/// The party `seed` at `home`, if a kind lives there and it has room.
fn settle(home: DVec2, wet: Wet, seed: u32, land: &Land) -> Option<Party> {
    let near = |way: DVec2| land.shore(home, way, SHORE_M).is_some();
    if !wet.park && !round(8).any(near) {
        return None;
    }
    let kinds = kinds_at((land.spot)(home));
    let kind = *kinds.get((unit(seed, 1) * kinds.len() as f64) as usize)?;
    let family = unit(seed, 2) < 0.22;
    let [few, many] = kind.party();
    let count = if family {
        // A hen and her ducklings.
        4 + (unit(seed, 3) * 5.0) as u32
    } else {
        few + (unit(seed, 3).powf(1.4) * f64::from(many - few + 1)) as u32
    };
    let reach = if family {
        0.8
    } else {
        spread_m(kind, count as usize)
    };
    let roam_m =
        (ROAM_M.into_iter()).find(|roam| land.open(home, wet, roam + reach + OFF_SHORE_M))?;
    let mut members: Vec<Member> = (0..count)
        .map(|k| {
            let own = unit(seed, 40 + k);
            let out = apart_m(kind) * (f64::from(k) + 0.25).sqrt();
            // Seeds in a sunflower: no two too close, in no rows.
            let offset = DVec2::from_angle(2.399_963 * f64::from(k)) * out;
            let role = match k {
                0 if family => Role::Hen,
                _ if family => Role::Duckling,
                _ if k % 2 == 0 => Role::Drake,
                _ => Role::Hen,
            };
            Member {
                role,
                offset: if family { DVec2::ZERO } else { offset },
                behind_m: if role == Role::Duckling {
                    0.3 + 0.29 * f64::from(k)
                } else {
                    0.0
                },
                own,
                rests: None,
            }
        })
        .collect();
    let canal = wet.water == Water::Canal;
    if !family && !canal && unit(seed, 4) < 0.45 {
        let some = (count as usize).div_ceil(3);
        let rests = land.bank(home, wet, seed, some);
        // The outermost go ashore.
        for (member, rest) in members.iter_mut().rev().zip(rests) {
            member.rests = Some(rest);
        }
    }
    Some(Party {
        kind,
        home: DVec3::new(home.x, wet.level_m, home.y),
        wet,
        roam_m,
        seed,
        members,
    })
}

/// A party swims on for so much of each of these spells (s), and then stays a while.
const SPELL_S: f64 = 38.0;
const GOING: f64 = 0.55;
/// How far (m) it goes in a spell.
const LEG_M: f64 = 6.0;
/// How long (s) a duck takes from one dabble to the next, and how much of that it is tipped up.
const DABBLE_S: f64 = 8.0;
const TIPPED: f64 = 0.45;

impl Party {
    /// Where on its round (radians) the party is at `t` (s), and how far (0 to 1) it is under way.
    fn way(&self, t: f64) -> (f64, f64) {
        let spells = t / SPELL_S + 40.0 * unit(self.seed, 5);
        let part = spells.fract();
        let gone = spells.floor() + ease(part / GOING);
        let under_way = ease(part / 0.08) * (1.0 - ease((part - GOING + 0.08) / 0.08));
        (gone * LEG_M / self.roam_m, under_way)
    }

    /// The place at `angle` on its round, from its home.
    fn on_round(&self, angle: f64) -> DVec2 {
        let lobe = (2.0 * angle + 6.0 * unit(self.seed, 6)).sin();
        let turn = if unit(self.seed, 7) < 0.5 { 1.0 } else { -1.0 };
        DVec2::from_angle(turn * angle) * self.roam_m * (0.84 + 0.16 * lobe)
    }

    /// How the duck `i` is at `t` (s).
    pub fn pose(&self, i: usize, t: f64) -> Pose {
        let member = &self.members[i];
        if let Some(rest) = member.rests {
            return Pose {
                at: rest.at,
                yaw: rest.yaw,
                tip: 0.0,
                tucked: f64::from(u8::from(rest.asleep)),
            };
        }
        let own = member.own * std::f64::consts::TAU;
        let (angle, under_way) = self.way(t);
        let still = 1.0 - under_way;
        let angle = angle - member.behind_m / self.roam_m;
        let ahead = self.on_round(angle + 0.01) - self.on_round(angle - 0.01);
        let duckling = member.role == Role::Duckling;
        let drift = DVec2::new((0.21 * t + own).sin(), (0.17 * t + 2.0 * own).cos());
        let drift = drift * if duckling { 0.022 } else { 0.09 };
        let at = self.on_round(angle) + member.offset + drift;
        // Under way they all face ahead; then each turns as it likes.
        let aside = if duckling { 0.5 } else { 1.7 };
        let turned = aside * (own + 0.11 * t).sin() * still + 0.06 * (0.9 * t + own).sin();
        let alone =
            member.role == Role::Hen && self.members.iter().any(|m| m.role == Role::Duckling);
        let dozes = !duckling && !alone && member.own > 0.86;
        let tip = if duckling || alone || dozes {
            0.0
        } else {
            self.dabble(i, t) * still * still
        };
        Pose {
            at: self.home + DVec3::new(at.x, 0.0, at.y),
            yaw: (-ahead.y).atan2(ahead.x) + turned,
            tip,
            tucked: if dozes { still } else { 0.0 },
        }
    }

    /// How far (0 to 1) the duck `i` is tipped up at `t` (s), if it has nothing else to do.
    fn dabble(&self, i: usize, t: f64) -> f64 {
        let turns = t / DABBLE_S + 13.0 * self.members[i].own;
        let hungry = unit(self.seed ^ i as u32, 100 + turns.floor() as u32) < 0.6;
        let part = turns.fract();
        let up = ease(part / 0.09) * (1.0 - ease((part - TIPPED) / 0.09));
        if hungry { up } else { 0.0 }
    }
}

/// How far a duck at `at` gives way to something long, a boat or the fly, that lies between the
/// points `hull` and wants `clear_m` of water round them: enough to be out of its way.
pub fn gives_way(at: DVec2, hull: [DVec2; 2], clear_m: f64) -> DVec2 {
    let [a, b] = hull;
    let along = b - a;
    let t = (at - a).dot(along) / along.length_squared().max(1e-9);
    let off = at - (a + along * t.clamp(0.0, 1.0));
    let away = off.length();
    if away >= clear_m {
        return DVec2::ZERO;
    }
    off.try_normalize()
        .unwrap_or(along.perp().normalize_or(DVec2::X))
        * (clear_m - away)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;
    use crate::deep_time::{CalendarYear, YearsBp};
    use crate::geo::{geo_to_render, latlon_to_geo};
    use crate::landmarks::pools;
    use crate::region::biome::BiomeClass;
    use crate::region::grid::RegionSpec;
    use crate::vegetation::continent::continent_of_present;

    fn spot(lat: f64, lon: f64, age: YearsBp) -> Spot {
        Spot {
            age,
            continent: continent_of_present(lat, lon),
            lat,
            lon,
            biome: BiomeClass::TemperateBroadleaf,
            elevation: 20.0,
        }
    }

    fn year(year: i32) -> YearsBp {
        YearsBp(f64::from(CalendarYear::PRESENT.0 - year))
    }

    const PARK: [f64; 2] = [40.7690, -73.9740];

    /// The parties of `side` by `side` tiles round a pond `radius_m` wide, its banks 0.2 m high.
    fn on_pond(radius_m: f64, side: i32, water: Water, park: bool) -> Vec<Party> {
        let wet = |p: DVec2| {
            (p.length() < radius_m).then_some(Wet {
                water,
                level_m: 3.0,
                depth_m: 1.0,
                park,
                quay: false,
            })
        };
        let land = Land {
            spot: &|_| spot(PARK[0], PARK[1], YearsBp(0.0)),
            water: &wet,
            ground_m: &|p| if p.length() < radius_m { 2.0 } else { 3.2 },
        };
        let tiles = (-side..side).flat_map(|x| (-side..side).map(move |y| IVec2::new(x, y)));
        tiles.filter_map(|tile| party(tile, &land)).collect()
    }

    #[test]
    fn central_park_has_its_own_ducks_in_every_year() {
        let at = |y: i32| kinds_at(spot(PARK[0], PARK[1], year(y)));
        for y in [1858, 1937, 2025] {
            let kinds = at(y);
            for duck in [Duck::Mallard, Duck::BlackDuck, Duck::WoodDuck] {
                assert!(kinds.contains(&duck), "{duck:?} in {y}");
            }
            assert_eq!(
                kinds
                    .iter()
                    .filter(|d| !matches!(d, Duck::Mallard | Duck::BlackDuck | Duck::WoodDuck))
                    .count(),
                0
            );
        }
        // The mallard took over from the black duck.
        let share = |y: i32, duck| {
            let kinds = at(y);
            kinds.iter().filter(|d| **d == duck).count() as f64 / kinds.len() as f64
        };
        assert!(share(1858, Duck::BlackDuck) > share(1858, Duck::Mallard));
        assert!(share(2025, Duck::Mallard) > 2.0 * share(2025, Duck::BlackDuck));
    }

    #[test]
    fn each_land_and_age_has_its_own_ducks() {
        use Duck::*;
        for (lat, lon, age, duck, there) in [
            (51.505, -0.17, 0.0, Mallard, true),
            (51.505, -0.17, 0.0, Mandarin, true),
            (51.505, -0.17, 200.0, Mandarin, false),
            (35.0, 135.8, 1000.0, Mandarin, true),
            (35.0, 135.8, 0.0, SpotBilled, true),
            (-33.86, 151.2, 0.0, PacificBlack, true),
            (-33.86, 151.2, 0.0, Mallard, true),
            (-33.86, 151.2, 500.0, Mallard, false),
            (-43.5, 172.6, 0.0, PacificBlack, true),
            (-1.3, 36.8, 0.0, YellowBilled, true),
            (-1.3, 36.8, 0.0, Mallard, false),
            (-34.6, -58.4, 0.0, Pintail, true),
            (9.0, -79.6, 0.0, Muscovy, true),
            (48.0, 11.0, 2.0e7, Early, true),
            (48.0, 11.0, 2.0e7, Mallard, false),
            (48.0, 11.0, 0.0, Early, false),
            (48.0, 11.0, 6.6e7, Early, false),
        ] {
            let kinds = kinds_at(spot(lat, lon, YearsBp(age)));
            assert_eq!(
                kinds.contains(&duck),
                there,
                "{duck:?} at {lat}, {lon}, {age}"
            );
        }
        for (lat, lon) in [(-75.0, 0.0), (80.0, -40.0)] {
            let ice = Spot {
                biome: BiomeClass::IceCap,
                ..spot(lat, lon, YearsBp(0.0))
            };
            assert!(kinds_at(ice).is_empty());
        }
    }

    #[test]
    fn a_parks_pond_has_ducks_and_the_sea_none() {
        let ponds: usize = [60.0, 80.0, 100.0]
            .map(|r| on_pond(r, 4, Water::Lake, true).len())
            .iter()
            .sum();
        assert!((15..45).contains(&ponds), "{ponds}");
        assert!(on_pond(200.0, 7, Water::Sea, false).is_empty());
        // Out on a big lake they keep near the shore.
        let lake = on_pond(300.0, 10, Water::Lake, false);
        assert!(lake.len() > 10);
        assert!(lake.iter().all(|p| p.home.length() > 300.0 - SHORE_M - 1.0));
    }

    /// The parties on each park water near a place, in each of 20 dives, however the tiles fall on
    /// it.
    fn on_park_waters([lat, lon]: [f64; 2]) -> BTreeMap<&'static str, Vec<Vec<Party>>> {
        let mut found: BTreeMap<&str, Vec<Vec<Party>>> = Default::default();
        for dive in 0..20 {
            let off = 0.0011 * f64::from(dive);
            let centre = geo_to_render(latlon_to_geo(lat + off, lon + off));
            let spec = RegionSpec::new(centre, YearsBp(0.0), 0);
            for pool in pools::for_region(&spec) {
                let water = |p: DVec2| {
                    let inside_m = pool.inside_m(p, 8.0).filter(|m| *m > 0.0)?;
                    Some(Wet {
                        water: Water::Lake,
                        level_m: 3.0,
                        depth_m: pool.depth_at(inside_m),
                        park: true,
                        quay: pool.has_quay(),
                    })
                };
                let land = Land {
                    spot: &|_| spot(lat, lon, YearsBp(0.0)),
                    water: &water,
                    ground_m: &|p| pool.ground_and_water(p, 3.0 - pools::SURFACE_M).0,
                };
                let [lo, hi] = pool.bounds().map(|p| (p / TILE_M).floor().as_ivec2());
                let tiles = (lo.x..=hi.x).flat_map(|x| (lo.y..=hi.y).map(move |y| (x, y)));
                let parties = tiles.filter_map(|(x, y)| party(IVec2::new(x, y), &land));
                found
                    .entry(pool.water())
                    .or_default()
                    .push(parties.collect());
            }
        }
        found
    }

    #[test]
    fn each_of_central_parks_ponds_has_ducks() {
        let found = on_park_waters([40.775, -73.97]);
        assert_eq!(found.len(), 7);
        for (pond, dives) in found {
            assert!(dives.iter().all(|parties| !parties.is_empty()), "{pond}");
        }
    }

    /// Tony, 2026-12-29: "Add ducks to the Patterson Park boat lake."
    #[test]
    fn patterson_parks_boat_lake_has_ducks() {
        let found = on_park_waters([39.288, -76.581]);
        assert_eq!(found.keys().collect::<Vec<_>>(), [&"Boat Lake"]);
        let dives = &found["Boat Lake"];
        assert!(dives.iter().all(|parties| !parties.is_empty()));
        // Those ashore sit on top of its stone edge, or on the island, and not inside the stone.
        let members = dives.iter().flatten().flat_map(|party| &party.members);
        let rests: Vec<Rest> = members.filter_map(|m| m.rests).collect();
        assert!(rests.len() > 20, "{}", rests.len());
        for rest in rests {
            let over_m = rest.at.y - 3.0;
            let on = [pools::QUAY_M[0], pools::CROWN_M];
            assert!(on.iter().any(|m| (over_m - m).abs() < 1e-9), "{over_m}");
        }
    }

    #[test]
    fn they_swim_on_the_water_keep_apart_and_never_jump() {
        let ponds = [30.0, 40.0, 50.0, 65.0, 90.0].map(|r| (r, on_pond(r, 4, Water::Lake, true)));
        let (mut rest, mut young, mut tipped) = (0, 0, 0);
        for (radius_m, party) in ponds
            .iter()
            .flat_map(|(r, all)| all.iter().map(|p| (*r, p)))
        {
            let long = f64::from(party.kind.length_m());
            let mut last: Vec<Option<Pose>> = vec![None; party.members.len()];
            for step in 0..1500 {
                let t = 5_000.0 + 0.2 * f64::from(step);
                let poses: Vec<Pose> = (0..party.members.len()).map(|i| party.pose(i, t)).collect();
                for (i, pose) in poses.iter().enumerate() {
                    let member = &party.members[i];
                    let out = DVec2::new(pose.at.x, pose.at.z).length();
                    if member.rests.is_some() {
                        assert!((radius_m + 1.8..radius_m + 6.0).contains(&out), "{out}");
                        assert_eq!(pose.at.y, 3.2);
                    } else {
                        assert!(out < radius_m - 1.0, "{out}");
                        assert_eq!(pose.at.y, 3.0);
                    }
                    if let Some(before) = last[i] {
                        let speed = before.at.distance(pose.at) / 0.2;
                        assert!(speed < 1.1, "{speed} m/s");
                        let turn = (before.yaw - pose.yaw + 9.0 * std::f64::consts::PI)
                            .rem_euclid(std::f64::consts::TAU)
                            - std::f64::consts::PI;
                        assert!(turn.abs() < 0.3, "{turn}");
                        assert!((before.tip - pose.tip).abs() < 0.45);
                    }
                    tipped += u32::from(pose.tip > 0.95);
                    last[i] = Some(*pose);
                    for (k, other) in poses[..i].iter().enumerate() {
                        let small = party.members[k].role == Role::Duckling
                            || member.role == Role::Duckling;
                        let least = if small { 0.12 } else { 0.62 * long };
                        let apart = other.at.distance(pose.at);
                        assert!(
                            apart > least,
                            "{:?} {i} {k} of {} at {t}, {} m round: {apart} m",
                            party.kind,
                            poses.len(),
                            party.roam_m
                        );
                    }
                }
            }
            rest += party.members.iter().filter(|m| m.rests.is_some()).count();
            young += party
                .members
                .iter()
                .filter(|m| m.role == Role::Duckling)
                .count();
        }
        assert!(
            rest > 0 && young > 0 && tipped > 0,
            "{rest} {young} {tipped}"
        );
    }

    #[test]
    fn a_duck_moves_aside_for_a_boat() {
        let hull = [DVec2::new(-2.0, 0.0), DVec2::new(2.0, 0.0)];
        assert_eq!(gives_way(DVec2::new(0.0, 3.0), hull, 2.0), DVec2::ZERO);
        let aside = gives_way(DVec2::new(0.0, 0.5), hull, 2.0);
        assert!((aside - DVec2::new(0.0, 1.5)).length() < 1e-9);
        let ahead = gives_way(DVec2::new(3.0, 0.0), hull, 2.0);
        assert!((ahead - DVec2::new(1.0, 0.0)).length() < 1e-9);
        // Dead in its path it still gets out of the way.
        assert!((gives_way(DVec2::ZERO, hull, 2.0).length() - 2.0).abs() < 1e-9);
    }
}
