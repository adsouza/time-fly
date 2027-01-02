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
use std::collections::HashMap;
use timefly_core::flight::obstacles::Obstacle;
use timefly_core::settlement::layout::MATERIAL_BAKED_BRICK;
use timefly_core::settlement::{KitId, SettlementField};

use super::finishes::Finish;
use super::material::{
    SettlementMaterial, building_tag, settlement_block_material, settlement_crowd_material,
    settlement_material,
};
use super::meshes::balconies;
use super::meshes::{
    MESHES, ROUND_BLOCK_MESHES, Skyline, TOWN_HOUSES, aerial_meshes, block_mesh,
    building_transform, chimney_mesh, city_block_mesh, form_meshes, foundation_mesh, platform_mesh,
    regional_index, round_block_mesh, street_block, town_house,
};
use super::textures::ensure_kit_textures;
use super::tiles::{
    Band, PlacedBuilding, PlatformFace, STREET_BLOCK_DETAIL_M, SettlementSettings,
    SettlementTileKey, SettlementTiles, ShownTile, SpawnStatus, TileLayout, city_block_packed,
    tier_ranges_scaled,
};
use crate::scatter::ScatterAnchor;
use crate::scene::ModelLodScale;
use crate::scene::PlantView;
use crate::scene::TERRAIN_LAYER;
use crate::scene::obstacles::BoxObstacles;
use timefly_core::settlement::architecture::Design;
use timefly_settlement::ranking::{
    self, CAP_HEIGHT_M, Change, Last, MAPPED_REACH_FACTOR, Ranking, Ranks,
};
use timefly_settlement::wind::Placed;

/// Tiles installed per frame at most (each spawns its buildings' entities).
pub const TILES_INSTALLED_PER_FRAME: usize = 2;
/// Tiles installed per frame on WebGL2 so tile setup spreads cleanly across early frames.
pub const WEBGL_TILES_INSTALLED_PER_FRAME: usize = 1;
/// The caps are re-applied once the camera has moved this far (m) or the tiles change.
pub const CAP_REFRESH_M: f64 = 25.0;
/// A building's entity in a tier is kept this far (m) past where it would be spawned (hidden
/// there when past its cap), so it isn't despawned and respawned as the camera moves.
pub const SLOT_KEEP_M: f32 = 2.0 * CAP_REFRESH_M as f32;
/// The most building entities spawned in one frame (the nearest first); the rest follow.
pub const SLOTS_SPAWNED_PER_FRAME: usize = 4_096;
/// Maximum real ECS building entities spawned per frame on WebGL2 (desktop / mobile).
/// Instanced block-crowd placeholders do not spawn ECS entities and still fill at full rate.
pub const WEBGL_ENTITY_SPAWNS_PER_FRAME: usize = 128;
pub const WEBGL_MOBILE_ENTITY_SPAWNS_PER_FRAME: usize = 64;

fn tiles_installed_per_frame() -> usize {
    if cfg!(all(feature = "webgl", target_arch = "wasm32")) {
        WEBGL_TILES_INSTALLED_PER_FRAME
    } else {
        TILES_INSTALLED_PER_FRAME
    }
}

pub(crate) fn entity_spawns_per_frame(webgl: bool, mobile: bool) -> usize {
    match (webgl, mobile) {
        (true, true) => WEBGL_MOBILE_ENTITY_SPAWNS_PER_FRAME,
        (true, false) => WEBGL_ENTITY_SPAWNS_PER_FRAME,
        (false, _) => SLOTS_SPAWNED_PER_FRAME,
    }
}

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
    /// The rowhouses' block tier, by their mesh's index.
    pub rowhouses: HashMap<u16, Handle<Mesh>>,
    /// The European town houses' and their church's block tier, by their mesh's index, and
    /// their street blocks' past the houses' own range, by [`Skyline`]: near, then distant.
    pub town_houses: HashMap<u16, Handle<Mesh>>,
    /// The other traditions' houses in a city's middle band ([`aerial_meshes`]), by their mesh.
    pub aerial: HashMap<u16, Handle<Mesh>>,
    pub street_blocks: Vec<[Handle<Mesh>; 2]>,
    /// A raised building's platform: a unit box ([`platform_mesh`]).
    pub platform: Handle<Mesh>,
    /// A cold land's chimney stack ([`chimney_mesh`]).
    pub chimney: Handle<Mesh>,
    /// A foundation on a slope ([`foundation_mesh`]), for the full tier and the block tier.
    pub foundation: [Handle<Mesh>; 2],
    /// Each kit family's full-tier material, by [`KitId`].
    pub materials: Vec<Handle<SettlementMaterial>>,
    pub finishes: Vec<Handle<SettlementMaterial>>,
    /// Entity-based block-tier materials (`SETTLEMENT_BLOCK`).
    pub block_materials: Vec<Handle<SettlementMaterial>>,
    pub block_finishes: Vec<Handle<SettlementMaterial>>,
    /// Instanced block-tier crowd materials (`SETTLEMENT_BLOCK` + `SETTLEMENT_CROWD`).
    pub crowd_materials: Vec<Handle<SettlementMaterial>>,
    pub crowd_finishes: Vec<Handle<SettlementMaterial>>,
}

impl SettlementAssets {
    pub(super) fn material(&self, kit: KitId) -> &Handle<SettlementMaterial> {
        self.materials
            .get(usize::from(kit.0))
            .unwrap_or(&self.materials[0])
    }

    pub(super) fn block_material(&self, kit: KitId) -> &Handle<SettlementMaterial> {
        self.block_materials
            .get(usize::from(kit.0))
            .unwrap_or(&self.block_materials[0])
    }

    pub(super) fn crowd_material(&self, kit: KitId) -> &Handle<SettlementMaterial> {
        self.crowd_materials
            .get(usize::from(kit.0))
            .unwrap_or(&self.crowd_materials[0])
    }
}

/// Builds the meshes, the kit textures and a material per kit family.
pub(super) fn load_settlement_assets(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<SettlementMaterial>>,
    mut turn: Option<ResMut<crate::scene::RegionAssetTurn>>,
    frame: Option<Res<bevy::diagnostic::FrameCount>>,
) {
    if !crate::scene::claim_region_asset_turn(turn.as_deref_mut(), frame.map(|f| f.0)) {
        return;
    }
    let timer = crate::scene::AssetLoadTimer::start();
    let (colour, normal) = ensure_kit_textures(&mut images);
    let kits = super::kits::shipped_kits();
    commands.insert_resource(SettlementAssets {
        forms: form_meshes().into_iter().map(|m| meshes.add(m)).collect(),
        block: meshes.add(block_mesh()),
        balconies: balconies::variants().map(|m| meshes.add(m)).collect(),
        city_block: meshes.add(city_block_mesh()),
        round_block: meshes.add(round_block_mesh()),
        detached: meshes.add(super::meshes::detached_mesh()),
        rowhouses: [Design::Brownstone, Design::MarbleRowhouse]
            .into_iter()
            .map(|d| {
                (
                    regional_index(d),
                    meshes.add(super::meshes::brownstone(d, true)),
                )
            })
            .collect(),
        town_houses: TOWN_HOUSES
            .into_iter()
            .map(|d| (regional_index(d), meshes.add(town_house(d, true))))
            .collect(),
        aerial: aerial_meshes()
            .into_iter()
            .map(|(form, mesh)| (form, meshes.add(mesh)))
            .collect(),
        street_blocks: Skyline::ALL
            .into_iter()
            .map(|skyline| [false, true].map(|distant| meshes.add(street_block(skyline, distant))))
            .collect(),
        platform: meshes.add(platform_mesh()),
        chimney: meshes.add(chimney_mesh()),
        foundation: [false, true].map(|block| meshes.add(foundation_mesh(block))),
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
        block_finishes: {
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
                    materials.add(settlement_block_material(&palette, &colour, &normal))
                })
                .collect()
        },
        block_materials: kits
            .families
            .iter()
            .map(|f| materials.add(settlement_block_material(f, &colour, &normal)))
            .collect(),
        crowd_finishes: {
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
                    materials.add(settlement_crowd_material(&palette, &colour, &normal))
                })
                .collect()
        },
        crowd_materials: kits
            .families
            .iter()
            .map(|f| materials.add(settlement_crowd_material(f, &colour, &normal)))
            .collect(),
    });
    timer.finish("settlement_assets");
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

/// A street block of town houses, drawn with its distant mesh until [`detail_street_blocks`]
/// finds it near.
#[derive(Component, Copy, Clone, Debug, PartialEq)]
pub(super) struct StreetBlock {
    skyline: Skyline,
    /// Where it stands, region-local.
    local_m: Vec3,
    distant: bool,
}

impl StreetBlock {
    pub(super) fn new(skyline: Skyline, local_m: Vec3) -> Self {
        Self {
            skyline,
            local_m,
            distant: true,
        }
    }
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

fn building_material(
    assets: &SettlementAssets,
    b: &PlacedBuilding,
    design: Option<Design>,
    block: bool,
) -> MeshMaterial3d<SettlementMaterial> {
    let finish_idx = design
        .and_then(|d| Finish::of(d, &super::kits::shipped_kits().family(b.kit).id))
        .map(|f| f as usize);
    MeshMaterial3d(if block {
        finish_idx
            .and_then(|i| assets.block_finishes.get(i))
            .unwrap_or_else(|| assets.block_material(b.kit))
            .clone()
    } else {
        finish_idx
            .and_then(|i| assets.finishes.get(i))
            .unwrap_or_else(|| assets.material(b.kit))
            .clone()
    })
}

fn select_spawn_block_mesh(
    assets: &SettlementAssets,
    b: &PlacedBuilding,
    design: Option<Design>,
    local_m: Vec3,
    transform: &mut Transform,
) -> (Handle<Mesh>, Option<StreetBlock>) {
    if let Some((skyline, [_, mesh])) = street_block_of(assets, b) {
        // Its stretches of roof stand at their own heights below the instance's.
        transform.scale.y /= skyline.mean();
        (mesh.clone(), Some(StreetBlock::new(skyline, local_m)))
    } else if b.band == Band::CityBlock {
        (assets.city_block.clone(), None)
    } else if let Some(mesh) = assets.town_houses.get(&b.mesh) {
        (mesh.clone(), None)
    } else if matches!(b.band, Band::CityHouse | Band::BesideWall)
        && let Some(mesh) = assets.aerial.get(&b.mesh)
    {
        (mesh.clone(), None)
    } else if design.is_some_and(keeps_its_form) {
        // The halls and temples are sparse: keep their tiled eaves and domes instead of red and
        // green cubes.
        (assets.forms[usize::from(b.mesh)].clone(), None)
    } else if let Some(mesh) = assets.rowhouses.get(&b.mesh) {
        (mesh.clone(), None)
    } else if b.band == Band::Detached {
        (assets.detached.clone(), None)
    } else if ROUND_BLOCK_MESHES.contains(&MESHES[usize::from(b.mesh)]) {
        (assets.round_block.clone(), None)
    } else {
        (assets.block.clone(), None)
    }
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
    let local_m = transform.translation;
    transform.translation -= anchor.as_vec3();
    let tagged = |material, temperate| {
        let tag = building_tag(material, b.seed, temperate);
        MeshTag::new(tag | (u32::from(b.band == Band::Mapped) << 30))
    };
    let design = Design::from_form(b.building.form);
    // Avoid climbing ivy on modern restyled civic/religious buildings (e.g. Coney Island synagogue).
    let temperate = b.temperate && !(b.band == Band::Mapped && design.is_some());
    let tag = tagged(b.building.material.0, temperate);
    let material = building_material(assets, b, design, block);
    let balcony = balconies::variant(b.mesh, &b.building, block)
        .and_then(|index| assets.balconies.get(index));
    let (mesh, street, range) = if let Some(mesh) = balcony {
        // Both tiers run their two balcony stacks along the long walls.
        if transform.scale.z > transform.scale.x {
            transform.scale = Vec3::new(transform.scale.z, transform.scale.y, transform.scale.x);
            transform.rotate_local_y(std::f32::consts::FRAC_PI_2);
        }
        let range = if block { block_range } else { full_range };
        (mesh.clone(), None, range)
    } else if block {
        let (mesh, street) = select_spawn_block_mesh(assets, b, design, local_m, &mut transform);
        (mesh, street, block_range)
    } else {
        (assets.forms[usize::from(b.mesh)].clone(), None, full_range)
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
    if let Some(street) = street {
        building.insert(street);
    }
    let id = building.id();
    // The platform is the building's child, so it shows and hides with it. A raised site's casts
    // no shadow, so the shadow passes keep R8's count of shadow-casting forms; a foundation is
    // the foot of its building's walls, whose shadow would start short of them without it.
    if let Some(local) = platform_transform(b) {
        // A stone-faced platform is walled in the kit's baked brick (the Tairona's terraces,
        // the Diquís cobble-faced mounds).
        let tag = if b.platform == PlatformFace::Stone {
            tagged(MATERIAL_BAKED_BRICK.0, false)
        } else {
            tag
        };
        let foundation = b.platform == PlatformFace::Foundation;
        let platform = if foundation {
            assets.foundation[usize::from(block)].clone()
        } else if block {
            assets.block.clone()
        } else {
            assets.platform.clone()
        };
        let mut platform = commands.spawn((
            Visibility::Inherited,
            RenderLayers::layer(TERRAIN_LAYER),
            Mesh3d(platform),
            material,
            local,
            tag,
            range.clone(),
            range_tag,
            ChildOf(id),
        ));
        if block || !foundation {
            platform.insert(NotShadowCaster);
        }
    }
    if !block {
        spawn_chimney(commands, assets, id, b, (range, range_tag));
    }
    id
}

/// Spawns the chimney stack of the house `b`, if its mesh has none of its own, as a child of its
/// entity `house` that shows as far off as it does.
fn spawn_chimney(
    commands: &mut Commands,
    assets: &SettlementAssets,
    house: Entity,
    b: &PlacedBuilding,
    range: (VisibilityRange, BuildingRange),
) {
    let (Some(stand), Some(chimney)) = (b.chimney_transform(), b.chimney) else {
        return;
    };
    let finish = chimney.masonry.finish() as usize;
    commands.spawn((
        Visibility::Inherited,
        RenderLayers::layer(TERRAIN_LAYER),
        Mesh3d(assets.chimney.clone()),
        MeshMaterial3d(assets.finishes[finish].clone()),
        stand,
        MeshTag::new(building_tag(MATERIAL_BAKED_BRICK.0, b.seed, false)),
        range,
        NotShadowCaster,
        ChildOf(house),
    ));
}

/// Whether a building of `design` stands so seldom that its own form can be drawn afar too.
pub(super) fn keeps_its_form(design: Design) -> bool {
    design.is_civic_landmark()
        || matches!(
            design,
            Design::Palace
                | Design::Pavilion
                | Design::Gatehouse
                | Design::Pagoda
                | Design::Shrine
                | Design::Ottoman
                | Design::Iwan
                | Design::Mughal
        )
}

/// The street block that a city block `b` draws with, near and distant.
pub(super) fn street_block_of<'a>(
    assets: &'a SettlementAssets,
    b: &PlacedBuilding,
) -> Option<(Skyline, &'a [Handle<Mesh>; 2])> {
    if b.band != Band::CityBlock {
        return None;
    }
    let skyline = Skyline::over(b.mesh, city_block_packed(b.seed))?;
    Some((skyline, assets.street_blocks.get(skyline as usize)?))
}

/// Gives the street blocks within [`STREET_BLOCK_DETAIL_M`] their near mesh and the ones past
/// it their distant one, as they spawn and once the camera has moved [`CAP_REFRESH_M`]. Most of
/// a city's blocks are far off: in full they doubled London's triangles.
pub(super) fn detail_street_blocks(
    view: Option<Res<PlantView>>,
    assets: Option<Res<SettlementAssets>>,
    lod_scale: Option<Res<ModelLodScale>>,
    mut at: Local<Option<(DVec3, f32)>>,
    mut blocks: Query<(&mut StreetBlock, &mut Mesh3d)>,
) {
    let (Some(view), Some(assets)) = (view, assets) else {
        return;
    };
    let scale = lod_scale
        .map_or(1.0, |scale| scale.scale())
        .clamp(crate::scene::MODEL_LOD_MIN, 1.0);
    let camera = view.camera_local_m;
    let moved = at.is_none_or(|(from, s)| from.distance(camera) >= CAP_REFRESH_M || s != scale);
    if moved {
        *at = Some((camera, scale));
    }
    for (mut block, mut mesh) in &mut blocks {
        if !moved && !block.is_added() {
            continue;
        }
        // A near block keeps its mesh a little past the range, so it doesn't flicker there.
        let keep = if block.distant { 0.0 } else { SLOT_KEEP_M };
        let range = STREET_BLOCK_DETAIL_M * scale + keep;
        let distant = block.local_m.distance(camera.as_vec3()) > range;
        if distant != block.distant {
            block.distant = distant;
            mesh.0 = assets.street_blocks[block.skyline as usize][usize::from(distant)].clone();
        }
    }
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
/// its own base, [`PlatformFace::margin_m`] wider all round. `None` on the ground.
pub(super) fn platform_transform(b: &PlacedBuilding) -> Option<Transform> {
    let base = b.platform_base_m?;
    let (h, f) = (b.building.height_m, &b.building.footprint);
    let rise = b.ground_m - base;
    let wider = |half: f64| ((half + b.platform.margin_m()) / half) as f32;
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
    let install_limit = tiles_installed_per_frame();
    let mut installed = 0;
    let mut kept = Vec::new();
    for (generation, key, layout) in std::mem::take(&mut tiles.ready) {
        if !tiles.accepts(generation) {
            debug!(?key, "a stale settlement tile dropped");
            continue;
        }
        if installed >= install_limit {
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
                .with_grounds(&layout.mapped_grounds)
                .with_windy(layout.survey.wind.iter().filter_map(Placed::open_round))
                .with_windy(layout.survey.under_lines.iter().copied()),
            None => SettlementField::default(),
        };
        tiles.forget_fields_reading(key);
        let max_height_m = layout
            .buildings
            .iter()
            .map(|b| b.building.height_m)
            .fold(0.0_f32, f32::max);
        tiles.shown.insert(
            key,
            ShownTile {
                key,
                max_height_m,
                kite_roofs,
                pens,
                obstacles: layout_obstacles(&layout.buildings, &layout.survey),
                ranking: Ranking::of(&layout.buildings, anchor),
                layout: Arc::new(layout),
                field: Arc::new(field),
                entity,
                full: vec![None; n],
                block: vec![None; n],
                block_hidden: vec![false; n],
                occupied_slots: 0,
            },
        );
        tiles.shown_revision += 1;
        tiles.dirty = true;
        tiles.draw_dirty |= n == 0;
        installed += 1;
    }
    tiles.ready = kept;
    if installed > 0 {
        tiles.placed_tiles = tiles
            .placed_tiles
            .saturating_add(installed as u32)
            .min(tiles.needed_tiles);
    }
    if tiles.dirty || (tiles.shown.is_empty() && !boxes.0.is_empty()) {
        // One chunk per tile, made once at its install: a change copies the chunks' pointers,
        // never every building's boxes (a dense region rebuilt a list of ~100,000 boxes, about
        // 10 MB, at every install, and macOS kept each freed list's pages dirty; M5 Task 22).
        boxes.0 = Arc::new(tiles.shown.values().map(|t| t.obstacles.clone()).collect());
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
    for handle in assets
        .block_materials
        .iter()
        .chain(&assets.block_finishes)
        .chain(&assets.crowd_materials)
        .chain(&assets.crowd_finishes)
    {
        if let Some(mut material) = materials.get_mut(handle) {
            material.extension.look.cap = cap;
        }
    }
}

/// A tile's colliders, allocated once at exactly their count.
fn layout_obstacles(
    buildings: &[PlacedBuilding],
    survey: &timefly_settlement::survey::Survey,
) -> Arc<[Obstacle]> {
    // A street block's box stands over its houses and yards: the houses collide.
    buildings
        .iter()
        .filter(|b| b.band != Band::CityBlock)
        .flat_map(PlacedBuilding::obstacles)
        .chain(survey.wind.iter().flat_map(|w| w.obstacles()))
        .chain(survey.power.iter().flat_map(|p| p.obstacles()))
        .collect()
}

/// A building that wants its entity in a tier.
#[derive(Copy, Clone, Debug)]
struct Spawn {
    /// Infill's full meshes go last, then the lowest rank first.
    order: (bool, f32),
    tile: SettlementTileKey,
    building: usize,
    block: bool,
    /// Where [`Ranking::hold`] finds it.
    at: usize,
}

/// Where the caps were last applied, and whether they have warned in this region.
#[derive(Resource, Default)]
pub(super) struct CapState {
    at: Option<DVec3>,
    generation: u64,
    warned: bool,
    /// The shown tiles' revision ([`SettlementTiles::shown_revision`]) last ranked.
    revision: u64,
    /// Remaining and spawned building counts when more entities wait for later frames
    /// ([`SLOTS_SPAWNED_PER_FRAME`]).
    pub(super) spawn_status: SpawnStatus,
    /// Scratch lists kept between frames: the buildings' ranks in each tier's reach and the
    /// spawns wanted.
    ranks: Ranks,
    spawns: Vec<Spawn>,
    /// The warnings logged so far (tests).
    pub(super) warnings: u32,
    /// The ranking passes made in this generation (tests).
    pub(super) passes: u64,
    /// The block tier's cap rank (m) while it binds ([`fade_blocks_at_cap`]).
    pub(super) block_cap: Option<f32>,
    /// The model-LOD scale last applied to spawned buildings' ranges.
    lod_scale: Option<f32>,
}

#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
pub(super) fn publish_drawn(
    mut tiles: ResMut<SettlementTiles>,
    cap_state: Res<CapState>,
    assets: Option<Res<SettlementAssets>>,
    fly: Option<Res<crate::application::position::FlyPlace>>,
    mut last_place: Local<Option<(f64, f64, f64)>>,
    mut drawn: ResMut<crate::scene::DrawnSettlements>,
    mut construction: ResMut<crate::scene::BuildingConstruction>,
    mut nearby: ResMut<crate::scene::NearbySettlement>,
) {
    let tiles = tiles.bypass_change_detection();
    let dirty = std::mem::take(&mut tiles.draw_dirty);
    if dirty {
        drawn.publish(
            tiles.grid(),
            tiles
                .shown()
                .filter_map(|(&key, tile)| tile.drawing().then_some(key)),
        );
    }
    let status = tiles.construction_status(assets.is_some(), cap_state.spawn_status);
    if *construction != status {
        *construction = status;
    }
    let low = fly
        .as_ref()
        .and_then(|f| f.0)
        .filter(|p| p.world == crate::application::position::ShotWorld::Region);
    let key = low.map(|p| (p.lat_deg, p.lon_deg, p.era_years));
    if dirty || *last_place != key {
        *last_place = key;
        let name = low.and_then(|p| tiles.settlement_name_near(&p).map(str::to_owned));
        nearby.set_if_neq(crate::scene::NearbySettlement(name));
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
    if !moved
        && !state.spawn_status.pending()
        && !scale_changed
        && state.revision == tiles.shown_revision
    {
        return;
    }
    // A tile that left took its ranks out of the cap's count, so the last cap proves nothing.
    let last = state
        .at
        .zip(state.block_cap)
        .filter(|_| state.revision == tiles.shown_revision)
        .map(|(camera, block)| Last { block, camera });
    state.at = Some(camera);
    state.revision = tiles.shown_revision;
    state.passes += 1;
    let scale = scale.clamp(crate::scene::MODEL_LOD_MIN, 1.0);
    // The scratch lists live in the state, so a frame reuses the last one's memory (M5 Task 22).
    let mut ranks = std::mem::take(&mut state.ranks);
    let caps = ranking::measure(
        tiles.shown.values().map(|t| &t.ranking),
        camera,
        scale,
        [settings.full_cap, settings.block_cap],
        last,
        &mut ranks,
    );
    state.block_cap = caps.block.is_finite().then_some(caps.block);
    if !state.warned && caps.bind() {
        state.warned = true;
        state.warnings += 1;
        warn!(
            full = ranks.full_len(),
            blocks = ranks.block_len(),
            full_cap = settings.full_cap,
            block_cap = settings.block_cap,
            "settlement caps bind: blocks ranked by apparent size with a mapped preference"
        );
    }
    state.ranks = ranks;
    // Bevy's change detection would see the entity bookkeeping as a change of the tiles.
    let tiles = tiles.bypass_change_detection();
    let mut spawns = std::mem::take(&mut state.spawns);
    spawns.clear();
    apply_tile_ranking_changes(
        tiles,
        camera,
        caps,
        scale,
        &mut commands,
        &mut visibility,
        &mut spawns,
    );
    let entity_limit = entity_spawns_per_frame(
        cfg!(all(feature = "webgl", target_arch = "wasm32")),
        crate::region::worker::on_mobile(),
    );
    let (remaining_full, remaining_blocks) = select_frame_spawns(
        &mut spawns,
        settings.block_crowds,
        SLOTS_SPAWNED_PER_FRAME,
        entity_limit,
    );
    spawn_frame_buildings(
        tiles,
        &spawns,
        settings.block_crowds,
        scale,
        &view,
        &assets,
        kites.as_deref(),
        livestock.as_deref(),
        &mut commands,
    );
    state.spawn_status = if remaining_full > 0 || remaining_blocks > 0 {
        let mut spawned_full = 0_u32;
        let mut spawned_blocks = 0_u32;
        for tile in tiles.shown.values() {
            let full = tile.full.iter().filter(|slot| slot.is_some()).count();
            spawned_full = spawned_full.saturating_add(full as u32);
            spawned_blocks =
                spawned_blocks.saturating_add(tile.occupied_slots.saturating_sub(full) as u32);
        }
        SpawnStatus {
            spawned_full,
            remaining_full,
            spawned_blocks,
            remaining_blocks,
        }
    } else {
        SpawnStatus::default()
    };
    state.spawns = spawns;
}

fn apply_tile_ranking_changes(
    tiles: &mut SettlementTiles,
    camera: DVec3,
    caps: ranking::Caps,
    scale: f32,
    commands: &mut Commands,
    visibility: &mut Query<&mut Visibility, With<SettlementBuilding>>,
    spawns: &mut Vec<Spawn>,
) {
    for (&key, t) in tiles.shown.iter_mut() {
        let (full, block, block_hidden) = (&mut t.full, &mut t.block, &mut t.block_hidden);
        let (occupied, draw_dirty) = (&mut t.occupied_slots, &mut tiles.draw_dirty);
        t.ranking.apply(
            camera,
            caps,
            scale,
            SLOT_KEEP_M,
            |building, band, in_block, change| {
                let slot = if in_block {
                    &mut block[building]
                } else {
                    &mut full[building]
                };
                match (change, *slot) {
                    (Change::Spawn { rank, at }, _) => spawns.push(Spawn {
                        order: (!in_block && band != Band::Mapped, rank),
                        tile: key,
                        building,
                        block: in_block,
                        at,
                    }),
                    (Change::Despawn, Some(entity)) => {
                        if entity != Entity::PLACEHOLDER {
                            commands.entity(entity).despawn();
                        } else if in_block {
                            block_hidden[building] = false;
                        }
                        *slot = None;
                        *occupied -= 1;
                        *draw_dirty |= *occupied == 0;
                    }
                    (Change::Show | Change::Hide, Some(entity)) => {
                        let hidden = change == Change::Hide;
                        if entity == Entity::PLACEHOLDER && in_block {
                            block_hidden[building] = hidden;
                        } else if let Ok(mut v) = visibility.get_mut(entity) {
                            *v = if hidden {
                                Visibility::Hidden
                            } else {
                                Visibility::Inherited
                            };
                        }
                    }
                    (_, None) => {}
                }
            },
        );
    }
}

#[expect(clippy::too_many_arguments, reason = "extracted from apply_caps")]
fn spawn_frame_buildings(
    tiles: &mut SettlementTiles,
    spawns: &[Spawn],
    block_crowds: bool,
    scale: f32,
    view: &PlantView,
    assets: &SettlementAssets,
    kites: Option<&super::kites::KiteAssets>,
    livestock: Option<&super::livestock::LivestockAssets>,
    commands: &mut Commands,
) {
    for &Spawn {
        tile: key,
        building: k,
        block,
        at,
        ..
    } in spawns
    {
        let Some(t) = tiles.shown.get_mut(&key) else {
            continue;
        };
        if block && block_crowds {
            tiles.draw_dirty |= t.occupied_slots == 0;
            t.occupied_slots += 1;
            t.ranking.hold(at, true);
            t.block[k] = Some(Entity::PLACEHOLDER);
            t.block_hidden[k] = false;
            continue;
        }
        let r = key.rect();
        let anchor = DVec3::new(r.min_m[0], 0.0, r.min_m[1]);
        let b = &t.layout.buildings[k];
        let entity = spawn_building_scaled(
            commands,
            assets,
            t.entity,
            anchor,
            b,
            block,
            Visibility::Inherited,
            scale,
        );
        tiles.draw_dirty |= t.occupied_slots == 0;
        t.occupied_slots += 1;
        t.ranking.hold(at, block);
        if block {
            t.block[k] = Some(entity);
        } else {
            t.full[k] = Some(entity);
            if let (Some(assets), Some(&roof)) = (kites, t.kite_roofs.get(&k)) {
                super::kites::launch(commands, assets, entity, b, roof);
            }
            if let (Some(assets), Some(&kind)) = (livestock, t.pens.get(&k)) {
                let ground_at = |x: f64, z: f64| {
                    timefly_core::terrain::drawn_ground_m(&view.grid, &view.settings, x, z, 0)
                };
                super::livestock::stock(commands, assets, entity, b, kind, &ground_at);
            }
        }
    }
}

fn compare_spawns(a: &Spawn, b: &Spawn) -> std::cmp::Ordering {
    let ((a_last, a_rank), (b_last, b_rank)) = (a.order, b.order);
    a_last.cmp(&b_last).then_with(|| a_rank.total_cmp(&b_rank))
}

/// Keeps at most `max_slots` total spawns and at most `max_entities` real ECS entity spawns for
/// this frame (nearest/mapped first). Returns `(remaining_full, remaining_blocks)` waiting for
/// later frames.
fn select_frame_spawns(
    spawns: &mut Vec<Spawn>,
    block_crowds: bool,
    max_slots: usize,
    max_entities: usize,
) -> (u32, u32) {
    if !block_crowds || max_entities >= max_slots {
        let limit = max_slots.min(max_entities);
        if spawns.len() <= limit {
            return (0, 0);
        }
        spawns.select_nth_unstable_by(limit, compare_spawns);
        let (mut remaining_full, mut remaining_blocks) = (0_u32, 0_u32);
        for s in &spawns[limit..] {
            if s.block {
                remaining_blocks = remaining_blocks.saturating_add(1);
            } else {
                remaining_full = remaining_full.saturating_add(1);
            }
        }
        spawns.truncate(limit);
        return (remaining_full, remaining_blocks);
    }
    let mut crowd_spawns = Vec::new();
    let mut entity_spawns = Vec::new();
    for spawn in spawns.drain(..) {
        if spawn.block {
            crowd_spawns.push(spawn);
        } else {
            entity_spawns.push(spawn);
        }
    }
    let remaining_full = entity_spawns.len().saturating_sub(max_entities) as u32;
    if remaining_full > 0 {
        entity_spawns.select_nth_unstable_by(max_entities, compare_spawns);
        entity_spawns.truncate(max_entities);
    }
    let crowd_limit = max_slots.saturating_sub(entity_spawns.len());
    let remaining_blocks = crowd_spawns.len().saturating_sub(crowd_limit) as u32;
    if remaining_blocks > 0 {
        crowd_spawns.select_nth_unstable_by(crowd_limit, compare_spawns);
        crowd_spawns.truncate(crowd_limit);
    }
    spawns.extend(crowd_spawns);
    spawns.extend(entity_spawns);
    (remaining_full, remaining_blocks)
}

#[cfg(test)]
mod cap_tests {
    use super::*;

    #[test]
    fn the_cap_fade_is_written_when_the_cap_binds_moves_or_lets_go() {
        assert_eq!(cap_look(None), Vec4::ZERO);
        let look = cap_look(Some(4_000.0));
        assert_eq!(look.x, 4_000.0);
        assert!(look.y > 0.0 && look.y < 1.0);
        assert_eq!(look.z, CAP_HEIGHT_M);
        // The shader compares ranks without the mapped preference.
        assert_eq!(look.w, 4_000.0 * MAPPED_REACH_FACTOR);
        assert!(!cap_fade_moved(None, None));
        assert!(cap_fade_moved(None, Some(4_000.0)));
        assert!(cap_fade_moved(Some(4_000.0), None));
        assert!(!cap_fade_moved(Some(4_000.0), Some(4_010.0)));
        assert!(cap_fade_moved(Some(4_000.0), Some(4_100.0)));
    }

    #[test]
    fn entity_spawn_budget_throttles_full_buildings_without_blocking_block_crowds() {
        let key = SettlementTileKey { ix: 0, iz: 0 };
        let mut spawns: Vec<Spawn> = (0..300)
            .map(|i| Spawn {
                order: (false, i as f32),
                tile: key,
                building: i,
                block: i < 200,
                at: i,
            })
            .collect();
        let (remaining_full, remaining_blocks) = select_frame_spawns(
            &mut spawns,
            true,
            SLOTS_SPAWNED_PER_FRAME,
            WEBGL_MOBILE_ENTITY_SPAWNS_PER_FRAME,
        );
        assert_eq!(
            remaining_full,
            100 - WEBGL_MOBILE_ENTITY_SPAWNS_PER_FRAME as u32
        );
        assert_eq!(remaining_blocks, 0);
        let crowds = spawns.iter().filter(|s| s.block).count();
        let entities = spawns.iter().filter(|s| !s.block).count();
        assert_eq!(crowds, 200);
        assert_eq!(entities, WEBGL_MOBILE_ENTITY_SPAWNS_PER_FRAME);
        // Nearest full buildings were kept.
        assert!(
            spawns
                .iter()
                .filter(|s| !s.block)
                .all(|s| s.building < 200 + 64)
        );

        assert_eq!(entity_spawns_per_frame(true, true), 64);
        assert_eq!(entity_spawns_per_frame(true, false), 128);
        assert_eq!(
            entity_spawns_per_frame(false, true),
            SLOTS_SPAWNED_PER_FRAME
        );
        assert_eq!(
            SettlementSettings::for_platform(true, true, true).full_cap,
            200
        );
        assert_eq!(
            SettlementSettings::for_platform(true, true, false).full_cap,
            500
        );
        assert_eq!(
            SettlementSettings::for_platform(true, false, false).full_cap,
            3_000
        );
        assert_eq!(
            SettlementSettings::for_platform(false, false, false).full_cap,
            6_000
        );
        // Montreal in 1991 wanted 54,861 blocks from 900 m, 2026-12-30.
        assert!(SettlementSettings::for_platform(false, false, false).block_cap > 54_861);
    }
}
