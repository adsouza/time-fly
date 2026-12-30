//! The small animals under the water round the nymph: fish in schools, turtles, crabs,
//! penguins near their colony, and what swam in older seas. Pure rules and motion; the shell draws
//! them. The large ones that come up for air are [`crate::maritime::wildlife`].
//!
//! The bed is ruled into home tiles; a tile may hold one [`Shoal`] of each kind that lives in the
//! water there ([`shoals`]). A shoal swims a loop about its home for ever ([`Shoal::pose`]), a pure
//! function of time, and parts round the nymph. Seahorses hold on to the seagrass instead
//! ([`Shoal::hang`]).

use std::f64::consts::TAU;

use bevy_math::{DVec2, DVec3, IVec2, Vec3Swizzles};

use super::ranges::RANGES;
use crate::flight::dive::{Column, Water};
use crate::ranges;
use crate::vegetation::bed_life::{Grown, Growth, Habitat, Plot};

/// Something that swims or crawls under the water.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Swimmer {
    /// Small silver fish in great schools: minnows and bleak, or anchovies in the sea.
    Fry,
    /// Bright little fish of warm rivers and lakes.
    Tetra,
    /// A banded fish of cool fresh water.
    Perch,
    /// A heavy slow fish that keeps to the bottom.
    Carp,
    Trout,
    /// The painted fish of the reefs.
    ReefFish,
    /// A deep silver fish of the shallow sea.
    Bream,
    /// A fish in thick shining scales, before today's kinds took over.
    Ganoid,
    /// A lobe-finned fish, kin of the coelacanth.
    LobeFin,
    /// A fish with its head and shoulders in armour.
    Placoderm,
    Jellyfish,
    Ammonite,
    Trilobite,
    SeaTurtle,
    /// A crab, which scuttles over the bed and never swims.
    Crab,
    Penguin,
    /// Upright, its tail wound round a clump of seagrass.
    Seahorse,
    /// A knifefish of South America's rivers, long as a man, that comes up for air.
    ElectricEel,
    /// Five arms, flat on the bed.
    SeaStar,
    /// Wider than it is long, on wings.
    MantaRay,
    /// It crawls on its eight arms.
    Octopus,
    /// It grazes the plants of warm shallows, in the sea and in rivers, and comes up for air.
    Manatee,
    /// It hunts alone in open water, its upper jaw drawn out to a flat sword.
    Swordfish,
    /// A shark whose eyes stand at the ends of its wide flat head.
    Hammerhead,
    /// A clear ball that rows with eight combs of hairs, which flash when it is touched.
    CombJelly,
    /// No longer than a finger, with lights along its belly and at the tips of two arms.
    FireflySquid,
    /// A turtle of ponds and rivers, which suns itself on their rocks
    /// ([`super::basking`]).
    PondTurtle,
    /// It rows along the bed of eastern Australia's rivers, its eyes shut, and floats up between
    /// two dives to chew what it found.
    Platypus,
}

/// Which water a kind lives in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Home {
    Sea,
    Reef,
    Fresh,
    /// Fresh water without the canals of a town.
    Wild,
    Any,
}

/// How deep in the water a kind keeps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Level {
    Middle,
    /// Down where the daylight fails ([`DARK_M`]).
    Dark,
    Low,
    /// On the bed.
    Bed,
    /// Over the whole depth, coming up to breathe.
    Breathes,
    /// Holding on to a plant.
    Held,
    /// On the bed, creeping too slowly to see.
    Creeps,
}

struct Ways {
    /// Millions of years, from the youngest stop it is met at to the oldest.
    ma: [f64; 2],
    home: Home,
    level: Level,
    /// °C.
    warmth_c: [f64; 2],
    depth_m: [f64; 2],
    /// The least and the most in a shoal.
    together: [u32; 2],
    /// The share of home tiles it is found in where it lives.
    share: f64,
    /// How wide (m) the shoal is, about its middle.
    spread_m: f64,
    /// The loop it swims (m, its radius) and how fast (m/s).
    loop_m: f64,
    speed_mps: f64,
}

impl Swimmer {
    pub const ALL: [Swimmer; 28] = [
        Swimmer::Fry,
        Swimmer::Tetra,
        Swimmer::Perch,
        Swimmer::Carp,
        Swimmer::Trout,
        Swimmer::ReefFish,
        Swimmer::Bream,
        Swimmer::Ganoid,
        Swimmer::LobeFin,
        Swimmer::Placoderm,
        Swimmer::Jellyfish,
        Swimmer::Ammonite,
        Swimmer::Trilobite,
        Swimmer::SeaTurtle,
        Swimmer::Crab,
        Swimmer::Penguin,
        Swimmer::Seahorse,
        Swimmer::ElectricEel,
        Swimmer::SeaStar,
        Swimmer::MantaRay,
        Swimmer::Octopus,
        Swimmer::Manatee,
        Swimmer::Swordfish,
        Swimmer::Hammerhead,
        Swimmer::CombJelly,
        Swimmer::FireflySquid,
        Swimmer::PondTurtle,
        Swimmer::Platypus,
    ];

    /// The large and rare ones, few enough to be marked on the water from the air ([`roamers`]).
    pub const ROAMERS: [Swimmer; 4] = [
        Swimmer::MantaRay,
        Swimmer::Manatee,
        Swimmer::Swordfish,
        Swimmer::Hammerhead,
    ];

    /// Its length (m).
    pub fn long_m(self) -> f32 {
        match self {
            Swimmer::Fry => 0.09,
            Swimmer::Tetra => 0.06,
            Swimmer::Perch => 0.24,
            Swimmer::Carp => 0.55,
            Swimmer::Trout => 0.38,
            Swimmer::ReefFish => 0.15,
            Swimmer::Bream => 0.34,
            Swimmer::Ganoid => 0.42,
            Swimmer::LobeFin => 1.1,
            Swimmer::Placoderm => 0.9,
            Swimmer::Jellyfish => 0.26,
            Swimmer::Ammonite => 0.26,
            Swimmer::Trilobite => 0.09,
            Swimmer::SeaTurtle => 1.05,
            Swimmer::PondTurtle => 0.28,
            Swimmer::Platypus => 0.5,
            Swimmer::Crab => 0.17,
            Swimmer::Penguin => 0.68,
            Swimmer::Seahorse => 0.16,
            Swimmer::ElectricEel => 1.6,
            Swimmer::SeaStar => 0.22,
            Swimmer::MantaRay => 2.7,
            Swimmer::Octopus => 0.62,
            Swimmer::Manatee => 3.0,
            Swimmer::Swordfish => 3.0,
            Swimmer::Hammerhead => 2.6,
            Swimmer::CombJelly => 0.09,
            Swimmer::FireflySquid => 0.075,
        }
    }

    /// The water (m) it needs over and under its middle.
    fn half_high_m(self) -> f64 {
        match self {
            // It lies level along the bed, for all its length.
            Swimmer::ElectricEel => 0.13,
            // Flat, but for the beat of its wings.
            Swimmer::MantaRay => 0.75,
            Swimmer::Manatee => 0.42,
            Swimmer::Platypus => 0.04,
            // Slim, but for the fin on their backs.
            Swimmer::Swordfish | Swimmer::Hammerhead => 0.55,
            other => 0.5 * f64::from(other.long_m()),
        }
    }

    fn ways(self) -> Ways {
        let fish = |ma: [f64; 2], home, together, share| Ways {
            ma,
            home,
            level: Level::Middle,
            warmth_c: [-2.0, 45.0],
            depth_m: [0.9, 60.0],
            together,
            share,
            spread_m: 1.2,
            loop_m: 4.0,
            speed_mps: 0.35,
        };
        let low = |ways: Ways| Ways {
            level: Level::Low,
            ..ways
        };
        match self {
            // Bony fish like today's: small ones from the Jurassic on.
            Swimmer::Fry => Ways {
                depth_m: [SHOAL_M, 60.0],
                spread_m: 1.5,
                loop_m: 5.0,
                ..fish([0.0, 150.0], Home::Any, [18, 36], 0.30)
            },
            Swimmer::Tetra => Ways {
                depth_m: [SHOAL_M, 60.0],
                warmth_c: [18.0, 45.0],
                spread_m: 0.7,
                loop_m: 2.5,
                speed_mps: 0.25,
                ..fish([0.0, 66.0], Home::Wild, [12, 24], 0.35)
            },
            Swimmer::Perch => Ways {
                warmth_c: [2.0, 18.0],
                ..fish([0.0, 50.0], Home::Fresh, [3, 8], 0.22)
            },
            Swimmer::Carp => low(Ways {
                warmth_c: [5.0, 30.0],
                speed_mps: 0.2,
                ..fish([0.0, 50.0], Home::Fresh, [1, 3], 0.12)
            }),
            Swimmer::Trout => Ways {
                warmth_c: [-6.0, 12.0],
                speed_mps: 0.5,
                ..fish([0.0, 35.0], Home::Wild, [1, 4], 0.18)
            },
            Swimmer::ReefFish => low(Ways {
                spread_m: 1.0,
                loop_m: 2.6,
                speed_mps: 0.22,
                depth_m: [1.2, 32.0],
                ..fish([0.0, 55.0], Home::Reef, [6, 14], 0.60)
            }),
            Swimmer::Bream => Ways {
                speed_mps: 0.45,
                loop_m: 6.0,
                warmth_c: [6.0, 45.0],
                ..fish([0.0, 66.0], Home::Sea, [3, 9], 0.20)
            },
            Swimmer::Ganoid => fish([66.0, 410.0], Home::Any, [3, 8], 0.24),
            Swimmer::LobeFin => low(Ways {
                speed_mps: 0.2,
                depth_m: [2.0, 60.0],
                ..fish([66.0, 410.0], Home::Any, [1, 1], 0.05)
            }),
            Swimmer::Placoderm => low(Ways {
                depth_m: [2.0, 60.0],
                ..fish([360.0, 430.0], Home::Any, [1, 2], 0.12)
            }),
            Swimmer::Jellyfish => Ways {
                spread_m: 2.6,
                loop_m: 1.5,
                speed_mps: 0.05,
                depth_m: [3.0, 60.0],
                ..fish([0.0, 550.0], Home::Sea, [2, 6], 0.10)
            },
            Swimmer::Ammonite => Ways {
                spread_m: 1.6,
                loop_m: 3.0,
                speed_mps: 0.16,
                depth_m: [3.0, 60.0],
                ..fish([66.0, 400.0], Home::Sea, [2, 6], 0.24)
            },
            Swimmer::Trilobite => Ways {
                level: Level::Bed,
                spread_m: 1.0,
                loop_m: 0.8,
                speed_mps: 0.02,
                ..fish([255.0, 541.0], Home::Sea, [3, 9], 0.40)
            },
            Swimmer::PondTurtle => Ways {
                level: Level::Breathes,
                warmth_c: [7.0, 45.0],
                depth_m: [0.9, 15.0],
                spread_m: 1.6,
                loop_m: 4.5,
                speed_mps: 0.3,
                ..fish([0.0, 66.0], Home::Wild, [1, 3], 0.34)
            },
            // Its ages and places are in `data/ecology/animals.json`. It dives 1.3 m on the mean, and
            // to 8.8 m at the most.
            Swimmer::Platypus => Ways {
                level: Level::Breathes,
                warmth_c: [-2.0, 28.0],
                depth_m: [0.5, 9.0],
                loop_m: 3.5,
                speed_mps: 0.35,
                ..fish([0.0, 1.0], Home::Wild, [1, 1], 0.2)
            },
            Swimmer::SeaTurtle => Ways {
                level: Level::Breathes,
                warmth_c: [19.0, 45.0],
                depth_m: [2.5, 60.0],
                loop_m: 9.0,
                speed_mps: 0.5,
                ..fish([0.0, 110.0], Home::Sea, [1, 1], 0.12)
            },
            Swimmer::Crab => Ways {
                level: Level::Bed,
                warmth_c: [4.0, 45.0],
                depth_m: [0.35, 30.0],
                spread_m: 1.2,
                loop_m: 1.4,
                speed_mps: 0.2,
                ..fish([0.0, 150.0], Home::Sea, [1, 4], 0.16)
            },
            Swimmer::Penguin => Ways {
                level: Level::Breathes,
                warmth_c: [-2.0, 24.0],
                depth_m: [2.0, 60.0],
                spread_m: 1.8,
                loop_m: 11.0,
                speed_mps: 2.6,
                ..fish([0.0, 40.0], Home::Sea, [4, 8], 0.5)
            },
            // The oldest known are 13 million years old. They reach the south of England.
            Swimmer::Seahorse => Ways {
                level: Level::Held,
                warmth_c: [11.0, 45.0],
                depth_m: [1.0, 20.0],
                spread_m: 2.4,
                loop_m: 0.5,
                speed_mps: 0.12,
                ..fish([0.0, 13.0], Home::Sea, [1, 2], 0.6)
            },
            // Its ages and places are in `data/ecology/animals.json`.
            Swimmer::ElectricEel => Ways {
                level: Level::Breathes,
                warmth_c: [20.0, 45.0],
                depth_m: [0.9, 12.0],
                loop_m: 3.0,
                speed_mps: 0.18,
                ..fish([0.0, 10.0], Home::Wild, [1, 1], 0.16)
            },
            // The oldest known are 480 million years old. They live in every sea.
            Swimmer::SeaStar => Ways {
                level: Level::Creeps,
                spread_m: 2.2,
                loop_m: 0.3,
                speed_mps: 0.003,
                ..fish([0.0, 480.0], Home::Sea, [1, 5], 0.45)
            },
            // Rays that sift plankton are known from the last 30 million years. They keep to
            // warm seas.
            Swimmer::MantaRay => Ways {
                warmth_c: [21.0, 45.0],
                depth_m: [5.0, 60.0],
                spread_m: 3.0,
                loop_m: 10.0,
                speed_mps: 0.9,
                ..fish([0.0, 28.0], Home::Sea, [1, 3], 2.5e-4)
            },
            // The oldest sure ones are Jurassic.
            Swimmer::Octopus => Ways {
                level: Level::Bed,
                depth_m: [1.2, 60.0],
                loop_m: 1.1,
                speed_mps: 0.05,
                ..fish([0.0, 165.0], Home::Sea, [1, 1], 0.22)
            },
            // Its ages and places are in `data/ecology/animals.json`. Water under 20 °C kills it.
            Swimmer::Manatee => Ways {
                level: Level::Breathes,
                warmth_c: [20.0, 45.0],
                depth_m: [1.4, 10.0],
                spread_m: 3.5,
                loop_m: 9.0,
                speed_mps: 0.6,
                ..fish([0.0, 10.0], Home::Any, [1, 3], 6.0e-4)
            },
            // The oldest known may be from the Middle Miocene. It bears water of 5 to 27 °C, and
            // comes up to the light only over deep water.
            Swimmer::Swordfish => Ways {
                warmth_c: [9.0, 45.0],
                depth_m: [12.0, 60.0],
                loop_m: 16.0,
                speed_mps: 1.6,
                ..fish([0.0, 15.0], Home::Sea, [1, 1], 2.0e-4)
            },
            // The oldest sure ones are Eocene.
            Swimmer::Hammerhead => Ways {
                warmth_c: [17.0, 45.0],
                depth_m: [5.0, 60.0],
                spread_m: 4.5,
                loop_m: 12.0,
                speed_mps: 0.9,
                ..fish([0.0, 45.0], Home::Sea, [1, 5], 2.0e-4)
            },
            // The oldest known are 520 million years old. They live in every sea.
            Swimmer::CombJelly => Ways {
                depth_m: [1.5, 60.0],
                spread_m: 2.2,
                loop_m: 1.2,
                speed_mps: 0.04,
                ..fish([0.0, 520.0], Home::Sea, [3, 9], 0.12)
            },
            // Its places are in `data/ecology/animals.json`. No old ones are known, so it is met
            // only in the ice ages and since.
            Swimmer::FireflySquid => Ways {
                level: Level::Dark,
                depth_m: [DARK_M[0] + 3.0, 60.0],
                spread_m: 1.2,
                loop_m: 2.4,
                speed_mps: 0.16,
                ..fish([0.0, 2.6], Home::Sea, [14, 30], 0.30)
            },
        }
    }

    fn lives(self, here: &Habitat, by_colony: bool) -> bool {
        let ways = self.ways();
        let within = |[a, b]: [f64; 2], v: f64| (a..=b).contains(&v);
        let water = match ways.home {
            Home::Sea => here.water == Water::Sea,
            Home::Reef => here.water == Water::Sea && here.has_reefs(),
            Home::Fresh => here.water != Water::Sea,
            // Turtles of the river go down it into the brackish water.
            Home::Wild if here.tidal && self == Swimmer::PondTurtle => true,
            Home::Wild => !matches!(here.water, Water::Sea | Water::Canal),
            Home::Any => true,
        };
        water
            && !here.lifeless()
            && within(ways.ma, here.age.myr())
            && within(ways.warmth_c, here.warmth_c())
            && match self {
                Swimmer::Penguin => by_colony,
                // In the lowlands' slow rivers, and in the shields' swift ones too.
                Swimmer::ElectricEel => {
                    let areas = &RANGES.electric_eel;
                    ranges::any(areas, here.age, here.lat_deg, here.lon_deg)
                }
                Swimmer::Manatee => {
                    ranges::any(&RANGES.manatee, here.age, here.lat_deg, here.lon_deg)
                }
                Swimmer::Platypus => {
                    ranges::any(&RANGES.platypus, here.age, here.lat_deg, here.lon_deg)
                }
                Swimmer::FireflySquid => {
                    let areas = &RANGES.firefly_squid;
                    ranges::any(areas, here.age, here.lat_deg, here.lon_deg)
                }
                _ => true,
            }
    }
}

/// The side of a home tile (m).
pub const HOME_M: f64 = 18.0;
/// Shoals are kept in tiles whose middle is this near (m) the nymph.
pub const SHOAL_REACH_M: f64 = 42.0;
/// Penguins swim within this distance (m) of their colony.
pub const COLONY_REACH_M: f64 = 1_200.0;
/// The nymph is given this much room (m).
const ROOM_M: f64 = 1.1;

/// The home tiles round `eye` (region-local m).
pub fn homes_round(eye: DVec2, sight_m: f64) -> Vec<IVec2> {
    let reach = SHOAL_REACH_M.min(sight_m * 1.6 + HOME_M / 2.0);
    let lo = ((eye - reach) / HOME_M).floor().as_ivec2();
    let hi = ((eye + reach) / HOME_M).floor().as_ivec2();
    (lo.y..=hi.y)
        .flat_map(|y| (lo.x..=hi.x).map(move |x| IVec2::new(x, y)))
        .filter(|t| ((t.as_dvec2() + 0.5) * HOME_M).distance(eye) <= reach)
        .collect()
}

fn unit(seed: u32, k: u32) -> f64 {
    let mut h = seed ^ k.wrapping_mul(0x9e37_79b9);
    for m in [0x2c1b_3c6d_u32, 0x297a_2d39] {
        h ^= h >> 15;
        h = h.wrapping_mul(m);
    }
    f64::from(h ^ (h >> 16)) / f64::from(u32::MAX)
}

/// The shallowest water (m) the smallest fish swim in.
const SHOAL_M: f64 = 0.3;

/// How high the middle of something of the bed is over it, for its length: a crab's on its legs.
const OFF_THE_BED: f64 = 0.155;

/// How wide (share) the loops are that a shoal tries in turn, narrower in a canal or a stream.
const ROOMS: [f64; 3] = [1.0, 0.55, 0.3];
/// The places it tries for each, in fresh water.
const TRIES: u32 = 4;
/// Over deep water those of the middle keep within this far (m) of the surface.
const TOP_M: f64 = 12.0;
/// Those of the dark water keep between these depths (m), where a firefly squid spends the night.
const DARK_M: [f64; 2] = [20.0, 48.0];

/// Where a seahorse's tail holds on, ahead of its middle and up from it, in its lengths.
pub const SEAHORSE_HOLD: DVec2 = DVec2::new(0.045, -0.38);
/// The least height (m) of the seagrass it holds on to, and how far up it does (share).
const HOLD_TALL_M: f32 = 0.24;
const HOLD_UP: f64 = 0.35;
/// How long (s) it holds on to one clump before it swims to the next.
const HOLD_S: f64 = 28.0;
/// The most of them in a shoal.
const HANGERS: usize = 2;

/// Where the members of a held shoal hold on: each goes between two places (region-local m).
type Holds = [[DVec3; 2]; HANGERS];

/// One school, or one animal on its own.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shoal {
    pub kind: Swimmer,
    /// The middle of its loop (region-local m).
    pub home: DVec2,
    pub count: u32,
    pub seed: u32,
    /// How wide its loop and the shoal are, as a share of what they are in open water.
    room: f64,
    /// Between these heights (m) there is water all along its loop.
    low_m: f64,
    high_m: f64,
    /// For those that hold on to plants.
    holds: Option<Holds>,
}

/// How one of a shoal swims at a moment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SwimPose {
    /// Its middle (region-local m).
    pub at: DVec3,
    /// The way it faces (a unit vector, level).
    pub heading: DVec2,
    /// Nose up (radians).
    pub pitch: f64,
    /// Where its limbs or tail are in their beat (radians).
    pub beat: f64,
}

/// The places near `home` where a shoal of up to `count` can hold on, and how many find one.
/// `plants` gives what grows on a small plot and the height (m) of its foot.
fn holds_near(
    home: DVec2,
    count: u32,
    reach_m: f64,
    plants: &impl Fn(IVec2) -> Vec<(Growth, f64)>,
) -> Option<(Holds, u32)> {
    let side = Plot::Small.tile_m();
    let lo = ((home - reach_m) / side).floor().as_ivec2();
    let hi = ((home + reach_m) / side).floor().as_ivec2();
    let plots = (lo.y..=hi.y).flat_map(|y| (lo.x..=hi.x).map(move |x| IVec2::new(x, y)));
    let mut places: Vec<DVec3> = plots
        .flat_map(plants)
        .filter(|(g, _)| g.kind == Grown::Seagrass && g.tall_m >= HOLD_TALL_M)
        .filter(|(g, _)| g.at.distance(home) < reach_m)
        .map(|(g, foot_m)| g.at.extend(foot_m + HOLD_UP * f64::from(g.tall_m)).xzy())
        .collect();
    // The nearest to `from` of those left.
    let mut nearest = |from: DVec2| {
        let away = |p: &DVec3| p.xz().distance_squared(from);
        let k = (0..places.len()).min_by(|a, b| away(&places[*a]).total_cmp(&away(&places[*b])))?;
        Some(places.swap_remove(k))
    };
    let mut pair = || {
        let first = nearest(home)?;
        Some([first, nearest(first.xz())?])
    };
    let first = pair()?;
    let more = (count > 1).then(pair).flatten();
    Some((
        [first, more.unwrap_or(first)],
        1 + u32::from(more.is_some()),
    ))
}

impl Swimmer {
    /// The seed of this kind's shoal in `tile`, if the tile is one of its homes.
    fn at_home(self, tile: IVec2) -> Option<u32> {
        let tag = (self as u32 + 1).wrapping_mul(0x85eb_ca6b);
        let seed = (tile.x as u32).wrapping_mul(0x9e37_79b1)
            ^ (tile.y as u32).wrapping_mul(0xc2b2_ae3d).rotate_left(11)
            ^ tag;
        (unit(seed, 0) < self.ways().share).then_some(seed)
    }
}

/// The shoals at home in `tile`. `column` is the water at a point; `plants` gives what grows on a
/// small plot ([`Plot::Small`]) with the height (m) of its foot.
pub fn shoals(
    tile: IVec2,
    here: &Habitat,
    by_colony: bool,
    column: impl Fn(DVec2) -> Option<Column>,
    plants: impl Fn(IVec2) -> Vec<(Growth, f64)>,
) -> Vec<Shoal> {
    Swimmer::ALL
        .into_iter()
        .filter(|kind| kind.lives(here, by_colony))
        .filter_map(|kind| settle(kind, kind.at_home(tile)?, tile, here, &column, &plants))
        .collect()
}

/// The large rare animals ([`Swimmer::ROAMERS`]) whose home tiles' lower corners lie in the square
/// of `side_m` from its own lower `corner`: the same that [`shoals`] brings in there, sought ahead
/// so they can be marked from the air. `here` is the water at a point as what lives in it knows it.
pub fn roamers(
    corner: DVec2,
    side_m: f64,
    here: impl Fn(DVec2) -> Habitat,
    column: impl Fn(DVec2) -> Option<Column>,
) -> Vec<Shoal> {
    let lo = corner / HOME_M;
    let hi = lo + side_m / HOME_M;
    let (lo, hi) = (lo.ceil().as_ivec2(), hi.ceil().as_ivec2());
    let tiles = (lo.y..hi.y).flat_map(|y| (lo.x..hi.x).map(move |x| IVec2::new(x, y)));
    tiles
        .flat_map(|tile| Swimmer::ROAMERS.map(|kind| (tile, kind)))
        .filter_map(|(tile, kind)| {
            let seed = kind.at_home(tile)?;
            let here = here((tile.as_dvec2() + 0.5) * HOME_M);
            if !kind.lives(&here, false) {
                return None;
            }
            settle(kind, seed, tile, &here, &column, &|_| Vec::new())
        })
        .collect()
}

/// The shoal of `kind` grown from `seed` in its home `tile`, where there is room for it.
fn settle(
    kind: Swimmer,
    seed: u32,
    tile: IVec2,
    here: &Habitat,
    column: &impl Fn(DVec2) -> Option<Column>,
    plants: &impl Fn(IVec2) -> Vec<(Growth, f64)>,
) -> Option<Shoal> {
    let ways = kind.ways();
    // Water all along the loop and as wide as the shoal, or it lives elsewhere.
    let water_round = |home: DVec2, room: f64| {
        let reach = room * (ways.loop_m + ways.spread_m);
        let ring = |n: u32, r: f64| {
            (0..n).map(move |k| home + r * DVec2::from_angle(f64::from(k) / f64::from(n) * TAU))
        };
        let looks = [home]
            .into_iter()
            .chain(ring(10, reach))
            .chain(ring(5, 0.5 * reach));
        looks
            .map(column)
            .try_fold((f64::MIN, f64::MAX), |(bed, level), c| {
                let c = c?;
                Some((bed.max(c.bed_m), level.min(c.level_m)))
            })
    };
    let held = ways.level == Level::Held;
    let (rooms, tries) = match here.water {
        Water::Sea if held => (&ROOMS[..1], TRIES),
        // The small fry keep along the beach.
        Water::Sea if kind == Swimmer::Fry => (&ROOMS[..], TRIES),
        Water::Sea => (&ROOMS[..1], 1),
        _ => (&ROOMS[..], TRIES),
    };
    let [few, many] = ways.together;
    let company = few + (unit(seed, 3) * f64::from(many - few + 1)) as u32;
    let places = rooms
        .iter()
        .flat_map(|room| (0..tries).map(move |k| (*room, k)));
    let (home, room, (bed, level), holds) = places.into_iter().find_map(|(room, k)| {
        let within = DVec2::new(unit(seed, 1 + 100 * k), unit(seed, 2 + 100 * k));
        let home = (tile.as_dvec2() + within) * HOME_M;
        let water = water_round(home, room)?;
        let holds = if held {
            Some(holds_near(home, company, ways.spread_m, plants)?)
        } else {
            None
        };
        Some((home, room, water, holds))
    })?;
    let [least, most] = ways.depth_m;
    let half_high = kind.half_high_m();
    // Those that swim free keep between two depths, however deep the bed is.
    let free = match ways.level {
        Level::Middle => Some([0.0, TOP_M]),
        Level::Dark => Some(DARK_M),
        _ => None,
    };
    let [top_m, foot_m] = free.unwrap_or([0.0, f64::MAX]);
    // It keeps this far off the bed and the surface (m), a small one less.
    let clear_m = half_high + (1.5 * half_high).min(0.12);
    // A platypus floats with its back awash.
    let clear_top_m = if kind == Swimmer::Platypus {
        half_high
    } else {
        clear_m
    };
    let high_m = level - top_m.max(clear_top_m);
    let low_m = (bed + clear_m).max(level - foot_m);
    let deep_m = level - bed;
    if deep_m < least || (deep_m > most && free.is_none()) || high_m - low_m < 0.1 {
        return None;
    }
    let count = holds.map_or(company, |(_, count)| count);
    Some(Shoal {
        kind,
        home,
        count: (room * f64::from(count)).ceil() as u32,
        seed,
        room,
        low_m,
        high_m,
        holds: holds.map(|(holds, _)| holds),
    })
}

/// How long (s) a platypus takes from one dive to the next: down for 31 s and afloat for 10.
const FORAGE_S: f64 = 41.0;

/// How high a platypus is between the bed (0) and the surface (1), `dives` dives after the start:
/// along the bed, up in 4 s, and afloat.
fn forages(dives: f64) -> f64 {
    let t = (((TAU * dives).cos() - 0.2) / 0.55).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl Shoal {
    /// The middle of the shoal at time `t` (s), and its place between the bed (0) and the surface
    /// (1).
    fn middle(&self, t: f64) -> (DVec2, f64) {
        let ways = self.kind.ways();
        let loop_m = self.room * ways.loop_m;
        let round = if unit(self.seed, 4) < 0.5 { 1.0 } else { -1.0 };
        let turn = round * ways.speed_mps / loop_m * t + TAU * unit(self.seed, 5);
        // A loop drawn out one way and never quite closed.
        let long = 0.75 + 0.25 * unit(self.seed, 6);
        let (s, c) = turn.sin_cos();
        let axis = DVec2::from_angle(TAU * unit(self.seed, 7) + 0.07 * turn);
        let at = self.home + loop_m * (axis * c + axis.perp() * s * long);
        // The dark is a deep layer, so what lives there goes up and down it more slowly.
        let climb = if ways.level == Level::Dark {
            0.10
        } else {
            0.35
        };
        let slow = (climb * turn + TAU * unit(self.seed, 8)).sin();
        let high = match ways.level {
            Level::Middle | Level::Dark => 0.5 + 0.3 * slow,
            Level::Low => 0.12 + 0.10 * slow,
            Level::Bed | Level::Held | Level::Creeps => 0.0,
            Level::Breathes if self.kind == Swimmer::Platypus => {
                forages(t / FORAGE_S + unit(self.seed, 9))
            }
            // Most of the time down, then up for a breath.
            Level::Breathes => {
                // How often it comes up (s), how short its breath is, and how low it swims.
                let (period, brief, low) = match self.kind {
                    Swimmer::Penguin => (14.0, 2, 0.15),
                    Swimmer::ElectricEel => (120.0, 10, 0.02),
                    Swimmer::Manatee => (70.0, 3, 0.10),
                    _ => (45.0, 2, 0.15),
                };
                let phase = TAU * (t / period + unit(self.seed, 9));
                (0.5 + 0.5 * phase.cos()).powi(brief) * (1.0 - low) + low
            }
        };
        (at, high)
    }

    /// Where the `member`th is at time `t`, before it gives way to anything. `bed` is the bed's
    /// height.
    fn place(&self, member: u32, t: f64, bed: &impl Fn(DVec2) -> Option<f64>) -> DVec3 {
        let ways = self.kind.ways();
        let own = |k: u32| unit(self.seed ^ member.wrapping_mul(0x632b_e5ab), 20 + k);
        // The members keep their places in the shoal, wandering a little in them.
        let lag = if self.count > 1 { 0.4 * own(0) } else { 0.0 };
        let (middle, high) = self.middle(t - lag);
        let drift = |k: u32| 0.22 * (0.7 * t * (0.6 + own(k)) + TAU * own(k + 1)).sin();
        let around = DVec2::from_angle(TAU * own(1)) * own(2).sqrt();
        let spread = if self.count > 1 {
            self.room * ways.spread_m
        } else {
            0.0
        };
        let at = middle + (around + DVec2::new(drift(3), drift(5))) * spread * 0.8;
        if ways.level == Level::Bed {
            let bed = bed(at).unwrap_or(self.low_m - 0.12);
            return at
                .extend(bed + OFF_THE_BED * f64::from(self.kind.long_m()))
                .xzy();
        }
        let deep = 0.6 * spread * (own(8) - 0.5 + drift(9));
        let y = self.low_m + (self.high_m - self.low_m) * high + deep;
        at.extend(y.clamp(self.low_m, self.high_m)).xzy()
    }

    /// The clock (s) the `member`th crab goes by: it scuttles a little way, stops, and scuttles
    /// on, never off the bed.
    fn scuttles(&self, member: u32, t: f64) -> f64 {
        /// How long (s) a run and the stop after it take, and the share of that it runs.
        const TURN_S: f64 = 7.0;
        const RUNS: f64 = 0.55;
        let own = unit(self.seed ^ member.wrapping_mul(0x632b_e5ab), 41);
        let turns = t / TURN_S + own;
        let run = (turns.rem_euclid(1.0) / RUNS).min(1.0);
        TURN_S * (turns.floor() + run * run * (3.0 - 2.0 * run))
    }

    /// How the `member`th of a held shoal hangs on to its plant at time `t` (s), or swims upright
    /// from one of its two to the other. It trusts to its looks: it doesn't give way.
    fn hang(&self, holds: &Holds, member: u32, t: f64) -> SwimPose {
        /// The share of the way it takes to turn into it, and out of it again.
        const TURN: f64 = 0.35;
        let own = |k: u32| unit(self.seed ^ member.wrapping_mul(0x632b_e5ab), 20 + k);
        let [a, b] = holds[member as usize % HANGERS];
        let swim_s = a.distance(b) / self.kind.ways().speed_mps + 7.0;
        let turns = t / (HOLD_S + swim_s) + 2.0 * own(0);
        let (from, to) = if turns.rem_euclid(2.0) < 1.0 {
            (a, b)
        } else {
            (b, a)
        };
        // How far on its way it is: 0 while it holds on.
        let held = HOLD_S / (HOLD_S + swim_s);
        let way = ((turns.rem_euclid(1.0) - held) / (1.0 - held)).max(0.0);
        let ease = |x: f64| {
            let x = x.clamp(0.0, 1.0);
            x * x * (3.0 - 2.0 * x)
        };
        // It looks about slowly while it holds on, and ahead when it swims.
        let rest = TAU * own(1);
        let looks = 0.7 * (0.13 * t + TAU * own(2)).sin();
        let along = (to - from).xz();
        let turn = (along.to_angle() - rest + 0.5 * TAU).rem_euclid(TAU) - 0.5 * TAU;
        let swims = ease(way / TURN) * ease((1.0 - way) / TURN);
        let heading = DVec2::from_angle(rest + swims * turn + (1.0 - swims) * looks);
        // The swell rocks it on its hold; it leans into its way.
        let pitch = 0.07 * (0.9 * t + TAU * own(3)).sin() - 0.22 * swims;
        let tail = from.lerp(to, ease(way)) + DVec3::Y * 0.10 * (0.5 * TAU * way).sin();
        let hold = DVec2::from_angle(pitch).rotate(SEAHORSE_HOLD * f64::from(self.kind.long_m()));
        SwimPose {
            at: tail - (heading * hold.x).extend(hold.y).xzy(),
            heading,
            pitch,
            beat: TAU * (t / self.kind.beat_s() + own(4)),
        }
    }

    /// How the `member`th of those that creep lies on the bed at time `t` (s): flat on its slope,
    /// and too slow to give way.
    fn creep(&self, member: u32, t: f64, bed: &impl Fn(DVec2) -> Option<f64>) -> SwimPose {
        const NEAR_M: f64 = 0.3;
        let ways = self.kind.ways();
        let own = |k: u32| unit(self.seed ^ member.wrapping_mul(0x632b_e5ab), 20 + k);
        let place = DVec2::from_angle(TAU * own(0)) * own(1).sqrt() * ways.spread_m;
        let place = self.home + self.room * place;
        let round = TAU * own(2) + ways.speed_mps / ways.loop_m * t;
        let at = place + self.room * ways.loop_m * DVec2::from_angle(round);
        let height = |p| bed(p).unwrap_or(self.low_m - 0.12);
        let rise = |way: DVec2| (height(place + NEAR_M * way) - height(place - NEAR_M * way)) / 2.0;
        let slope = DVec2::new(rise(DVec2::X), rise(DVec2::Y)) / NEAR_M;
        // It faces up the slope, if there is one.
        let heading = if slope.length() > 0.03 {
            slope.normalize()
        } else {
            DVec2::from_angle(TAU * own(3))
        };
        SwimPose {
            at: at.extend(height(at) + 0.01).xzy(),
            heading,
            pitch: slope.length().atan().min(0.9),
            beat: 0.0,
        }
    }

    /// How the `member`th swims at time `t` (s), giving way to the nymph at `eye`.
    pub fn pose(
        &self,
        member: u32,
        t: f64,
        eye: Option<DVec3>,
        bed: impl Fn(DVec2) -> Option<f64>,
    ) -> SwimPose {
        const AHEAD_S: f64 = 0.25;
        if let Some(holds) = &self.holds {
            return self.hang(holds, member, t);
        }
        if self.kind.ways().level == Level::Creeps {
            return self.creep(member, t, &bed);
        }
        let t = if self.kind == Swimmer::Crab {
            self.scuttles(member, t)
        } else {
            t
        };
        let here = self.place(member, t, &bed);
        let ahead = self.place(member, t + AHEAD_S, &bed) - here;
        let level = DVec2::new(ahead.x, ahead.z);
        let mut heading = level.normalize_or(DVec2::X);
        // A crab goes sideways.
        if self.kind == Swimmer::Crab {
            heading = heading.perp();
        }
        let pitch = match self.kind {
            Swimmer::Crab => {
                let reach = 0.5 * f64::from(self.kind.long_m());
                let at = DVec2::new(here.x, here.z);
                let fall = bed(at + reach * heading).zip(bed(at - reach * heading));
                fall.map_or(0.0, |(fore, aft)| ((fore - aft) / (2.0 * reach)).atan())
            }
            Swimmer::Trilobite
            | Swimmer::Jellyfish
            | Swimmer::CombJelly
            | Swimmer::Ammonite
            | Swimmer::Octopus => 0.0,
            _ => ahead.y.atan2(level.length().max(0.02)).clamp(-0.9, 0.9),
        };
        let room = ROOM_M + 0.5 * f64::from(self.kind.long_m());
        let away = eye.map_or(DVec3::ZERO, |eye| {
            let off = here - eye;
            let near = off.length();
            let push = 0.7 * (room - near).max(0.0);
            // Something on the bed only sidles.
            let up = if self.kind.ways().level == Level::Bed {
                0.0
            } else {
                1.0
            };
            off.normalize_or(DVec3::X) * push * DVec3::new(1.0, up, 1.0)
        });
        let mut at = here + away;
        if self.kind.ways().level != Level::Bed {
            at.y = at.y.clamp(self.low_m, self.high_m);
        } else if let Some(bed) = bed(DVec2::new(at.x, at.z)) {
            at.y = bed + OFF_THE_BED * f64::from(self.kind.long_m());
        }
        // One that lies along the bed keeps its tail off it as it rises, and its head under water.
        let half_long = 0.5 * f64::from(self.kind.long_m());
        let clear = (at.y - self.low_m).min(self.high_m - at.y).max(0.0) + self.kind.half_high_m();
        let steepest = (clear / half_long).min(1.0).asin();
        let pitch = pitch.clamp(-steepest, steepest);
        let own = unit(self.seed ^ member.wrapping_mul(0x632b_e5ab), 40);
        SwimPose {
            at,
            heading,
            pitch,
            beat: TAU * (t / self.kind.beat_s() * (0.9 + 0.2 * own) + own),
        }
    }
}

impl Swimmer {
    /// One beat of its tail, its flippers, its legs or its bell (s): the longer the slower.
    fn beat_s(self) -> f64 {
        match self {
            Swimmer::Jellyfish => 2.6,
            Swimmer::Ammonite => 2.2,
            Swimmer::SeaTurtle => 2.8,
            Swimmer::PondTurtle => 1.3,
            Swimmer::Platypus => 0.75,
            Swimmer::Penguin => 0.55,
            Swimmer::Crab => 0.8,
            Swimmer::Trilobite => 1.0,
            // The fin on its back is a blur.
            Swimmer::Seahorse => 0.14,
            Swimmer::Octopus => 4.5,
            Swimmer::Swordfish => 1.3,
            Swimmer::Hammerhead => 2.2,
            Swimmer::CombJelly => 3.0,
            Swimmer::FireflySquid => 0.9,
            fish => 0.28 + 0.9 * f64::from(fish.long_m()),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;
    use crate::deep_time::{StopCatalog, YearsBp};
    use crate::region::biome::BiomeClass;
    use crate::vegetation::bed_life::growths;

    fn here(water: Water, ma: f64, lat_deg: f64) -> Habitat {
        Habitat {
            water,
            age: YearsBp(ma * 1e6),
            biome: BiomeClass::TemperateBroadleaf,
            lat_deg,
            lon_deg: 0.0,
            clear: true,
            brisk: false,
            tidal: false,
        }
    }

    /// Seagrass over sand on the bed of [`column`].
    fn meadow(here: Habitat) -> impl Fn(IVec2) -> Vec<(Growth, f64)> {
        move |plot| {
            let bed = |p| column(p).map(|c| c.bed_m);
            let sand = |p| Some(([0.0, 1.0, 0.0, 0.0], -bed(p)?));
            growths(plot, Plot::Small, &here, sand)
                .into_iter()
                .map(|g| (g, bed(g.at).unwrap()))
                .collect()
        }
    }

    fn bare(_: IVec2) -> Vec<(Growth, f64)> {
        Vec::new()
    }

    /// Water 12 m deep whose bed slopes a little.
    fn column(p: DVec2) -> Option<Column> {
        Some(Column {
            bed_m: -12.0 + 0.01 * p.x,
            level_m: 0.0,
        })
    }

    fn all(here: &Habitat, colony: bool) -> Vec<Shoal> {
        by_tile(here, colony).flatten().collect()
    }

    fn by_tile(here: &Habitat, colony: bool) -> impl Iterator<Item = Vec<Shoal>> + '_ {
        (0..900).map(move |k| {
            let tile = IVec2::new(k % 30 - 15, k / 30 - 15);
            shoals(tile, here, colony, column, meadow(*here))
        })
    }

    fn kinds(here: &Habitat, colony: bool) -> HashSet<Swimmer> {
        all(here, colony).iter().map(|s| s.kind).collect()
    }

    /// 2026-12-24: crabs swam up off the bed, as only a few kinds do.
    #[test]
    fn a_crab_scuttles_on_the_bed_and_stops() {
        let slope = |p: DVec2| -5.0 + 0.1 * p.x;
        let column = |p: DVec2| {
            Some(Column {
                bed_m: slope(p),
                level_m: 0.0,
            })
        };
        let water = here(Water::Sea, 0.0, 20.0);
        let homes = (0..400).map(|k| IVec2::new(k % 20, k / 20));
        let homes = homes.filter(|t| (0..3).contains(&t.x));
        let crab = homes
            .flat_map(|t| shoals(t, &water, false, column, |_| Vec::new()))
            .find(|s| s.kind == Swimmer::Crab)
            .expect("a crab");
        let pose = |t| crab.pose(0, t, None, |p| Some(slope(p)));
        let (mut still, mut quick, mut askew) = (0, 0, 0);
        for i in 0..1000 {
            let (a, b) = (pose(f64::from(i) * 0.05), pose(f64::from(i + 1) * 0.05));
            let over = a.at.y - slope(DVec2::new(a.at.x, a.at.z));
            assert!((0.0..0.04).contains(&over), "{over}");
            let went = b.at - a.at;
            let mps = went.length() / 0.05;
            assert!(mps < 1.6, "{mps}");
            still += u32::from(mps < 1e-6);
            if mps > 0.1 {
                quick += 1;
                let way = DVec2::new(went.x, went.z).normalize();
                // Where it turns on the spot it may be a little off.
                askew += u32::from(way.dot(a.heading).abs() > 0.35);
            }
        }
        assert!(still > 300 && quick > 200, "{still} {quick}");
        assert!(20 * askew < quick, "it goes sideways: {askew} of {quick}");
    }

    #[test]
    fn every_kind_keeps_to_its_age_and_water() {
        use Swimmer::*;
        let reef = kinds(&here(Water::Sea, 0.0, 12.0), false);
        for k in [
            Fry, ReefFish, Bream, Jellyfish, SeaTurtle, Crab, Seahorse, SeaStar, Octopus,
        ] {
            assert!(reef.contains(&k), "{reef:?}");
        }
        for k in [
            Perch, Carp, Trout, Tetra, Penguin, Ammonite, Trilobite, Ganoid,
        ] {
            assert!(!reef.contains(&k), "{k:?}");
        }
        let lake = kinds(&here(Water::Lake, 0.0, 50.0), false);
        assert_eq!(lake, HashSet::from([Fry, Perch, Carp, Trout, PondTurtle]));
        let hudson = Habitat {
            tidal: true,
            ..here(Water::Sea, 0.0, 40.8)
        };
        let mut sea = kinds(&here(Water::Sea, 0.0, 40.8), false);
        assert!(sea.insert(PondTurtle));
        assert_eq!(kinds(&hudson, false), sea);
        let canal = kinds(&here(Water::Canal, 0.0, 50.0), false);
        assert_eq!(canal, HashSet::from([Fry, Perch, Carp]));
        let chalk = kinds(&here(Water::Sea, 100.0, 10.0), false);
        assert!(chalk.contains(&Ammonite) && chalk.contains(&SeaTurtle));
        assert!(!chalk.contains(&ReefFish) && !chalk.contains(&Trilobite));
        let devonian = kinds(&here(Water::Sea, 400.0, 10.0), false);
        for k in [Placoderm, Trilobite, Ammonite, Ganoid, Jellyfish, SeaStar] {
            assert!(devonian.contains(&k), "{devonian:?}");
        }
        assert!(!devonian.contains(&Fry) && !devonian.contains(&Crab));
        assert!(devonian.contains(&CombJelly));
        // The great dying took the trilobites.
        assert!(!kinds(&here(Water::Sea, 250.0, 10.0), false).contains(&Trilobite));
        assert_eq!(
            kinds(&here(Water::Sea, 540.0, 10.0), false),
            HashSet::from([Jellyfish, Trilobite])
        );
    }

    /// The rare ones of the 36 km² round the origin, in water `deep_m` deep.
    fn roaming(here: Habitat, deep_m: f64) -> Vec<Shoal> {
        roamers(
            DVec2::splat(-3_000.0),
            6_000.0,
            |_| here,
            |_| Some(flat(deep_m)),
        )
    }

    fn flat(deep_m: f64) -> Column {
        Column {
            bed_m: -deep_m,
            level_m: 0.0,
        }
    }

    #[test]
    fn mantas_are_rare_and_roam_warm_seas() {
        let of = |here, deep_m| {
            let all = roaming(here, deep_m);
            all.iter().filter(|s| s.kind == Swimmer::MantaRay).count()
        };
        // One party to a square kilometre or so.
        let reef = of(here(Water::Sea, 0.0, 12.0), 15.0);
        assert!((15..60).contains(&reef), "{reef}");
        assert_eq!(of(here(Water::Sea, 0.0, 12.0), 3.0), 0);
        assert_eq!(of(here(Water::Sea, 0.0, 55.0), 15.0), 0);
        assert_eq!(of(here(Water::Sea, 50.0, 12.0), 15.0), 0);
        assert_eq!(of(amazon(), 15.0), 0);
    }

    #[test]
    fn swordfish_keep_to_deep_water_and_hammerheads_to_warm() {
        let of = |kind, ma, lat, deep_m| {
            let all = roaming(here(Water::Sea, ma, lat), deep_m);
            all.iter().filter(|s| s.kind == kind).count()
        };
        use Swimmer::{Hammerhead, Swordfish};
        for (kind, ma, lat, deep_m) in [
            (Swordfish, 0.0, 40.0, 40.0),
            (Swordfish, 5.0, 12.0, 300.0),
            (Hammerhead, 0.0, 12.0, 8.0),
            (Hammerhead, 40.0, 12.0, 300.0),
        ] {
            let found = of(kind, ma, lat, deep_m);
            assert!((8..50).contains(&found), "{kind:?} {ma} {lat}: {found}");
        }
        assert_eq!(of(Swordfish, 0.0, 40.0, 8.0), 0);
        assert_eq!(of(Swordfish, 0.0, 70.0, 40.0), 0);
        assert_eq!(of(Swordfish, 40.0, 12.0, 40.0), 0);
        assert_eq!(of(Hammerhead, 0.0, 55.0, 40.0), 0);
        assert_eq!(of(Hammerhead, 66.0, 12.0, 40.0), 0);
    }

    #[test]
    fn firefly_squid_swarm_in_the_dark_round_japan() {
        let swarms = |lat_deg, lon_deg, deep_m| {
            let sea = Habitat {
                lat_deg,
                lon_deg,
                ..here(Water::Sea, 0.0, 0.0)
            };
            let all = (0..200)
                .flat_map(|k| shoals(IVec2::new(k, 0), &sea, false, |_| Some(flat(deep_m)), bare));
            all.filter(|s| s.kind == Swimmer::FireflySquid)
                .collect::<Vec<_>>()
        };
        for deep_m in [30.0, 900.0] {
            // Toyama Bay.
            let met = swarms(37.0, 137.3, deep_m);
            assert!(met.len() > 30, "{}", met.len());
            for shoal in met.iter().take(10) {
                for k in 0..200 {
                    let at = shoal.pose(k % shoal.count, f64::from(k), None, |_| Some(-deep_m));
                    assert!((-48.0..=-20.0).contains(&at.at.y), "{at:?}");
                }
            }
        }
        assert!(swarms(37.0, 137.3, 15.0).is_empty());
        assert!(swarms(37.0, -122.5, 30.0).is_empty());
    }

    #[test]
    fn platypuses_live_in_eastern_australias_rivers_alone() {
        let live = |water, year: f64, lat, lon_deg| {
            let place = Habitat {
                lon_deg,
                age: YearsBp(year),
                ..here(water, 0.0, lat)
            };
            Swimmer::Platypus.lives(&place, false)
        };
        let creek = Water::River { half_width_m: 6.0 };
        // Eungella, the Yarra, Lake Lea, King Island.
        for (lat, lon) in [
            (-21.1, 148.5),
            (-37.7, 145.2),
            (-41.5, 146.0),
            (-39.9, 144.0),
        ] {
            assert!(live(creek, 0.0, lat, lon) && live(Water::Lake, 1e5, lat, lon));
            assert!(!live(Water::Canal, 0.0, lat, lon) && !live(Water::Sea, 0.0, lat, lon));
            assert!(!live(creek, 3e5, lat, lon), "{lat} {lon}: too early");
        }
        // Perth, Alice Springs, Darwin, New Zealand, England.
        for (lat, lon) in [
            (-32.0, 116.0),
            (-23.7, 133.9),
            (-12.5, 131.0),
            (-41.0, 175.0),
            (51.5, 0.0),
        ] {
            assert!(!live(creek, 0.0, lat, lon), "{lat} {lon}");
        }
        // Gone from Adelaide, and brought to Kangaroo Island.
        let in_year = |year, lat, lon| live(creek, YearsBp::of_year(year).0, lat, lon);
        assert!(in_year(1857, -34.9, 138.7) && !in_year(1950, -34.9, 138.7));
        assert!(!in_year(1900, -35.9, 136.8) && in_year(1950, -35.9, 136.8));
    }

    #[test]
    fn a_platypus_works_along_the_bed_and_floats_between_two_dives() {
        let place = Habitat {
            lon_deg: 146.0,
            ..here(Water::Lake, 0.0, -41.5)
        };
        let deep_m = 1.6;
        let found = (0..400).find_map(|k| {
            let tile = IVec2::new(k % 20, k / 20);
            let all = shoals(tile, &place, false, |_| Some(flat(deep_m)), bare);
            all.into_iter().find(|s| s.kind == Swimmer::Platypus)
        });
        let platypus = found.expect("a platypus");
        let level_m = flat(deep_m).level_m;
        let (mut afloat, mut low) = (0, 0);
        let step_s = 0.05;
        let turns = (3.0 * FORAGE_S / step_s) as u32;
        let depth = |i: u32| {
            let pose = platypus.pose(0, f64::from(i) * step_s, None, |_| Some(level_m - deep_m));
            level_m - pose.at.y
        };
        for i in 0..turns {
            let d = depth(i);
            assert!((0.03..deep_m - 0.05).contains(&d), "{d}");
            assert!((depth(i + 1) - d).abs() < 0.8 * step_s, "it bobs up");
            afloat += u32::from(d < 0.08);
            low += u32::from(d > 0.8 * deep_m);
        }
        let share = |n: u32| f64::from(n) / f64::from(turns);
        assert!((0.2..0.35).contains(&share(afloat)), "{}", share(afloat));
        assert!(share(low) > 0.5, "{}", share(low));
    }

    #[test]
    fn manatees_graze_warm_shallows_on_both_sides_of_the_atlantic() {
        let live = |water, ma, lat, lon_deg, deep_m| {
            let place = Habitat {
                biome: BiomeClass::TropicalRainforest,
                lon_deg,
                ..here(water, ma, lat)
            };
            let all = roaming(place, deep_m);
            all.iter().any(|s| s.kind == Swimmer::Manatee)
        };
        let river = Water::River { half_width_m: 80.0 };
        // Florida, Belize, the Amazon, the Orinoco, the Gambia, the Niger's delta.
        for (water, lat, lon) in [
            (Water::Sea, 27.8, -82.6),
            (Water::Sea, 17.5, -88.1),
            (river, -3.2, -60.0),
            (river, 8.2, -63.5),
            (river, 13.4, -16.0),
            (Water::Sea, 4.4, 6.5),
        ] {
            assert!(live(water, 0.0, lat, lon, 3.0), "{lat} {lon}");
            assert!(!live(water, 0.0, lat, lon, 30.0), "{lat} {lon}: too deep");
            assert!(!live(water, 20.0, lat, lon, 3.0), "{lat} {lon}: too early");
        }
        // The Pacific side, Hawaii, the Red Sea, Queensland.
        for (lat, lon) in [(8.5, -79.8), (21.0, -157.0), (22.0, 38.0), (-18.0, 146.5)] {
            assert!(!live(Water::Sea, 0.0, lat, lon, 3.0), "{lat} {lon}");
        }
        // They were in South America before they reached Florida.
        assert!(live(river, 5.0, -3.2, -60.0, 3.0));
        assert!(!live(Water::Sea, 5.0, 27.8, -82.6, 3.0));
    }

    #[test]
    fn a_marked_roamer_is_the_one_met_under_the_water() {
        let sea = here(Water::Sea, 0.0, 12.0);
        let marked = roaming(sea, 15.0);
        assert!(marked.len() > 10);
        for shoal in marked {
            let tile = (shoal.home / HOME_M).floor().as_ivec2();
            let met = shoals(tile, &sea, false, |_| Some(flat(15.0)), bare);
            assert!(met.contains(&shoal), "{shoal:?}");
        }
        // Tiles side by side share none and miss none.
        let part = |x: f64, y: f64| {
            roamers(DVec2::new(x, y), 3_000.0, |_| sea, |_| Some(flat(15.0))).len()
        };
        let parts = part(-3e3, -3e3) + part(0.0, -3e3) + part(-3e3, 0.0) + part(0.0, 0.0);
        assert_eq!(parts, roaming(sea, 15.0).len());
    }

    /// A lake of the flood plain near Manaus.
    fn amazon() -> Habitat {
        Habitat {
            biome: BiomeClass::TropicalRainforest,
            lon_deg: -60.0,
            ..here(Water::Lake, 0.0, -3.2)
        }
    }

    #[test]
    fn nothing_swims_in_the_dead_sea() {
        let galilee = Habitat {
            biome: BiomeClass::HotDesert,
            lon_deg: 35.6,
            ..here(Water::Lake, 0.0, 32.8)
        };
        assert!(!kinds(&galilee, false).is_empty());
        for ma in [0.0, 0.021, 1.0] {
            let dead = Habitat {
                age: YearsBp(ma * 1e6),
                lat_deg: 31.45,
                lon_deg: 35.45,
                ..galilee
            };
            assert!(kinds(&dead, false).is_empty() && roaming(dead, 5.0).is_empty());
        }
    }

    #[test]
    fn electric_eels_live_only_in_warm_wild_water_in_south_america() {
        let eels = |here: Habitat| kinds(&here, false).contains(&Swimmer::ElectricEel);
        let river = Water::River { half_width_m: 40.0 };
        let at = |lat_deg, lon_deg| Habitat {
            water: river,
            lat_deg,
            lon_deg,
            ..amazon()
        };
        assert!(eels(amazon()));
        // The Orinoco's plains, the Suriname River, the Xingu.
        for (lat, lon) in [(7.9, -67.5), (5.0, -55.2), (-3.5, -52.0)] {
            assert!(eels(at(lat, lon)), "{lat} {lon}");
        }
        // The Congo, the Mekong, Florida, the Magdalena, the Paraná.
        for (lat, lon) in [
            (-1.0, 18.0),
            (12.0, 105.0),
            (26.0, -81.0),
            (8.5, -74.5),
            (-27.5, -59.0),
        ] {
            assert!(!eels(at(lat, lon)), "{lat} {lon}");
        }
        let ages = |ma: f64| Habitat {
            age: YearsBp(ma * 1e6),
            ..amazon()
        };
        assert!(eels(ages(5.0)) && !eels(ages(10.0)));
        assert!(eels(Habitat {
            brisk: true,
            ..at(-3.5, -52.0)
        }));
        for not in [
            Habitat {
                water: Water::Sea,
                ..amazon()
            },
            Habitat {
                water: Water::Canal,
                ..amazon()
            },
            Habitat {
                biome: BiomeClass::Alpine,
                ..amazon()
            },
        ] {
            assert!(!eels(not), "{not:?}");
        }
    }

    #[test]
    fn an_electric_eel_lies_low_and_comes_up_to_breathe_without_touching_the_bed() {
        let bed = |p: DVec2| column(p).map(|c| c.bed_m);
        let eel = all(&amazon(), false)
            .into_iter()
            .find(|s| s.kind == Swimmer::ElectricEel)
            .expect("an eel");
        let half = 0.5 * f64::from(eel.kind.long_m());
        let (mut low, mut top) = (0, f64::MIN);
        for k in 0..1600 {
            let p = eel.pose(0, f64::from(k) * 0.1, None, bed);
            let rise = half * p.pitch.sin().abs();
            assert!(p.at.y - rise > bed(p.at.xz()).unwrap(), "{k}: {p:?}");
            assert!(p.at.y + rise < 0.0, "{k}: {p:?}");
            low += u32::from(p.at.y < eel.low_m + 1.0);
            top = top.max(p.at.y);
        }
        assert!(low > 1000, "low for {low} of 1600");
        assert!(top > -0.5, "{top}");
    }

    #[test]
    fn seahorses_hold_on_to_seagrass() {
        let sea = here(Water::Sea, 0.0, 40.0);
        let plants = meadow(sea);
        let found: Vec<_> = all(&sea, false)
            .into_iter()
            .filter(|s| s.kind == Swimmer::Seahorse)
            .collect();
        assert!(found.len() > 100, "{}", found.len());
        assert!(found.iter().any(|s| s.count == 1) && found.iter().any(|s| s.count == 2));
        let bed = |p: DVec2| column(p).map(|c| c.bed_m);
        for shoal in found.iter().take(12) {
            let mut held = 0;
            for k in 0..600 {
                let pose = shoal.pose(0, f64::from(k) * 0.2, None, bed);
                let hold = DVec2::from_angle(pose.pitch)
                    .rotate(SEAHORSE_HOLD * f64::from(shoal.kind.long_m()));
                let tail = pose.at + (pose.heading * hold.x).extend(hold.y).xzy();
                let plot = (tail.xz() / Plot::Small.tile_m()).floor().as_ivec2();
                let near = |(g, foot): &(Growth, f64)| {
                    let on = tail.y - foot;
                    g.kind == Grown::Seagrass
                        && g.at.distance(tail.xz()) < 0.01
                        && (0.05..f64::from(g.tall_m)).contains(&on)
                };
                held += u32::from(plants(plot).iter().any(near));
            }
            assert!((300..600).contains(&held), "held {held} of 600");
        }
        // None over bare sand, in cold water, or before the oldest known.
        let none = |here: Habitat| !kinds(&here, false).contains(&Swimmer::Seahorse);
        assert!(none(self::here(Water::Sea, 0.0, 62.0)));
        assert!(none(self::here(Water::Sea, 20.0, 10.0)));
        let bare = (0..400).flat_map(|k| shoals(IVec2::new(k, 0), &sea, false, column, bare));
        assert!(bare.into_iter().all(|s| s.kind != Swimmer::Seahorse));
    }

    #[test]
    fn sea_stars_lie_flat_on_the_bed_and_hardly_move() {
        let slope = |p: DVec2| Some(-12.0 + 0.2 * p.x + 0.1 * p.y);
        let stars = all(&here(Water::Sea, 0.0, 62.0), false);
        let stars: Vec<_> = stars
            .iter()
            .filter(|s| s.kind == Swimmer::SeaStar)
            .collect();
        assert!(stars.len() > 200, "{}", stars.len());
        for star in stars.iter().take(30) {
            for member in 0..star.count {
                let pose =
                    |t: f64| star.pose(member, t, Some(star.home.extend(-11.9).xzy()), slope);
                let (p, later) = (pose(0.0), pose(10.0));
                assert!((p.at.y - slope(p.at.xz()).unwrap()).abs() < 0.02);
                assert!(p.at.distance(later.at) < 0.05);
                assert!((p.pitch.tan() - 0.05f64.sqrt()).abs() < 1e-6, "{p:?}");
                assert!(p.heading.dot(DVec2::new(2.0, 1.0).normalize()) > 0.999);
            }
        }
    }

    #[test]
    fn a_seahorse_turns_smoothly() {
        let sea = here(Water::Sea, 0.0, 30.0);
        let bed = |p: DVec2| column(p).map(|c| c.bed_m);
        let shoals = all(&sea, false);
        let some = shoals.iter().filter(|s| s.kind == Swimmer::Seahorse);
        for shoal in some.take(20) {
            for k in 0..1500 {
                let pose = |k: i32| shoal.pose(0, f64::from(k) * 0.05, None, bed);
                let (a, b) = (pose(k), pose(k + 1));
                assert!(
                    a.heading.angle_to(b.heading).abs() < 0.12,
                    "{k}: {a:?} {b:?}"
                );
                assert!((a.pitch - b.pitch).abs() < 0.03, "{k}");
            }
        }
    }

    #[test]
    fn penguins_swim_only_near_their_colony() {
        let south = here(Water::Sea, 0.0, -62.0);
        assert!(!kinds(&south, false).contains(&Swimmer::Penguin));
        let near: Vec<_> = all(&south, true)
            .into_iter()
            .filter(|s| s.kind == Swimmer::Penguin)
            .collect();
        assert!(near.len() > 100);
        assert!(near.iter().all(|s| (4..=8).contains(&s.count)));
    }

    #[test]
    fn every_stop_has_something_swimming_in_its_sea() {
        for stop in StopCatalog::shipped().stops() {
            let sea = here(Water::Sea, stop.age.myr(), 10.0);
            assert!(
                by_tile(&sea, false).any(|s| !s.is_empty()),
                "{:?}",
                stop.age
            );
        }
    }

    #[test]
    fn nothing_leaves_the_water_or_jumps() {
        let bed = |p: DVec2| column(p).map(|c| c.bed_m);
        let seas = [
            here(Water::Sea, 0.0, 12.0),
            here(Water::Lake, 0.0, 50.0),
            here(Water::Sea, 400.0, 10.0),
            amazon(),
        ];
        let mut seen = HashSet::new();
        let florida = Habitat {
            lon_deg: -80.0,
            ..here(Water::Sea, 0.0, 26.0)
        };
        let rare = [(&seas[0], 0.0), (&florida, 3.0)].map(|(h, raised_m)| {
            roamers(
                DVec2::splat(-300.0),
                3_000.0,
                |_| *h,
                |p| {
                    column(p).filter(|_| p.x.abs() < 280.0).map(|c| Column {
                        level_m: c.level_m,
                        bed_m: c.bed_m + raised_m,
                    })
                },
            )
        });
        for shoal in seas
            .iter()
            .flat_map(|h| all(h, true))
            .chain(rare.into_iter().flatten())
        {
            if !seen.insert(shoal.kind) {
                continue;
            }
            let half = shoal.kind.half_high_m();
            for member in [0, shoal.count - 1] {
                let mut last: Option<SwimPose> = None;
                for k in 0..1200 {
                    let p = shoal.pose(member, f64::from(k) * 0.1, None, bed);
                    let what = shoal.kind;
                    assert!(p.at.y > bed(p.at.xz()).unwrap(), "{what:?} {k}: {}", p.at);
                    assert!(p.at.y + half < 0.0, "{what:?} {k}: {}", p.at);
                    assert!((p.heading.length() - 1.0).abs() < 1e-9);
                    let ways = what.ways();
                    let far = p.at.xz().distance(shoal.home);
                    assert!(far < ways.loop_m + 1.3 * ways.spread_m, "{what:?}: {far}");
                    if let Some(last) = last {
                        let step = last.at.distance(p.at);
                        let most = 0.1 * (2.0 * ways.speed_mps + 1.2);
                        assert!(step < most, "{what:?} moved {step} m");
                    }
                    last = Some(p);
                }
            }
        }
        assert!(seen.len() > 17, "{seen:?}");
        for roamer in Swimmer::ROAMERS {
            assert!(seen.contains(&roamer), "{roamer:?}");
        }
    }

    #[test]
    fn a_school_parts_round_the_nymph() {
        let sea = here(Water::Sea, 0.0, 12.0);
        let school = all(&sea, false)
            .into_iter()
            .find(|s| s.kind == Swimmer::Fry)
            .expect("a school");
        let bed = |p: DVec2| column(p).map(|c| c.bed_m);
        let eye = school.pose(3, 50.0, None, bed).at + DVec3::new(0.05, 0.02, 0.0);
        for member in 0..school.count {
            let free = school.pose(member, 50.0, None, bed).at;
            let gives = school.pose(member, 50.0, Some(eye), bed).at;
            assert!(gives.distance(eye) >= free.distance(eye) - 1e-9);
            assert!(gives.distance(eye) > 0.6, "{}", gives.distance(eye));
        }
    }

    #[test]
    fn a_narrow_canal_has_fish_that_keep_between_its_walls() {
        let town = here(Water::Canal, 0.0, 31.0);
        let canal = |p: DVec2| {
            (p.x.abs() < 4.5).then_some(Column {
                bed_m: -2.5,
                level_m: 0.0,
            })
        };
        let shoals: Vec<_> = (0..200)
            .flat_map(|k| shoals(IVec2::new(k % 2 - 1, k / 2), &town, false, canal, bare))
            .collect();
        assert!(shoals.len() > 40, "{}", shoals.len());
        for kind in [Swimmer::Fry, Swimmer::Perch, Swimmer::Carp] {
            let shoal = shoals.iter().find(|s| s.kind == kind).expect("one");
            for k in 0..600 {
                for member in 0..shoal.count {
                    let at = shoal
                        .pose(member, f64::from(k) * 0.3, None, |_| Some(-2.5))
                        .at;
                    assert!(at.x.abs() < 4.5, "{kind:?} {at}");
                }
            }
        }
    }

    #[test]
    fn over_deep_water_fish_keep_near_the_top() {
        let deep = |_: DVec2| {
            Some(Column {
                bed_m: -300.0,
                level_m: 0.0,
            })
        };
        let lake = here(Water::Lake, 0.0, 46.0);
        let shoals: Vec<_> = (0..200)
            .flat_map(|k| shoals(IVec2::new(k, 0), &lake, false, deep, bare))
            .collect();
        assert!(shoals.iter().any(|s| s.kind == Swimmer::Perch));
        assert!(shoals.iter().all(|s| s.kind != Swimmer::Carp));
        for s in &shoals {
            let y = s.pose(0, 7.0, None, |_| Some(-300.0)).at.y;
            assert!(y > -TOP_M && y < 0.0, "{s:?}: {y}");
        }
    }

    #[test]
    fn a_shoal_needs_water_all_round() {
        let sea = here(Water::Lake, 0.0, 50.0);
        let shore = |p: DVec2| column(p).filter(|_| p.x > 0.0);
        for k in 0..400 {
            for s in shoals(IVec2::new(k % 4 - 2, k / 4), &sea, false, shore, bare) {
                assert!(s.home.x > s.room * s.kind.ways().loop_m);
            }
        }
        let puddle = |_: DVec2| {
            Some(Column {
                bed_m: -0.25,
                level_m: 0.0,
            })
        };
        assert!((0..400).all(|k| shoals(IVec2::new(k, 0), &sea, false, puddle, bare).is_empty()));
    }
}
