//! Wild roaming hominin bands outside camps: *Australopithecus* foraging across African savannas
//! at 3 Ma, and foraging parties of *Homo erectus*, *Homo floresiensis*, Denisovans, Neanderthals,
//! and early *Homo sapiens* between 1.8 Ma and 38 ka.

use std::collections::HashMap;
use std::f32::consts::TAU;

use bevy::camera::visibility::{RenderLayers, VisibilityRange};
use bevy::math::{DVec2, DVec3};
use bevy::prelude::*;
use bevy::transform::TransformSystems;
use timefly_core::culture::hominins::{self, ARCHAIC_MIN_AGE_BP, HOMININ_MAX_AGE_BP, Hominin};
use timefly_core::deep_time::{CalendarYear, YearsBp};
use timefly_core::discoveries::Find;
use timefly_core::geo::{geo_to_latlon, latlon_to_geo, render_to_geo};
use timefly_core::region::biome::BiomeClass;
use timefly_core::region::grid::RegionGrid;
use timefly_core::settlement::skins::peoples_at;
use timefly_core::terrain::{LodSettings, blended_water, drawn_ground_m};
use timefly_core::vegetation::kinds::SizeClass;
use timefly_core::vegetation::place::{Plant, biome_at};
use timefly_people::band::{Tool, Walker, stride_pose, walker};
use timefly_people::figure::{Clothes, FUR};
use timefly_people::{Folk, Hat, Headgear, Look, Rgb, Skins, Surface};
use timefly_shell::people::{daylit, head_on};

use crate::plants::PlantTiles;
use crate::render_origin::{RenderOrigin, RenderOriginSystems};
use crate::scene::{PlantTileSystems, PlantView, TERRAIN_LAYER};
use crate::spotting::Spottable;

/// Bands spawn within this distance (m) of the fly and despawn past [`KEEP_M`].
const SPAWN_M: f64 = 135.0;
const KEEP_M: f64 = 150.0;
const FADE_M: std::ops::Range<f32> = 105.0..130.0;
/// Minimum spacing (m) between two roaming bands.
const APART_M: f64 = 160.0;
const TRUNK_CLEAR_M: f64 = 2.5;
const MAX_SLOPE: f32 = 0.45;
const CANDIDATE_TRIES: u32 = 12;

const HIDE: &[Rgb] = &[
    [150, 108, 68],
    [176, 136, 92],
    [122, 84, 54],
    [206, 178, 136],
    [142, 86, 62],
    [98, 76, 58],
];
const PELT: &[Rgb] = &[[112, 86, 62], [84, 62, 46], [142, 132, 120], [150, 96, 56]];
const SOLES: Rgb = [92, 66, 44];
const FUR_COAT: Rgb = [62, 42, 28];

pub(super) fn install(app: &mut App) {
    app.add_systems(
        PostUpdate,
        (find, draw.after(RenderOriginSystems))
            .chain()
            .after(PlantTileSystems)
            .before(TransformSystems::Propagate),
    );
}

#[derive(Clone, Copy, Debug)]
struct Dice(u32);

impl Dice {
    fn new(seed: u32) -> Self {
        Self(seed)
    }

    fn next(&mut self) -> u32 {
        let mut x = self.0.wrapping_add(0x9e37_79b9);
        self.0 = x;
        x ^= x >> 16;
        x = x.wrapping_mul(0x7feb_352d);
        x ^= x >> 15;
        x = x.wrapping_mul(0x846c_a68b);
        x ^ (x >> 16)
    }

    fn roll(&mut self) -> f32 {
        self.next() as f32 / u32::MAX as f32
    }

    fn between(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.roll()
    }

    fn pick<T: Copy>(&mut self, from: &[T]) -> T {
        from[(self.next() as usize) % from.len()]
    }
}

/// One segment of a band's closed loop: walk to `to`, then pause to forage for `pause_s`.
#[derive(Clone, Copy, Debug)]
pub struct Leg {
    pub from: Vec2,
    pub to: Vec2,
    pub walk_s: f32,
    pub pause_s: f32,
}

/// A member specification stored purely on the tile before meshing.
#[derive(Clone, Copy, Debug)]
pub struct MemberSpec {
    pub seed: u64,
    pub child: bool,
    pub lag_s: f32,
    pub side_m: f32,
    pub tool: Tool,
    pub skin: Skins,
    pub year: CalendarYear,
}

/// A roaming hominin band anchored at `foot` (region-local m).
#[derive(Clone, Debug)]
pub struct Band {
    pub foot: DVec3,
    pub kind: Hominin,
    pub biome: Option<BiomeClass>,
    pub lat: f64,
    pub elev_m: f64,
    pub speed_m_s: f32,
    pub phase_s: f32,
    pub legs: Vec<Leg>,
    pub round_s: f32,
    pub members: Vec<MemberSpec>,
}

/// Bands planned for a vegetation tile.
#[derive(Component, Default)]
pub struct HomininBands(pub Vec<Band>);

#[derive(Component, Clone, Copy)]
struct BandPart;

/// Active entity set for one drawn band member.
struct DrawnMember {
    walker: Walker,
    trunk: Entity,
    arms: [[Entity; 2]; 2],
    legs: [[Entity; 2]; 2],
    feet: [Entity; 2],
    tool: Option<Entity>,
    spec: MemberSpec,
}

struct DrawnBand {
    members: Vec<DrawnMember>,
}

impl DrawnBand {
    fn despawn(&self, commands: &mut Commands) {
        for m in &self.members {
            commands.entity(m.trunk).try_despawn();
            for pair in m.arms.iter().chain(&m.legs) {
                for &e in pair {
                    commands.entity(e).try_despawn();
                }
            }
            for &e in &m.feet {
                commands.entity(e).try_despawn();
            }
            if let Some(t) = m.tool {
                commands.entity(t).try_despawn();
            }
        }
    }
}

fn tile_seed(ix: i64, iz: i64, age: YearsBp) -> u32 {
    let hx = (ix as u32).wrapping_mul(0x9e37_79b1);
    let hz = (iz as u32).wrapping_mul(0x85eb_ca77);
    let ha = (age.0.round() as u32).wrapping_mul(0xc2b2_ae3d);
    hx ^ hz.rotate_left(13) ^ ha.rotate_left(7)
}

fn is_active_age(age: YearsBp) -> bool {
    (ARCHAIC_MIN_AGE_BP..HOMININ_MAX_AGE_BP).contains(&age.0)
}

fn is_tibet(lat: f64, lon: f64) -> bool {
    (27.0..=40.0).contains(&lat) && (78.0..=104.0).contains(&lon)
}

fn altitude_ok(kind: Hominin, lat: f64, lon: f64, elev_m: f64) -> bool {
    let limit = if kind == Hominin::Denisovan && is_tibet(lat, lon) {
        4600.0
    } else {
        4200.0
    };
    elev_m <= limit
}

fn clear_of_trunks(pos: DVec2, plants: &[Plant]) -> bool {
    let min_sq = TRUNK_CLEAR_M * TRUNK_CLEAR_M;
    plants
        .iter()
        .all(|p| p.local_m.xz().distance_squared(pos) >= min_sq)
}

fn spot_valid(
    grid: &RegionGrid,
    settings: &LodSettings,
    pos: DVec2,
    plants: &[Plant],
) -> Option<(f32, Option<BiomeClass>)> {
    let foot = drawn_ground_m(grid, settings, pos.x, pos.y, 0);
    if !foot.is_finite() || foot <= 0.2 {
        return None;
    }
    let water = blended_water(grid, pos.x, pos.y);
    if water.thickness_m > 0.0 || (water.ribbon_m >= 0.0 && water.level_m > foot) {
        return None;
    }
    let gx = drawn_ground_m(grid, settings, pos.x + 3.0, pos.y, 0);
    let gz = drawn_ground_m(grid, settings, pos.x, pos.y + 3.0, 0);
    if (gx - foot).abs().max((gz - foot).abs()) / 3.0 > MAX_SLOPE {
        return None;
    }
    let biome = biome_at(grid, pos.x, pos.y);
    if biome == Some(BiomeClass::IceCap) {
        return None;
    }
    if !clear_of_trunks(pos, plants) {
        return None;
    }
    Some((foot, biome))
}

fn build_loop(
    foot: DVec3,
    plants: &[Plant],
    speed: f32,
    dice: &mut Dice,
    dry_ok: impl Fn(DVec2) -> bool,
) -> Vec<Leg> {
    let count = 4 + (dice.next() as usize % 3);
    let base = dice.roll() * TAU;
    let mut pts = Vec::with_capacity(count);
    for i in 0..count {
        let angle = base + i as f32 * TAU / count as f32 + dice.between(-0.22, 0.22);
        let radius = dice.between(10.0, 22.0);
        let off = Vec2::from_angle(angle) * radius;
        let world = foot.xz() + off.as_dvec2();
        if clear_of_trunks(world, plants) && dry_ok(world) {
            pts.push(off);
        } else {
            pts.push(off * 0.4);
        }
    }
    if pts.len() < 3 {
        return Vec::new();
    }
    let mut legs = Vec::with_capacity(pts.len());
    for i in 0..pts.len() {
        let from = pts[i];
        let to = pts[(i + 1) % pts.len()];
        let dist = from.distance(to).max(1.0);
        legs.push(Leg {
            from,
            to,
            walk_s: dist / speed,
            pause_s: dice.between(2.5, 5.0),
        });
    }
    legs
}

fn member_tool(kind: Hominin, child: bool, dice: &mut Dice) -> Tool {
    if child {
        return Tool::None;
    }
    let r = dice.roll();
    if kind == Hominin::Australopithecus {
        if r < 0.80 { Tool::None } else { Tool::Stick }
    } else if r < 0.45 {
        Tool::Spear
    } else if r < 0.72 {
        Tool::Handaxe
    } else if r < 0.90 {
        Tool::Stick
    } else {
        Tool::None
    }
}

struct BandSpot {
    kind: Hominin,
    lat: f64,
    lon: f64,
    age: YearsBp,
    biome: Option<BiomeClass>,
    elev_m: f64,
    foot: DVec3,
}

fn band_spec(
    spot: BandSpot,
    plants: &[Plant],
    seed: u32,
    dry_ok: impl Fn(DVec2) -> bool,
) -> Option<Band> {
    let BandSpot {
        kind,
        lat,
        lon,
        age,
        biome,
        elev_m,
        foot,
    } = spot;
    let mut dice = Dice::new(seed ^ 0x3b71_9d4f);
    let chance = if kind == Hominin::Australopithecus {
        0.45
    } else {
        0.30
    };
    if dice.roll() >= chance {
        return None;
    }
    let count = if kind == Hominin::Australopithecus {
        3 + (dice.next() as usize % 4)
    } else {
        2 + (dice.next() as usize % 4)
    };
    let speed_m_s = match kind {
        Hominin::Australopithecus | Hominin::Floresiensis => dice.between(0.72, 0.92),
        _ => dice.between(0.90, 1.22),
    };
    let legs = build_loop(foot, plants, speed_m_s, &mut dice, dry_ok);
    if legs.is_empty() {
        return None;
    }
    let round_s: f32 = legs.iter().map(|l| l.walk_s + l.pause_s).sum();
    let skin = match kind.skin_band(lat, lon) {
        Some(band) => Skins::of(band),
        None => Skins(peoples_at(latlon_to_geo(lat, lon), age)),
    };
    let year = CalendarYear(age.date().0.round() as i32);
    let mut members = Vec::with_capacity(count);
    for i in 0..count {
        let child = count >= 4 && i == count - 1;
        let side = (i as f32 - (count as f32 - 1.0) * 0.5) * 1.15;
        members.push(MemberSpec {
            seed: u64::from(dice.next()),
            child,
            lag_s: i as f32 * 1.25,
            side_m: side,
            tool: member_tool(kind, child, &mut dice),
            skin,
            year,
        });
    }
    Some(Band {
        foot,
        kind,
        biome,
        lat,
        elev_m,
        speed_m_s,
        phase_s: dice.roll() * round_s,
        legs,
        round_s,
        members,
    })
}

/// Pure deterministic planner for tests and headless verification.
#[cfg(test)]
fn plan_at(
    kind_override_geo: (f64, f64),
    age: YearsBp,
    biome: Option<BiomeClass>,
    elev_m: f64,
    seed: u32,
) -> Option<Band> {
    if !is_active_age(age) {
        return None;
    }
    let (lat, lon) = kind_override_geo;
    let kind = hominins::pick_at(lat, lon, age, seed)?;
    if !altitude_ok(kind, lat, lon, elev_m) || biome == Some(BiomeClass::IceCap) {
        return None;
    }
    let spot = BandSpot {
        kind,
        lat,
        lon,
        age,
        biome,
        elev_m,
        foot: DVec3::new(0.0, elev_m, 0.0),
    };
    band_spec(spot, &[], seed, |_| true)
}

fn dress_for(
    kind: Hominin,
    look: &Look,
    biome: Option<BiomeClass>,
    lat: f64,
    elev_m: f64,
    seed: u64,
) -> (Clothes, Headgear) {
    let mut dice = Dice::new(seed as u32 ^ 0x6a09_e667);
    if kind == Hominin::Australopithecus {
        let clothes = Clothes {
            shirt: FUR_COAT,
            trousers: FUR_COAT,
            belt: FUR_COAT,
            shoes: look.skin(),
            top: FUR,
            sleeves: 0.96,
            legs: 0.95,
            ..Clothes::new(FUR_COAT, FUR_COAT, look.skin())
        };
        return (clothes, Headgear::BARE);
    }
    let cold = matches!(
        biome,
        Some(BiomeClass::Tundra | BiomeClass::Boreal | BiomeClass::ColdDesert | BiomeClass::Alpine)
    ) || lat.abs() >= 48.0
        || elev_m >= 2600.0;
    let bitter = biome == Some(BiomeClass::Tundra) || lat.abs() >= 58.0 || elev_m >= 3200.0;
    let hot = matches!(
        biome,
        Some(BiomeClass::TropicalRainforest | BiomeClass::MonsoonSavanna | BiomeClass::HotDesert)
    ) || lat.abs() < 22.0;
    let hide = dice.pick(HIDE);
    let legs = dice.pick(HIDE);
    if cold {
        let pelt = dice.pick(PELT);
        let worn = if bitter {
            Headgear::new(Hat::Pelt, dice.pick(PELT))
        } else {
            Headgear::BARE
        };
        let clothes = Clothes {
            shirt: if bitter { pelt } else { hide },
            top: if bitter { FUR } else { Surface::Weave },
            shoes: SOLES,
            sleeves: if bitter { 0.80 } else { 0.45 },
            legs: if bitter { 1.0 } else { 0.90 },
            mantle: Some(pelt),
            boots: if bitter { 0.28 } else { 0.14 },
            bulk: if bitter { 0.011 } else { 0.004 },
            ..Clothes::new(hide, legs, SOLES)
        };
        (clothes, worn)
    } else if hot {
        let covered = matches!(
            look.build,
            timefly_people::Build::Woman | timefly_people::Build::Child
        );
        let (top, shirt) = if covered {
            (Surface::Weave, hide)
        } else {
            (Surface::Skin, look.skin())
        };
        let clothes = Clothes {
            shirt,
            top,
            sleeves: 0.0,
            legs: 0.42,
            shoes: look.skin(),
            ..Clothes::new(shirt, legs, look.skin())
        };
        (clothes, Headgear::BARE)
    } else {
        let clothes = Clothes {
            sleeves: 0.0,
            legs: 0.55,
            shoes: look.skin(),
            ..Clothes::new(hide, legs, look.skin())
        };
        (clothes, Headgear::BARE)
    }
}

fn find(
    mut commands: Commands,
    view: Option<Res<PlantView>>,
    plants: Option<Res<PlantTiles>>,
    known: Query<(), With<HomininBands>>,
    existing: Query<&HomininBands>,
) {
    let (Some(view), Some(plants)) = (view, plants) else {
        return;
    };
    let age = view.grid.spec.snapshot;
    if !is_active_age(age) {
        return;
    }
    let next = plants.placed().find(|tile| {
        tile.shown
            && tile.key.class == SizeClass::Tree
            && tile.nearest_m(view.camera_local_m) < KEEP_M + 6.0
            && !known.contains(tile.entity)
    });
    let Some(tile) = next else {
        return;
    };
    let seed = tile_seed(tile.key.ix, tile.key.iz, age);
    let mut dice = Dice::new(seed);
    let centre = tile.key.centre();
    let other_feet: Vec<DVec3> = existing
        .iter()
        .flat_map(|b| b.0.iter().map(|x| x.foot))
        .collect();
    let mut found = Vec::new();
    for attempt in 0..CANDIDATE_TRIES {
        let off = DVec2::new(
            f64::from(dice.between(-96.0, 96.0)),
            f64::from(dice.between(-96.0, 96.0)),
        );
        let pos = centre + off;
        if other_feet.iter().any(|f| f.xz().distance(pos) < APART_M) {
            continue;
        }
        let Some((foot_y, biome)) = spot_valid(&view.grid, &view.settings, pos, &tile.plants)
        else {
            continue;
        };
        let dir = view.grid.spec.frame().local_to_dir(pos.x, pos.y);
        let (lat, lon) = geo_to_latlon(render_to_geo(dir));
        let Some(kind) = hominins::pick_at(lat, lon, age, seed.wrapping_add(attempt)) else {
            continue;
        };
        if !altitude_ok(kind, lat, lon, f64::from(foot_y)) {
            continue;
        }
        let foot = DVec3::new(pos.x, f64::from(foot_y), pos.y);
        let dry_ok = |p: DVec2| {
            let y = drawn_ground_m(&view.grid, &view.settings, p.x, p.y, 0);
            let w = blended_water(&view.grid, p.x, p.y);
            y > 0.2 && w.thickness_m <= 0.0 && !(w.ribbon_m >= 0.0 && w.level_m > y)
        };
        let spot = BandSpot {
            kind,
            lat,
            lon,
            age,
            biome,
            elev_m: f64::from(foot_y),
            foot,
        };
        if let Some(band) = band_spec(spot, &tile.plants, seed.wrapping_add(attempt * 31), dry_ok) {
            found.push(band);
            break;
        }
    }
    commands.entity(tile.entity).insert(HomininBands(found));
}

fn build_member(
    band: &Band,
    spec: MemberSpec,
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
) -> DrawnMember {
    let folk = Folk {
        skin: spec.skin,
        kind: band.kind,
        ..Folk::everyone(spec.year)
    };
    let preview = if spec.child {
        Look::child(spec.seed, folk)
    } else {
        Look::new(spec.seed, folk)
    };
    let (clothes, worn) = dress_for(
        band.kind,
        &preview,
        band.biome,
        band.lat,
        band.elev_m,
        spec.seed,
    );
    let w = walker(
        spec.seed, band.kind, folk, clothes, worn, spec.tool, spec.child,
    );
    let range = VisibilityRange {
        start_margin: 0.0..0.0,
        end_margin: FADE_M,
        use_aabb: false,
    };
    let look = (daylit(), RenderLayers::layer(TERRAIN_LAYER), range);
    let trunk = commands
        .spawn((
            BandPart,
            Mesh3d(meshes.add(w.parts.trunk.clone())),
            Transform::default(),
            Visibility::Inherited,
            look.clone(),
        ))
        .id();
    commands.spawn((head_on(trunk, w.parts.head), look.clone()));
    if let Some(find) = Find::hominin(band.kind) {
        commands.entity(trunk).insert((
            Spottable::new(find, 1.6 * w.look.tall()),
            Name::new(band.kind.name()),
        ));
    }
    let arm_meshes = w.parts.arms.each_ref().map(|m| meshes.add(m.clone()));
    let leg_meshes = w.parts.legs.each_ref().map(|m| meshes.add(m.clone()));
    let foot_mesh = meshes.add(w.parts.foot.clone());
    let tool_mesh = w.parts.tool.as_ref().map(|m| meshes.add(m.clone()));
    let spawn_part = |commands: &mut Commands, mesh: Handle<Mesh>| {
        commands
            .spawn((
                BandPart,
                Mesh3d(mesh),
                Transform::default(),
                Visibility::Inherited,
                look.clone(),
            ))
            .id()
    };
    let arms = [0, 1].map(|_| {
        [
            spawn_part(commands, arm_meshes[0].clone()),
            spawn_part(commands, arm_meshes[1].clone()),
        ]
    });
    let legs = [0, 1].map(|_| {
        [
            spawn_part(commands, leg_meshes[0].clone()),
            spawn_part(commands, leg_meshes[1].clone()),
        ]
    });
    let feet = [0, 1].map(|_| spawn_part(commands, foot_mesh.clone()));
    let tool = tool_mesh.map(|m| spawn_part(commands, m));
    DrawnMember {
        walker: w,
        trunk,
        arms,
        legs,
        feet,
        tool,
        spec,
    }
}

/// Sample a band's closed loop at cycle time `t`: returns `(offset_xz, forward_xz, walk_blend, forage_blend)`.
fn sample_loop(legs: &[Leg], round_s: f32, t: f32) -> (Vec2, Vec2, f32, f32) {
    let mut rem = t.rem_euclid(round_s);
    for leg in legs {
        let total = leg.walk_s + leg.pause_s;
        if rem < total {
            let dir = (leg.to - leg.from).normalize_or(Vec2::X);
            if rem < leg.walk_s {
                let u = (rem / leg.walk_s.max(1e-4)).clamp(0.0, 1.0);
                return (leg.from.lerp(leg.to, u), dir, 1.0, 0.0);
            }
            let p = (rem - leg.walk_s) / leg.pause_s.max(1e-4);
            let forage = (p * std::f32::consts::PI).sin().max(0.0);
            return (leg.to, dir, 0.0, forage);
        }
        rem -= total;
    }
    let first = legs[0];
    (
        first.from,
        (first.to - first.from).normalize_or(Vec2::X),
        0.0,
        0.0,
    )
}

fn pose_member(
    m: &DrawnMember,
    band: &Band,
    clock: f32,
    view: &PlantView,
    origin: &RenderOrigin,
    commands: &mut Commands,
    transforms: &mut Query<&mut Transform, With<BandPart>>,
) {
    let t = clock + band.phase_s - m.spec.lag_s;
    let (off, dir, walk_b, forage_b) = sample_loop(&band.legs, band.round_s, t);
    let perp = Vec2::new(-dir.y, dir.x);
    let xz = band.foot.xz() + (off + perp * m.spec.side_m).as_dvec2();
    let y = drawn_ground_m(&view.grid, &view.settings, xz.x, xz.y, 0);
    let world = DVec3::new(xz.x, f64::from(y), xz.y);
    let yaw = (-dir.y).atan2(dir.x);
    let root = Transform::from_translation(origin.to_render(world))
        .with_rotation(Quat::from_rotation_y(yaw));
    let look_at = if forage_b > 0.45 {
        Vec3::new(1.2, 0.3, 0.0)
    } else {
        Vec3::new(4.0, 1.45, 0.0)
    };
    let posed = stride_pose(&m.walker, t, band.speed_m_s, walk_b, forage_b, look_at);
    super::street_animals::put(
        commands,
        transforms,
        m.trunk,
        root * Transform::from_isometry(posed.trunk),
    );
    for (side, pair) in m.arms.iter().enumerate() {
        for (b, &e) in pair.iter().enumerate() {
            let (iso, long) = posed.arms[side][b];
            super::street_animals::put(
                commands,
                transforms,
                e,
                root * Transform::from_isometry(iso).with_scale(Vec3::new(long, 1.0, 1.0)),
            );
        }
    }
    for (side, pair) in m.legs.iter().enumerate() {
        for (b, &e) in pair.iter().enumerate() {
            let (iso, long) = posed.legs[side][b];
            super::street_animals::put(
                commands,
                transforms,
                e,
                root * Transform::from_isometry(iso).with_scale(Vec3::new(long, 1.0, 1.0)),
            );
        }
    }
    for (side, &e) in m.feet.iter().enumerate() {
        super::street_animals::put(
            commands,
            transforms,
            e,
            root * Transform::from_isometry(posed.shoes[side]),
        );
    }
    if let Some(tool_e) = m.tool {
        let (iso, long) = posed.arms[1][1];
        let hand = Vec3::X * (0.5 * m.walker.arm_m * m.walker.parts.size * long);
        super::street_animals::put(
            commands,
            transforms,
            tool_e,
            root * Transform::from_isometry(iso) * Transform::from_translation(hand),
        );
    }
}

#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
fn draw(
    mut commands: Commands,
    view: Option<Res<PlantView>>,
    tiles: Query<(Entity, &HomininBands)>,
    origin: Res<RenderOrigin>,
    time: Res<Time>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut drawn: Local<HashMap<(Entity, usize), DrawnBand>>,
    mut transforms: Query<&mut Transform, With<BandPart>>,
) {
    let active = view
        .as_deref()
        .is_some_and(|v| is_active_age(v.grid.spec.snapshot));
    let eye = view.as_deref().map(|v| v.camera_local_m);
    let band_of = |(tile, k): &(Entity, usize)| tiles.get(*tile).ok()?.1.0.get(*k);
    drawn.retain(|id, band| {
        let keep = active
            && eye.is_some_and(|eye| band_of(id).is_some_and(|b| b.foot.distance(eye) <= KEEP_M));
        if !keep {
            band.despawn(&mut commands);
        }
        keep
    });
    let (Some(view), Some(eye)) = (view, eye) else {
        return;
    };
    if !active {
        return;
    }
    for (tile, bands) in &tiles {
        for (k, band) in bands.0.iter().enumerate() {
            if band.foot.distance(eye) <= SPAWN_M {
                drawn.entry((tile, k)).or_insert_with(|| DrawnBand {
                    members: band
                        .members
                        .iter()
                        .map(|&spec| build_member(band, spec, &mut commands, &mut meshes))
                        .collect(),
                });
            }
        }
    }
    let clock = time.elapsed_secs_wrapped();
    for (id, drawn_band) in drawn.iter() {
        let Some(band) = band_of(id) else {
            continue;
        };
        for m in &drawn_band.members {
            pose_member(
                m,
                band,
                clock,
                &view,
                &origin,
                &mut commands,
                &mut transforms,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn find_band(lat: f64, lon: f64, age: f64, biome: Option<BiomeClass>, elev: f64) -> Band {
        (0..64)
            .find_map(|s| plan_at((lat, lon), YearsBp(age), biome, elev, s))
            .expect("expected a band")
    }

    #[test]
    fn roaming_bands_match_eras_and_dress() {
        let a = find_band(
            -2.99,
            35.35,
            3.0e6,
            Some(BiomeClass::MonsoonSavanna),
            1400.0,
        );
        assert_eq!(a.kind, Hominin::Australopithecus);
        assert!((3..=6).contains(&a.members.len()));
        let af = Folk::everyone(a.members[0].year).kind(a.kind);
        let al = Look::new(a.members[0].seed, af);
        let (ac, aw) = dress_for(a.kind, &al, a.biome, a.lat, a.elev_m, a.members[0].seed);
        assert!(ac.is_bare_fur());
        assert_eq!(aw.hat, Hat::Bare);

        let e_af = find_band(
            -2.99,
            35.35,
            1.0e6,
            Some(BiomeClass::MonsoonSavanna),
            1400.0,
        );
        assert_eq!(e_af.kind, Hominin::Erectus);
        let e_jv = find_band(
            -7.44,
            110.83,
            1.0e6,
            Some(BiomeClass::TropicalRainforest),
            120.0,
        );
        assert_eq!(e_jv.kind, Hominin::Erectus);

        let eu_100 = find_band(48.8, 2.3, 100_000.0, Some(BiomeClass::Tundra), 120.0);
        assert_eq!(eu_100.kind, Hominin::Neanderthal);
        let nf = Folk::everyone(eu_100.members[0].year).kind(eu_100.kind);
        let nl = Look::new(eu_100.members[0].seed, nf);
        let (nc, nw) = dress_for(
            eu_100.kind,
            &nl,
            eu_100.biome,
            eu_100.lat,
            eu_100.elev_m,
            eu_100.members[0].seed,
        );
        assert!(!nc.is_bare_fur());
        assert_eq!(nw.hat, Hat::Pelt);

        let altai_kinds: std::collections::BTreeSet<Hominin> = (0..64)
            .filter_map(|s| {
                plan_at(
                    (51.40, 84.68),
                    YearsBp(100_000.0),
                    Some(BiomeClass::Boreal),
                    670.0,
                    s,
                )
            })
            .map(|b| b.kind)
            .collect();
        assert_eq!(
            altai_kinds,
            std::collections::BTreeSet::from([Hominin::Denisovan, Hominin::Neanderthal])
        );

        let flores = find_band(
            -8.53,
            120.44,
            100_000.0,
            Some(BiomeClass::TropicalRainforest),
            500.0,
        );
        assert_eq!(flores.kind, Hominin::Floresiensis);

        let eu_50: std::collections::BTreeSet<Hominin> = (0..64)
            .filter_map(|s| {
                plan_at(
                    (48.8, 2.3),
                    YearsBp(50_000.0),
                    Some(BiomeClass::Steppe),
                    100.0,
                    s,
                )
            })
            .map(|b| b.kind)
            .collect();
        assert_eq!(
            eu_50,
            std::collections::BTreeSet::from([Hominin::Neanderthal, Hominin::Sapiens])
        );

        for age in [0.0, 21_000.0, 66.0e6] {
            assert!(
                (0..32).all(|s| plan_at(
                    (-2.99, 35.35),
                    YearsBp(age),
                    Some(BiomeClass::MonsoonSavanna),
                    1400.0,
                    s
                )
                .is_none()),
                "no roaming bands at {age}"
            );
        }
    }

    #[test]
    fn dress_for_covers_cold_hot_and_temperate_climates() {
        let folk = Folk::everyone(CalendarYear(-98_000)).kind(Hominin::Sapiens);
        let look = |build| {
            let mut l = Look::new(7, folk);
            l.build = build;
            l
        };
        // Non-bitter cold: boreal, moderate latitude and elevation.
        let (mild_cold, mild_hat) = dress_for(
            Hominin::Neanderthal,
            &look(timefly_people::Build::Man),
            Some(BiomeClass::Boreal),
            45.0,
            500.0,
            11,
        );
        assert_eq!(mild_cold.top, Surface::Weave);
        assert_eq!(mild_hat.hat, Hat::Bare);

        // Hot biome: covered for woman/child, bare chest for man.
        let (hot_woman, hot_hat) = dress_for(
            Hominin::Sapiens,
            &look(timefly_people::Build::Woman),
            Some(BiomeClass::TropicalRainforest),
            5.0,
            100.0,
            12,
        );
        assert_eq!(hot_woman.top, Surface::Weave);
        assert_eq!(hot_hat.hat, Hat::Bare);

        let (hot_man, _) = dress_for(
            Hominin::Sapiens,
            &look(timefly_people::Build::Man),
            Some(BiomeClass::TropicalRainforest),
            5.0,
            100.0,
            13,
        );
        assert_eq!(hot_man.top, Surface::Skin);

        // Temperate fallback.
        let (temp, temp_hat) = dress_for(
            Hominin::Sapiens,
            &look(timefly_people::Build::Man),
            Some(BiomeClass::TemperateRainforest),
            35.0,
            100.0,
            14,
        );
        assert_eq!(temp.legs, 0.55);
        assert_eq!(temp_hat.hat, Hat::Bare);
    }

    #[test]
    fn draw_spawns_poses_and_despawns_bands() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<Assets<Mesh>>()
            .init_resource::<RenderOrigin>()
            .add_systems(Update, draw);

        // Missing PlantView returns early.
        app.update();
        assert_eq!(
            app.world_mut()
                .query_filtered::<Entity, With<BandPart>>()
                .iter(app.world())
                .count(),
            0
        );

        let mut view = super::super::bank(10.0, 0.08, true);
        let mut grid = (*view.grid).clone();
        grid.spec.snapshot = YearsBp(100_000.0);
        view.grid = std::sync::Arc::new(grid);
        view.camera_local_m = DVec3::new(10.0, 10.0, 0.0);
        app.insert_resource(view.clone());

        let band = Band {
            foot: DVec3::new(10.0, 10.0, 0.0),
            kind: Hominin::Neanderthal,
            biome: Some(BiomeClass::Tundra),
            lat: 48.8,
            elev_m: 120.0,
            speed_m_s: 1.0,
            phase_s: 0.0,
            legs: vec![Leg {
                from: Vec2::ZERO,
                to: Vec2::new(4.0, 0.0),
                walk_s: 4.0,
                pause_s: 2.0,
            }],
            round_s: 6.0,
            members: vec![
                MemberSpec {
                    seed: 1,
                    child: false,
                    lag_s: 0.0,
                    side_m: 0.0,
                    tool: Tool::Spear,
                    skin: Skins::of([20, 40]),
                    year: CalendarYear(-98_000),
                },
                MemberSpec {
                    seed: 2,
                    child: true,
                    lag_s: 4.5,
                    side_m: 1.0,
                    tool: Tool::None,
                    skin: Skins::of([20, 40]),
                    year: CalendarYear(-98_000),
                },
            ],
        };
        app.world_mut().spawn(HomininBands(vec![band]));
        app.update();
        let spawned = app
            .world_mut()
            .query_filtered::<Entity, With<BandPart>>()
            .iter(app.world())
            .count();
        assert!(spawned > 0, "expected band parts to spawn");

        // Move camera past KEEP_M so retain despawns every part.
        app.insert_resource(PlantView {
            camera_local_m: DVec3::new(10.0 + KEEP_M + 100.0, 10.0, 0.0),
            ..view
        });
        app.update();
        let remaining = app
            .world_mut()
            .query_filtered::<Entity, With<BandPart>>()
            .iter(app.world())
            .count();
        assert_eq!(remaining, 0, "expected band parts to despawn");
    }
}
