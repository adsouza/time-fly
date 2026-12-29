//! What grows on the bed round the nymph, and the dead wood that has sunk to it. Pure rules; the
//! shell draws it.
//!
//! Each kind ([`Grown`]) has the ages it lived in, the water, depth and warmth it needs, and the
//! ground it takes root on ([`Needs`]). Flowering plants went back into fresh water about 120
//! million years ago and into the sea some 80 million years ago; before them there were
//! stoneworts, and horsetails stood in the shallows. Kelp is younger still, and only in cool
//! water over rock.
//!
//! **Reefs** grow in warm, shallow, clear and salty water, where that is far from a river's mouth,
//! and in patches ([`reef`]). Who built them changed: stromatolites, then tabulate corals and
//! stromatoporoids, sponges, the first of today's corals in the Jurassic, rudist clams beside them
//! in the Cretaceous, and today's reefs since. After the great dying of 250 million years ago
//! there were none.

use bevy_math::{DVec2, IVec2};

use crate::deep_time::YearsBp;
use crate::flight::bed::BedMix;
use crate::flight::dive::Water;
use crate::maritime::sea_ice::global_temperature_c;
use crate::ranges::any;
use crate::region::biome::BiomeClass;
use crate::region::noise::gradient_noise2;
use crate::vegetation::cultivated::PLANTS;

/// Something that grows, or lies dead, on the bed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Grown {
    /// Long leaves that stream in the current: eelgrass of fresh water, crowfoot.
    Ribbonweed,
    /// Leafy stems that reach for the light.
    Pondweed,
    /// Low whorled stoneworts.
    Stonewort,
    /// Reeds in the shallows, up through the surface.
    Reed,
    /// Horsetails, where reeds stood later.
    Horsetail,
    /// Water lilies: stalks from the mud, pads on the surface and white or pink flowers among them.
    Lily,
    /// A sunken trunk.
    Log,
    Kelp,
    Seagrass,
    /// Small seaweeds on stones.
    Seaweed,
    /// Sea lilies, on their stalks.
    SeaLily,
    /// Rounded heads of coral, grooved like a brain.
    BrainCoral,
    /// Thickets of branching coral.
    StaghornCoral,
    /// Flat plates of coral on a foot.
    TableCoral,
    SeaFan,
    /// Clams like upturned horns, in clusters.
    Rudist,
    /// Tabulate corals: low domes of honeycomb.
    HoneycombCoral,
    /// Single corals like a bent horn.
    HornCoral,
    /// Layered mounds of a calcite sponge.
    Stromatoporoid,
    /// Vases and tubes.
    Sponge,
    /// Domes laid down by microbes.
    Stromatolite,
    /// The sacred lotus: round leaves held above the water, and great pink flowers over them.
    Lotus,
    /// North America's lotus, whose flowers are pale yellow.
    YellowLotus,
}

/// The two sizes of tile on which things grow, by how far off they are seen.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Plot {
    /// Leaves and small heads.
    Small,
    /// Kelp, logs, reeds and big coral.
    Large,
}

impl Plot {
    pub const ALL: [Plot; 2] = [Plot::Small, Plot::Large];

    /// The side of a tile (m).
    pub fn tile_m(self) -> f64 {
        match self {
            Plot::Small => 4.0,
            Plot::Large => 12.0,
        }
    }

    /// How far from the nymph it is grown (m).
    pub fn reach_m(self) -> f64 {
        match self {
            Plot::Small => 17.0,
            Plot::Large => 34.0,
        }
    }
}

/// What a kind needs. Ages are in millions of years, from the youngest it is drawn at to the
/// oldest.
#[derive(Clone, Copy, Debug)]
struct Needs {
    ma: [f64; 2],
    depth_m: [f64; 2],
    /// The water's (the sea's) or the land's warmth, °C.
    warmth_c: [f64; 2],
    /// How it takes to mud, sand, gravel and rock.
    ground: BedMix,
    /// How many are on a square metre where it thrives.
    per_m2: f32,
    /// Its least and greatest height (m).
    tall_m: [f32; 2],
    /// How wide (m) its patches run; 0 for none.
    patch_m: f64,
    plot: Plot,
}

/// Loose ground.
const LOOSE: BedMix = [1.0, 1.0, 0.35, 0.0];
/// Ground that holds.
const FIRM: BedMix = [0.0, 0.05, 0.8, 1.0];
/// Reefs cover whatever they stand on.
const ANY: BedMix = [0.6, 1.0, 1.0, 1.0];

impl Grown {
    pub const ALL: [Grown; 23] = [
        Grown::Ribbonweed,
        Grown::Pondweed,
        Grown::Stonewort,
        Grown::Reed,
        Grown::Horsetail,
        Grown::Lily,
        Grown::Log,
        Grown::Kelp,
        Grown::Seagrass,
        Grown::Seaweed,
        Grown::SeaLily,
        Grown::BrainCoral,
        Grown::StaghornCoral,
        Grown::TableCoral,
        Grown::SeaFan,
        Grown::Rudist,
        Grown::HoneycombCoral,
        Grown::HornCoral,
        Grown::Stromatoporoid,
        Grown::Sponge,
        Grown::Stromatolite,
        Grown::Lotus,
        Grown::YellowLotus,
    ];

    /// Whether it belongs to a reef.
    pub fn of_reef(self) -> bool {
        use Grown::*;
        matches!(
            self,
            BrainCoral
                | StaghornCoral
                | TableCoral
                | SeaFan
                | Rudist
                | HoneycombCoral
                | HornCoral
                | Stromatoporoid
                | Sponge
                | Stromatolite
        )
    }

    /// Whether it stands up through the surface, or lies on it.
    pub fn breaks_surface(self) -> bool {
        matches!(
            self,
            Grown::Reed | Grown::Horsetail | Grown::Lily | Grown::Lotus | Grown::YellowLotus
        )
    }

    /// Whether it is seen on the water from the air. The reeds that stand in the water's edge there
    /// are the land's plants ([`PlantKind::Bulrush`](super::kinds::PlantKind::Bulrush)).
    pub fn on_the_water(self) -> bool {
        matches!(self, Grown::Lily | Grown::Lotus | Grown::YellowLotus)
    }

    /// Whether it lives in `water`.
    fn lives_in(self, water: Water) -> bool {
        use Grown::*;
        match self {
            // Leaves that stream need a current, or at least stand it.
            Ribbonweed => matches!(water, Water::River { .. } | Water::Lake),
            Pondweed => water != Water::Sea,
            Lily | Lotus | YellowLotus => match water {
                Water::River { half_width_m } => half_width_m < 25.0,
                water => water == Water::Lake,
            },
            Stonewort | Reed | Horsetail => {
                matches!(water, Water::River { .. } | Water::Lake)
            }
            Log => matches!(water, Water::River { .. } | Water::Lake),
            _ => water == Water::Sea,
        }
    }

    fn needs(self) -> Needs {
        use Grown::*;
        let any_warmth = [-50.0, 60.0];
        let fresh = |ma: [f64; 2], depth_m, per_m2, tall_m| Needs {
            ma,
            depth_m,
            warmth_c: [2.0, 60.0],
            ground: LOOSE,
            per_m2,
            tall_m,
            patch_m: 9.0,
            plot: Plot::Small,
        };
        let coral = |ma: [f64; 2], depth_m, per_m2, tall_m: [f32; 2]| Needs {
            ma,
            depth_m,
            warmth_c: [REEF_MIN_C, 45.0],
            ground: ANY,
            per_m2,
            tall_m,
            patch_m: 0.0,
            plot: if tall_m[1] > 0.6 {
                Plot::Large
            } else {
                Plot::Small
            },
        };
        match self {
            Ribbonweed => fresh([0.0, 110.0], [0.12, 4.5], 2.2, [0.4, 1.6]),
            Pondweed => fresh([0.0, 100.0], [0.3, 5.0], 1.2, [0.5, 2.2]),
            Stonewort => fresh([0.0, 410.0], [1.0, 9.0], 2.6, [0.12, 0.35]),
            Reed => Needs {
                plot: Plot::Large,
                patch_m: 26.0,
                ..fresh([0.0, 66.0], [0.2, 1.9], 2.4, [2.4, 3.4])
            },
            Horsetail => Needs {
                plot: Plot::Large,
                patch_m: 26.0,
                ..fresh([70.0, 370.0], [0.2, 1.9], 1.8, [2.2, 3.2])
            },
            Lily => Needs {
                plot: Plot::Large,
                patch_m: 30.0,
                warmth_c: [6.0, 60.0],
                ..fresh([0.0, 110.0], [0.8, 2.6], 0.35, [1.0, 2.6])
            },
            // In shallower water than the lilies.
            Lotus | YellowLotus => Needs {
                plot: Plot::Large,
                patch_m: 38.0,
                warmth_c: [9.0, 60.0],
                ..fresh([0.0, 2.6], [0.25, 1.7], 0.3, [1.0, 2.6])
            },
            Log => Needs {
                ma: [0.0, 375.0],
                depth_m: [0.8, 14.0],
                warmth_c: any_warmth,
                ground: [1.0, 1.0, 0.8, 0.3],
                per_m2: 0.012,
                tall_m: [0.12, 0.42],
                patch_m: 0.0,
                plot: Plot::Large,
            },
            Kelp => Needs {
                ma: [0.0, 30.0],
                depth_m: [4.0, 26.0],
                warmth_c: [3.0, 19.5],
                ground: [0.0, 0.12, 1.0, 1.0],
                per_m2: 0.16,
                tall_m: [6.0, 22.0],
                patch_m: 60.0,
                plot: Plot::Large,
            },
            // Up to the edge of the water, where it shows from the air.
            Seagrass => Needs {
                ma: [0.0, 80.0],
                depth_m: [0.1, 16.0],
                warmth_c: [7.0, 40.0],
                ground: [0.6, 1.0, 0.1, 0.0],
                per_m2: 4.0,
                tall_m: [0.2, 0.6],
                patch_m: 34.0,
                plot: Plot::Small,
            },
            Seaweed => Needs {
                ma: [0.0, 550.0],
                depth_m: [0.08, 18.0],
                warmth_c: [-2.0, 40.0],
                ground: FIRM,
                per_m2: 3.2,
                tall_m: [0.08, 0.4],
                patch_m: 5.0,
                plot: Plot::Small,
            },
            SeaLily => Needs {
                ma: [90.0, 480.0],
                depth_m: [6.0, 50.0],
                warmth_c: [4.0, 45.0],
                ground: [0.6, 1.0, 1.0, 0.8],
                per_m2: 0.7,
                tall_m: [0.3, 1.0],
                patch_m: 14.0,
                plot: Plot::Small,
            },
            BrainCoral => coral([0.0, 170.0], [1.5, 26.0], 0.10, [0.3, 1.3]),
            StaghornCoral => coral([0.0, 50.0], [1.5, 18.0], 0.55, [0.25, 0.6]),
            TableCoral => coral([0.0, 50.0], [2.0, 16.0], 0.05, [0.35, 0.9]),
            SeaFan => coral([0.0, 66.0], [3.0, 40.0], 0.30, [0.3, 0.6]),
            Rudist => coral([66.0, 145.0], [1.5, 20.0], 1.0, [0.15, 0.5]),
            HoneycombCoral => coral([360.0, 480.0], [1.5, 26.0], 0.5, [0.12, 0.5]),
            HornCoral => coral([255.0, 480.0], [2.0, 35.0], 0.8, [0.08, 0.3]),
            Stromatoporoid => coral([360.0, 480.0], [1.5, 26.0], 0.10, [0.3, 1.2]),
            Sponge => coral([0.0, 249.0], [3.0, 40.0], 0.30, [0.2, 0.6]),
            Stromatolite => coral([480.0, 550.0], [1.0, 15.0], 0.12, [0.3, 1.0]),
        }
    }
}

/// Reefs need water at least this warm (°C): 30° from the equator today.
const REEF_MIN_C: f64 = 21.4;
/// Sponges built the reefs of these ages (millions of years), before today's corals.
const SPONGE_REEF_MA: [f64; 2] = [255.0, 350.0];

/// The mean warmth (°C) of the sea's surface at `lat_deg` in the world of `age`.
pub fn sea_warmth_c(age: YearsBp, lat_deg: f64) -> f64 {
    let warmer = global_temperature_c(age) - 14.0;
    let tropics = (27.5 + 0.35 * warmer).min(35.0);
    let pole = (-1.0 + 1.3 * warmer).clamp(-1.8, 22.0);
    let polar = lat_deg.to_radians().sin().abs().powf(2.4);
    tropics + (pole - tropics) * polar
}

/// The mean warmth (°C) of still or running water in the land of `biome`.
fn land_warmth_c(biome: BiomeClass) -> f64 {
    match biome {
        BiomeClass::TropicalRainforest | BiomeClass::MonsoonSavanna | BiomeClass::HotDesert => 25.0,
        BiomeClass::Mediterranean => 16.0,
        BiomeClass::Steppe
        | BiomeClass::ColdDesert
        | BiomeClass::TemperateBroadleaf
        | BiomeClass::TemperateRainforest => 10.0,
        BiomeClass::Boreal => 3.0,
        BiomeClass::Alpine | BiomeClass::Tundra => -4.0,
        BiomeClass::IceCap => -20.0,
    }
}

/// Whether trees stand along the water.
fn wooded(biome: BiomeClass) -> bool {
    matches!(
        biome,
        BiomeClass::TropicalRainforest
            | BiomeClass::MonsoonSavanna
            | BiomeClass::Mediterranean
            | BiomeClass::TemperateBroadleaf
            | BiomeClass::TemperateRainforest
            | BiomeClass::Boreal
    )
}

/// Whether the sea here is the Mediterranean since it refilled 5.3 million years ago: its last coral
/// reefs died as it dried up, and none has grown there since, warm as it is off Egypt.
fn mediterranean(age: YearsBp, lat_deg: f64, lon_deg: f64) -> bool {
    age.0 <= 5.33e6 && within([30.2, 46.0], lat_deg) && within([-5.6, 36.3], lon_deg)
}

/// Whether nothing but microbes can live in `water` here: the Dead Sea, nearly ten times as salt as
/// the ocean. The basin has held a salt lake ever since it was cut off from the Mediterranean, late
/// in the Pliocene ([Katz and Starinsky 2009](https://cris.huji.ac.il/en/publications/geochemical-history-of-the-dead-sea/)),
/// at times up to near the Sea of Galilee; the Jordan that runs into it is fresh.
pub fn lifeless(water: Water, age: YearsBp, lat_deg: f64, lon_deg: f64) -> bool {
    water == Water::Lake
        && age.0 <= 2.6e6
        && within([30.6, 32.6], lat_deg)
        && within([35.2, 35.75], lon_deg)
}

/// The water round the nymph as what grows in it knows it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Habitat {
    pub water: Water,
    pub age: YearsBp,
    /// Of the land beside it.
    pub biome: BiomeClass,
    pub lat_deg: f64,
    pub lon_deg: f64,
    /// Whether the sea is clear here: no river's mud reaches it.
    pub clear: bool,
    /// Whether a brisk river sweeps the bed.
    pub brisk: bool,
    /// Whether the sea here is a tidal river's, brackish between its banks
    /// ([`crate::region::tidal_rivers`]).
    pub tidal: bool,
}

impl Habitat {
    /// Whether it is too salt for plants and animals ([`lifeless`]).
    pub fn lifeless(&self) -> bool {
        lifeless(self.water, self.age, self.lat_deg, self.lon_deg)
    }

    /// The water's mean warmth (°C).
    pub fn warmth_c(&self) -> f64 {
        if self.water == Water::Sea {
            sea_warmth_c(self.age, self.lat_deg)
        } else {
            land_warmth_c(self.biome)
        }
    }

    /// Whether a reef can grow here at all.
    pub fn has_reefs(&self) -> bool {
        let ma = self.age.myr();
        self.water == Water::Sea
            && self.clear
            && self.warmth_c() >= REEF_MIN_C
            && !mediterranean(self.age, self.lat_deg, self.lon_deg)
            && Grown::ALL
                .iter()
                .any(|g| g.of_reef() && *g != Grown::Sponge && within(g.needs().ma, ma))
            || self.sponge_reefs()
    }

    fn sponge_reefs(&self) -> bool {
        self.water == Water::Sea
            && self.clear
            && self.warmth_c() >= REEF_MIN_C
            && within(SPONGE_REEF_MA, self.age.myr())
    }

    /// Whether this is a part of the world where a lotus grows; other kinds are at home anywhere.
    fn at_home(&self, kind: Grown) -> bool {
        let areas = match kind {
            Grown::Lotus => &PLANTS.lotus,
            Grown::YellowLotus => &PLANTS.yellow_lotus,
            _ => return true,
        };
        any(areas, self.age, self.lat_deg, self.lon_deg)
    }

    /// The kinds that live here, with how many of each a square metre holds where they thrive.
    pub fn kinds(&self, plot: Plot) -> Vec<(Grown, f32)> {
        if self.lifeless() {
            return Vec::new();
        }
        let (ma, warmth, reefs) = (self.age.myr(), self.warmth_c(), self.has_reefs());
        let lives = |g: &Grown| {
            let needs = g.needs();
            let era = within(needs.ma, ma) || (*g == Grown::Sponge && self.sponge_reefs());
            needs.plot == plot
                && g.lives_in(self.water)
                && era
                && within(needs.warmth_c, warmth)
                && (reefs || !g.of_reef())
                && (*g != Grown::Log || wooded(self.biome))
                && self.at_home(*g)
        };
        let thrives = |g: Grown| {
            let share = match g {
                // Fast water tears out all but what streams with it.
                Grown::Pondweed | Grown::Stonewort | Grown::Reed | Grown::Horsetail
                    if self.brisk =>
                {
                    0.15
                }
                Grown::Lily | Grown::Lotus | Grown::YellowLotus if self.brisk => 0.0,
                Grown::Sponge if self.sponge_reefs() => 4.0,
                _ => 1.0,
            };
            (g, g.needs().per_m2 * share)
        };
        Grown::ALL.into_iter().filter(lives).map(thrives).collect()
    }
}

fn within([least, most]: [f64; 2], v: f64) -> bool {
    (least..=most).contains(&v)
}

/// The noise of patches `size_m` wide, -1 to 1, over the region.
fn patches(at: DVec2, size_m: f64, seed: u32) -> f64 {
    let q = at / size_m;
    let cell = q.floor();
    f64::from(gradient_noise2(
        cell.as_ivec2().to_array(),
        (q - cell).as_vec2().to_array(),
        seed,
    ))
}

const REEF_SEED: u32 = 0x3ee0f;

/// How much of a reef there is at `at` (region-local m), 0 to 1: heads and ridges some tens of
/// metres across with sand between.
pub fn reef(at: DVec2) -> f32 {
    let ridge = patches(at, 70.0, REEF_SEED) + 0.55 * patches(at, 23.0, REEF_SEED + 1);
    ((ridge + 0.12) * 4.0).clamp(0.0, 1.0) as f32
}

/// One of what grows on the bed.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Growth {
    pub kind: Grown,
    /// Where it stands (region-local m).
    pub at: DVec2,
    /// Its height (m); a log's thickness.
    pub tall_m: f32,
    pub yaw: f32,
    /// 0 to 1: which of its shapes and colours it takes.
    pub shade: f32,
}

fn hash(tile: IVec2, kind: Grown, i: u32, k: u32) -> f32 {
    let mut h = 0x51f1_5e3d_u32;
    for part in [tile.x as u32, tile.y as u32, kind as u32, i, k] {
        h = (h ^ part).wrapping_mul(0x2c1b_3c6d);
        h ^= h >> 15;
        h = h.wrapping_mul(0x297a_2d39);
        h ^= h >> 13;
    }
    h as f32 / u32::MAX as f32
}

/// What grows on the tile `tile` of `plot` (its place in whole tiles from the region's centre):
/// always the same. `bed` gives what the bed is made of at a point and its depth (m), `None` where
/// there is no water.
pub fn growths(
    tile: IVec2,
    plot: Plot,
    here: &Habitat,
    bed: impl Fn(DVec2) -> Option<(BedMix, f64)>,
) -> Vec<Growth> {
    let side = plot.tile_m();
    let mut out = Vec::new();
    for (kind, per_m2) in here.kinds(plot) {
        let needs = kind.needs();
        // A few more are tried than stand: a share of one is a chance of one.
        let expected = per_m2 * (side * side) as f32;
        let tries = expected.ceil().max(1.0) as u32;
        let chance = expected / tries as f32;
        for i in 0..tries {
            let r = |k| hash(tile, kind, i, k);
            let at = (tile.as_dvec2() + DVec2::new(f64::from(r(0)), f64::from(r(1)))) * side;
            if r(2) >= chance {
                continue;
            }
            let Some((mix, depth_m)) = bed(at) else {
                continue;
            };
            if !within(needs.depth_m, depth_m) {
                continue;
            }
            let ground: f32 = (0..4).map(|k| mix[k] * needs.ground[k]).sum();
            let patch = if kind.of_reef() {
                reef(at)
            } else if needs.patch_m > 0.0 {
                let seed = 0x9a7c + kind as u32;
                ((patches(at, needs.patch_m, seed) + 0.05) * 5.0).clamp(0.0, 1.0) as f32
            } else {
                1.0
            };
            // Seagrass and weed leave the reef to the coral.
            let patch = if !kind.of_reef() && here.has_reefs() {
                patch * (1.0 - reef(at))
            } else {
                patch
            };
            if r(3) >= ground * patch {
                continue;
            }
            let [least, most] = needs.tall_m;
            // Many small ones, few large.
            let size = r(4).powf(1.6);
            let tall = least + (most - least) * size;
            let depth = depth_m as f32;
            let tall_m = match kind {
                // Up through the surface, or up to it.
                Grown::Reed | Grown::Horsetail => tall.max(depth + 0.7),
                Grown::Lotus | Grown::YellowLotus => tall.max(depth + 0.55),
                Grown::Lily => depth,
                Grown::Kelp => tall.min(depth - 0.4),
                Grown::Pondweed | Grown::Ribbonweed | Grown::Seagrass | Grown::Seaweed => {
                    tall.min(0.85 * depth)
                }
                _ => tall,
            };
            out.push(Growth {
                kind,
                at,
                tall_m,
                yaw: r(5) * std::f32::consts::TAU,
                shade: r(6),
            });
        }
    }
    out
}

/// The tiles of `plot` round `eye` (region-local m) on which something could be seen.
pub fn plots_round(eye: DVec2, plot: Plot, sight_m: f64) -> Vec<IVec2> {
    plots_within(eye, plot, plot.reach_m().min(sight_m * 1.3))
}

/// The tiles of `plot` that come within `reach` m of `eye` (region-local m).
pub fn plots_within(eye: DVec2, plot: Plot, reach: f64) -> Vec<IVec2> {
    let side = plot.tile_m();
    let lo = ((eye - reach) / side).floor().as_ivec2();
    let hi = ((eye + reach) / side).floor().as_ivec2();
    (lo.y..=hi.y)
        .flat_map(|y| (lo.x..=hi.x).map(move |x| IVec2::new(x, y)))
        .filter(|tile| {
            let near = eye.clamp(tile.as_dvec2() * side, (*tile + 1).as_dvec2() * side);
            near.distance(eye) <= reach
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;
    use crate::deep_time::StopCatalog;

    const SAND: BedMix = [0.0, 1.0, 0.0, 0.0];
    const ROCK: BedMix = [0.0, 0.0, 0.0, 1.0];
    const MUD: BedMix = [1.0, 0.0, 0.0, 0.0];

    fn sea(ma: f64, lat_deg: f64) -> Habitat {
        Habitat {
            water: Water::Sea,
            age: YearsBp(ma * 1e6),
            biome: BiomeClass::HotDesert,
            lat_deg,
            lon_deg: 0.0,
            clear: true,
            brisk: false,
            tidal: false,
        }
    }

    fn fresh(water: Water, ma: f64, biome: BiomeClass) -> Habitat {
        Habitat {
            water,
            biome,
            ..sea(ma, 45.0)
        }
    }

    /// The kinds that grow on `mix` at `depth_m` over a good stretch of bed.
    fn found(here: &Habitat, mix: BedMix, depth_m: f64) -> HashSet<Grown> {
        let mut out = HashSet::new();
        for plot in Plot::ALL {
            for k in 0..900 {
                let tile = IVec2::new(k % 30, k / 30);
                let all = growths(tile, plot, here, |_| Some((mix, depth_m)));
                out.extend(all.iter().map(|g| g.kind));
            }
        }
        out
    }

    /// The Dead Sea off Ein Gedi.
    fn dead_sea() -> Habitat {
        Habitat {
            lat_deg: 31.45,
            lon_deg: 35.45,
            ..fresh(Water::Lake, 0.0, BiomeClass::HotDesert)
        }
    }

    #[test]
    fn nothing_grows_in_the_dead_sea() {
        let stops = StopCatalog::shipped().stops().iter().map(|s| s.age);
        for age in stops.filter(|a| a.0 <= 2e6) {
            for mix in [SAND, MUD, ROCK] {
                let here = Habitat { age, ..dead_sea() };
                assert_eq!(found(&here, mix, 2.0), HashSet::new(), "{age:?}");
            }
        }
        // The Jordan does have plants, and so do the Sea of Galilee and the Red Sea.
        let river = Water::River { half_width_m: 12.0 };
        for (water, lat_deg, lon_deg) in [
            (river, 31.78, 35.54),
            (Water::Lake, 32.8, 35.6),
            (Water::Sea, 29.5, 34.95),
        ] {
            let here = Habitat {
                water,
                lat_deg,
                lon_deg,
                ..dead_sea()
            };
            assert!(!found(&here, SAND, 2.0).is_empty(), "{water:?}");
        }
    }

    #[test]
    fn todays_reefs_are_where_the_sea_is_warm_shallow_and_clear() {
        let coral = [Grown::BrainCoral, Grown::StaghornCoral, Grown::TableCoral];
        let reef = found(&sea(0.0, 15.0), SAND, 6.0);
        assert!(coral.iter().all(|c| reef.contains(c)), "{reef:?}");
        for (what, here, depth) in [
            ("cold", sea(0.0, 45.0), 6.0),
            ("deep", sea(0.0, 15.0), 45.0),
            (
                "muddy",
                Habitat {
                    clear: false,
                    ..sea(0.0, 15.0)
                },
                6.0,
            ),
            (
                "fresh",
                fresh(Water::Lake, 0.0, BiomeClass::TropicalRainforest),
                6.0,
            ),
        ] {
            let there = found(&here, SAND, depth);
            assert!(
                !coral.iter().any(|c| there.contains(c)),
                "{what}: {there:?}"
            );
        }
        // The Great Barrier Reef and the Red Sea have them, the Mediterranean does not.
        assert!(sea(0.0, -20.0).has_reefs() && sea(0.0, 27.0).has_reefs());
        assert!(!sea(0.0, 36.0).has_reefs());
        let warmed = |ma, lon_deg| Habitat {
            lon_deg,
            ..sea(ma, 31.3)
        };
        assert!(warmed(0.0, 51.0).has_reefs(), "the north of the Gulf");
        assert!(!warmed(0.0, 30.1).has_reefs(), "off Alexandria");
        assert!(!found(&warmed(0.0, 30.1), SAND, 6.0).is_empty());
    }

    #[test]
    fn each_age_has_its_own_reef_makers() {
        let makers = |ma| {
            let all = found(&sea(ma, 5.0), SAND, 7.0);
            all.into_iter()
                .filter(|g| g.of_reef())
                .collect::<HashSet<_>>()
        };
        assert!(makers(100.0).contains(&Grown::Rudist));
        assert!(!makers(100.0).contains(&Grown::StaghornCoral));
        assert!(makers(150.0).contains(&Grown::BrainCoral));
        assert_eq!(makers(250.0), HashSet::new(), "after the great dying");
        assert!(makers(300.0).contains(&Grown::Sponge));
        let devonian = makers(400.0);
        for g in [
            Grown::HoneycombCoral,
            Grown::HornCoral,
            Grown::Stromatoporoid,
        ] {
            assert!(devonian.contains(&g), "{devonian:?}");
        }
        assert_eq!(makers(540.0), HashSet::from([Grown::Stromatolite]));
    }

    #[test]
    fn plants_keep_to_their_age_climate_and_ground() {
        let kelp = |here: &Habitat, mix| found(here, mix, 14.0).contains(&Grown::Kelp);
        assert!(kelp(&sea(0.0, 37.0), ROCK));
        assert!(!kelp(&sea(0.0, 10.0), ROCK), "too warm");
        assert!(!kelp(&sea(35.0, 50.0), ROCK), "too early");
        assert!(!kelp(&sea(0.0, 37.0), MUD), "nothing to hold");
        let grass = |ma| found(&sea(ma, 30.0), SAND, 5.0).contains(&Grown::Seagrass);
        assert!(grass(0.0) && grass(66.0) && !grass(100.0));

        let lake = |ma, depth| {
            found(
                &fresh(Water::Lake, ma, BiomeClass::TemperateBroadleaf),
                SAND,
                depth,
            )
        };
        let now = lake(0.0, 1.5);
        for g in [Grown::Reed, Grown::Lily, Grown::Pondweed, Grown::Log] {
            assert!(now.contains(&g), "{now:?}");
        }
        assert!(!now.contains(&Grown::Horsetail));
        let coal = lake(300.0, 1.5);
        assert!(coal.contains(&Grown::Horsetail) && coal.contains(&Grown::Log));
        assert!(!coal.contains(&Grown::Reed) && !coal.contains(&Grown::Lily));
        // Nothing but seaweed before there was anything on land.
        assert_eq!(lake(540.0, 1.5), HashSet::new());
        assert!(!lake(0.0, 12.0).contains(&Grown::Pondweed), "too dark");
        let bare = fresh(Water::Lake, 0.0, BiomeClass::HotDesert);
        assert!(!found(&bare, SAND, 2.0).contains(&Grown::Log));
    }

    #[test]
    fn heights_fit_the_water() {
        for depth in [1.0, 1.8, 4.5, 9.0, 20.0] {
            for here in [
                sea(0.0, 37.0),
                sea(0.0, 5.0),
                fresh(Water::Lake, 0.0, BiomeClass::TemperateBroadleaf),
                fresh(Water::River { half_width_m: 12.0 }, 0.0, BiomeClass::Boreal),
            ] {
                for plot in Plot::ALL {
                    for k in 0..60 {
                        for g in growths(IVec2::new(k, 3), plot, &here, |_| Some((SAND, depth))) {
                            let through = matches!(g.kind, Grown::Reed | Grown::Horsetail);
                            assert_eq!(f64::from(g.tall_m) > depth + 1e-3, through, "{g:?}");
                            assert!(g.tall_m > 0.0, "{g:?}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn the_sea_cools_toward_the_poles_at_every_stop() {
        for stop in StopCatalog::shipped().stops() {
            let at = |lat| sea_warmth_c(stop.age, lat);
            assert!(
                (20.0..36.0).contains(&at(0.0)),
                "{:?} {}",
                stop.age,
                at(0.0)
            );
            assert!(at(0.0) > at(40.0) && at(40.0) > at(80.0));
            assert!((at(-33.0) - at(33.0)).abs() < 1e-9);
        }
    }

    #[test]
    fn a_tile_always_grows_the_same() {
        let here = sea(0.0, 15.0);
        let grow = || {
            growths(IVec2::new(-7, 12), Plot::Small, &here, |_| {
                Some((SAND, 5.0))
            })
        };
        assert_eq!(grow(), grow());
        let side = Plot::Small.tile_m();
        for g in grow() {
            assert_eq!((g.at / side).floor().as_ivec2(), IVec2::new(-7, 12));
        }
    }

    #[test]
    fn lotuses_keep_to_their_homes() {
        let pond = |ma, lat_deg, lon_deg| {
            let here = Habitat {
                lat_deg,
                lon_deg,
                ..fresh(Water::Lake, ma, BiomeClass::TemperateBroadleaf)
            };
            let all = found(&here, MUD, 1.0);
            assert!(all.contains(&Grown::Lily));
            [Grown::Lotus, Grown::YellowLotus].map(|g| all.contains(&g))
        };
        assert_eq!(pond(0.0, 30.25, 120.14), [true, false], "Hangzhou");
        assert_eq!(pond(0.005, 26.0, 82.0), [true, false], "the Ganges");
        assert_eq!(pond(0.0, 38.9, -76.9), [false, true], "Washington");
        assert_eq!(pond(0.0, 51.5, 0.0), [false, false], "Essex");
        assert_eq!(pond(60.0, 30.25, 120.14), [false, false]);
    }
}
