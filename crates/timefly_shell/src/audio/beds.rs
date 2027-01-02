//! Ambient beds (sound plan, PR 5): long loops under everything, mixed from what is around the
//! fly. Wind always, louder high up and at speed; surf near a coast and open sea offshore;
//! rivers, rapids and lake shores near them; the life of the land below (birdsong in forests,
//! the jungle's din, crickets and cicadas in open country, frogs by fresh water), each only in
//! eras that had it; and the murmur of towns where the land is built on: a street of walkers
//! speaking the country's languages from the 1929 stop on ([`super::streets`]), a market's voices
//! and hooves before, and an Amazonian people's voices in the Americas' own towns. No bed has
//! motor traffic or car horns: the game has no cars (Tony, 2026-12-21).
//!
//! - **Sensing** ([`survey`]): the region's coarse inner field (a texel every ~290 m) within
//!   [`SURVEY_RADIUS_M`] of the fly, a few times a second: the nearest shore, river and lake
//!   shore, the shares of sea, ice, built land and each biome, and the nearest rapids boulder.
//!   Built land counts only where its settlement tile has started to draw its buildings
//!   (`DrawnSettlements::contains`): the land use is read at once, but on the web a town's houses
//!   are placed a millisecond a frame, and its chatter seconds before them was confusing (Tony,
//!   2026-12-15).
//! - **Mixing** ([`levels`]): pure rules from the survey, the height above ground, the speed
//!   and the age to a level (dB) per bed. Life fades fast with height (8.4 dB per doubling
//!   above [`GROUND_EAR_M`]), towns and water carry further, and wind grows with height.
//! - **Loading**: the beds heard everywhere load with the cues; a town's own ([`Bed::of_a_place`])
//!   load when first wanted and make way for the next town's ([`load_wanted`]), since each takes
//!   some 10 MB decoded.
//! - **Playing** ([`run_beds`]): each audible bed loops on the ambience channel and glides to
//!   its level, panned toward its water; beds that fall silent fade out. On the globe all fade,
//!   and so do they while the player has them off (`N`, `SoundSettings::ambient`). The placed
//!   loops on the same channel (trains, ships, volcanoes, colonies) play on.
use std::{collections::HashMap, sync::Arc, time::Duration};

use bevy::math::{DVec2, DVec3, Vec2, Vec3};
use bevy::prelude::*;
use bevy_kira_audio::prelude::{
    AudioChannel, AudioControl, AudioInstance, AudioSource, AudioTween, PlaybackState,
};
use timefly_core::deep_time::YearsBp;
use timefly_core::geo::{RenderDir, render_to_geo};
use timefly_core::region::biome::BiomeClass;
use timefly_core::region::grid::{Field, RegionGrid, RegionSpec, decode_landuse_share};
use timefly_core::settlement::languages::{indigenous_americas, street_language};

use super::streets::Street;
use super::{Ambience, mix};
use crate::region::ActiveRegion;
use crate::scene::DrawnSettlements;
use crate::scene::PlantView;
use crate::scene::RegionCamera;
use crate::scene::obstacles::Underground;

/// A long loop of a place's sound.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Bed {
    /// Gusting wind (synthesised: `tools/sounds/synth_cues.py`).
    Wind,
    /// Waves breaking on a shore.
    Surf,
    /// The open sea's gentle wash, offshore.
    SeaCalm,
    /// A river's flow.
    River,
    /// Water rushing over rocks.
    Rapids,
    /// Water lapping at a lake's shore.
    Lake,
    /// Ice creaking and settling.
    Ice,
    /// Birdsong in woods.
    ForestBirds,
    /// A rainforest's insects and frogs.
    Jungle,
    /// Crickets in grass.
    Crickets,
    /// Cicadas in warm, open woods.
    Cicadas,
    /// Frogs by fresh water.
    Frogs,
    /// A modern town: voices and footsteps in a street without cars.
    Street(Street),
    /// An older town: the voices of a market.
    CityOld,
    /// Hooves and cart wheels in town streets.
    Hooves,
    /// A town of the Americas' own peoples: talk in Tapirapé, a Tupi language.
    CityAmericas,
}

impl Bed {
    /// The beds heard all over the world.
    #[cfg(test)]
    const EVERYWHERE: [Bed; 14] = [
        Bed::Wind,
        Bed::Surf,
        Bed::SeaCalm,
        Bed::River,
        Bed::Rapids,
        Bed::Lake,
        Bed::Ice,
        Bed::ForestBirds,
        Bed::Jungle,
        Bed::Crickets,
        Bed::Cicadas,
        Bed::Frogs,
        Bed::CityOld,
        Bed::Hooves,
    ];

    /// Its file under `assets/sounds/`.
    pub fn file(self) -> &'static str {
        match self {
            Bed::Wind => "ambient/wind.ogg",
            Bed::Surf => "ambient/surf.ogg",
            Bed::SeaCalm => "ambient/sea_calm.ogg",
            Bed::River => "ambient/river.ogg",
            Bed::Rapids => "ambient/rapids.ogg",
            Bed::Lake => "ambient/lake.ogg",
            Bed::Ice => "ambient/ice.ogg",
            Bed::ForestBirds => "ambient/forest_birds.ogg",
            Bed::Jungle => "ambient/jungle.ogg",
            Bed::Crickets => "ambient/crickets.ogg",
            Bed::Cicadas => "ambient/cicadas.ogg",
            Bed::Frogs => "ambient/frogs.ogg",
            Bed::Street(street) => street.file(),
            Bed::CityOld => "ambient/city_old.ogg",
            Bed::Hooves => "ambient/hooves.ogg",
            Bed::CityAmericas => "ambient/city_americas.ogg",
        }
    }

    /// Whether only some towns have it, so its file loads when one is near.
    fn of_a_place(self) -> bool {
        matches!(self, Bed::Street(_) | Bed::CityAmericas)
    }
}

/// How far around the fly the fields are read (m).
pub const SURVEY_RADIUS_M: f64 = 2500.0;
/// Shares (sea, biome, built, ice) are taken within this distance (m).
const SHARE_RADIUS_M: f64 = 1200.0;
/// Below this height above ground (m) the land's life is heard in full.
pub const GROUND_EAR_M: f32 = 15.0;
/// The land's life fades faster with height than water's and towns' 6 dB per doubling: small voices
/// in leaves don't carry up (8.4 dB per doubling; gone by about 500 m).
const LIFE_FALLOFF: f32 = 1.4;
/// Beds quieter than this (dB) are not played.
const QUIETEST_DB: f32 = -45.0;
/// At most this many beds play besides the wind.
const MAX_BEDS: usize = 5;

/// The nearest of something: how far along the ground (m) and which way (local x, z).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Near {
    pub distance_m: f32,
    pub toward: Vec2,
}

/// What is around the fly.
#[derive(Clone, Debug, PartialEq)]
pub struct Surroundings {
    /// Height above the ground (m).
    pub agl_m: f32,
    /// The fly's speed (m/s).
    pub speed_mps: f32,
    /// The era's age.
    pub age: YearsBp,
    /// Sea water that touches land.
    pub shore: Option<Near>,
    pub river: Option<Near>,
    /// A rapid's boulder.
    pub rapids: Option<Near>,
    /// Lake water that touches land.
    pub lake: Option<Near>,
    /// Shares of the nearby texels (0–1).
    pub sea: f32,
    pub ice: f32,
    pub built: f32,
    /// The voices of the towns here.
    pub town: Town,
    /// Each biome class's share of the nearby texels (land only, so sea dilutes them).
    pub biomes: [f32; 12],
}

impl Default for Surroundings {
    /// Nothing around: on bare ground today.
    fn default() -> Self {
        Surroundings {
            agl_m: 0.0,
            speed_mps: 0.0,
            age: YearsBp(0.0),
            shore: None,
            river: None,
            rapids: None,
            lake: None,
            sea: 0.0,
            ice: 0.0,
            built: 0.0,
            town: Town::default(),
            biomes: [0.0; 12],
        }
    }
}

/// Whose voices are heard in the towns of a place and time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Town {
    /// The recording a modern town plays.
    pub street: Street,
    /// Whether the town is one of the Americas' own peoples'.
    pub indigenous_americas: bool,
}

impl Default for Town {
    fn default() -> Self {
        Town {
            street: Street::Tours,
            indigenous_americas: false,
        }
    }
}

impl Town {
    /// The towns at local (x, z) `at_m` in `spec`'s region and age.
    fn at(spec: &RegionSpec, at_m: DVec2) -> Town {
        let geo = render_to_geo(spec.frame().local_to_dir(at_m.x, at_m.y));
        let age = spec.snapshot;
        Town {
            street: street_language(geo, age).map_or(Town::default().street, Street::of),
            indigenous_americas: indigenous_americas(geo, age),
        }
    }
}

/// A bed as it should sound now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BedLevel {
    pub bed: Bed,
    pub db: f32,
    /// Which way its source lies (local x, z), for beds that have one.
    pub toward: Option<Vec2>,
    pub rate: f32,
}

/// Reads the field around `at_m` (local metres; y the height above sea level). `boulders` are
/// the rapids' boulders in local (x, z) metres. `drawn` says whether the buildings at a local
/// (x, z) have started to draw: built land elsewhere counts as unbuilt, so a town is heard only
/// once it is seen.
pub fn survey(
    field: &Field,
    at_m: DVec3,
    ground_m: f32,
    boulders: &[DVec2],
    drawn: impl Fn(DVec2) -> bool,
) -> Surroundings {
    let mut s = Surroundings {
        agl_m: (at_m.y as f32 - ground_m).max(0.0),
        ..default()
    };
    let res = field.res() as i64;
    let step = field.spacing_m();
    let half = field.size_m / 2.0;
    let (elev, level, surface, landuse) = (
        field.elevation_m(),
        field.water_level_m(),
        field.surface(),
        field.landuse(),
    );
    #[derive(PartialEq, Clone, Copy)]
    enum Kind {
        Land,
        Sea,
        Lake,
        River,
    }
    let kind = |i: usize| {
        if level[i] <= elev[i] + 0.3 {
            Kind::Land
        } else if field.is_river(i) {
            Kind::River
        } else if level[i].abs() < 1.0 {
            Kind::Sea
        } else {
            Kind::Lake
        }
    };
    let col0 = ((at_m.x + half) / step).round() as i64;
    let row0 = ((at_m.z + half) / step).round() as i64;
    let reach = (SURVEY_RADIUS_M / step).ceil() as i64;
    let nearest = |slot: &mut Option<Near>, d: f64, offset: DVec2| {
        if slot.is_none_or(|n| d < f64::from(n.distance_m)) {
            *slot = Some(Near {
                distance_m: d as f32,
                toward: offset.as_vec2().normalize_or_zero(),
            });
        }
    };
    let (mut counted, mut biomes) = (0u32, [0u32; 12]);
    let (mut sea, mut ice, mut built) = (0u32, 0.0f32, 0.0f32);
    for row in (row0 - reach).max(0)..=(row0 + reach).min(res - 1) {
        for col in (col0 - reach).max(0)..=(col0 + reach).min(res - 1) {
            let offset = DVec2::new(
                -half + col as f64 * step - at_m.x,
                -half + row as f64 * step - at_m.z,
            );
            let d = offset.length();
            if d > SURVEY_RADIUS_M {
                continue;
            }
            let i = (row * res + col) as usize;
            let k = kind(i);
            let touches_land = || {
                [(-1, 0), (1, 0), (0, -1), (0, 1)].iter().any(|(dr, dc)| {
                    let (r, c) = (row + dr, col + dc);
                    (0..res).contains(&r)
                        && (0..res).contains(&c)
                        && kind((r * res + c) as usize) == Kind::Land
                })
            };
            match k {
                Kind::River => nearest(&mut s.river, d, offset),
                Kind::Sea if touches_land() => nearest(&mut s.shore, d, offset),
                Kind::Lake if touches_land() => nearest(&mut s.lake, d, offset),
                _ => {}
            }
            if d > SHARE_RADIUS_M {
                continue;
            }
            counted += 1;
            if k == Kind::Sea {
                sea += 1;
            }
            ice += f32::from(surface[i][2]) / 255.0;
            if k == Kind::Land {
                let share = decode_landuse_share(landuse[i][2]).unwrap_or(0.0);
                if share > 0.0 && drawn(at_m.xz() + offset) {
                    built += share;
                }
                if let Some(b) = BiomeClass::from_u8(surface[i][0]) {
                    biomes[b as usize] += 1;
                }
            }
        }
    }
    if counted > 0 {
        let n = counted as f32;
        s.sea = sea as f32 / n;
        s.ice = ice / n;
        s.built = built / n;
        s.biomes = biomes.map(|c| c as f32 / n);
    }
    let here = at_m.xz();
    for b in boulders {
        let offset = *b - here;
        let d = offset.length();
        if d <= SURVEY_RADIUS_M {
            nearest(&mut s.rapids, d, offset);
        }
    }
    s
}

/// How much quieter a sound of the ground is heard at `agl_m`: 6 dB per doubling above
/// `ear_m`.
fn height_db(agl_m: f32, ear_m: f32) -> f32 {
    -6.02 * (agl_m.max(ear_m) / ear_m).log2()
}

/// A share's level (dB): 0 for all around, −6 dB for a half, and so on.
fn share_db(share: f32) -> f32 {
    mix::amplitude_db(share.clamp(0.0, 1.0))
}

/// The bed for a biome in an era, and how much of the biome's share it takes. Birdsong
/// choruses are songbirds' (the passerines' spread, about 50 Ma); the jungle's and the
/// cicadas' din is Cenozoic (66 Ma); crickets have chirped since the Triassic (about 240 Ma).
fn life(biome: BiomeClass, age: YearsBp) -> Vec<(Bed, f32)> {
    let years = age.0;
    use BiomeClass::*;
    let songbirds = years < 50e6;
    let cenozoic = years < 66e6;
    let crickets = years < 240e6;
    let mut beds = Vec::new();
    let mut add = |ok: bool, bed: Bed, part: f32| {
        if ok {
            beds.push((bed, part));
        }
    };
    match biome {
        TropicalRainforest => {
            add(cenozoic, Bed::Jungle, 1.0);
            add(!cenozoic && crickets, Bed::Crickets, 1.0);
        }
        MonsoonSavanna => {
            add(cenozoic, Bed::Cicadas, 0.6);
            add(crickets, Bed::Crickets, 0.6);
        }
        HotDesert => add(crickets, Bed::Crickets, 0.25),
        Steppe => add(crickets, Bed::Crickets, 0.8),
        Mediterranean => {
            add(cenozoic, Bed::Cicadas, 1.0);
            add(!cenozoic && crickets, Bed::Crickets, 0.7);
            add(songbirds, Bed::ForestBirds, 0.4);
        }
        TemperateBroadleaf | TemperateRainforest => {
            add(songbirds, Bed::ForestBirds, 1.0);
            add(!songbirds && crickets, Bed::Crickets, 0.5);
        }
        Boreal => add(songbirds, Bed::ForestBirds, 0.6),
        ColdDesert | Tundra | IceCap | Alpine => {}
    }
    beds
}

/// Each bed's level for these surroundings, loudest first: the wind, then at most
/// [`MAX_BEDS`] others louder than [`QUIETEST_DB`]. `land_fauna` is whether the era has land
/// animals at all (`timefly_core::fauna::has_land_fauna`).
pub fn levels(s: &Surroundings, land_fauna: bool) -> Vec<BedLevel> {
    let agl = s.agl_m;
    let near = |n: Option<Near>, reach_m: f32| {
        n.and_then(|n| {
            let d = n.distance_m.hypot(agl);
            mix::distance_db(d, reach_m).map(|db| (db, n.toward))
        })
    };
    let mut beds: Vec<BedLevel> = Vec::new();
    let mut put = |bed: Bed, db: f32, toward: Option<Vec2>| {
        beds.push(BedLevel {
            bed,
            db,
            toward,
            rate: 1.0,
        });
    };
    // Water.
    if let Some((db, toward)) = near(s.shore, 3000.0) {
        put(Bed::Surf, db - 2.0, Some(toward));
    }
    if s.sea > 0.05 {
        // The open sea, where the shore's surf has faded.
        let offshore = s
            .shore
            .map_or(1.0, |n| (n.distance_m / 1500.0).clamp(0.0, 1.0));
        put(
            Bed::SeaCalm,
            -6.0 + share_db(s.sea * offshore) + height_db(agl, 40.0),
            None,
        );
    }
    if let Some((db, toward)) = near(s.river, 1200.0) {
        put(Bed::River, db - 3.0, Some(toward));
    }
    if let Some((db, toward)) = near(s.rapids, 700.0) {
        put(Bed::Rapids, db, Some(toward));
    }
    if let Some((db, toward)) = near(s.lake, 500.0) {
        put(Bed::Lake, db - 4.0, Some(toward));
    }
    if s.ice > 0.2 {
        put(
            Bed::Ice,
            -10.0 + share_db(s.ice) + height_db(agl, 30.0),
            None,
        );
    }
    // Life.
    if land_fauna {
        let mut shares: HashMap<Bed, f32> = HashMap::new();
        for (i, share) in s.biomes.iter().enumerate() {
            let Some(biome) = BiomeClass::from_u8(i as u8).filter(|_| *share > 0.0) else {
                continue;
            };
            for (bed, part) in life(biome, s.age) {
                *shares.entry(bed).or_default() += share * part;
            }
        }
        let base = |bed| match bed {
            Bed::Jungle => -6.0,
            Bed::ForestBirds => -8.0,
            Bed::Cicadas => -10.0,
            _ => -12.0,
        };
        let mut shares: Vec<_> = shares.into_iter().collect();
        shares.sort_by_key(|(bed, _)| *bed);
        for (bed, share) in shares {
            put(
                bed,
                base(bed) + share_db(share) + LIFE_FALLOFF * height_db(agl, GROUND_EAR_M),
                None,
            );
        }
        // Frogs by fresh water in warm lands, since the Jurassic.
        let warm: f32 = [
            BiomeClass::TropicalRainforest,
            BiomeClass::MonsoonSavanna,
            BiomeClass::Mediterranean,
            BiomeClass::TemperateBroadleaf,
            BiomeClass::TemperateRainforest,
        ]
        .iter()
        .map(|b| s.biomes[*b as usize])
        .sum();
        let fresh = [s.river, s.lake]
            .into_iter()
            .flatten()
            .map(|n| n.distance_m)
            .reduce(f32::min);
        if let Some(d) = fresh.filter(|_| warm > 0.2 && s.age.0 < 200e6)
            && let Some(db) = mix::distance_db(d.hypot(agl), 500.0)
        {
            put(Bed::Frogs, -10.0 + db + share_db(warm), None);
        }
    }
    // Towns: heard from higher than the land's life.
    if s.built > 0.02 {
        let town = share_db(s.built) + height_db(agl, 40.0);
        if s.age.0 < 120.0 {
            put(Bed::Street(s.town.street), -4.0 + town, None);
        } else if s.town.indigenous_americas {
            // No hooves: the Americas had no horses or carts before contact.
            put(Bed::CityAmericas, -6.0 + town, None);
        } else {
            put(Bed::CityOld, -6.0 + town, None);
            if s.age.0 < 500.0 && s.built > 0.1 {
                put(Bed::Hooves, -12.0 + town, None);
            }
        }
    }
    beds.retain(|b| b.db > QUIETEST_DB);
    beds.sort_by(|a, b| b.db.total_cmp(&a.db).then(a.bed.cmp(&b.bed)));
    beds.truncate(MAX_BEDS);
    // Wind: a breath near the ground, a rush high up and at speed.
    let up = (1.0 + agl / 30.0).log2();
    let fast = (s.speed_mps / 80.0).clamp(0.0, 1.0);
    beds.insert(
        0,
        BedLevel {
            bed: Bed::Wind,
            db: (-24.0 + 2.5 * up + 8.0 * fast).min(-6.0),
            toward: None,
            rate: 0.8 + 0.35 * fast + 0.1 * (agl / 1000.0).clamp(0.0, 1.0),
        },
    );
    beds
}

/// Most beds kept decoded in memory at once (`MAX_BEDS + 1` play together, with room for
/// short-lived transitions).
const MAX_BANKED_BEDS: usize = 6;

/// The beds' files, loaded lazily when wanted and evicted LRU when idle.
#[derive(Resource, Default)]
pub(super) struct BedBank {
    handles: HashMap<Bed, Handle<AudioSource>>,
    last_wanted: HashMap<Bed, u64>,
    tick: u64,
}

impl BedBank {
    /// Every bed's file handle.
    pub(super) fn handles(&self) -> impl Iterator<Item = &Handle<AudioSource>> {
        self.handles.values()
    }

    fn get(&self, bed: Bed) -> Option<&Handle<AudioSource>> {
        self.handles.get(&bed)
    }

    fn request(&mut self, bed: Bed, server: &AssetServer) -> bool {
        self.tick = self.tick.wrapping_add(1);
        self.last_wanted.insert(bed, self.tick);
        if self.handles.contains_key(&bed) {
            return false;
        }
        self.handles.insert(bed, load(server, bed));
        true
    }

    fn retain(&mut self, mut keep: impl FnMut(Bed) -> bool) {
        self.handles.retain(|&bed, _| {
            let kept = keep(bed);
            if !kept {
                self.last_wanted.remove(&bed);
            }
            kept
        });
    }

    fn trim(&mut self, keep: impl Fn(Bed) -> bool, max: usize) {
        while self.handles.len() > max {
            let victim = self
                .handles
                .keys()
                .copied()
                .filter(|&bed| !keep(bed))
                .min_by_key(|&bed| (self.last_wanted.get(&bed).copied().unwrap_or(0), bed));
            let Some(bed) = victim else {
                break;
            };
            self.handles.remove(&bed);
            self.last_wanted.remove(&bed);
        }
    }
}

/// What the beds should sound like now ([`levels`]), refreshed a few times a second.
#[derive(Resource, Default)]
pub(super) struct BedMix(Vec<BedLevel>);

/// The beds playing now.
#[derive(Resource, Default)]
pub(super) struct Playing(HashMap<Bed, Handle<AudioInstance>>);

impl Playing {
    /// Whether any bed plays.
    pub(super) fn any(&self) -> bool {
        !self.0.is_empty()
    }
}

/// How often the fields are read (s).
const SURVEY_EVERY_S: f64 = 0.25;

fn load(server: &AssetServer, bed: Bed) -> Handle<AudioSource> {
    server.load(format!("sounds/{}", bed.file()))
}

/// Loads any bed the mix asks for, swaps out old place beds when a new place bed arrives,
/// trims idle beds LRU above [`MAX_BANKED_BEDS`], and clears idle beds when outside a region.
pub(super) fn load_wanted(
    view: Option<Res<PlantView>>,
    mix: Res<BedMix>,
    playing: Option<Res<Playing>>,
    server: Res<AssetServer>,
    mut bank: ResMut<BedBank>,
) {
    let wanted = |bed: Bed| mix.0.iter().any(|level| level.bed == bed);
    let is_playing = |bed: Bed| playing.as_ref().is_some_and(|p| p.0.contains_key(&bed));
    let new_place = mix
        .0
        .iter()
        .any(|level| level.bed.of_a_place() && !bank.handles.contains_key(&level.bed));
    if new_place {
        bank.retain(|bed| !bed.of_a_place() || wanted(bed) || is_playing(bed));
    }
    for level in &mix.0 {
        bank.request(level.bed, &server);
    }
    if view.is_none() {
        bank.retain(|bed| wanted(bed) || is_playing(bed));
    } else {
        bank.trim(|bed| wanted(bed) || is_playing(bed), MAX_BANKED_BEDS);
    }
}

/// How far (m) the fly moves before its towns' voices are looked up again.
const TOWN_EVERY_M: f64 = 2000.0;

/// The last survey: when and where, the boulders of the grid it read, and the towns' voices
/// with where they were looked up.
#[derive(Default)]
pub(super) struct Sensing {
    last: Option<(f64, DVec3)>,
    speed_mps: f32,
    boulders: Option<(std::sync::Weak<RegionGrid>, Vec<DVec2>)>,
    town: Option<(DVec2, Town)>,
}

impl Sensing {
    /// The voices of the towns at local `at_m`.
    fn town_at(&mut self, grid: &RegionGrid, at_m: DVec2) -> Town {
        match self.town {
            Some((was, town)) if was.distance(at_m) < TOWN_EVERY_M => town,
            _ => {
                let town = Town::at(&grid.spec, at_m);
                self.town = Some((at_m, town));
                town
            }
        }
    }
}

#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
pub(super) fn sense(
    view: Option<Res<PlantView>>,
    region: Option<Res<ActiveRegion>>,
    sound: Option<Res<mix::SoundSettings>>,
    settlements: Option<Res<DrawnSettlements>>,
    underground: Option<Res<Underground>>,
    time: Res<Time<Real>>,
    mut sensing: Local<Sensing>,
    mut mix: ResMut<BedMix>,
) {
    // Off (or on the globe): nothing to survey, and every bed fades out.
    let Some(view) = view.filter(|_| sound.is_none_or(|s| s.ambient)) else {
        *sensing = Sensing::default();
        mix.0.clear();
        return;
    };
    let now = time.elapsed_secs_f64();
    let at = view.camera_local_m;
    if Underground::holds(underground.as_deref(), at) {
        // Neither the wind nor the wood is heard through the rock.
        mix.0.clear();
        return;
    }
    if let Some((then, was)) = sensing.last {
        let dt = now - then;
        if dt < SURVEY_EVERY_S {
            return;
        }
        let speed = ((at - was).length() / dt) as f32;
        // Smoothed, and a jump (a dive, a date change) is not speed.
        if speed < 2000.0 {
            sensing.speed_mps += (speed - sensing.speed_mps) * 0.5;
        }
    }
    sensing.last = Some((now, at));
    let grid = &view.grid;
    let fresh = sensing
        .boulders
        .as_ref()
        .is_none_or(|(g, _)| !g.ptr_eq(&Arc::downgrade(grid)));
    if fresh {
        let basis = region
            .as_ref()
            .filter(|r| Arc::ptr_eq(&r.grid, grid))
            .map(|r| r.frame.basis());
        let boulders = basis.map_or_else(Vec::new, |basis| {
            grid.boulders
                .iter()
                .filter_map(|b| basis.dir_to_local(RenderDir(b.dir)))
                .map(|(x, z)| DVec2::new(x, z))
                .collect()
        });
        sensing.boulders = Some((Arc::downgrade(grid), boulders));
        sensing.town = None;
    }
    let boulders = sensing.boulders.as_ref().map_or(&[][..], |(_, b)| b);
    let ground = timefly_core::terrain::blended_height_m(grid, at.x, at.z);
    // The settlement tiles round the fly whose buildings draw; without settlements at all
    // (headless tests) built land counts everywhere.
    let drawn = |p: DVec2| {
        settlements
            .as_ref()
            .is_none_or(|tiles| tiles.contains(grid, p))
    };
    let mut s = survey(&grid.inner, at, ground, boulders, drawn);
    s.speed_mps = sensing.speed_mps;
    let age = grid.spec.snapshot;
    s.age.0 = age.0;
    if s.built > 0.0 {
        s.town = sensing.town_at(grid, at.xz());
    }
    mix.0 = levels(&s, timefly_core::fauna::has_land_fauna(age));
}

pub(super) fn run_beds(
    mix: Res<BedMix>,
    camera: Query<(&Camera, &GlobalTransform), With<RegionCamera>>,
    bank: Res<BedBank>,
    sources: Res<Assets<AudioSource>>,
    mut instances: ResMut<Assets<AudioInstance>>,
    mut playing: ResMut<Playing>,
    ambience: Res<AudioChannel<Ambience>>,
) {
    let right = camera
        .iter()
        .find(|(c, _)| c.is_active)
        .map_or(Vec3::X, |(_, t)| t.right().as_vec3());
    let fade = AudioTween::linear(Duration::from_millis(1500));
    let glide = AudioTween::linear(Duration::from_millis(600));
    stop_unmixed(&mut playing, &mix.0, &mut instances, fade);
    for level in &mix.0 {
        // Wide sources: panned only part way.
        let pan = level
            .toward
            .map_or(0.0, |t| 0.6 * mix::pan(Vec3::new(t.x, 0.0, t.y), right));
        if let Some(handle) = playing.0.get(&level.bed).cloned() {
            follow(&mut playing, &mut instances, level, (handle, pan, glide));
            continue;
        }
        let Some(file) = bank.get(level.bed) else {
            continue;
        };
        if let Some(data) = sources.get(file) {
            let handle = start(&ambience, file, data, level, (pan, fade));
            playing.0.insert(level.bed, handle);
        }
    }
}

/// Fades out the beds playing that the mix no longer holds.
fn stop_unmixed(
    playing: &mut Playing,
    mix: &[BedLevel],
    instances: &mut Assets<AudioInstance>,
    fade: AudioTween,
) {
    playing.0.retain(|bed, handle| {
        if mix.iter().any(|b| b.bed == *bed) {
            return true;
        }
        if let Some(mut instance) = instances.get_mut(handle.id()) {
            instance.stop(fade);
        }
        false
    });
}

/// Glides a playing bed to its `level` and `pan`; forgets it once it has stopped.
fn follow(
    playing: &mut Playing,
    instances: &mut Assets<AudioInstance>,
    level: &BedLevel,
    (handle, pan, glide): (Handle<AudioInstance>, f32, AudioTween),
) {
    match instances.get_mut(handle.id()) {
        Some(instance) if instance.state() == PlaybackState::Stopped => {
            playing.0.remove(&level.bed);
        }
        Some(mut instance) => {
            instance.set_decibels(level.db, glide);
            instance.set_panning(pan, glide);
            instance.set_playback_rate(f64::from(level.rate), glide);
        }
        None => {}
    }
}

/// How far along its loop a bed starts (0–1): its own place for each, from its file's name.
fn start_share(bed: Bed) -> f64 {
    let sum: u32 = bed.file().bytes().map(u32::from).sum();
    f64::from(sum * 37 % 100) / 100.0
}

/// Starts a bed's loop, fading in, somewhere along it, so a bed coming back doesn't repeat its
/// opening.
fn start(
    ambience: &AudioChannel<Ambience>,
    file: &Handle<AudioSource>,
    data: &AudioSource,
    level: &BedLevel,
    (pan, fade): (f32, AudioTween),
) -> Handle<AudioInstance> {
    let length_s = data.sound.duration().as_secs_f64();
    let start = start_share(level.bed) * length_s;
    ambience
        .play(file.clone())
        .looped()
        .start_from(start)
        .with_volume(level.db)
        .with_panning(pan)
        .with_playback_rate(f64::from(level.rate))
        .fade_in(fade)
        .handle()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(agl_m: f32) -> Surroundings {
        Surroundings { agl_m, ..default() }
    }

    fn db_of(beds: &[BedLevel], bed: Bed) -> Option<f32> {
        beds.iter().find(|b| b.bed == bed).map(|b| b.db)
    }

    #[test]
    fn every_bed_has_its_file() {
        let towns = Street::ALL.map(Bed::Street).into_iter();
        for bed in Bed::EVERYWHERE
            .into_iter()
            .chain(towns)
            .chain([Bed::CityAmericas])
        {
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../timefly/assets/sounds")
                .join(bed.file());
            assert!(path.is_file(), "{bed:?}: {} is missing", bed.file());
        }
    }

    #[test]
    fn wind_always_blows_and_rises_with_height_and_speed() {
        let low = levels(&at(2.0), true);
        assert_eq!(low[0].bed, Bed::Wind);
        let high = levels(&at(1500.0), true);
        let fast = levels(
            &Surroundings {
                speed_mps: 80.0,
                ..at(2.0)
            },
            true,
        );
        assert!(high[0].db > low[0].db + 6.0);
        assert!(fast[0].db > low[0].db + 6.0 && fast[0].rate > low[0].rate);
        assert!(high[0].db <= -6.0, "never a roar");
    }

    #[test]
    fn surf_by_the_shore_and_calm_sea_offshore() {
        let coast = Surroundings {
            shore: Some(Near {
                distance_m: 100.0,
                toward: Vec2::X,
            }),
            sea: 0.5,
            ..at(5.0)
        };
        let beds = levels(&coast, true);
        assert!(db_of(&beds, Bed::Surf).unwrap() > -6.0);
        assert!(db_of(&beds, Bed::SeaCalm).is_none_or(|db| db < -20.0));
        let offshore = Surroundings {
            sea: 1.0,
            ..at(5.0)
        };
        let beds = levels(&offshore, true);
        assert!(db_of(&beds, Bed::Surf).is_none());
        assert!(db_of(&beds, Bed::SeaCalm).unwrap() > -10.0);
    }

    #[test]
    fn life_fits_the_era_and_fades_with_height() {
        let mut forest = at(5.0);
        forest.biomes[BiomeClass::TemperateBroadleaf as usize] = 1.0;
        let today = levels(&forest, true);
        assert!(db_of(&today, Bed::ForestBirds).unwrap() > -12.0);
        // The Cretaceous: no songbird chorus, crickets instead.
        forest.age = YearsBp(90e6);
        let cretaceous = levels(&forest, true);
        assert!(db_of(&cretaceous, Bed::ForestBirds).is_none());
        assert!(db_of(&cretaceous, Bed::Crickets).is_some());
        // No land animals at all: wind only.
        assert_eq!(levels(&forest, false).len(), 1);
        // High above the woods the birds are gone.
        forest.age = YearsBp(0.0);
        forest.agl_m = 800.0;
        assert!(db_of(&levels(&forest, true), Bed::ForestBirds).is_none());
    }

    #[test]
    fn towns_have_their_countrys_street_from_the_1929_stop_and_hooves_before() {
        let street = Bed::Street(Street::Tunis);
        let mut town = Surroundings {
            built: 0.6,
            town: Town {
                street: Street::Tunis,
                indigenous_americas: false,
            },
            ..at(20.0)
        };
        assert!(db_of(&levels(&town, true), street).is_some());
        town.age = YearsBp(97.0); // 1929
        assert!(db_of(&levels(&town, true), street).is_some());
        town.age = YearsBp(250.0); // 1776
        let old = levels(&town, true);
        assert!(db_of(&old, street).is_none());
        assert!(db_of(&old, Bed::CityOld).is_some() && db_of(&old, Bed::Hooves).is_some());
    }

    #[test]
    fn the_americas_own_towns_have_their_own_voices_and_no_hooves() {
        let mut town = Surroundings {
            built: 0.6,
            age: YearsBp(500.0), // 1526
            town: Town {
                street: Street::Apan,
                indigenous_americas: true,
            },
            ..at(20.0)
        };
        for age in [499.0, 1000.0] {
            town.age = YearsBp(age);
            let beds = levels(&town, true);
            assert!(db_of(&beds, Bed::CityAmericas).is_some());
            assert!(db_of(&beds, Bed::CityOld).is_none() && db_of(&beds, Bed::Hooves).is_none());
        }
        town.age = YearsBp(0.0);
        let beds = levels(&town, true);
        assert!(db_of(&beds, Bed::Street(Street::Apan)).is_some());
        assert!(db_of(&beds, Bed::CityAmericas).is_none());
    }

    #[test]
    fn a_town_speaks_the_language_of_where_the_fly_is() {
        use timefly_core::geo::{geo_to_render, latlon_to_geo};
        let spec = |lat, lon, year| {
            let centre = geo_to_render(latlon_to_geo(lat, lon));
            RegionSpec::new(centre, YearsBp::of_year(year), 1)
        };
        // Reims, and 200 km south and north-east of it.
        let reims = spec(49.26, 4.03, 1991);
        assert_eq!(Town::at(&reims, DVec2::ZERO).street, Street::Tours);
        assert_eq!(
            Town::at(&reims, DVec2::new(0.0, 200e3)).street,
            Street::Tours
        );
        assert_eq!(
            Town::at(&reims, DVec2::new(200e3, -200e3)).street,
            Street::Berlin
        );
        let tenochtitlan = Town::at(&spec(19.43, -99.13, 1450), DVec2::ZERO);
        assert!(tenochtitlan.indigenous_americas);
        let mexico_city = Town::at(&spec(19.43, -99.13, 1991), DVec2::ZERO);
        assert_eq!(mexico_city.street, Street::Apan);
        assert!(!mexico_city.indigenous_americas);
    }

    fn test_view() -> PlantView {
        use timefly_core::geo::{geo_to_render, latlon_to_geo};
        use timefly_core::region::biome::BiomeClass;
        use timefly_core::terrain::LodSettings;
        use timefly_core::vegetation::continent::Continent;
        use timefly_core::vegetation::place::fixtures::grid_with;
        let grid = std::sync::Arc::new(grid_with(
            geo_to_render(latlon_to_geo(49.26, 4.03)),
            YearsBp(0.0),
            BiomeClass::TemperateBroadleaf,
            Continent::Eurasia,
            0,
            |_, _| 0.0,
        ));
        PlantView {
            grid,
            camera_local_m: DVec3::ZERO,
            heading: bevy::math::DVec2::NEG_Y,
            settings: LodSettings::region(),
        }
    }

    fn bank_app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<AudioSource>()
            .init_resource::<BedBank>()
            .init_resource::<BedMix>()
            .init_resource::<Playing>()
            .insert_resource(test_view())
            .add_systems(Update, load_wanted);
        app
    }

    fn banked_after(app: &mut App, wanted: &[Bed]) -> Vec<Bed> {
        app.world_mut().resource_mut::<BedMix>().0 = wanted
            .iter()
            .map(|&bed| BedLevel {
                bed,
                db: -10.0,
                toward: None,
                rate: 1.0,
            })
            .collect();
        app.update();
        let mut beds: Vec<Bed> = app
            .world()
            .resource::<BedBank>()
            .handles
            .keys()
            .copied()
            .collect();
        beds.sort();
        beds
    }

    #[test]
    fn a_towns_recording_loads_when_wanted_and_makes_way_for_the_next() {
        let mut app = bank_app();
        let (tours, berlin) = (Bed::Street(Street::Tours), Bed::Street(Street::Berlin));
        assert_eq!(banked_after(&mut app, &[Bed::Wind]), [Bed::Wind]);
        assert_eq!(
            banked_after(&mut app, &[Bed::Wind, tours]),
            [Bed::Wind, tours]
        );
        assert_eq!(
            banked_after(&mut app, &[Bed::Wind]),
            [Bed::Wind, tours],
            "kept until another town is wanted or the cap evicts it"
        );
        assert_eq!(banked_after(&mut app, &[berlin]), [Bed::Wind, berlin]);
    }

    #[test]
    fn everywhere_beds_load_lazily_and_evict_lru_above_cap() {
        let mut app = bank_app();
        assert!(app.world().resource::<BedBank>().handles.is_empty());

        let beds = &Bed::EVERYWHERE[..MAX_BANKED_BEDS];
        for &bed in beds {
            banked_after(&mut app, &[bed]);
        }
        assert_eq!(
            app.world().resource::<BedBank>().handles.len(),
            MAX_BANKED_BEDS
        );
        // Protect beds[0] as playing and refresh beds[1] so beds[2] is evicted first.
        app.world_mut()
            .resource_mut::<Playing>()
            .0
            .insert(beds[0], Handle::default());
        banked_after(&mut app, &[beds[1]]);

        let extra = Bed::EVERYWHERE[MAX_BANKED_BEDS];
        let now = banked_after(&mut app, &[extra]);
        assert_eq!(now.len(), MAX_BANKED_BEDS);
        assert!(now.contains(&beds[0]), "playing bed kept");
        assert!(now.contains(&beds[1]), "recently wanted bed kept");
        assert!(!now.contains(&beds[2]), "oldest idle bed evicted");
        assert!(now.contains(&extra), "new bed loaded");
    }

    #[test]
    fn leaving_region_clears_idle_beds() {
        let mut app = bank_app();
        banked_after(&mut app, &[Bed::Wind, Bed::Surf]);
        app.world_mut()
            .resource_mut::<Playing>()
            .0
            .insert(Bed::Surf, Handle::default());
        app.world_mut().remove_resource::<PlantView>();
        assert_eq!(banked_after(&mut app, &[]), [Bed::Surf]);
        app.world_mut().resource_mut::<Playing>().0.clear();
        assert_eq!(banked_after(&mut app, &[]), []);
    }

    #[test]
    fn frogs_need_fresh_water_nearby() {
        let mut marsh = at(3.0);
        marsh.biomes[BiomeClass::TropicalRainforest as usize] = 0.8;
        assert!(db_of(&levels(&marsh, true), Bed::Frogs).is_none());
        marsh.lake = Some(Near {
            distance_m: 80.0,
            toward: Vec2::Y,
        });
        let beds = levels(&marsh, true);
        assert!(db_of(&beds, Bed::Frogs).is_some());
        assert!(db_of(&beds, Bed::Lake).is_some());
    }

    #[test]
    fn at_most_a_few_beds_play() {
        let mut busy = Surroundings {
            shore: Some(Near {
                distance_m: 50.0,
                toward: Vec2::X,
            }),
            river: Some(Near {
                distance_m: 50.0,
                toward: Vec2::Y,
            }),
            lake: Some(Near {
                distance_m: 50.0,
                toward: -Vec2::Y,
            }),
            rapids: Some(Near {
                distance_m: 50.0,
                toward: Vec2::Y,
            }),
            sea: 0.3,
            built: 0.3,
            ice: 0.5,
            ..at(1.0)
        };
        busy.biomes[BiomeClass::TropicalRainforest as usize] = 0.4;
        busy.biomes[BiomeClass::Mediterranean as usize] = 0.3;
        let beds = levels(&busy, true);
        assert_eq!(beds.len(), MAX_BEDS + 1);
        assert_eq!(beds[0].bed, Bed::Wind);
        assert!(beds[1..].windows(2).all(|w| w[0].db >= w[1].db));
    }

    /// A town's land use is read before its houses are placed (a millisecond a frame on the
    /// web): its murmur waits for the buildings there to draw, and grows as they spread.
    #[test]
    fn a_town_is_heard_only_where_its_buildings_draw() {
        let res = 41u32;
        let size = 40.0 * 100.0; // a texel every 100 m, from -2 km to +2 km
        let n = (res * res) as usize;
        let mut field = Field::dry(res, size, vec![10.0; n], vec![[0; 4]; n]);
        let all_built = timefly_core::region::grid::encode_landuse_share(Some(1.0));
        for cell in field.landuse_mut() {
            cell[2] = all_built;
        }
        let at = DVec3::new(0.0, 30.0, 0.0);
        let town = |drawn: &dyn Fn(DVec2) -> bool| {
            let s = survey(&field, at, 10.0, &[], drawn);
            (
                s.built,
                db_of(&levels(&s, true), Bed::Street(Street::Tours)),
            )
        };
        let (none, quiet) = town(&|_| false);
        assert_eq!(none, 0.0);
        assert!(quiet.is_none(), "no murmur before a house is drawn");
        // Only the east half drawn so far.
        let (half, some) = town(&|p| p.x >= 0.0);
        assert!((0.4..0.6).contains(&half), "{half}");
        let (all, full) = town(&|_| true);
        assert!((all - 1.0).abs() < 1e-3, "{all}");
        assert!(
            some.unwrap() < full.unwrap() - 4.0,
            "the murmur grows as the town draws"
        );
    }

    /// A small field: land in the west half, sea in the east, a lake and a river on the land.
    #[test]
    fn the_survey_reads_shore_river_lake_and_shares() {
        let res = 41u32;
        let size = 40.0 * 100.0; // a texel every 100 m
        let n = (res * res) as usize;
        let mut elevation = vec![10.0f32; n];
        let forest = [BiomeClass::TemperateBroadleaf as u8, 0, 0, 0];
        let mut surface = vec![forest; n];
        for row in 0..res {
            for col in 21..res {
                let i = (row * res + col) as usize;
                elevation[i] = -20.0;
                surface[i] = [0, 0, 0, 0];
            }
        }
        let mut field = Field::dry(res, size, elevation.clone(), surface);
        let levels = field.water_level_m_mut();
        for (i, h) in elevation.iter().enumerate() {
            if *h < 0.0 {
                levels[i] = 0.0;
            }
        }
        // A lake texel at row 20, col 10: water above its ground, not at sea level.
        let lake = 20 * res as usize + 10;
        levels[lake] = 15.0;
        // The fly at the land's middle (col 15, row 20), 30 m up.
        let at = DVec3::new(-2000.0 + 1500.0, 40.0, 0.0);
        let s = survey(&field, at, 10.0, &[DVec2::new(-500.0, 300.0)], |_| true);
        assert!((s.agl_m - 30.0).abs() < 1e-3);
        let shore = s.shore.unwrap();
        assert!((shore.distance_m - 600.0).abs() < 1.0, "{shore:?}");
        assert!(shore.toward.x > 0.99, "the sea is east");
        let lake = s.lake.unwrap();
        assert!((lake.distance_m - 500.0).abs() < 1.0 && lake.toward.x < -0.99);
        assert!(s.river.is_none());
        let rapids = s.rapids.unwrap();
        assert!((rapids.distance_m - 300.0).abs() < 1.0);
        assert!(s.sea > 0.1 && s.sea < 0.5, "{}", s.sea);
        let woods = s.biomes[BiomeClass::TemperateBroadleaf as usize];
        assert!(
            (woods + s.sea - 1.0).abs() < 0.01,
            "land is woods, the rest sea"
        );
    }
}
