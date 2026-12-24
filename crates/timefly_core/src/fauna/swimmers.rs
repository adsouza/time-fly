//! The small animals under the water round the nymph: fish in schools, turtles, crabs,
//! penguins near their colony, and what swam in older seas. Pure rules and motion; the shell draws
//! them. The large ones that come up for air are [`crate::maritime::wildlife`].
//!
//! The bed is ruled into home tiles; a tile may hold one [`Shoal`] of each kind that lives in the
//! water there ([`shoals`]). A shoal swims a loop about its home for ever ([`Shoal::pose`]), a pure
//! function of time, and parts round the nymph.

use std::f64::consts::TAU;

use bevy_math::{DVec2, DVec3, IVec2, Vec3Swizzles};

use crate::flight::dive::{Column, Water};
use crate::vegetation::bed_life::Habitat;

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
    /// A crab that swims with its paddles.
    Crab,
    Penguin,
    /// A turtle of ponds and rivers, which suns itself on their rocks
    /// ([`super::basking`]).
    PondTurtle,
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
    Low,
    /// On the bed.
    Bed,
    /// Over the whole depth, coming up to breathe.
    Breathes,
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
    pub const ALL: [Swimmer; 17] = [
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
        Swimmer::PondTurtle,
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
            Swimmer::Crab => 0.17,
            Swimmer::Penguin => 0.68,
            Swimmer::PondTurtle => 0.28,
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
                spread_m: 1.5,
                loop_m: 5.0,
                ..fish([0.0, 150.0], Home::Any, [18, 36], 0.30)
            },
            Swimmer::Tetra => Ways {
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
                depth_m: [0.9, 30.0],
                spread_m: 1.6,
                loop_m: 1.4,
                speed_mps: 0.22,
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
            Swimmer::PondTurtle => Ways {
                level: Level::Breathes,
                warmth_c: [7.0, 45.0],
                depth_m: [0.9, 15.0],
                spread_m: 1.6,
                loop_m: 4.5,
                speed_mps: 0.3,
                ..fish([0.0, 66.0], Home::Wild, [1, 3], 0.34)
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
            Home::Wild => !matches!(here.water, Water::Sea | Water::Canal),
            Home::Any => true,
        };
        water
            && within(ways.ma, here.age.myr())
            && within(ways.warmth_c, here.warmth_c())
            && (self != Swimmer::Penguin || by_colony)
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

/// How wide (share) the loops are that a shoal tries in turn, narrower in a canal or a stream.
const ROOMS: [f64; 3] = [1.0, 0.55, 0.3];
/// The places it tries for each, in fresh water.
const TRIES: u32 = 4;
/// Over deep water those of the middle keep within this far (m) of the surface.
const TOP_M: f64 = 12.0;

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

/// The shoals at home in `tile`. `column` is the water at a point.
pub fn shoals(
    tile: IVec2,
    here: &Habitat,
    by_colony: bool,
    column: impl Fn(DVec2) -> Option<Column>,
) -> Vec<Shoal> {
    let mut found = Vec::new();
    for kind in Swimmer::ALL {
        if !kind.lives(here, by_colony) {
            continue;
        }
        let ways = kind.ways();
        let tag = (kind as u32 + 1).wrapping_mul(0x85eb_ca6b);
        let seed = (tile.x as u32).wrapping_mul(0x9e37_79b1)
            ^ (tile.y as u32).wrapping_mul(0xc2b2_ae3d).rotate_left(11)
            ^ tag;
        if unit(seed, 0) >= ways.share {
            continue;
        }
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
                .map(&column)
                .try_fold((f64::MIN, f64::MAX), |(bed, level), c| {
                    let c = c?;
                    Some((bed.max(c.bed_m), level.min(c.level_m)))
                })
        };
        let (rooms, tries) = if here.water == Water::Sea {
            (&ROOMS[..1], 1)
        } else {
            (&ROOMS[..], TRIES)
        };
        let places = rooms
            .iter()
            .flat_map(|room| (0..tries).map(move |k| (*room, k)));
        let Some((home, room, (bed, level))) = places.into_iter().find_map(|(room, k)| {
            let within = DVec2::new(unit(seed, 1 + 100 * k), unit(seed, 2 + 100 * k));
            let home = (tile.as_dvec2() + within) * HOME_M;
            water_round(home, room).map(|water| (home, room, water))
        }) else {
            continue;
        };
        let [least, most] = ways.depth_m;
        let middle = ways.level == Level::Middle;
        let half_long = 0.5 * f64::from(kind.long_m());
        let high_m = level - 0.12 - half_long;
        let mut low_m = bed + 0.12 + half_long;
        if middle {
            low_m = low_m.max(level - TOP_M);
        }
        let deep_m = level - bed;
        if deep_m < least || (deep_m > most && !middle) || high_m - low_m < 0.1 {
            continue;
        }
        let [few, many] = ways.together;
        found.push(Shoal {
            kind,
            home,
            count: (room * f64::from(few + (unit(seed, 3) * f64::from(many - few + 1)) as u32))
                .ceil() as u32,
            seed,
            room,
            low_m,
            high_m,
        });
    }
    found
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
        let slow = (0.35 * turn + TAU * unit(self.seed, 8)).sin();
        let high = match ways.level {
            Level::Middle => 0.5 + 0.3 * slow,
            Level::Low => 0.12 + 0.10 * slow,
            Level::Bed => 0.0,
            // Most of the time down, then up for a breath.
            Level::Breathes => {
                let period = if self.kind == Swimmer::Penguin {
                    14.0
                } else {
                    45.0
                };
                let phase = TAU * (t / period + unit(self.seed, 9));
                (0.5 + 0.5 * phase.cos()).powi(2) * 0.85 + 0.15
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
            return at.extend(bed + self.off_the_bed(t + 9.0 * own(7))).xzy();
        }
        let deep = 0.6 * spread * (own(8) - 0.5 + drift(9));
        let y = self.low_m + (self.high_m - self.low_m) * high + deep;
        at.extend(y.clamp(self.low_m, self.high_m)).xzy()
    }

    /// How high (m) over the bed something of the bed is: a crab swims up off it and settles
    /// again.
    fn off_the_bed(&self, t: f64) -> f64 {
        const SWIM_S: f64 = 11.0;
        if self.kind != Swimmer::Crab {
            return 0.02;
        }
        let share = (t / SWIM_S).rem_euclid(1.0);
        0.05 + 0.75 * (1.35 * (0.5 - 0.5 * (TAU * share).cos()) - 0.2).clamp(0.0, 1.0)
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
        let here = self.place(member, t, &bed);
        let ahead = self.place(member, t + AHEAD_S, &bed) - here;
        let level = DVec2::new(ahead.x, ahead.z);
        let mut heading = level.normalize_or(DVec2::X);
        // A crab goes sideways.
        if self.kind == Swimmer::Crab {
            heading = heading.perp();
        }
        let pitch = match self.kind {
            Swimmer::Crab | Swimmer::Trilobite | Swimmer::Jellyfish | Swimmer::Ammonite => 0.0,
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
        }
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
            Swimmer::Penguin => 0.55,
            Swimmer::Crab => 0.4,
            Swimmer::Trilobite => 1.0,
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

    fn here(water: Water, ma: f64, lat_deg: f64) -> Habitat {
        Habitat {
            water,
            age: YearsBp(ma * 1e6),
            biome: BiomeClass::TemperateBroadleaf,
            lat_deg,
            clear: true,
            brisk: false,
        }
    }

    /// Water 12 m deep whose bed slopes a little.
    fn column(p: DVec2) -> Option<Column> {
        Some(Column {
            bed_m: -12.0 + 0.01 * p.x,
            level_m: 0.0,
        })
    }

    fn all(here: &Habitat, colony: bool) -> Vec<Shoal> {
        (0..900)
            .flat_map(|k| shoals(IVec2::new(k % 30 - 15, k / 30 - 15), here, colony, column))
            .collect()
    }

    fn kinds(here: &Habitat, colony: bool) -> HashSet<Swimmer> {
        all(here, colony).iter().map(|s| s.kind).collect()
    }

    #[test]
    fn every_kind_keeps_to_its_age_and_water() {
        use Swimmer::*;
        let reef = kinds(&here(Water::Sea, 0.0, 12.0), false);
        for k in [Fry, ReefFish, Bream, Jellyfish, SeaTurtle, Crab] {
            assert!(reef.contains(&k), "{reef:?}");
        }
        for k in [
            Perch, Carp, Trout, Tetra, Penguin, Ammonite, Trilobite, Ganoid,
        ] {
            assert!(!reef.contains(&k), "{k:?}");
        }
        let lake = kinds(&here(Water::Lake, 0.0, 50.0), false);
        assert_eq!(lake, HashSet::from([Fry, Perch, Carp, Trout, PondTurtle]));
        let canal = kinds(&here(Water::Canal, 0.0, 50.0), false);
        assert_eq!(canal, HashSet::from([Fry, Perch, Carp]));
        let chalk = kinds(&here(Water::Sea, 100.0, 10.0), false);
        assert!(chalk.contains(&Ammonite) && chalk.contains(&SeaTurtle));
        assert!(!chalk.contains(&ReefFish) && !chalk.contains(&Trilobite));
        let devonian = kinds(&here(Water::Sea, 400.0, 10.0), false);
        for k in [Placoderm, Trilobite, Ammonite, Ganoid, Jellyfish] {
            assert!(devonian.contains(&k), "{devonian:?}");
        }
        assert!(!devonian.contains(&Fry) && !devonian.contains(&Crab));
        // The great dying took the trilobites.
        assert!(!kinds(&here(Water::Sea, 250.0, 10.0), false).contains(&Trilobite));
        assert_eq!(
            kinds(&here(Water::Sea, 540.0, 10.0), false),
            HashSet::from([Jellyfish, Trilobite])
        );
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
            assert!(!kinds(&sea, false).is_empty(), "{:?}", stop.age);
        }
    }

    #[test]
    fn nothing_leaves_the_water_or_jumps() {
        let bed = |p: DVec2| column(p).map(|c| c.bed_m);
        let seas = [
            here(Water::Sea, 0.0, 12.0),
            here(Water::Lake, 0.0, 50.0),
            here(Water::Sea, 400.0, 10.0),
        ];
        let mut seen = HashSet::new();
        for shoal in seas.iter().flat_map(|h| all(h, true)) {
            if !seen.insert(shoal.kind) {
                continue;
            }
            let half = 0.5 * f64::from(shoal.kind.long_m());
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
        assert!(seen.len() > 12, "{seen:?}");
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
            .flat_map(|k| shoals(IVec2::new(k % 2 - 1, k / 2), &town, false, canal))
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
            .flat_map(|k| shoals(IVec2::new(k, 0), &lake, false, deep))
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
            for s in shoals(IVec2::new(k % 4 - 2, k / 4), &sea, false, shore) {
                assert!(s.home.x > s.room * s.kind.ways().loop_m);
            }
        }
        let puddle = |_: DVec2| {
            Some(Column {
                bed_m: -0.5,
                level_m: 0.0,
            })
        };
        assert!((0..400).all(|k| shoals(IVec2::new(k, 0), &sea, false, puddle).is_empty()));
    }
}
