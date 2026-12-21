//! Drawing the placed settlement tiles (M5 plan D7, ruling R8): one entity per tile anchored at
//! its corner ([`ScatterAnchor`], so a recentre of the render origin moves one transform), and
//! under it each building drawn in a tier, as instances of shared meshes under its kit's one
//! material.
//!
//! - **Drawn buildings only** (M5 Task 15): a building has an entity in a tier only while it is
//!   within that tier's reach and its cap ([`apply_caps`]), plus [`SLOT_KEEP_M`] so a camera
//!   moving back and forth doesn't respawn it. Bevy never returns an entity table's memory, so
//!   an entity for every building of a dense region (Mt Fuji today: about 89,000, two entities
//!   each) stayed resident after leaving it; now a region holds at most about the caps' worth.
//!   At most [`SLOTS_SPAWNED_PER_FRAME`] are spawned a frame, nearest first.
//!
//! - **Full tier:** the building's form mesh, out to [`BUILDING_FULL_RANGE_M`], casting shadows.
//! - **Block tier:** the unit box ([`super::meshes::block_mesh`]) in the roof's mean colour, from
//!   there out to [`BUILDING_BLOCK_RANGE_M`], casting none (R8); a round house's or yurt's is
//!   its wall and cone in their mean colours ([`super::meshes::round_block_mesh`]).
//! - **Draw calls** grow with the forms in view (one bin per form and pass), never with the
//!   buildings: every building of a form shares its mesh and its kit's material.
//! - **Caps** ([`apply_caps`]): at most [`SettlementSettings::full_cap`] full meshes and
//!   [`SettlementSettings::block_cap`] blocks within their ranges. Mapped buildings have first
//!   claim on full meshes. Blocks compete by apparent size with a mapped preference
//!   ([`block_priority`]). One warning is logged per region.
//! - **Colliders:** every drawn building is [`Obstacle::OrientedBox`]es in [`BoxObstacles`]: one
//!   box, or a courtyard house's four round its open courtyard ([`PlacedBuilding::obstacles`]).

use std::sync::Arc;

use bevy::camera::visibility::{RenderLayers, VisibilityRange};
use bevy::light::NotShadowCaster;
use bevy::math::DVec3;
use bevy::mesh::MeshTag;
use bevy::prelude::*;
use timefly_core::flight::obstacles::Obstacle;
use timefly_core::settlement::layout::MATERIAL_BAKED_BRICK;
use timefly_core::settlement::{KitId, SettlementField};

use super::finishes::Finish;
use super::material::{SettlementMaterial, building_tag, settlement_material};
use super::meshes::balconies;
use super::meshes::{
    MESHES, ROUND_BLOCK_MESHES, block_mesh, building_transform, city_block_mesh, form_meshes,
    platform_mesh, round_block_mesh,
};
use super::textures::ensure_kit_textures;
use super::tiles::{
    Band, PLATFORM_MARGIN_M, PlacedBuilding, SettlementSettings, SettlementTileKey,
    SettlementTiles, ShownTile, TileLayout, tier_ranges_scaled,
};
use super::{BUILDING_FULL_RANGE_M, CITY_BAND_M, TIER_BAND_M};
use crate::scatter::ScatterAnchor;
use crate::scene::BUILDING_BLOCK_RANGE_M;
use crate::scene::ModelLodScale;
use crate::scene::PlantView;
use crate::scene::TERRAIN_LAYER;
use crate::scene::obstacles::BoxObstacles;
use timefly_core::settlement::architecture::Design;

/// Tiles installed per frame at most (each spawns its buildings' entities).
pub const TILES_INSTALLED_PER_FRAME: usize = 2;
/// The caps are re-applied once the camera has moved this far (m) or the tiles change.
pub const CAP_REFRESH_M: f64 = 25.0;
/// A building's entity in a tier is kept this far (m) past where it would be spawned (hidden
/// there when past its cap), so it isn't despawned and respawned as the camera moves.
pub const SLOT_KEEP_M: f32 = 2.0 * CAP_REFRESH_M as f32;
/// The most building entities spawned in one frame (the nearest first); the rest follow.
pub const SLOTS_SPAWNED_PER_FRAME: usize = 4_096;

/// The meshes and the kits' materials, built once at startup.
#[derive(Resource, Debug)]
pub struct SettlementAssets {
    /// Every mesh, in [`super::meshes::MESHES`] order.
    pub forms: Vec<Handle<Mesh>>,
    pub block: Handle<Mesh>,
    /// Shared variants for eligible apartment blocks in both tiers.
    pub balconies: Vec<Handle<Mesh>>,
    /// A city street block's box ([`city_block_mesh`]).
    pub city_block: Handle<Mesh>,
    /// A round house's block tier ([`round_block_mesh`]).
    pub round_block: Handle<Mesh>,
    pub detached: Handle<Mesh>,
    pub brownstone: Handle<Mesh>,
    /// A raised building's platform: a unit box ([`platform_mesh`]).
    pub platform: Handle<Mesh>,
    /// Each kit family's material, by [`KitId`].
    pub materials: Vec<Handle<SettlementMaterial>>,
    pub finishes: Vec<Handle<SettlementMaterial>>,
}

impl SettlementAssets {
    pub(super) fn material(&self, kit: KitId) -> &Handle<SettlementMaterial> {
        self.materials
            .get(usize::from(kit.0))
            .unwrap_or(&self.materials[0])
    }
}

/// Builds the meshes, the kit textures and a material per kit family.
pub(super) fn load_settlement_assets(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<SettlementMaterial>>,
) {
    let (colour, normal) = ensure_kit_textures(&mut images);
    let kits = super::kits::shipped_kits();
    commands.insert_resource(SettlementAssets {
        forms: form_meshes().into_iter().map(|m| meshes.add(m)).collect(),
        block: meshes.add(block_mesh()),
        balconies: balconies::variants().map(|m| meshes.add(m)).collect(),
        city_block: meshes.add(city_block_mesh()),
        round_block: meshes.add(round_block_mesh()),
        detached: meshes.add(super::meshes::detached_mesh()),
        brownstone: meshes.add(super::meshes::brownstone(true)),
        platform: meshes.add(platform_mesh()),
        finishes: {
            let modern_base = kits
                .families
                .iter()
                .find(|f| f.id == "metro")
                .unwrap_or(&kits.families[0]);
            Finish::ALL
                .into_iter()
                .map(|finish| {
                    let base = match finish {
                        Finish::Limestone
                        | Finish::CivicBrick
                        | Finish::FactoryBrick
                        | Finish::Brownstone => modern_base,
                        _ => &kits.families[0],
                    };
                    let palette = finish.family(base);
                    materials.add(settlement_material(&palette, &colour, &normal))
                })
                .collect()
        },
        materials: kits
            .families
            .iter()
            .map(|f| materials.add(settlement_material(f, &colour, &normal)))
            .collect(),
    });
}

/// A building's entity of the full or block tier.
#[derive(Component, Copy, Clone, Debug, PartialEq, Eq)]
pub struct SettlementBuilding {
    pub block: bool,
}

/// Identifies a spawned building or platform's tier and band so [`apply_caps`] can rescale its
/// `VisibilityRange` when [`ModelLodScale`] changes.
#[derive(Component, Copy, Clone, Debug, PartialEq, Eq)]
pub(super) struct BuildingRange {
    block: bool,
    band: Band,
}

/// A tile's entity.
#[derive(Component, Copy, Clone, Debug, PartialEq, Eq)]
pub struct SettlementTileEntity;

/// Spawns a tile's entity, anchored at `anchor` (region-local), with no buildings yet:
/// [`apply_caps`] spawns the drawn ones under it ([`spawn_building`]).
pub fn spawn_tile_entity(commands: &mut Commands, anchor: DVec3) -> Entity {
    commands
        .spawn((
            SettlementTileEntity,
            ScatterAnchor { local_m: anchor },
            Transform::default(),
            Visibility::Visible,
        ))
        .id()
}

/// Spawns building `b`'s entity in the block tier (`block`) or the full tier under `tile`
/// (anchored at `anchor`), shown or hidden (`visibility`), with its platform as its child.
pub fn spawn_building(
    commands: &mut Commands,
    assets: &SettlementAssets,
    tile: Entity,
    anchor: DVec3,
    b: &PlacedBuilding,
    block: bool,
    visibility: Visibility,
) -> Entity {
    spawn_building_scaled(commands, assets, tile, anchor, b, block, visibility, 1.0)
}

/// [`spawn_building`] with LOD transition ranges scaled by `lod_scale`.
#[expect(
    clippy::too_many_arguments,
    reason = "matches spawn_building plus lod_scale"
)]
pub fn spawn_building_scaled(
    commands: &mut Commands,
    assets: &SettlementAssets,
    tile: Entity,
    anchor: DVec3,
    b: &PlacedBuilding,
    block: bool,
    visibility: Visibility,
    lod_scale: f32,
) -> Entity {
    let (full_range, block_range) = tier_ranges_scaled(b.band, lod_scale);
    let mut transform = building_transform(&b.building, b.ground_m);
    transform.translation -= anchor.as_vec3();
    let tagged = |material, temperate| {
        let tag = building_tag(material, b.seed, temperate);
        MeshTag::new(tag | (u32::from(b.band == Band::Mapped) << 30))
    };
    let design = Design::from_form(b.building.form);
    // Avoid climbing ivy on modern restyled civic/religious buildings (e.g. Coney Island synagogue).
    let temperate = b.temperate && !(b.band == Band::Mapped && design.is_some());
    let tag = tagged(b.building.material.0, temperate);
    let finish = design.and_then(|d| assets.finishes.get(Finish::of(d) as usize));
    let material = MeshMaterial3d(finish.unwrap_or_else(|| assets.material(b.kit)).clone());
    let balcony = balconies::variant(b.mesh, &b.building, block)
        .and_then(|index| assets.balconies.get(index));
    let (mesh, range) = if let Some(mesh) = balcony {
        // Both tiers run their two balcony stacks along the long walls.
        if transform.scale.z > transform.scale.x {
            transform.scale = Vec3::new(transform.scale.z, transform.scale.y, transform.scale.x);
            transform.rotate_local_y(std::f32::consts::FRAC_PI_2);
        }
        (mesh.clone(), if block { block_range } else { full_range })
    } else if block && b.band == Band::CityBlock {
        (assets.city_block.clone(), block_range)
    } else if block
        && (matches!(
            design,
            Some(Design::Palace | Design::Pavilion | Design::Gatehouse)
        ) || (b.band == Band::CityHouse && design == Some(Design::ChineseHouse)))
    {
        // The halls are sparse, and individual houses only reach the city block
        // transition. Keep the tiled eaves instead of red cubes and flat slabs.
        (assets.forms[usize::from(b.mesh)].clone(), block_range)
    } else if block && b.building.form == Design::Brownstone.form() {
        (assets.brownstone.clone(), block_range)
    } else if block && b.band == Band::Detached {
        (assets.detached.clone(), block_range)
    } else if block && ROUND_BLOCK_MESHES.contains(&MESHES[usize::from(b.mesh)]) {
        (assets.round_block.clone(), block_range)
    } else if block {
        (assets.block.clone(), block_range)
    } else {
        (assets.forms[usize::from(b.mesh)].clone(), full_range)
    };
    let range_tag = BuildingRange {
        block,
        band: b.band,
    };
    let mut building = commands.spawn((
        SettlementBuilding { block },
        range_tag,
        visibility,
        RenderLayers::layer(TERRAIN_LAYER),
        Mesh3d(mesh),
        material.clone(),
        transform,
        tag.clone(),
        range.clone(),
        ChildOf(tile),
    ));
    // Blocks cast no shadows (R8).
    if block {
        building.insert(NotShadowCaster);
    }
    // The platform is the building's child, so it shows and hides with it. It casts no shadow,
    // so the shadow passes keep R8's count of shadow-casting forms.
    if let Some(local) = platform_transform(b) {
        // A stone-faced platform is walled in the kit's baked brick (the Tairona's terraces,
        // the Diquís cobble-faced mounds).
        let tag = if b.stone_platform {
            tagged(MATERIAL_BAKED_BRICK.0, false)
        } else {
            tag
        };
        let platform = if block {
            assets.block.clone()
        } else {
            assets.platform.clone()
        };
        building.with_child((
            Visibility::Inherited,
            RenderLayers::layer(TERRAIN_LAYER),
            Mesh3d(platform),
            material,
            local,
            tag,
            range,
            range_tag,
            NotShadowCaster,
        ));
    }
    building.id()
}

/// Spawns `layout`'s tile entity, anchored at `anchor` (region-local), with every building in
/// both tiers: the worst case the game no longer draws (`examples/town_draws.rs` measures it).
/// Returns the tile and each building's full and block entities.
pub fn spawn_tile(
    commands: &mut Commands,
    assets: &SettlementAssets,
    anchor: DVec3,
    layout: &TileLayout,
) -> (Entity, Vec<Entity>, Vec<Entity>) {
    let tile = spawn_tile_entity(commands, anchor);
    let mut tier = |block| {
        layout
            .buildings
            .iter()
            .map(|b| {
                spawn_building(
                    commands,
                    assets,
                    tile,
                    anchor,
                    b,
                    block,
                    Visibility::Inherited,
                )
            })
            .collect::<Vec<_>>()
    };
    let full = tier(false);
    let block = tier(true);
    (tile, full, block)
}

/// A raised building's platform, in its building's unit frame: from its platform's base up to
/// its own base, [`PLATFORM_MARGIN_M`] wider all round. `None` on the ground.
pub(super) fn platform_transform(b: &PlacedBuilding) -> Option<Transform> {
    let base = b.platform_base_m?;
    let (h, f) = (b.building.height_m, &b.building.footprint);
    let rise = b.ground_m - base;
    let wider = |half: f64| ((half + PLATFORM_MARGIN_M) / half) as f32;
    Some(Transform {
        translation: Vec3::new(0.0, -rise / h, 0.0),
        rotation: Quat::IDENTITY,
        scale: Vec3::new(wider(f.half[0]), rise / h, wider(f.half[1])),
    })
}

/// Installs placed tiles (at most [`TILES_INSTALLED_PER_FRAME`], nearest first), dropping stale
/// ones, and keeps [`BoxObstacles`] to the drawn buildings.
pub(super) fn install_settlement_tiles(
    kites: Option<Res<super::kites::KiteAssets>>,
    mut commands: Commands,
    view: Option<Res<PlantView>>,
    mut tiles: ResMut<SettlementTiles>,
    mut boxes: ResMut<BoxObstacles>,
) {
    let tiles = &mut *tiles;
    if let Some(view) = &view {
        let camera = bevy::math::DVec2::new(view.camera_local_m.x, view.camera_local_m.z);
        tiles
            .ready
            .sort_by(|a, b| a.1.distance_m(camera).total_cmp(&b.1.distance_m(camera)));
    }
    let mut installed = 0;
    let mut kept = Vec::new();
    for (generation, key, layout) in std::mem::take(&mut tiles.ready) {
        if !tiles.accepts(generation) {
            debug!(?key, "a stale settlement tile dropped");
            continue;
        }
        if installed >= TILES_INSTALLED_PER_FRAME {
            kept.push((generation, key, layout));
            continue;
        }
        if let Some(existing) = tiles.shown.get_mut(&key) {
            if layout.survey.detail > existing.layout.survey.detail {
                let target = Arc::make_mut(&mut existing.layout);
                target.survey.chunks = layout.survey.chunks;
                target.survey.detail = layout.survey.detail;
                tiles.dirty = true;
                installed += 1;
            }
            continue;
        }
        let r = key.rect();
        let anchor = DVec3::new(r.min_m[0], 0.0, r.min_m[1]);
        let entity = spawn_tile_entity(&mut commands, anchor);
        let kite_roofs = kites
            .as_deref()
            .zip(tiles.grid.as_deref())
            .map(|(assets, grid)| super::kites::roofs(assets, grid, anchor, &layout))
            .unwrap_or_default();
        let pens = tiles
            .grid
            .as_deref()
            .map(|grid| super::livestock::pens(grid, &layout.buildings))
            .unwrap_or_default();
        let n = layout.buildings.len();
        let field = match &tiles.grid {
            Some(grid) => SettlementField::new(&grid.spec.frame().basis(), &layout.sites)
                .with_land_cover(grid.surveyed_land())
                .with_surveys(layout.survey.reservations().cloned().collect())
                .with_playgrounds(&layout.mapped_playgrounds)
                .with_grounds(&layout.mapped_grounds),
            None => SettlementField::default(),
        };
        tiles.forget_fields_reading(key);
        tiles.shown.insert(
            key,
            ShownTile {
                kite_roofs,
                pens,
                obstacles: layout_obstacles(&layout.buildings),
                layout: Arc::new(layout),
                field: Arc::new(field),
                entity,
                full: vec![None; n],
                block: vec![None; n],
                occupied_slots: 0,
            },
        );
        tiles.shown_revision += 1;
        tiles.dirty = true;
        tiles.draw_dirty |= n == 0;
        installed += 1;
    }
    tiles.ready = kept;
    if tiles.dirty || (tiles.shown.is_empty() && !boxes.0.is_empty()) {
        // One chunk per tile, made once at its install: a change copies the chunks' pointers,
        // never every building's boxes (a dense region rebuilt a list of ~100,000 boxes, about
        // 10 MB, at every install, and macOS kept each freed list's pages dirty; M5 Task 22).
        boxes.0 = Arc::new(tiles.shown.values().map(|t| t.obstacles.clone()).collect());
    }
}

/// How the block tier's cap ranks a building `d` metres away and `height_m` tall: by its
/// apparent size, its distance scaled by [`CAP_HEIGHT_M`] over its height, so a far tower
/// outranks a nearer house. Buildings up to [`CAP_HEIGHT_M`] rank by distance alone. From
/// 2,500 m over Harlem the 20,000 nearest boxes were the low blocks round it, and Midtown's
/// towers were hidden.
pub fn block_rank(d: f32, height_m: f32) -> f32 {
    d * CAP_HEIGHT_M / height_m.max(CAP_HEIGHT_M)
}

/// The height (m) up to which the block cap ranks buildings by distance alone ([`block_rank`]).
pub const CAP_HEIGHT_M: f32 = 12.0;

/// A mapped roof can be 25% farther away than equally tall infill and still compete.
/// Making this preference absolute hides even the largest towers when a survey fills
/// the entire block budget with small roofs.
const MAPPED_REACH_FACTOR: f32 = 1.25;

fn block_priority(band: Band, distance: f32, height_m: f32) -> f32 {
    let rank = block_rank(distance, height_m);
    if band == Band::Mapped {
        rank / MAPPED_REACH_FACTOR
    } else {
        rank
    }
}

/// The share of the block cap's rank over which the boxes thin out before it
/// (`settlement.wesl`): from 8 km over Brooklyn the 20,000 nearest boxes ended in a hard ring
/// a few kilometres out, darker and more textured than the roofscape painted beyond.
pub const CAP_FADE_SHARE: f32 = 0.3;

/// The materials' cap fade is rewritten once the cap's rank has moved by this share of it.
pub const CAP_FADE_REFRESH: f32 = 0.005;

/// The block cap as the settlement materials read it ([`SettlementLook::cap`](super::material::SettlementLook::cap)):
/// its rank and fade while it binds, nothing (x 0) while it doesn't.
pub fn cap_look(cap: Option<f32>) -> Vec4 {
    cap.map_or(Vec4::ZERO, |rank| {
        // The shader compares unweighted ranks, so undo the mapped preference for w.
        Vec4::new(
            rank,
            CAP_FADE_SHARE,
            CAP_HEIGHT_M,
            rank * MAPPED_REACH_FACTOR,
        )
    })
}

/// Whether the materials' cap fade, last written for `old`, needs rewriting for `new`: when
/// the cap starts or stops binding, or its rank moves by [`CAP_FADE_REFRESH`] of it.
pub fn cap_fade_moved(old: Option<f32>, new: Option<f32>) -> bool {
    match (old, new) {
        (None, None) => false,
        (Some(a), Some(b)) => (a - b).abs() > CAP_FADE_REFRESH * a,
        _ => true,
    }
}

/// Writes the block cap into every settlement material, so the block tier thins out before it
/// (`settlement.wesl`) instead of ending in a hard ring.
pub(super) fn fade_blocks_at_cap(
    state: Res<CapState>,
    assets: Option<Res<SettlementAssets>>,
    mut materials: ResMut<Assets<SettlementMaterial>>,
    mut written: Local<Option<f32>>,
) {
    let Some(assets) = assets else {
        return;
    };
    if !cap_fade_moved(*written, state.block_cap) {
        return;
    }
    *written = state.block_cap;
    let cap = cap_look(state.block_cap);
    for handle in assets.materials.iter().chain(&assets.finishes) {
        if let Some(mut material) = materials.get_mut(handle) {
            material.extension.look.cap = cap;
        }
    }
}

/// A tile's colliders, allocated once at exactly their count.
fn layout_obstacles(buildings: &[PlacedBuilding]) -> Arc<[Obstacle]> {
    // A street block's box stands over its houses and yards: the houses collide.
    buildings
        .iter()
        .filter(|b| b.band != Band::CityBlock)
        .flat_map(PlacedBuilding::obstacles)
        .collect()
}

/// The distance (m) within which the `cap` nearest of `distances` lie: the cap'th smallest, or
/// infinity while there are no more than `cap`.
pub fn cap_distance(distances: &mut [f32], cap: usize) -> f32 {
    if distances.len() <= cap {
        return f32::INFINITY;
    }
    let (_, nth, _) = distances.select_nth_unstable_by(cap, f32::total_cmp);
    *nth
}

/// Full meshes always go to mapped buildings first, then to the nearest infill.
#[derive(Default)]
struct FullDistances {
    mapped: Vec<f32>,
    generated: Vec<f32>,
}
impl FullDistances {
    fn clear(&mut self) {
        self.mapped.clear();
        self.generated.clear();
    }
    fn push(&mut self, band: Band, rank: f32) {
        if band == Band::Mapped {
            self.mapped.push(rank);
        } else {
            self.generated.push(rank);
        }
    }
    fn limits(&mut self, budget: usize) -> [f32; 2] {
        let remaining = budget.saturating_sub(self.mapped.len());
        [
            cap_distance(&mut self.generated, remaining),
            cap_distance(&mut self.mapped, budget),
        ]
    }
    fn len(&self) -> usize {
        self.mapped.len() + self.generated.len()
    }
}

/// Where the caps were last applied, and whether they have warned in this region.
#[derive(Resource, Default)]
pub(super) struct CapState {
    at: Option<DVec3>,
    generation: u64,
    warned: bool,
    /// The shown tiles' revision ([`SettlementTiles::shown_revision`]) last ranked.
    revision: u64,
    /// More building entities wait to be spawned ([`SLOTS_SPAWNED_PER_FRAME`]).
    pending: bool,
    /// Scratch lists kept between frames: the buildings' distances in each tier's band and the
    /// spawns wanted.
    full_d: FullDistances,
    block_d: Vec<f32>,
    spawns: Vec<(bool, f32, SettlementTileKey, usize, bool)>,
    /// The warnings logged so far (tests).
    pub(super) warnings: u32,
    /// The ranking passes made in this generation (tests).
    pub(super) passes: u64,
    /// The block tier's cap rank (m) while it binds ([`fade_blocks_at_cap`]).
    pub(super) block_cap: Option<f32>,
    /// The model-LOD scale last applied to spawned buildings' ranges.
    lod_scale: Option<f32>,
}

/// A building's distance (m) from the camera, at its footprint's centre on its ground.
fn distance(b: &PlacedBuilding, camera: DVec3) -> f32 {
    let c = b.building.footprint.centre;
    DVec3::new(c[0], f64::from(b.ground_m), c[1]).distance(camera) as f32
}

/// The full tier's reach (m): its range and half its crossfade, scaled by `lod_scale`.
fn full_reach_m(lod_scale: f32) -> f32 {
    let s = lod_scale.clamp(crate::scene::MODEL_LOD_MIN, 1.0);
    (BUILDING_FULL_RANGE_M + TIER_BAND_M / 2.0) * s
}

/// The block tier's reach for each band: from its start crossfade's near edge to its end.
fn block_reach(band: Band, lod_scale: f32) -> (f32, f32) {
    let s = lod_scale.clamp(crate::scene::MODEL_LOD_MIN, 1.0);
    let (start, end) = band.block_reach_scaled(s);
    let edge = if start == BUILDING_FULL_RANGE_M * s {
        (TIER_BAND_M * s) / 2.0
    } else {
        (CITY_BAND_M * s) / 2.0
    };
    let end = if end == BUILDING_BLOCK_RANGE_M {
        end
    } else {
        end + (CITY_BAND_M * s) / 2.0
    };
    (start - edge, end)
}

/// The caps this frame: the full tier's rank limit for infill and for mapped buildings, and
/// the block tier's (infinite while a cap does not bind).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Caps {
    full: [f32; 2],
    block: f32,
}

impl Caps {
    fn bind(self) -> bool {
        self.block.is_finite() || self.full.into_iter().any(f32::is_finite)
    }

    /// The two tiers a building of `band` may be drawn in: the full tier within its reach,
    /// the block tier within the band's; a tier that never draws the band has no reach.
    fn tiers(self, band: Band, lod_scale: f32) -> [Tier; 2] {
        let (inner, outer) = block_reach(band, lod_scale);
        let full_outer = if band.full() {
            full_reach_m(lod_scale)
        } else {
            0.0
        };
        let source = usize::from(band == Band::Mapped);
        [
            Tier {
                block: false,
                inner: 0.0,
                outer: full_outer,
                cap: self.full[source],
            },
            Tier {
                block: true,
                inner,
                outer,
                cap: self.block,
            },
        ]
    }
}

/// One tier's reach and cap for a building.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Tier {
    block: bool,
    inner: f32,
    outer: f32,
    cap: f32,
}

/// What a building's slot in a tier should hold.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Slot {
    /// Within the reach and the cap: an entity, spawned if missing.
    Wanted,
    /// Within the cap and [`SLOT_KEEP_M`] of the reach: an entity there stays shown, but none
    /// is spawned.
    Shown,
    /// Past the cap by less than [`SLOT_KEEP_M`]: an entity there is hidden.
    Hidden,
    /// Past the keep margins: an entity there is despawned.
    Dropped,
}

impl Tier {
    /// The building's rank in the tier: the full tier ranks by distance, the block tier by
    /// apparent size.
    fn rank(self, b: &PlacedBuilding, d: f32) -> f32 {
        if self.block {
            block_priority(b.band, d, b.building.height_m)
        } else {
            d
        }
    }

    /// Wanted within the reach and the cap; kept up to [`SLOT_KEEP_M`] past either (hidden
    /// past the cap); dropped beyond.
    fn slot(self, d: f32, rank: f32) -> Slot {
        let kept = d > self.inner - SLOT_KEEP_M
            && d < self.outer + SLOT_KEEP_M
            && rank < self.cap + SLOT_KEEP_M;
        if !kept {
            Slot::Dropped
        } else if rank >= self.cap {
            Slot::Hidden
        } else if d > self.inner && d < self.outer {
            Slot::Wanted
        } else {
            Slot::Shown
        }
    }
}

/// The caps of the buildings shown, ranked within each tier's reach of `camera`; `full_d` and
/// `block_d` are scratch lists, left holding the ranks.
fn measure_caps<'a>(
    buildings: impl Iterator<Item = &'a PlacedBuilding>,
    camera: DVec3,
    full_d: &mut FullDistances,
    block_d: &mut Vec<f32>,
    settings: &SettlementSettings,
    lod_scale: f32,
) -> Caps {
    let full_reach = full_reach_m(lod_scale);
    full_d.clear();
    block_d.clear();
    for b in buildings {
        let d = distance(b, camera);
        if d < full_reach && b.band.full() {
            full_d.push(b.band, d);
        }
        let (inner, outer) = block_reach(b.band, lod_scale);
        if d < outer && d > inner {
            block_d.push(block_priority(b.band, d, b.building.height_m));
        }
    }
    Caps {
        full: full_d.limits(settings.full_cap),
        block: cap_distance(block_d, settings.block_cap),
    }
}

fn update_building_ranges(
    ranges: &mut Query<(&BuildingRange, &mut VisibilityRange)>,
    lod_scale: f32,
) {
    for (tag, mut range) in ranges.iter_mut() {
        let (full, block) = tier_ranges_scaled(tag.band, lod_scale);
        let want = if tag.block { block } else { full };
        range.set_if_neq(want);
    }
}

/// Spawns the entities of the buildings drawn in each tier (within its reach and its cap, the
/// nearest first), despawns those past it by more than [`SLOT_KEEP_M`], and hides the ones
/// between (module docs).
#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
pub(super) fn apply_caps(
    kites: Option<Res<super::kites::KiteAssets>>,
    livestock: Option<Res<super::livestock::LivestockAssets>>,
    mut commands: Commands,
    view: Option<Res<PlantView>>,
    settings: Res<SettlementSettings>,
    assets: Option<Res<SettlementAssets>>,
    mut tiles: ResMut<SettlementTiles>,
    mut state: ResMut<CapState>,
    mut visibility: Query<&mut Visibility, With<SettlementBuilding>>,
    lod_scale: Option<Res<ModelLodScale>>,
    mut ranges: Query<(&BuildingRange, &mut VisibilityRange)>,
) {
    let (Some(view), Some(assets)) = (view, assets) else {
        return;
    };
    let scale = lod_scale.as_deref().map_or(1.0, ModelLodScale::scale);
    let camera = view.camera_local_m;
    if state.generation != tiles.generation {
        *state = CapState {
            generation: tiles.generation,
            warnings: state.warnings,
            ..default()
        };
    }
    let scale_changed = state.lod_scale != Some(scale);
    if scale_changed {
        update_building_ranges(&mut ranges, scale);
        state.lod_scale = Some(scale);
    }
    let moved = state.at.is_none_or(|a| a.distance(camera) >= CAP_REFRESH_M);
    if !moved && !state.pending && !scale_changed && state.revision == tiles.shown_revision {
        return;
    }
    state.at = Some(camera);
    state.revision = tiles.shown_revision;
    state.passes += 1;
    // The scratch lists live in the state, so a frame reuses the last one's memory (M5 Task 22).
    let mut full_d = std::mem::take(&mut state.full_d);
    let mut block_d = std::mem::take(&mut state.block_d);
    let caps = measure_caps(
        tiles.shown.values().flat_map(|t| &t.layout.buildings),
        camera,
        &mut full_d,
        &mut block_d,
        &settings,
        scale,
    );
    state.block_cap = caps.block.is_finite().then_some(caps.block);
    if !state.warned && caps.bind() {
        state.warned = true;
        state.warnings += 1;
        warn!(
            full = full_d.len(),
            blocks = block_d.len(),
            full_cap = settings.full_cap,
            block_cap = settings.block_cap,
            "settlement caps bind: blocks ranked by apparent size with a mapped preference"
        );
    }
    // Bevy's change detection would see the entity bookkeeping as a change of the tiles.
    let tiles = tiles.bypass_change_detection();
    let mut spawns = std::mem::take(&mut state.spawns);
    spawns.clear();
    for (key, t) in tiles.shown.iter_mut() {
        for (k, b) in t.layout.buildings.iter().enumerate() {
            let d = distance(b, camera);
            for tier in caps.tiers(b.band, scale) {
                let slot = if tier.block {
                    &mut t.block[k]
                } else {
                    &mut t.full[k]
                };
                let rank = tier.rank(b, d);
                match (tier.slot(d, rank), *slot) {
                    (Slot::Dropped, Some(entity)) => {
                        commands.entity(entity).despawn();
                        *slot = None;
                        t.occupied_slots -= 1;
                        tiles.draw_dirty |= t.occupied_slots == 0;
                    }
                    (wanted, Some(entity)) => {
                        let want = if wanted == Slot::Hidden {
                            Visibility::Hidden
                        } else {
                            Visibility::Inherited
                        };
                        if let Ok(mut v) = visibility.get_mut(entity)
                            && *v != want
                        {
                            *v = want;
                        }
                    }
                    (Slot::Wanted, None) => spawns.push((
                        !tier.block && b.band != Band::Mapped,
                        rank,
                        *key,
                        k,
                        tier.block,
                    )),
                    _ => {}
                }
            }
        }
    }
    spawns.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.total_cmp(&b.1)));
    state.pending = spawns.len() > SLOTS_SPAWNED_PER_FRAME;
    spawns.truncate(SLOTS_SPAWNED_PER_FRAME);
    for &(_, _, key, k, block) in &spawns {
        let Some(t) = tiles.shown.get_mut(&key) else {
            continue;
        };
        let r = key.rect();
        let anchor = DVec3::new(r.min_m[0], 0.0, r.min_m[1]);
        let b = &t.layout.buildings[k];
        let entity = spawn_building_scaled(
            &mut commands,
            &assets,
            t.entity,
            anchor,
            b,
            block,
            Visibility::Inherited,
            scale,
        );
        tiles.draw_dirty |= t.occupied_slots == 0;
        t.occupied_slots += 1;
        if block {
            t.block[k] = Some(entity);
        } else {
            t.full[k] = Some(entity);
            if let (Some(assets), Some(&roof)) = (kites.as_deref(), t.kite_roofs.get(&k)) {
                super::kites::launch(&mut commands, assets, entity, b, roof);
            }
            if let (Some(assets), Some(&kind)) = (livestock.as_deref(), t.pens.get(&k)) {
                let ground_at = |x: f64, z: f64| {
                    timefly_core::terrain::drawn_ground_m(&view.grid, &view.settings, x, z, 0)
                };
                super::livestock::stock(&mut commands, assets, entity, b, kind, &ground_at);
            }
        }
    }
    state.full_d = full_d;
    state.block_d = block_d;
    state.spawns = spawns;
}

#[cfg(test)]
mod cap_tests {
    use super::*;

    #[test]
    fn a_slot_is_wanted_in_reach_kept_at_the_margins_and_dropped_beyond() {
        let tier = Tier {
            block: true,
            inner: 400.,
            outer: 2_000.,
            cap: 900.,
        };
        assert_eq!(tier.slot(1_000., 100.), Slot::Wanted);
        // Just outside the reach, within the keep margin: an entity stays, none is spawned.
        assert_eq!(tier.slot(390., 100.), Slot::Shown);
        assert_eq!(tier.slot(2_010., 100.), Slot::Shown);
        // Past the cap but within its margin: hidden, wherever it is.
        assert_eq!(tier.slot(1_000., 905.), Slot::Hidden);
        // Past either margin: dropped.
        assert_eq!(tier.slot(1_000., 900. + SLOT_KEEP_M + 1.), Slot::Dropped);
        assert_eq!(tier.slot(400. - SLOT_KEEP_M - 1., 100.), Slot::Dropped);
        assert_eq!(tier.slot(2_000. + SLOT_KEEP_M + 1., 100.), Slot::Dropped);
    }

    #[test]
    fn bands_that_never_draw_full_meshes_have_no_full_reach() {
        let caps = Caps {
            full: [100., 200.],
            block: f32::INFINITY,
        };
        let [full, block] = caps.tiers(Band::Mapped, 1.0);
        assert!(!full.block && block.block);
        assert_eq!(full.cap, 200.);
        for band in [Band::Any, Band::Mapped, Band::CityBlock] {
            let [full, _] = caps.tiers(band, 1.0);
            assert_eq!(full.outer > 0.0, band.full());
        }
        assert!(caps.bind());
    }

    #[test]
    fn full_meshes_admit_mapped_buildings_before_nearer_infill() {
        let mut distances = FullDistances::default();
        for rank in [1., 2., 3.] {
            distances.push(Band::Any, rank);
        }
        for rank in [200., 300.] {
            distances.push(Band::Mapped, rank);
        }
        assert_eq!(distances.limits(3), [2., f32::INFINITY]);
        assert_eq!(distances.limits(1), [1., 300.]);
        assert_eq!(distances.limits(0), [1., 200.]);
    }

    #[test]
    fn saturated_survey_keeps_prominent_infill_and_prefers_comparable_mapped_roofs() {
        let tower = block_priority(Band::Any, 6_000., 90.);
        let mapped = block_priority(Band::Mapped, 1_100., 8.);
        let infill = block_priority(Band::Any, 1_000., 8.);
        let distant = block_priority(Band::Mapped, 4_000., 8.);
        let mut ranks = [distant, mapped, infill, tower];
        let cap = cap_distance(&mut ranks, 2);
        assert!(tower < cap && mapped < cap);
        assert!(infill >= cap && distant >= cap);
        let fade = cap_look(Some(cap));
        assert_eq!(fade.x, block_rank(1_000., 8.));
        assert_eq!(fade.w, block_rank(1_250., 8.));
        assert!(cap_distance(&mut ranks, 4).is_infinite());
    }

    #[test]
    fn the_block_cap_keeps_far_towers_before_near_houses() {
        // A 200 m tower 8 km off looks bigger than an 8 m house 1 km off.
        assert!(block_rank(8_000.0, 200.0) < block_rank(1_000.0, 8.0));
        // Low buildings rank by distance alone.
        assert_eq!(block_rank(1_500.0, 6.0), 1_500.0);
        assert_eq!(block_rank(1_500.0, CAP_HEIGHT_M), 1_500.0);
    }

    #[test]
    fn the_cap_fade_is_written_when_the_cap_binds_moves_or_lets_go() {
        assert_eq!(cap_look(None), Vec4::ZERO);
        let look = cap_look(Some(4_000.0));
        assert_eq!(look.x, 4_000.0);
        assert!(look.y > 0.0 && look.y < 1.0);
        assert_eq!(look.z, CAP_HEIGHT_M);
        assert!(!cap_fade_moved(None, None));
        assert!(cap_fade_moved(None, Some(4_000.0)));
        assert!(cap_fade_moved(Some(4_000.0), None));
        assert!(!cap_fade_moved(Some(4_000.0), Some(4_010.0)));
        assert!(cap_fade_moved(Some(4_000.0), Some(4_100.0)));
    }
}
