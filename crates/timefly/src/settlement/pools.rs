//! Drawing the placed settlement tiles (M5 plan D7, ruling R8): one entity per tile anchored at
//! its corner ([`ScatterAnchor`], so a recentre of the render origin moves one transform), and
//! under it each building twice, as instances of shared meshes under its kit's one material.
//!
//! - **Full tier:** the building's form mesh, out to [`BUILDING_FULL_RANGE_M`], casting shadows.
//! - **Block tier:** the unit box ([`super::meshes::block_mesh`]) in the roof's mean colour, from
//!   there out to [`BUILDING_BLOCK_RANGE_M`], casting none (R8).
//! - **Draw calls** grow with the forms in view (one bin per form and pass), never with the
//!   buildings: every building of a form shares its mesh and its kit's material.
//! - **Caps** ([`apply_caps`]): at most [`SettlementSettings::full_cap`] full meshes and
//!   [`SettlementSettings::block_cap`] blocks within their ranges; beyond a cap the farthest are
//!   hidden (the nearest win) and one warning is logged per region.
//! - **Colliders:** every drawn building is [`Obstacle::OrientedBox`]es in [`BoxObstacles`]: one
//!   box, or a courtyard house's four round its open courtyard ([`PlacedBuilding::obstacles`]).

use std::sync::Arc;

use bevy::camera::visibility::RenderLayers;
use bevy::light::NotShadowCaster;
use bevy::math::DVec3;
use bevy::mesh::MeshTag;
use bevy::prelude::*;
use timefly_core::flight::obstacles::Obstacle;
use timefly_core::settlement::{KitId, SettlementField};

use super::material::{SettlementMaterial, building_tag, settlement_material};
use super::meshes::{block_mesh, building_transform, form_index, form_meshes, platform_mesh};
use super::textures::kit_texture_arrays;
use super::tiles::{
    PLATFORM_MARGIN_M, PlacedBuilding, SettlementSettings, SettlementTiles, ShownTile, TileLayout,
    tier_ranges,
};
use super::{BUILDING_BLOCK_RANGE_M, BUILDING_FULL_RANGE_M, TIER_BAND_M};
use crate::plants::PlantView;
use crate::plants::obstacles::BoxObstacles;
use crate::scatter::ScatterAnchor;
use crate::terrain::TERRAIN_LAYER;

/// Tiles installed per frame at most (each spawns its buildings' entities).
pub const TILES_INSTALLED_PER_FRAME: usize = 2;
/// The caps are re-applied once the camera has moved this far (m) or the tiles change.
pub const CAP_REFRESH_M: f64 = 25.0;

/// The meshes and the kits' materials, built once at startup.
#[derive(Resource, Debug)]
pub struct SettlementAssets {
    /// Each form's mesh, in [`super::meshes::FORMS`] order.
    pub forms: Vec<Handle<Mesh>>,
    pub block: Handle<Mesh>,
    /// A raised building's platform: a unit box ([`platform_mesh`]).
    pub platform: Handle<Mesh>,
    /// Each kit family's material, by [`KitId`].
    pub materials: Vec<Handle<SettlementMaterial>>,
}

impl SettlementAssets {
    fn material(&self, kit: KitId) -> &Handle<SettlementMaterial> {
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
    let (colour, normal) = kit_texture_arrays();
    let (colour, normal) = (images.add(colour), images.add(normal));
    let kits = super::kits::shipped_kits();
    commands.insert_resource(SettlementAssets {
        forms: form_meshes().into_iter().map(|m| meshes.add(m)).collect(),
        block: meshes.add(block_mesh()),
        platform: meshes.add(platform_mesh()),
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

/// A tile's entity.
#[derive(Component, Copy, Clone, Debug, PartialEq, Eq)]
pub struct SettlementTileEntity;

/// Spawns `layout`'s tile entity, anchored at `anchor` (region-local), with each building's full
/// and block entities.
pub fn spawn_tile(
    commands: &mut Commands,
    assets: &SettlementAssets,
    anchor: DVec3,
    layout: &TileLayout,
) -> (Entity, Vec<Entity>, Vec<Entity>) {
    let (full_range, block_range) = tier_ranges();
    let mut full = Vec::with_capacity(layout.buildings.len());
    let mut block = Vec::with_capacity(layout.buildings.len());
    let tile = commands
        .spawn((
            SettlementTileEntity,
            ScatterAnchor { local_m: anchor },
            Transform::default(),
            Visibility::Visible,
        ))
        .with_children(|parent| {
            for b in &layout.buildings {
                let mut transform = building_transform(&b.building, b.ground_m);
                transform.translation -= anchor.as_vec3();
                let tag = MeshTag::new(building_tag(b.building.material.0, b.seed));
                let material = MeshMaterial3d(assets.material(b.kit).clone());
                let platform = platform_transform(b);
                let mut full_building = parent.spawn((
                    SettlementBuilding { block: false },
                    Visibility::Inherited,
                    RenderLayers::layer(TERRAIN_LAYER),
                    Mesh3d(assets.forms[form_index(b.building.form)].clone()),
                    material.clone(),
                    transform,
                    tag.clone(),
                    full_range.clone(),
                ));
                // The platform is the building's child, so it shows and hides with it. It casts
                // no shadow, so the shadow passes keep R8's count of shadow-casting forms.
                if let Some(local) = platform {
                    full_building.with_child((
                        Visibility::Inherited,
                        RenderLayers::layer(TERRAIN_LAYER),
                        Mesh3d(assets.platform.clone()),
                        material.clone(),
                        local,
                        tag.clone(),
                        full_range.clone(),
                        NotShadowCaster,
                    ));
                }
                full.push(full_building.id());
                let mut block_building = parent.spawn((
                    SettlementBuilding { block: true },
                    Visibility::Inherited,
                    RenderLayers::layer(TERRAIN_LAYER),
                    Mesh3d(assets.block.clone()),
                    material.clone(),
                    transform,
                    tag.clone(),
                    block_range.clone(),
                    NotShadowCaster,
                ));
                if let Some(local) = platform {
                    block_building.with_child((
                        Visibility::Inherited,
                        RenderLayers::layer(TERRAIN_LAYER),
                        Mesh3d(assets.block.clone()),
                        material,
                        local,
                        tag,
                        block_range.clone(),
                        NotShadowCaster,
                    ));
                }
                block.push(block_building.id());
            }
        })
        .id();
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
    mut commands: Commands,
    view: Option<Res<PlantView>>,
    assets: Option<Res<SettlementAssets>>,
    mut tiles: ResMut<SettlementTiles>,
    mut boxes: ResMut<BoxObstacles>,
) {
    let tiles = &mut *tiles;
    let Some(assets) = assets else { return };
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
        if installed >= TILES_INSTALLED_PER_FRAME || tiles.shown.contains_key(&key) {
            kept.push((generation, key, layout));
            continue;
        }
        let r = key.rect();
        let anchor = DVec3::new(r.min_m[0], 0.0, r.min_m[1]);
        let (entity, full, block) = spawn_tile(&mut commands, &assets, anchor, &layout);
        let field = match &tiles.grid {
            Some(grid) => SettlementField::new(&grid.spec.frame().basis(), &layout.sites),
            None => SettlementField::default(),
        };
        tiles.shown.insert(
            key,
            ShownTile {
                layout: Arc::new(layout),
                field: Arc::new(field),
                entity,
                full,
                block,
            },
        );
        tiles.dirty = true;
        installed += 1;
    }
    tiles.ready = kept;
    if tiles.dirty || (tiles.shown.is_empty() && !boxes.0.is_empty()) {
        let list: Vec<Obstacle> = tiles
            .shown
            .values()
            .flat_map(|t| {
                t.layout
                    .buildings
                    .iter()
                    .flat_map(PlacedBuilding::obstacles)
            })
            .collect();
        boxes.0 = Arc::new(list);
    }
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

/// Where the caps were last applied, and whether they have warned in this region.
#[derive(Resource, Default)]
pub(super) struct CapState {
    at: Option<DVec3>,
    generation: u64,
    warned: bool,
    tiles: usize,
    /// The warnings logged so far (tests).
    pub(super) warnings: u32,
}

/// Hides the farthest full meshes and blocks beyond their caps (module docs).
pub(super) fn apply_caps(
    view: Option<Res<PlantView>>,
    settings: Res<SettlementSettings>,
    tiles: Res<SettlementTiles>,
    mut state: ResMut<CapState>,
    mut visibility: Query<&mut Visibility, With<SettlementBuilding>>,
) {
    let Some(view) = view else { return };
    let camera = view.camera_local_m;
    if state.generation != tiles.generation {
        *state = CapState {
            generation: tiles.generation,
            warnings: state.warnings,
            ..default()
        };
    }
    let moved = state.at.is_none_or(|a| a.distance(camera) >= CAP_REFRESH_M);
    if !moved && state.tiles == tiles.shown.len() && !tiles.is_changed() {
        return;
    }
    state.at = Some(camera);
    state.tiles = tiles.shown.len();
    let far = |b: &PlacedBuilding| {
        let c = b.building.footprint.centre;
        DVec3::new(c[0], f64::from(b.ground_m), c[1]).distance(camera) as f32
    };
    let full_reach = BUILDING_FULL_RANGE_M + TIER_BAND_M / 2.0;
    let mut full_d = Vec::new();
    let mut block_d = Vec::new();
    for t in tiles.shown.values() {
        for b in &t.layout.buildings {
            let d = far(b);
            if d < full_reach {
                full_d.push(d);
            }
            if d < BUILDING_BLOCK_RANGE_M && d > BUILDING_FULL_RANGE_M - TIER_BAND_M / 2.0 {
                block_d.push(d);
            }
        }
    }
    let full_cap = cap_distance(&mut full_d, settings.full_cap);
    let block_cap = cap_distance(&mut block_d, settings.block_cap);
    if (full_cap.is_finite() || block_cap.is_finite()) && !state.warned {
        state.warned = true;
        state.warnings += 1;
        warn!(
            full = full_d.len(),
            blocks = block_d.len(),
            full_cap = settings.full_cap,
            block_cap = settings.block_cap,
            "settlement caps bind: the farthest buildings are hidden"
        );
    }
    for t in tiles.shown.values() {
        for (k, b) in t.layout.buildings.iter().enumerate() {
            let d = far(b);
            for (entity, cap) in [(t.full[k], full_cap), (t.block[k], block_cap)] {
                let want = if d < cap {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                };
                if let Ok(mut v) = visibility.get_mut(entity)
                    && *v != want
                {
                    *v = want;
                }
            }
        }
    }
}
