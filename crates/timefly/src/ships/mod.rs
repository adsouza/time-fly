//! Boats in region worlds (M5 plan D8, Task 13): the shell over [`timefly_core::maritime`].
//!
//! - **Routes** ([`VesselRoutes`]): once the shown region's era has its continental pass (the
//!   [`HydroCache`]), each vessel that [`sails`] at that age gets its route on the era's rivers
//!   ([`vessel_route`]): its river's, its coast's or sea lane's, or its lake's. A route that
//!   fails validation draws no traffic and logs one `info`.
//! - **In the region** ([`Ships`]): each valid route that enters the region is drawn there: a
//!   river traced along the region's drawn river, every stretch of it ([`trace_all_sliced`]), keeping
//!   a hull's corners clear of the banks; a coast or lane along its chord on the drawn sea, stepped
//!   offshore round the shallows, every deep stretch of it ([`lane_paths_sliced`]); a lake as a loop about its point
//!   ([`lake_path_sliced`]). Each gets [`Vessel::count_on`] boats for the drawn length.
//! - **Each frame** ([`pose_ships`]): every boat's place on its traced path is a function of its
//!   slot and the virtual clock ([`travel`]); it floats at the drawn water's level with its heave,
//!   roll and pitch, its sail swaying ([`sway`]), its wake trailing at its heading. Boat and wake
//!   drop by the Earth's curvature for their distance from the camera, as the terrain and the
//!   water drop ([`dropped`]); the wake is also drawn over the water's depth pull
//!   ([`wake_placement`]). Its hull and mast, within [`OBSTACLE_REACH_M`] of the fly, are
//!   rewritten into [`MovingObstacles`] as an oriented box and a capsule.
//! - **Era changes.** A [`RegionSnapshotChanged`], a new region grid or leaving the region
//!   despawns every boat at once, before the new world shows; the new grid's boats are built
//!   only once it is the one shown, so a 1340 BCE stop never shows a 2260 BCE boat.
//!
//! - **Harbours** ([`harbour`]): settlements at water moor boats of the vessel drawn nearest on
//!   their water.
//! - **Submarines** ([`submarine`]) sail the same lanes with only their periscopes out of the
//!   water. Their foam and the hull's dim shape are their wake; they never moor and make no sound.
//! - **Boating places** ([`boating`]): the gondolas and water buses of Venice's canals, which go on
//!   rounds instead of up and down a route, with people rowing ([`craft`]).
//!
//! [`ShipsPlugin`] is all of it; [`add_headless_ship_systems`] the same without assets that need
//! the renderer's material plugin, for tests.

pub mod boating;
mod company;
mod crew;
mod cruise_pier;
pub mod harbour;

#[cfg(test)]
mod tests;

use crate::work::{SharedBudget, Slice};
use std::{
    pin::Pin,
    sync::{Arc, Mutex},
    task::{Context, Poll, Waker},
    time::Duration,
};
use timefly_core::work::Checkpoint;

use bevy::asset::AssetEventSystems;
use bevy::camera::visibility::{RenderLayers, VisibilityRange};
use bevy::light::NotShadowCaster;
use bevy::math::{DVec2, DVec3};
use bevy::mesh::MeshTag;
use bevy::prelude::*;
use bevy::transform::TransformSystems;
use timefly_core::deep_time::YearsBp;
use timefly_core::discoveries::Find;
use timefly_core::geo::RenderDir;
use timefly_core::geo::render_to_geo;
use timefly_core::hydrology::EraHydrology;
use timefly_core::landuse::{self, LandUseSteps};
use timefly_core::maritime::drawn::{
    DrawnPath, DrawnWater, beside_river, drawn_water_at, people_along, trace_all_sliced,
};
use timefly_core::maritime::lanes::{
    OFFSHORE_REACH_M, SHOAL_MARGIN_M, is_tidal, lake_path_sliced, lake_route, lane_paths_sliced,
    lane_route, standing_depth_at, tide_reaches,
};
use timefly_core::maritime::motion::{slot_seed, sway, travel};
use timefly_core::maritime::routes::{Route, RouteError, river_route};
use timefly_core::maritime::{Vessel, Water, shipped_vessels, traffic_factor};
use timefly_core::region::REGION_SIZE_M;
use timefly_core::region::grid::{RegionGrid, RegionSpec};
use timefly_core::terrain::{blended_water, curvature_drop_m};
use timefly_geom::Builder;
use timefly_materials::ships::{
    SAIL_SHADER, SailExtension, SailLook, SailMaterial, register_sail_material,
};
pub use timefly_ships::{BoatPose, KitHeights, sails};
use timefly_ships::{
    below, craft, cruise, double_ender, fleet, ice, kit_heights, kits, landing, meshes, steamboat,
    submarine, wake, water_slides,
};
use timefly_texgen::DETAIL_SCALE;
use timefly_texgen::wood::{Wood, wood_texture};

use crate::application::dive::DiveState;
use crate::application::flight::FlyEye;
use crate::hydro::{HydroCache, HydroStatus};
use crate::landuse::LandUse;
use crate::people::daylit;
use crate::region::RegionSnapshotChanged;
use crate::render_origin::RenderOrigin;
use crate::scene::PlantView;
use crate::scene::RegionCamera;
use crate::scene::TERRAIN_LAYER;
use crate::scene::UnderwaterOnly;
use crate::scene::obstacles::{MovingObstacles, OBSTACLE_REACH_M};
use crate::scene::shade_floor_emissive;
use crate::spotting::Spottable;
use crate::textures::PaintImages;
use crate::water::{Swell, water_pull_m};

/// `v`'s route on an era's continental pass: its river's ([`river_route`]), its lane's
/// ([`lane_route`]) or its lake's ([`lake_route`]). A boating place's vessels and
/// harbour ferries have none.
pub fn vessel_route(v: &Vessel, era: &EraHydrology) -> Result<Route, RouteError> {
    match &v.water {
        Water::River { .. } => river_route(&era.lattice, &era.rivers, &v.water, &v.hull),
        Water::Coast { .. } | Water::SeaLane { .. } => lane_route(&v.water, |d| era.ocean_tap(d)),
        Water::Lake { .. } => lake_route(&v.water, |d| era.lake_tap(d).is_some()),
        // Its boats go on rounds ([`boating`]).
        Water::Boating { .. } | Water::Ferries { .. } => Err(RouteError::NoRiver),
    }
}

/// Boats draw out to this distance (m), fading over the last [`SHIP_FADE_M`].
pub const SHIP_RANGE_M: f32 = 8_000.0;
pub const SHIP_FADE_M: f32 = 400.0;
/// A traced path keeps this far inside the region's inner field (m).
pub const EDGE_MARGIN_M: f64 = 2_000.0;
/// The wake floats this far above the water (m).
pub const WAKE_LIFT_M: f32 = 0.04;
/// The share of the light on the sail that passes through the cloth (Bevy's diffuse
/// transmission): its shaded face shows the sun through it.
pub const SAIL_TRANSMISSION: f32 = 0.4;

/// A render-space point `at` dropped by the Earth's curvature for its horizontal distance from
/// a camera at `camera`, as the terrain, the water and the settlements drop in their shaders.
pub fn dropped(at: Vec3, camera: Vec3) -> Vec3 {
    let d = f64::from(at.xz().distance(camera.xz()));
    at - Vec3::Y * curvature_drop_m(d) as f32
}

/// Where a wake whose apex is at render-space `at` (already [`dropped`]) is drawn for a camera
/// at `camera`, and its scale: moved toward the camera along the view ray by the water's depth
/// pull at that distance ([`water_pull_m`]) and scaled about the camera by the same factor, so
/// it covers the same pixels but is no longer hidden by the water, whose depth `water.wesl`
/// pulls toward the eye by up to a metre (a wake [`WAKE_LIFT_M`] above it was drawn under it:
/// the boat renders of 2026-12-04 showed none). Scaling about the camera pulls each point by
/// the same share of its distance; the water's pull is the largest share of the distance
/// nearest the eye ([`water_pull_m`] over the distance falls with it), so the share is taken at
/// the wake's nearest possible point, [`WAKE_REACH_M`] times its `size` ([`wake_size`]) nearer
/// than its apex: every point is pulled at least as far as the water under it. (Taken at the
/// apex, a wake seen from astern lost its near arms under the water.)
pub fn wake_placement(at: Vec3, camera: Vec3, size: f32) -> (Vec3, f32) {
    over_water(at, camera, WAKE_REACH_M * size)
}

/// As [`wake_placement`], for anything that reaches `reach_m` from render-space `at`: the water's
/// surface is drawn through it where the surface truly is, and no higher.
pub fn over_water(at: Vec3, camera: Vec3, reach_m: f32) -> (Vec3, f32) {
    let ray = at - camera;
    let distance = ray.length();
    if distance <= f32::EPSILON {
        return (at, 1.0);
    }
    let nearest = (distance - reach_m).max(1.0);
    // At most a half (`water_pull_m` keeps to half the distance).
    let k = 1.0 - water_pull_m(nearest, 1.0) / nearest;
    (camera + ray * k, k)
}

/// The farthest any point of the wake mesh lies from its apex (m): its length plus half its
/// widest arm.
pub const WAKE_REACH_M: f32 = wake::WAKE_LENGTH_M + 2.0;

/// The wake's size for a hull `length_m` long, as a share of the mesh's: the mesh is a 12 m
/// boat's, a canoe's is a third of it, a 120 m steamship's ten times it (and no more: the
/// 150 m ferry's drawn at the 12 m boat's was hidden under its hull).
pub fn wake_size(length_m: f64) -> f32 {
    ((length_m / 12.0) as f32).clamp(0.35, WAKE_MAX_SIZE)
}

/// The largest wake, as a share of the mesh's.
pub const WAKE_MAX_SIZE: f32 = 10.0;

/// How a vessel's wake lies on the water: how far astern of its middle (m) its origin is, its
/// mesh's size, and how far it reaches from there in [`WAKE_REACH_M`]s.
struct WakeFit {
    astern_m: f64,
    size: f32,
    reach: f32,
}

fn wake_fit(v: &Vessel) -> WakeFit {
    if let Some(reach_m) = submarine::surface_reach_m(&v.type_id, &v.hull) {
        return WakeFit {
            astern_m: 0.0,
            size: 1.0,
            reach: reach_m / WAKE_REACH_M,
        };
    }
    let size = wake_size(v.hull.length_m);
    WakeFit {
        astern_m: v.hull.length_m / 2.0,
        size,
        reach: size,
    }
}

/// Each vessel's route on the shown age's rivers, by index into [`shipped_vessels`]: only
/// vessels whose era holds the age. Tests insert it directly.
#[derive(Resource, Clone, Debug, Default)]
pub struct VesselRoutes {
    pub age: Option<YearsBp>,
    pub routes: Vec<(usize, Result<Route, RouteError>)>,
}

/// A route traced in the shown region.
#[derive(Clone, Debug)]
pub struct ShownRoute {
    /// Index into [`shipped_vessels`].
    pub vessel: usize,
    pub path: Arc<DrawnPath>,
}

/// A boat: its route in [`Ships::shown`], its slot's seed and phase, and its wake.
#[derive(Component, Clone, Debug)]
pub struct Ship {
    pub route: usize,
    pub slot: u32,
    pub seed: u64,
    pub phase_m: f64,
    pub wake: Entity,
}

/// The boats of the shown region (module docs).
#[derive(Resource, Default)]
pub struct Ships {
    grid: Option<Arc<RegionGrid>>,
    awaiting: Option<RegionSpec>,
    pub(crate) built: bool,
    tracing: Option<Mutex<ShipTrace>>,
    shown: Vec<ShownRoute>,
    entities: Vec<Entity>,
}

type ShipTrace = Pin<Box<dyn Future<Output = Vec<ShownRoute>> + Send>>;

/// CPU time for tracing ships in each displayed frame.
const TRACE_BUDGET: Duration = Duration::from_millis(3);

impl Ships {
    /// The region grid the boats are on.
    pub fn grid(&self) -> Option<&Arc<RegionGrid>> {
        self.grid.as_ref()
    }

    #[cfg(test)]
    pub(crate) fn set_grid_for_test(&mut self, grid: Arc<RegionGrid>) {
        self.grid = Some(grid);
    }

    /// The routes traced in the shown region.
    pub fn shown(&self) -> &[ShownRoute] {
        &self.shown
    }

    /// Despawns every boat and forgets the region.
    fn clear(&mut self, commands: &mut Commands) {
        for e in self.entities.drain(..) {
            commands.entity(e).despawn();
        }
        self.shown.clear();
        self.grid = None;
        self.built = false;
        self.tracing = None;
    }
}

/// A kit's oar mesh and material, and its tholes with their sides (−1 port, 1 starboard).
pub type OarAssets = (Handle<Mesh>, Handle<StandardMaterial>, Vec<(Vec3, f32)>);

/// One vessel's drawn parts: its body meshes with their materials, and each sail with its
/// mast's foot (local).
#[derive(Clone)]
pub struct KitAssets {
    exhaust: Vec<Vec3>,
    pub body: Vec<(Handle<Mesh>, Handle<StandardMaterial>)>,
    /// The water slides that today's have on top ([`water_slides`]).
    slides: Vec<(Handle<Mesh>, Handle<StandardMaterial>)>,
    pub sails: Vec<(Handle<Mesh>, Handle<SailMaterial>, Vec3)>,
    /// The oar every thole carries, and the tholes with their sides (−1 port, 1 starboard).
    pub oars: Option<OarAssets>,
    /// The paddle wheel, and the middle of each axle that one turns on.
    pub wheels: Option<(Handle<Mesh>, Handle<StandardMaterial>, Vec<Vec3>)>,
    /// What of it is under the water ([`below`]), and its propeller with where each turns.
    below: Option<BelowAssets>,
    /// A submarine's periscope, which looks round, and where it stands.
    scope: Option<(Handle<Mesh>, Handle<StandardMaterial>, Vec3)>,
    /// What the surface shows of a submarine, in place of a wake: each boat lays its own on the
    /// swell.
    surface: Option<Mesh>,
    /// Those who row a boating place's craft.
    crew: Vec<CrewAssets>,
    /// Those it carries.
    company: timefly_ships::company::Company,
    /// How far off it is drawn (m).
    range_m: f32,
}

type KitKey = (String, [u64; 3]);

fn kit_key(v: &Vessel) -> KitKey {
    (
        v.type_id.clone(),
        [
            v.hull.length_m.to_bits(),
            v.hull.beam_m.to_bits(),
            v.hull.draft_m.to_bits(),
        ],
    )
}

impl ShipAssets {
    pub(super) fn get(&self, vessel: usize) -> Option<&KitAssets> {
        self.kits.get(vessel)?.as_ref()?.as_ref()
    }

    pub(super) fn ensure(
        &mut self,
        vessel: usize,
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<StandardMaterial>,
        sail_materials: &mut Assets<SailMaterial>,
    ) -> Option<&KitAssets> {
        if self.kits.get(vessel)?.is_some() {
            return self.kits[vessel].as_ref()?.as_ref();
        }
        let v = &shipped_vessels()[vessel];
        let key = kit_key(v);
        let built = if let Some(cached) = self.by_key.get(&key) {
            cached.clone()
        } else {
            let made = self.build_kit(v, meshes, materials, sail_materials);
            self.by_key.insert(key, made.clone());
            made
        };
        self.kits[vessel] = Some(built);
        self.kits[vessel].as_ref()?.as_ref()
    }

    #[cfg(test)]
    pub(super) fn ensure_all(
        &mut self,
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<StandardMaterial>,
        sail_materials: &mut Assets<SailMaterial>,
    ) {
        for index in 0..self.kits.len() {
            let _ = self.ensure(index, meshes, materials, sail_materials);
        }
    }

    #[cfg(test)]
    pub(super) fn built_count(&self) -> usize {
        self.kits.iter().filter(|k| k.is_some()).count()
    }

    #[cfg(test)]
    pub(super) fn unique_built_count(&self) -> usize {
        self.by_key.len()
    }

    fn material(
        &mut self,
        materials: &mut Assets<StandardMaterial>,
        paint: &kits::Paint,
        sail: bool,
        wood: Option<Wood>,
    ) -> Handle<StandardMaterial> {
        let look = (*paint, sail, wood);
        if let Some((_, h)) = self.paint_cache.iter().find(|(l, _)| *l == look) {
            return h.clone();
        }
        let images = wood.map(|w| &self.woods[w as usize]);
        let h = materials.add(kit_material(paint, sail, images));
        self.paint_cache.push((look, h.clone()));
        h
    }

    fn sail_material(
        &mut self,
        sail_materials: &mut Assets<SailMaterial>,
        paint: &kits::Paint,
    ) -> Handle<SailMaterial> {
        if let Some((_, h)) = self.sail_cache.iter().find(|(p, _)| p == paint) {
            return h.clone();
        }
        let h = sail_materials.add(SailMaterial {
            base: kit_material(paint, true, None),
            extension: SailExtension {
                look: SailLook {
                    cloth: Vec4::new(0.0, 0.045, 3.4, 0.055),
                    wind: Vec4::new(0.35, 0.55, 0.08, 0.035),
                },
            },
        });
        self.sail_cache.push((*paint, h.clone()));
        h
    }

    fn build_kit(
        &mut self,
        v: &Vessel,
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<StandardMaterial>,
        sail_materials: &mut Assets<SailMaterial>,
    ) -> Option<KitAssets> {
        let Some(kit) = kits::kit(&v.type_id) else {
            return submarine_assets(v, meshes, &self.bottoms, &self.scopes)
                .or_else(|| craft_assets(v, meshes, &self.bottoms, &self.finishes));
        };
        let geometry = meshes::kit_geometry(&kit, &v.hull);
        let below =
            below::below(&v.type_id, &v.hull, &kit.form, kit.strakes).map(|parts| BelowAssets {
                hull: meshes.add(parts.hull),
                screw: parts.screw.map(|(mesh, at)| (meshes.add(mesh), at)),
                paint: parts
                    .timber
                    .map_or(&self.bottoms, |t| &self.planked[t.wood as usize])
                    .clone(),
            });
        let body = geometry
            .body
            .iter()
            .map(|piece| {
                // Hulls shade round and darken toward the keel; the rest shades round.
                let shape = piece.part.shape();
                let mesh = if piece.colour == kit.hull_colour {
                    shape.graded_mesh(-(v.hull.draft_m as f32), kit.form.deck_m)
                } else {
                    shape.smooth_mesh()
                };
                let (mesh, paint, wood) = dressed(piece, mesh, &kit);
                (
                    meshes.add(mesh),
                    self.material(materials, paint, false, wood),
                )
            })
            .collect();
        let slides = water_slides::pieces(&kit)
            .iter()
            .map(|piece| {
                let mesh = piece.part.shape().smooth_mesh();
                let (mesh, paint, wood) = dressed(piece, mesh, &kit);
                (
                    meshes.add(mesh),
                    self.material(materials, paint, false, wood),
                )
            })
            .collect();
        let oars = geometry.oars.as_ref().map(|(oar, pins)| {
            let (mesh, paint, wood) = dressed(oar, oar.part.shape().smooth_mesh(), &kit);
            (
                meshes.add(mesh),
                self.material(materials, paint, false, wood),
                pins.clone(),
            )
        });
        let wheels = geometry.wheel.as_ref().map(|(wheel, centre)| {
            let shape = wheel.part.shape();
            let (mesh, paint, wood) = dressed(wheel, shape.smooth_mesh(), &kit);
            (
                meshes.add(mesh),
                self.material(materials, paint, false, wood),
                vec![*centre],
            )
        });
        let sails = geometry
            .sails
            .iter()
            .map(|(sail, foot)| {
                let cloth = &kit.colours[kit.sail_colour];
                let mesh = sail_mesh(sail, cloth, &kit.colours[kit.spar_colour]);
                (
                    meshes.add(mesh),
                    self.sail_material(sail_materials, cloth),
                    *foot,
                )
            })
            .collect();
        Some(KitAssets {
            exhaust: kits::exhausts(&kit, v.hull.length_m as f32),
            below,
            body,
            slides,
            oars,
            wheels,
            sails,
            scope: None,
            surface: None,
            crew: Vec::new(),
            company: timefly_ships::company::Company::default(),
            range_m: SHIP_RANGE_M,
        })
    }

    fn company(&self, vessel: usize) -> Option<&timefly_ships::company::Company> {
        Some(&self.get(vessel)?.company)
    }

    /// What the `limb`th part of the crew of this vessel's boats is, if it is one of someone.
    fn crewman(&self, vessel: usize, limb: usize) -> Option<&craft::What> {
        match &self.get(vessel)?.crew.get(limb)?.what {
            CrewPart::Body(what) => Some(what),
            CrewPart::Oar(..) => None,
        }
    }
}

/// A part of someone rowing or of their oars, and how each of it moves.
#[derive(Clone)]
struct CrewAssets {
    what: CrewPart,
    motions: Vec<craft::Motion>,
}

#[derive(Clone)]
enum CrewPart {
    Oar(Handle<Mesh>, Handle<StandardMaterial>),
    Body(Box<craft::What>),
}

#[derive(Clone)]
struct BelowAssets {
    hull: Handle<Mesh>,
    screw: Option<(Handle<Mesh>, Vec<Vec3>)>,
    paint: Handle<StandardMaterial>,
}

type PaintKey = (kits::Paint, bool, Option<Wood>);

/// The boats' meshes and materials: shared palettes built up front, and each kitted vessel's
/// parts built lazily and deduplicated by `(type_id, hull)`.
#[derive(Resource, Clone)]
pub struct ShipAssets {
    puff: Handle<Mesh>,
    smoke: Handle<StandardMaterial>,
    woods: [PaintImages; Wood::ALL.len()],
    bottoms: Handle<StandardMaterial>,
    scopes: Handle<StandardMaterial>,
    planked: [Handle<StandardMaterial>; Wood::ALL.len()],
    paint_cache: Vec<(PaintKey, Handle<StandardMaterial>)>,
    sail_cache: Vec<(kits::Paint, Handle<SailMaterial>)>,
    kits: Vec<Option<Option<KitAssets>>>,
    by_key: std::collections::HashMap<KitKey, Option<KitAssets>>,
    /// Each [`craft::Finish`]'s, in [`craft::Finish::ALL`]'s order.
    pub finishes: [Handle<StandardMaterial>; craft::Finish::ALL.len()],
    pub wake: Handle<Mesh>,
    pub foam: Handle<StandardMaterial>,
}

/// How much more light than the shade floor's the bare wood of a boat keeps, turned from the sun:
/// it is so dark that at the floor alone a hull was a black shape without a plank to see.
const WOOD_SHADE_LIFT: f32 = 2.5;

/// A two-sided material in `paint` with the shade floor, transmissive for a sail, and on wood
/// with its grain and relief.
fn kit_material(paint: &kits::Paint, sail: bool, wood: Option<&PaintImages>) -> StandardMaterial {
    let [r, g, b] = paint.srgb;
    let shade = wood.map(|w| w.shade.clone());
    // The wood's shades are halved in their texture.
    let scale = if shade.is_some() { DETAIL_SCALE } else { 1.0 };
    let colour = Color::from(Color::srgb(r, g, b).to_linear() * scale);
    let wood_lift = match paint.wood {
        Some(kits::Coat::Clear) => WOOD_SHADE_LIFT,
        _ => 1.0,
    };
    StandardMaterial {
        base_color: colour,
        base_color_texture: shade.clone(),
        emissive_texture: shade,
        normal_map_texture: wood.map(|w| w.relief.clone()),
        perceptual_roughness: paint.roughness,
        double_sided: true,
        cull_mode: None,
        emissive: if paint.luminous {
            LinearRgba::new(1.1, 0.62, 0.18, 0.0)
        } else {
            shade_floor_emissive(colour) * wood_lift
        },
        // Thin cloth: lit through from the sunny side, so its shaded face isn't black.
        diffuse_transmission: if sail { SAIL_TRANSMISSION } else { 0.0 },
        alpha_mode: crate::scene::FADES,
        ..default()
    }
}

/// A piece's `mesh` on its timber, with its paint and its wood.
fn dressed<'a>(
    piece: &meshes::Piece,
    mesh: Mesh,
    kit: &'a kits::VesselKit,
) -> (Mesh, &'a kits::Paint, Option<Wood>) {
    let mesh = match piece.timber {
        Some(timber) => piece.part.on_timber(mesh, timber),
        None => mesh,
    };
    let wood = piece.timber.map(|t| t.wood);
    (mesh, &kit.colours[piece.colour], wood)
}

/// A sail and its yards as one mesh in the `cloth`'s material: the vertex colours turn that to the
/// `spar`'s on the yards, while `UV_0` holds `[belly_give, leech_flutter]` (`[0, 0]` on rigid yards)
/// and `UV_1` holds `[span_m, travel_phase]`.
fn sail_mesh(sail: &meshes::Sail, cloth: &kits::Paint, spar: &kits::Paint) -> Mesh {
    let linear = |p: &kits::Paint| Color::srgb_from_array(p.srgb).to_linear().to_vec3();
    let with_attrs = |b: &Builder, tint: Vec3, uv0: Vec<[f32; 2]>, uv1: Vec<[f32; 2]>| {
        let mesh = b.smooth_mesh();
        let colours = vec![tint.extend(1.0).to_array(); mesh.count_vertices()];
        mesh.with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colours)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv0)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, uv1)
    };
    let cloth_uv0: Vec<[f32; 2]> = sail
        .cloth
        .triangles()
        .iter()
        .flatten()
        .map(|&i| sail.cloth_uv[i])
        .collect();
    let cloth_uv1: Vec<[f32; 2]> = sail
        .cloth
        .triangles()
        .iter()
        .flatten()
        .map(|&i| sail.cloth_span[i])
        .collect();
    let yard_count = sail.yards.triangles().len() * 3;
    let mut mesh = with_attrs(&sail.cloth, Vec3::ONE, cloth_uv0, cloth_uv1);
    let yards = with_attrs(
        &sail.yards,
        linear(spar) / linear(cloth),
        vec![[0.0, 0.0]; yard_count],
        vec![[1.0, 0.0]; yard_count],
    );
    mesh.merge(&yards).expect("both are tinted meshes");
    mesh
}

/// A submarine's parts: its hull in the `paint` of the bottoms, what stands out of the water in
/// that of the `scopes`. `None` for a vessel that isn't one.
fn submarine_assets(
    v: &Vessel,
    meshes: &mut Assets<Mesh>,
    paint: &Handle<StandardMaterial>,
    scopes: &Handle<StandardMaterial>,
) -> Option<KitAssets> {
    let below = submarine::below(&v.type_id, &v.hull)?;
    let above = submarine::above(&v.type_id, &v.hull)?;
    let surface = submarine::surface_mesh(&v.type_id, &v.hull)?;
    Some(KitAssets {
        exhaust: Vec::new(),
        body: vec![(meshes.add(above.fixed), scopes.clone())],
        slides: Vec::new(),
        sails: Vec::new(),
        oars: None,
        wheels: None,
        below: Some(BelowAssets {
            hull: meshes.add(below.hull),
            screw: below.screw.map(|(mesh, at)| (meshes.add(mesh), at)),
            paint: paint.clone(),
        }),
        scope: above
            .scope
            .map(|(mesh, foot)| (meshes.add(mesh), scopes.clone(), foot)),
        surface: Some(surface),
        crew: Vec::new(),
        company: timefly_ships::company::Company::default(),
        range_m: SHIP_RANGE_M,
    })
}

/// How far off (m) the craft of a boating place are drawn, by their length, and those who row them.
const CRAFT_RANGE_PER_M: f32 = 180.0;
const CREW_RANGE_M: f32 = 900.0;

/// The parts of a boating place's craft, each finish in one of `finishes` ([`craft::Finish::ALL`]'s
/// order), its bottom in `paint`. `None` for a vessel that isn't one.
fn craft_assets(
    v: &Vessel,
    meshes: &mut Assets<Mesh>,
    paint: &Handle<StandardMaterial>,
    finishes: &[Handle<StandardMaterial>],
) -> Option<KitAssets> {
    let craft = fleet::craft(&v.type_id, &v.hull)?;
    let look = |finish| {
        let k = craft::Finish::ALL.iter().position(|f| *f == finish);
        finishes[k.expect("every finish is listed")].clone()
    };
    Some(KitAssets {
        exhaust: craft.exhaust,
        body: craft
            .body
            .into_iter()
            .map(|(finish, mesh)| (meshes.add(mesh), look(finish)))
            .collect(),
        slides: Vec::new(),
        sails: Vec::new(),
        oars: None,
        wheels: craft
            .wheels
            .map(|w| (meshes.add(w.mesh), look(craft::Finish::Matte), w.axles)),
        below: Some(BelowAssets {
            hull: meshes.add(craft.below),
            screw: None,
            paint: paint.clone(),
        }),
        scope: None,
        surface: None,
        company: craft.company,
        crew: craft
            .crew
            .into_iter()
            .map(|limb| CrewAssets {
                what: match limb.what {
                    craft::What::Oar(mesh) => {
                        CrewPart::Oar(meshes.add(mesh), look(craft::Finish::Matte))
                    }
                    body => CrewPart::Body(Box::new(body)),
                },
                motions: limb.motions,
            })
            .collect(),
        range_m: (v.hull.length_m as f32 * CRAFT_RANGE_PER_M).min(SHIP_RANGE_M),
    })
}

pub(crate) fn load_ship_assets(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut turn: Option<ResMut<crate::scene::RegionAssetTurn>>,
    frame: Option<Res<bevy::diagnostic::FrameCount>>,
) {
    if !crate::scene::claim_region_asset_turn(turn.as_deref_mut(), frame.map(|f| f.0)) {
        return;
    }
    let timer = crate::scene::AssetLoadTimer::start();
    let woods = Wood::ALL.map(|wood| PaintImages::new(&wood_texture(wood), &mut images));
    // The bottoms are painted by their vertex colours.
    let bottom = |wood: Option<&PaintImages>| StandardMaterial {
        perceptual_roughness: 0.8,
        double_sided: true,
        cull_mode: None,
        base_color: Color::from(LinearRgba::WHITE * wood.map_or(1.0, |_| DETAIL_SCALE)),
        base_color_texture: wood.map(|w| w.shade.clone()),
        normal_map_texture: wood.map(|w| w.relief.clone()),
        alpha_mode: crate::scene::FADES,
        ..default()
    };
    let bottoms = materials.add(bottom(None));
    // What stands out of a submarine is painted by its vertices too, and takes the shade's floor.
    let scopes = materials.add(StandardMaterial {
        emissive: shade_floor_emissive(Color::srgb(0.3, 0.32, 0.34)),
        alpha_mode: crate::scene::FADES,
        ..bottom(None)
    });
    let finishes = craft::Finish::ALL.map(|finish| {
        let (roughness, metallic) = match finish {
            craft::Finish::Gloss => (0.28, 0.0),
            craft::Finish::Matte => (0.85, 0.0),
            craft::Finish::Metal => (0.35, 0.6),
            _ => (0.4, 0.0),
        };
        let [r, g, b] = finish.shade();
        materials.add(StandardMaterial {
            perceptual_roughness: roughness,
            metallic,
            emissive: shade_floor_emissive(Color::srgb(r, g, b)),
            alpha_mode: crate::scene::FADES,
            ..bottom(None)
        })
    });
    let planked = Wood::ALL.map(|wood| materials.add(bottom(Some(&woods[wood as usize]))));
    let foam = materials.add(StandardMaterial {
        base_color: Color::srgba(1.0, 1.0, 1.0, 1.0),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        cull_mode: None,
        ..default()
    });
    commands.insert_resource(ShipAssets {
        puff: meshes.add(Sphere::new(1.).mesh().uv(8, 5)),
        smoke: materials.add(StandardMaterial {
            base_color: Color::srgba(0.16, 0.15, 0.14, 0.26),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        }),
        woods,
        bottoms,
        scopes,
        planked,
        paint_cache: Vec::new(),
        sail_cache: Vec::new(),
        kits: vec![None; shipped_vessels().len()],
        by_key: std::collections::HashMap::new(),
        finishes,
        wake: meshes.add(wake::wake_mesh()),
        foam,
    });
    timer.finish("ship_assets");
}

/// Boats: their assets and systems.
pub struct ShipsPlugin;

impl Plugin for ShipsPlugin {
    #[tracing::instrument(name = "ShipsPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        if app.world().contains_resource::<Assets<Shader>>() && register_sail_material(app) {
            let shader = Shader::from_wesl(
                include_str!("../../assets/shaders/sail.wesl"),
                "embedded://timefly/sail.wesl",
            );
            let _ = app
                .world_mut()
                .resource_mut::<Assets<Shader>>()
                .insert(SAIL_SHADER.id(), shader);
        }
        add_headless_ship_systems(app);
    }
}

/// Everything (tests): the app needs `Assets<Mesh>` and `Assets<StandardMaterial>`, and a
/// [`PlantView`] the test writes.
pub fn add_headless_ship_systems(app: &mut App) {
    app.init_asset::<SailMaterial>()
        .add_message::<RegionSnapshotChanged>()
        .init_resource::<VesselRoutes>()
        .init_resource::<Ships>()
        .init_resource::<harbour::Harbours>()
        .init_resource::<boating::Boating>()
        .init_resource::<boating::BoatingObstacles>()
        .init_resource::<MovingObstacles>()
        .init_resource::<crate::scene::RegionAssetTurn>()
        .add_systems(
            Startup,
            load_ship_assets.run_if(not(resource_exists::<crate::scene::GlobeRenderStatus>)),
        )
        .add_systems(Update, (crew::draw_crews, company::draw_company))
        .add_systems(
            Update,
            load_ship_assets
                .run_if(resource_exists::<crate::scene::GlobeRenderStatus>)
                .run_if(not(resource_exists::<ShipAssets>))
                .run_if(crate::scene::region_assets_due),
        )
        .configure_sets(PostUpdate, ShipSystems.before(TransformSystems::Propagate))
        // The foam's new shape is drawn with this frame's swell, not the last one's.
        .configure_sets(PostUpdate, ShipSystems.before(AssetEventSystems))
        .add_systems(
            PostUpdate,
            (
                route_vessels,
                stream_ships,
                harbour::moor_boats,
                boating::stream_boating,
                boating::clear_stages,
                boating::clear_ferry_ways,
                boating::pose_boating,
                boating::pose_landings,
                pose_ships,
                ride_swell,
                drift_smoke,
                harbour::pose_moored,
                lose_far_boats,
            )
                .chain()
                .in_set(ShipSystems),
        );
}

/// The boats' systems (in `PostUpdate`, before the transforms propagate).
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ShipSystems;

/// Fills [`VesselRoutes`] for the shown region's age once its continental pass is ready.
fn route_vessels(
    view: Option<Res<PlantView>>,
    hydro: Option<Res<HydroCache>>,
    mut routes: ResMut<VesselRoutes>,
) {
    let (Some(view), Some(hydro)) = (view, hydro) else {
        return;
    };
    let age = view.grid.spec.snapshot;
    if routes.age == Some(age) {
        return;
    }
    let HydroStatus::Ready(era) = hydro.status(age) else {
        return;
    };
    routes.age = Some(age);
    routes.routes = shipped_vessels()
        .iter()
        .enumerate()
        .filter(|(_, v)| sails(v, age))
        .map(|(k, v)| {
            let route = vessel_route(v, &era);
            match &route {
                Ok(r) => info!(
                    vessel = v.id,
                    km = r.length_m() / 1e3,
                    to_sea = r.ends_at_sea,
                    "vessel route"
                ),
                Err(e) => info!(vessel = v.id, reason = ?e, "vessel route refused: no traffic"),
            }
            (k, route)
        })
        .collect();
}

/// Whether region-local `p` lies inside the inner field, [`EDGE_MARGIN_M`] from its edge.
fn inside(p: DVec2) -> bool {
    p.x.abs().max(p.y.abs()) < REGION_SIZE_M / 2.0 - EDGE_MARGIN_M
}

/// Separate nearby runs so an excursion outside the region never becomes
/// a straight shortcut across it. Keep a margin for tracing and offshore offsets.
/// Both the river lattice and the 5 km lane samples are finer than this margin.
pub fn route_in_region(grid: &RegionGrid, route: &Route) -> Vec<Vec<DVec2>> {
    let basis = grid.spec.frame().basis();
    let bound = REGION_SIZE_M / 2.0 - EDGE_MARGIN_M + timefly_core::maritime::drawn::MAX_DRIFT_M;
    let mut runs = Vec::new();
    let mut run = Vec::new();
    for p in route.points() {
        if let Some((x, z)) = basis.dir_to_local(RenderDir(*p))
            && x.abs().max(z.abs()) <= bound
        {
            run.push(DVec2::new(x, z));
        } else if run.len() >= 2 {
            runs.push(std::mem::take(&mut run));
        } else {
            run.clear();
        }
    }
    if run.len() >= 2 {
        runs.push(run);
    }
    runs
}

/// The traced paths of the valid `routes` of vessels in their era at `grid`'s age that enter
/// it.
pub fn trace_routes(grid: &RegionGrid, routes: &VesselRoutes) -> Vec<ShownRoute> {
    bevy::tasks::block_on(trace_routes_sliced(grid, routes, &mut ()))
}

async fn trace_routes_sliced(
    grid: &RegionGrid,
    routes: &VesselRoutes,
    checkpoint: &mut impl Checkpoint,
) -> Vec<ShownRoute> {
    let vessels = shipped_vessels();
    if routes.routes.is_empty() {
        return Vec::new();
    }
    let chart = ice::Chart::new(grid);
    use timefly_core::landmarks;
    use timefly_core::works::{Work, Works};
    let water = landmarks::waterways::for_region(&grid.spec);
    let barriers = Works::of(water.boat_barriers().cloned().map(Work::Canal));
    // The terrain is open water under an island drawn as narrow land.
    let mut islands = landmarks::for_region_in(landmarks::narrow_land::shipped(), &grid.spec);
    islands.retain(landmarks::narrow_land::is_island);
    let mut shown = Vec::new();
    for (k, result) in &routes.routes {
        checkpoint.checkpoint().await;
        let (Some(v), Ok(route)) = (vessels.get(*k), result) else {
            continue;
        };
        if !v.in_era(grid.spec.snapshot) {
            continue;
        }
        let need_m = v.hull.draft_m + SHOAL_MARGIN_M;
        let side = if matches!(v.water, Water::SeaLane { .. }) {
            ice::PASS_M
        } else {
            0.
        };
        let depth = |p| {
            let d = standing_depth_at(grid, p)?;
            if islands.iter().any(|l| l.contains(p, v.hull.beam_m)) {
                return None;
            }
            chart
                .clear(p, v.hull, side + timefly_core::maritime::drawn::RESAMPLE_M)
                .then_some(d)
        };
        let mut paths = Vec::new();
        match &v.water {
            Water::Lake { .. } => {
                if let Some((x, z)) = grid
                    .spec
                    .frame()
                    .basis()
                    .dir_to_local(RenderDir(route.points()[0]))
                {
                    paths.extend(
                        lake_path_sliced(depth, DVec2::new(x, z), inside, need_m, checkpoint).await,
                    );
                }
            }
            water => {
                let runs = route_in_region(grid, route);
                let mut tidal = false;
                if matches!(water, Water::River { .. }) {
                    for run in &runs {
                        paths.extend(
                            trace_all_sliced(
                                |p| drawn_water_at(grid, p),
                                run,
                                inside,
                                v.hull.beam_m,
                                checkpoint,
                            )
                            .await,
                        );
                    }
                    // An estuary continues over standing water only if the hull fits its river.
                    // Where the tide reaches the vessel's port and past it there is no river to
                    // fit, and it sails the tidal water alone.
                    if paths.is_empty() {
                        tidal = runs.first().is_some_and(|run| tide_reaches(grid, run[0]))
                            && !runs
                                .iter()
                                .any(|run| beside_river(grid, run, OFFSHORE_REACH_M));
                        if !tidal {
                            continue;
                        }
                    }
                }
                let depth = |p| depth(p).filter(|_| !tidal || is_tidal(grid, p));
                for run in &runs {
                    paths.extend(lane_paths_sliced(depth, run, inside, need_m, checkpoint).await);
                }
            }
        }
        shown.extend(
            paths
                .into_iter()
                .flat_map(|path| {
                    navigable_stretches(path, |a, b| {
                        let leg = b - a;
                        water.boat_area_blocks(a, b)
                            || (!barriers.is_empty()
                                && barriers.overlaps_canal(
                                    (a + b) * 0.5,
                                    leg.normalize_or(DVec2::X),
                                    DVec2::new(
                                        (leg.length() + v.hull.length_m) * 0.5,
                                        v.hull.beam_m * 0.5,
                                    ),
                                ))
                    })
                })
                .filter(|path| chart.safe(path, v.hull, side))
                .map(|path| ShownRoute {
                    vessel: *k,
                    path: Arc::new(path),
                }),
        );
    }
    shown
}

/// Keep usable stretches on both sides of a dated obstruction. Check whole legs so a
/// narrow crest between two resampling points cannot be crossed.
fn navigable_stretches(
    path: DrawnPath,
    mut blocked: impl FnMut(DVec2, DVec2) -> bool,
) -> Vec<DrawnPath> {
    let mut start = 0;
    let mut parts = Vec::new();
    let points = path.points();
    let widths = path.half_width_m();
    for (i, pair) in points.windows(2).enumerate() {
        if blocked(pair[0], pair[1]) {
            if start < i {
                parts.push(DrawnPath::new(
                    points[start..=i].to_vec(),
                    widths[start..=i].to_vec(),
                ));
            }
            start = i + 1;
        }
    }
    if start == 0 {
        return vec![path];
    }
    if points.len() - start >= 2 {
        parts.push(DrawnPath::new(
            points[start..].to_vec(),
            widths[start..].to_vec(),
        ));
    }
    parts
}

/// Despawns the boats on a change and builds the shown region's (module docs).
#[allow(clippy::too_many_arguments)]
fn stream_ships(
    mut commands: Commands,
    view: Option<Res<PlantView>>,
    routes: Res<VesselRoutes>,
    assets: Option<ResMut<ShipAssets>>,
    mut ships: ResMut<Ships>,
    mut snapshots: MessageReader<RegionSnapshotChanged>,
    mut moving: ResMut<MovingObstacles>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut sail_materials: ResMut<Assets<SailMaterial>>,
    landuse: Option<Res<LandUse>>,
) {
    let changed_to = snapshots.read().last().map(|m| m.spec);
    let ships = &mut *ships;
    let Some(view) = view else {
        ships.awaiting = None;
        if ships.grid.is_some() {
            ships.clear(&mut commands);
            moving.0.clear();
        }
        return;
    };
    if let Some(spec) = changed_to
        && ships.grid.as_ref().is_none_or(|g| g.spec != spec)
    {
        if !ships.entities.is_empty() {
            info!(
                boats = ships.entities.len() / 2,
                "boats cleared: a snapshot change"
            );
        }
        ships.clear(&mut commands);
        moving.0.clear();
        ships.awaiting = (view.grid.spec != spec).then_some(spec);
    }
    if ships.awaiting.is_some_and(|spec| view.grid.spec != spec) {
        return;
    }
    ships.awaiting = None;
    if !ships
        .grid
        .as_ref()
        .is_some_and(|g| Arc::ptr_eq(g, &view.grid))
    {
        ships.clear(&mut commands);
        moving.0.clear();
        ships.grid = Some(view.grid.clone());
    }
    if routes.is_changed() {
        ships.tracing = None;
    }
    if ships.built || routes.age != Some(view.grid.spec.snapshot) {
        return;
    }
    let Some(mut assets) = assets else {
        return;
    };
    let trace = ships.tracing.get_or_insert_with(|| {
        let grid = view.grid.clone();
        let routes = routes.clone();
        Mutex::new(Box::pin(async move {
            let mut slice = Slice::new(SharedBudget::new(TRACE_BUDGET));
            let shown = trace_routes_sliced(&grid, &routes, &mut slice).await;
            slice.record();
            info!(
                slices = slice.count,
                longest_ms = slice.longest.as_secs_f64() * 1e3,
                "ship routes traced"
            );
            shown
        }))
    });
    let mut cx = Context::from_waker(Waker::noop());
    let Poll::Ready(shown) = trace.get_mut().unwrap().as_mut().poll(&mut cx) else {
        return;
    };
    ships.tracing = None;
    ships.shown = shown;
    ships.built = true;
    let vessels = shipped_vessels();
    let age = view.grid.spec.snapshot;
    // The region waited for the land-use steps its age reads; without them (deep time, a failed
    // load) every route carries the table's traffic.
    let steps = landuse.map_or_else(LandUseSteps::default, |l| l.steps_for(age));
    let grid = &view.grid;
    let basis = grid.spec.frame().basis();
    let density = |p: DVec2| {
        if !matches!(drawn_water_at(grid, p), DrawnWater::Dry) {
            return None;
        }
        let dir = basis.local_to_dir(p.x, p.y);
        landuse::values(&steps, render_to_geo(dir), age).density_per_km2
    };
    for (r, shown) in ships.shown.iter().enumerate() {
        let v = &vessels[shown.vessel];
        if v.is_rare() && longest_of(&ships.shown, shown.vessel) != Some(r) {
            continue;
        }
        let people = people_along(&shown.path, density);
        let count = v.count_among(shown.path.length_m(), people);
        info!(
            vessel = v.id,
            km = shown.path.length_m() / 1e3,
            people_per_km2 = people,
            factor = traffic_factor(people),
            boats = count,
            "boats on the drawn water"
        );
        if count > 0 {
            assets.ensure(
                shown.vessel,
                &mut meshes,
                &mut materials,
                &mut sail_materials,
            );
        }
        for slot in 0..count {
            let seed = slot_seed(&v.id, slot);
            let (root, wake) = spawn_boat(&mut commands, &assets, &mut meshes, shown.vessel, seed);
            fit_slides(&mut commands, &assets, (root, shown.vessel), age);
            commands.entity(root).insert(Ship {
                route: r,
                slot,
                seed,
                phase_m: v.starting_phase_m(slot, count, shown.path.length_m()),
                wake,
            });
            if let Some(find) = Find::boat(&v.type_id) {
                let size_m = if submarine::is_submarine(&v.type_id) {
                    submarine::SEEN_BY_M
                } else {
                    v.hull.length_m as f32
                };
                let spottable = Spottable::new(find, size_m);
                commands.entity(root).insert(spottable);
            }
            let engine = steamboat::is_steamboat(&v.type_id).then(|| engine_voice(v.hull.length_m));
            let kit = kits::kit(&v.type_id);
            if let Some(voice) = kit.map_or(engine, |k| boat_voice(&k, v.hull.length_m)) {
                commands.entity(root).insert((
                    crate::audio::SoundLoop {
                        voice,
                        at_m: DVec3::INFINITY,
                    },
                    crate::audio::Carried,
                ));
            }
            ships.entities.push(root);
            ships.entities.push(wake);
        }
    }
}

/// Which of the `shown` routes is the longest of this vessel's.
fn longest_of(shown: &[ShownRoute], vessel: usize) -> Option<usize> {
    let of = shown.iter().enumerate().filter(|(_, s)| s.vessel == vessel);
    of.max_by(|(_, a), (_, b)| a.path.length_m().total_cmp(&b.path.length_m()))
        .map(|(r, _)| r)
}

/// How a boat sounds under way: steamers and motor ships by their engines (the longer, the
/// deeper), paddle steamers churning, rowed boats by their oars, sailing ships by their creaking
/// timbers and rigging. Small canoes and rafts are silent.
pub fn boat_voice(kit: &kits::VesselKit, length_m: f64) -> Option<crate::audio::Voice> {
    use crate::audio::{Cue, Voice};
    let deep = depth_of_voice(length_m);
    Some(if !kit.funnels.is_empty() || kit.paddle_wheel.is_some() {
        engine_voice(length_m)
    } else if kit.oars.is_some() {
        Voice::of(Cue::Oars)
    } else if !kit.masts.is_empty() {
        Voice::pitched(Cue::SailCreak, deep.max(0.8)).at(if length_m < 15.0 { -6.0 } else { 0.0 })
    } else if kit.cabins.is_empty() {
        return None;
    } else {
        // A cabin and no masts, oars or funnel: a launch or motor boat.
        Voice::pitched(Cue::BoatMotor, deep)
    })
}

/// How a boat's sound is pitched for its length.
fn depth_of_voice(length_m: f64) -> f32 {
    ((40.0 / length_m.max(5.0)).sqrt() as f32).clamp(0.6, 1.4)
}

/// The engines of a boat this long.
fn engine_voice(length_m: f64) -> crate::audio::Voice {
    use crate::audio::{Cue, Voice};
    let cue = if length_m < 25.0 {
        Cue::BoatMotor
    } else {
        Cue::ShipEngine
    };
    Voice::pitched(cue, depth_of_voice(length_m))
}

/// The sail's entity, a child of its boat.
#[derive(Component, Copy, Clone, Debug)]
pub struct ShipSail;

/// A part that moves while its boat is under way, a child of its boat: an oar at its thole
/// (on its side, −1 port or 1 starboard), a paddle wheel at its axle, a propeller on its shaft,
/// a periscope on its foot, or someone rowing on theirs.
#[derive(Component, Copy, Clone, Debug)]
pub enum ShipStroke {
    Oar {
        thole: Vec3,
        side: f32,
    },
    Wheel {
        axle: Vec3,
    },
    Screw {
        shaft: Vec3,
    },
    Scope {
        foot: Vec3,
    },
    /// A part of someone rowing, or of their oars.
    Crew(craft::Motion),
}

/// One stroke of the oars (s): about 26 a minute, a cruising galley's rate.
pub const OAR_STROKE_S: f32 = 2.3;
/// How far an oar sweeps either side of square to the hull, and how far its blade lifts out
/// of the water on the way forward (radians).
const OAR_SWEEP: f32 = 0.38;
const OAR_LIFT: f32 = 0.16;
/// A paddle wheel's turn rate (radians a second): about 20 turns a minute.
const WHEEL_RATE: f32 = 2.1;
/// A propeller's (radians a second): about 75 turns a minute, a big ship's.
const SCREW_RATE: f32 = 7.9;
/// A periscope's, looking round (radians a second): about 3 turns a minute.
const SCOPE_RATE: f32 = 0.3;

impl ShipStroke {
    /// Its pose `t` seconds into the voyage: an oar sweeps aft through the water, lifts and
    /// swings forward again; the wheel turns its paddles aft along the bottom.
    pub fn pose(self, t: f32) -> Transform {
        match self {
            Self::Oar { thole, side } => {
                let phase = std::f32::consts::TAU * (t / OAR_STROKE_S).fract();
                // Forward of square (a > 0) at the catch, aft at the finish; the blade comes
                // out of the water for the swing forward.
                let a = OAR_SWEEP * phase.cos();
                let lift = OAR_LIFT * (-phase.sin()).max(0.0);
                let face = if side > 0.0 {
                    Quat::IDENTITY
                } else {
                    Quat::from_rotation_y(std::f32::consts::PI)
                };
                Transform::from_translation(thole).with_rotation(
                    face * Quat::from_rotation_y(a * side) * Quat::from_rotation_x(-lift),
                )
            }
            Self::Wheel { axle } => Transform::from_translation(axle)
                .with_rotation(Quat::from_rotation_z(-WHEEL_RATE * t)),
            Self::Screw { shaft } => Transform::from_translation(shaft).with_rotation(
                Quat::from_rotation_x((SCREW_RATE * t) % std::f32::consts::TAU),
            ),
            Self::Scope { foot } => Transform::from_translation(foot).with_rotation(
                Quat::from_rotation_y((SCOPE_RATE * t) % std::f32::consts::TAU),
            ),
            Self::Crew(motion) => motion.pose(t),
        }
    }
}

#[derive(Component)]
pub struct Smoke {
    mouth: Vec3,
    phase: f64,
    /// Its puffs' size as a share of a liner's.
    size: f32,
    /// How fast its boat goes, as a share of its full speed; less than 0 astern.
    way: f32,
}

fn drift_smoke(time: Res<Time<Virtual>>, mut smoke: Query<(&Smoke, &mut Transform)>) {
    for (p, mut transform) in &mut smoke {
        let t = (time.elapsed_secs_f64() / 5. + p.phase).fract() as f32;
        let radius = (2.5 + 7. * t) * (1. - t.powi(4));
        transform.translation =
            p.mouth + Vec3::new(-48. * p.way * t, 23. * t.sqrt(), 2. * t) * p.size;
        transform.scale = Vec3::new(1.65, 1., 1.) * radius * p.size;
    }
}

/// Puts the water slides of `age` on `root`, a boat of vessel `index` ([`spawn_hull`]).
fn fit_slides(
    commands: &mut Commands,
    assets: &ShipAssets,
    (root, index): (Entity, usize),
    age: YearsBp,
) {
    if !water_slides::sailing(age) {
        return;
    }
    for (mesh, material) in assets.get(index).iter().flat_map(|k| &k.slides) {
        commands.entity(root).with_child((
            Mesh3d(mesh.clone()),
            MeshMaterial3d(material.clone()),
            Transform::default(),
            Visibility::Inherited,
            RenderLayers::layer(TERRAIN_LAYER),
            range_to(SHIP_RANGE_M),
        ));
    }
}

/// Spawns one boat of vessel `index` (its root, with its kit's body parts and sails as
/// children) and its wake, both hidden until posed.
fn spawn_boat(
    commands: &mut Commands,
    assets: &ShipAssets,
    meshes: &mut Assets<Mesh>,
    index: usize,
    seed: u64,
) -> (Entity, Entity) {
    let root = spawn_hull(commands, assets, index, Rig::Set(seed));
    let surface = assets
        .get(index)
        .and_then(|k| k.surface.clone())
        .map(|mesh| meshes.add(mesh));
    let submarine = surface.is_some();
    let shape = surface.unwrap_or_else(|| assets.wake.clone());
    let wake = spawn_wake(commands, shape, assets);
    if submarine {
        commands.entity(wake).insert(SeenFromAbove);
    }
    (root, wake)
}

/// A wake of this shape, hidden until posed.
fn spawn_wake(commands: &mut Commands, shape: Handle<Mesh>, assets: &ShipAssets) -> Entity {
    commands
        .spawn((
            Mesh3d(shape),
            MeshMaterial3d(assets.foam.clone()),
            Transform::default(),
            Visibility::Hidden,
            RenderLayers::layer(TERRAIN_LAYER),
            range_to(SHIP_RANGE_M),
            NotShadowCaster,
        ))
        .id()
}

/// What the surface shows of a submarine: under the water its hull itself is seen instead.
#[derive(Component)]
struct SeenFromAbove;

/// Under the water no boat is drawn farther off than this (m): half the longest hull and well past
/// the clearest water's sight.
const UNDER_RANGE_M: f32 = 400.0;

/// A boat's root, under way or moored.
type Afloat = Or<(With<Ship>, With<harbour::Moored>, With<boating::OnRound>)>;

/// Hides the boats and wakes the murk swallows. They are not left to the fog: a boat fading out at
/// [`SHIP_RANGE_M`] leaves pixels out that its depth keeps from the water behind it.
fn lose_far_boats(
    dive: Option<Res<DiveState>>,
    cameras: Query<&GlobalTransform, With<RegionCamera>>,
    ships: Query<&Ship>,
    rounds: Query<&boating::OnRound>,
    boats: Query<Entity, Afloat>,
    mut drawn: Query<(&Transform, &mut Visibility, Has<SeenFromAbove>)>,
) {
    let eye = cameras.iter().next().map(GlobalTransform::translation);
    let Some(eye) = eye.filter(|_| dive.is_some_and(|d| d.submerged())) else {
        return;
    };
    let wakes = ships.iter().map(|s| s.wake);
    let wakes = wakes.chain(rounds.iter().filter_map(|r| r.wake));
    for entity in boats.iter().chain(wakes) {
        if let Ok((at, mut visibility, from_above)) = drawn.get_mut(entity)
            && (from_above || at.translation.distance(eye) > UNDER_RANGE_M)
        {
            *visibility = Visibility::Hidden;
        }
    }
}

/// Drawn out to `range_m`, fading over the last [`SHIP_FADE_M`] of it, or its last fifth where
/// that is less.
fn range_to(range_m: f32) -> VisibilityRange {
    let fade_m = SHIP_FADE_M.min(range_m * 0.2);
    VisibilityRange {
        start_margin: 0.0..0.0,
        end_margin: range_m - fade_m..range_m,
        use_aabb: false,
    }
}

/// Whether a boat is out on the water.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Rig {
    /// Its sails are taken in, not drawn, and nobody rows it.
    Furled,
    /// Its sails are set, and one of those who may work it is aboard, by this seed.
    Set(u64),
}

/// A boat of vessel `index` without its wake: its body parts and its sails at their mast feet
/// (hidden until posed).
fn spawn_hull(commands: &mut Commands, assets: &ShipAssets, index: usize, rig: Rig) -> Entity {
    let furled = rig == Rig::Furled;
    let layer = RenderLayers::layer(TERRAIN_LAYER);
    let kit = assets.get(index);
    let range = range_to(kit.map_or(SHIP_RANGE_M, |k| k.range_m));
    commands
        .spawn((Transform::default(), Visibility::Hidden))
        .with_children(|b| {
            let part = |mesh: &Handle<Mesh>, material: &Handle<StandardMaterial>, t: Transform| {
                (
                    Mesh3d(mesh.clone()),
                    MeshMaterial3d(material.clone()),
                    t,
                    Visibility::Inherited,
                    layer.clone(),
                    range.clone(),
                )
            };
            if !furled {
                let v = &shipped_vessels()[index];
                let size = match fleet::is_craft(&v.type_id) {
                    true if v.hull.length_m < 40.0 => 0.16,
                    true => 0.4,
                    false => 1.0,
                };
                let way = 1.0;
                for (stack, &mouth) in kit.iter().flat_map(|k| &k.exhaust).enumerate() {
                    for i in 0..5 {
                        let phase = f64::from(i) / 5. + stack as f64 * 0.13;
                        b.spawn((
                            Smoke {
                                mouth,
                                phase,
                                size,
                                way,
                            },
                            part(
                                &assets.puff,
                                &assets.smoke,
                                Transform::from_translation(mouth),
                            ),
                            NotShadowCaster,
                        ));
                    }
                }
            }
            for (mesh, material) in kit.iter().flat_map(|k| &k.body) {
                b.spawn(part(mesh, material, Transform::IDENTITY));
            }
            for (mesh, material, pins) in kit.iter().flat_map(|k| &k.oars) {
                for &(thole, side) in pins {
                    let stroke = ShipStroke::Oar { thole, side };
                    b.spawn((
                        stroke,
                        part(mesh, material, stroke.pose(0.0)),
                        NotShadowCaster,
                    ));
                }
            }
            for (mesh, material, axles) in kit.iter().flat_map(|k| &k.wheels) {
                for &axle in axles {
                    let stroke = ShipStroke::Wheel { axle };
                    b.spawn((stroke, part(mesh, material, stroke.pose(0.0))));
                }
            }
            for (mesh, material, foot) in kit.iter().flat_map(|k| &k.scope) {
                let stroke = ShipStroke::Scope { foot: *foot };
                b.spawn((stroke, part(mesh, material, stroke.pose(0.0))));
            }
            if let Rig::Set(who) = rig {
                for kit in kit.iter() {
                    let shown = range_to(company::COMPANY_RANGE_M.min(range.end_margin.end));
                    for (berth, who) in kit.company.aboard(who) {
                        let seat = kit.company.berths[berth];
                        b.spawn((
                            company::Taken {
                                berth,
                                who,
                                vessel: index,
                            },
                            Transform::from_translation(seat.at)
                                .with_rotation(Quat::from_rotation_y(seat.yaw)),
                            Visibility::Inherited,
                            layer.clone(),
                            shown.clone(),
                        ));
                    }
                }
                let crew = kit.iter().flat_map(|k| &k.crew).enumerate();
                let shown = range_to(CREW_RANGE_M.min(range.end_margin.end));
                for (limb, one) in crew {
                    for stroke in one.motions.iter().copied().map(ShipStroke::Crew) {
                        let at = stroke.pose(0.0);
                        let place = (
                            stroke,
                            at,
                            Visibility::Inherited,
                            layer.clone(),
                            shown.clone(),
                        );
                        let mut one_of = b.spawn(place);
                        match &one.what {
                            CrewPart::Oar(mesh, paint) => {
                                one_of.insert((Mesh3d(mesh.clone()), MeshMaterial3d(paint.clone())))
                            }
                            CrewPart::Body(_) => {
                                let vessel = index;
                                one_of.insert((crew::Aboard { vessel, limb, who }, daylit()))
                            }
                        };
                    }
                }
            }
            for below in kit.iter().flat_map(|k| &k.below) {
                let under = |mesh: &Handle<Mesh>, t: Transform| {
                    (
                        UnderwaterOnly,
                        Mesh3d(mesh.clone()),
                        MeshMaterial3d(below.paint.clone()),
                        t,
                        Visibility::Hidden,
                        layer.clone(),
                        NotShadowCaster,
                    )
                };
                b.spawn((
                    Name::new("HullBelow"),
                    under(&below.hull, Transform::IDENTITY),
                ));
                if let Some((mesh, places)) = &below.screw {
                    for &shaft in places {
                        let stroke = ShipStroke::Screw { shaft };
                        b.spawn((stroke, under(mesh, stroke.pose(0.0))));
                    }
                }
            }
            for (mesh, material, foot) in kit.iter().flat_map(|k| &k.sails) {
                let vis = if furled {
                    Visibility::Hidden
                } else {
                    Visibility::Inherited
                };
                b.spawn((
                    ShipSail,
                    Mesh3d(mesh.clone()),
                    MeshMaterial3d(material.clone()),
                    Transform::from_translation(*foot),
                    vis,
                    layer.clone(),
                    range.clone(),
                    MeshTag::new((index as u32).wrapping_mul(2_654_435_761) >> 16),
                    NotShadowCaster,
                ));
            }
        })
        .id()
}

/// Where slot `ship` floats on `path` in `grid` at `elapsed_s` (module docs).
pub fn boat_pose(
    grid: &RegionGrid,
    path: &DrawnPath,
    v: &Vessel,
    ship: &Ship,
    elapsed_s: f64,
) -> BoatPose {
    let t = travel(path.length_m(), ship.phase_m, elapsed_s, v.speed_mps);
    let (p, ahead) = path.at(t.along_m);
    let heading = if t.downstream { ahead } else { -ahead };
    // Opposing ships keep to starboard on deep sea lanes. Ease into
    // the common turnaround at each end and stay on the validated track
    // where a shallow shelf prevents the offset.
    let mut p = p;
    if matches!(v.water, Water::SeaLane { .. }) {
        let end = t.along_m.min(path.length_m() - t.along_m);
        let side = DVec2::new(-heading.y, heading.x);
        let candidate = p + side * (end * 0.25).min(ice::PASS_M);
        if [-0.5, 0., 0.5].into_iter().all(|k| {
            let at = candidate + heading * (k * v.hull.length_m);
            standing_depth_at(grid, at).is_some_and(|d| d >= v.hull.draft_m + SHOAL_MARGIN_M)
        }) {
            p = candidate;
        }
    }
    let level_m = blended_water(grid, p.x, p.y).level_m;
    let s = sway(elapsed_s, ship.seed);
    // Under the waves a hull hardly rocks.
    let rocks = if submarine::is_submarine(&v.type_id) {
        submarine::SWAY_SHARE
    } else {
        1.0
    };
    BoatPose {
        at_m: DVec3::new(p.x, f64::from(level_m) + rocks * s.heave_m, p.y),
        level_m,
        heading,
        roll: (rocks * s.roll) as f32,
        pitch: (rocks * s.pitch) as f32,
        sail: s.sail as f32,
    }
}

/// The boats' roots: their slot, their parts and their pose.
type BoatQuery<'w, 's> = Query<
    'w,
    's,
    (
        &'static Ship,
        &'static Children,
        &'static mut Transform,
        &'static mut Visibility,
    ),
    Without<ShipSail>,
>;
/// The wakes: every posed entity that is neither a boat nor a sail.
type StrokeQuery<'w, 's> = Query<
    'w,
    's,
    (&'static ShipStroke, &'static mut Transform),
    (Without<Ship>, Without<ShipSail>),
>;

type WakeQuery<'w, 's> = Query<
    'w,
    's,
    (&'static mut Transform, &'static mut Visibility),
    (Without<Ship>, Without<ShipSail>, Without<ShipStroke>),
>;

/// How high (m) the swell raises the drawn sea near a boat at `pose`, by the region-local place,
/// seen from the render-space `camera`. Nothing from under the water, whose surface is drawn
/// level there (`crate::underwater`): the Turtle hung out of it by half her hull.
fn swell_about(
    grid: &RegionGrid,
    time: &Time<Virtual>,
    origin: &RenderOrigin,
    camera: Option<Vec3>,
    submerged: bool,
    pose: &BoatPose,
) -> impl Fn(DVec2) -> f32 + use<> {
    let over = camera.map_or(0.0, |c| origin.to_local(c).y as f32 - pose.level_m);
    let swell = Swell::new(grid, time.elapsed_secs_wrapped(), over);
    let depth_m = blended_water(grid, pose.at_m.x, pose.at_m.z).thickness_m;
    move |at| {
        if submerged {
            0.0
        } else {
            swell.height_m(at, depth_m)
        }
    }
}

/// The foam and the shape over a submarine follow the swell while the camera is this near (m);
/// farther off the whole of it is a streak.
const RIDE_RANGE_M: f32 = 1_500.0;

/// Lays what the surface shows of the submarines on the swell, which would hide most of a flat
/// one.
fn ride_swell(
    time: Res<Time<Virtual>>,
    ships: Res<Ships>,
    origin: Option<Res<RenderOrigin>>,
    cameras: Query<&GlobalTransform, With<RegionCamera>>,
    boats: Query<&Ship>,
    surfaces: Query<(&Mesh3d, &Transform), With<SeenFromAbove>>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let (Some(grid), Some(camera)) = (ships.grid.as_ref(), cameras.iter().next()) else {
        return;
    };
    let origin = origin.map(|o| *o).unwrap_or_default();
    let camera = camera.translation();
    for ship in &boats {
        let Ok((mesh, at)) = surfaces.get(ship.wake) else {
            continue;
        };
        if at.translation.distance(camera) > RIDE_RANGE_M {
            continue;
        }
        let (Some(shown), Some(mut mesh)) = (ships.shown.get(ship.route), meshes.get_mut(&mesh.0))
        else {
            continue;
        };
        let v = &shipped_vessels()[shown.vessel];
        let pose = boat_pose(grid, &shown.path, v, ship, time.elapsed_secs_f64());
        let swell = swell_about(grid, &time, &origin, Some(camera), false, &pose);
        let starboard = DVec2::new(-pose.heading.y, pose.heading.x);
        submarine::lay_on(&mut mesh, |p| {
            let (ahead, across) = (f64::from(p.x), f64::from(p.y));
            swell(pose.at_m.xz() + pose.heading * ahead + starboard * across)
        });
    }
}

/// Poses every boat for this frame and rewrites [`MovingObstacles`] (module docs).
#[allow(clippy::too_many_arguments)]
pub fn pose_ships(
    time: Res<Time<Virtual>>,
    ships: Res<Ships>,
    origin: Option<Res<RenderOrigin>>,
    fly: FlyEye,
    mut boats: BoatQuery,
    mut sails: Query<&mut Transform, With<ShipSail>>,
    mut strokes: StrokeQuery,
    mut wakes: WakeQuery,
    mut moving: ResMut<MovingObstacles>,
    cameras: Query<&GlobalTransform, With<RegionCamera>>,
    moored: Query<&harbour::Moored>,
    boating: Res<boating::BoatingObstacles>,
    dive: Option<Res<DiveState>>,
) {
    let fly = fly.spot();
    let submerged = dive.is_some_and(|d| d.submerged());
    let Some(grid) = ships.grid.as_ref() else {
        return;
    };
    let origin = origin.map(|o| *o).unwrap_or_default();
    // Last frame's camera (the transforms propagate after this): a few metres off at most,
    // which moves the drop and the pull by far less than a centimetre.
    let camera = cameras.iter().next().map(GlobalTransform::translation);
    let elapsed = time.elapsed_secs_f64();
    let vessels = shipped_vessels();
    let mut obstacles = boating.0.clone();
    for (ship, children, mut transform, mut visibility) in &mut boats {
        let Some(shown) = ships.shown.get(ship.route) else {
            continue;
        };
        let v = &vessels[shown.vessel];
        let mut pose = boat_pose(grid, &shown.path, v, ship, elapsed);
        if submarine::is_awash(&v.type_id) {
            let swell = swell_about(grid, &time, &origin, camera, submerged, &pose);
            pose.at_m.y += f64::from(swell(pose.at_m.xz()));
        }
        let yaw = Quat::from_rotation_y(pose.yaw());
        let at = origin.to_render(pose.at_m);
        let at = camera.map_or(at, |c| dropped(at, c));
        *transform = Transform::from_translation(at).with_rotation(
            yaw * Quat::from_rotation_x(pose.roll) * Quat::from_rotation_z(pose.pitch),
        );
        *visibility = Visibility::Inherited;
        for child in children.iter() {
            if let Ok(mut sail) = sails.get_mut(child) {
                sail.rotation = Quat::from_rotation_y(pose.sail);
            } else if let Ok((stroke, mut t)) = strokes.get_mut(child) {
                // Each boat rows (or turns its wheel) on its own beat.
                *t = stroke.pose(elapsed as f32 + ship.route as f32 * 0.37);
            }
        }
        if let Ok((mut wake, mut wake_visibility)) = wakes.get_mut(ship.wake) {
            let WakeFit {
                astern_m,
                size,
                reach,
            } = wake_fit(v);
            let apex = pose.at_m - DVec3::new(pose.heading.x, 0.0, pose.heading.y) * astern_m;
            let at = DVec3::new(apex.x, f64::from(pose.level_m + WAKE_LIFT_M), apex.z);
            let at = origin.to_render(at);
            let (at, scale) =
                camera.map_or((at, 1.0), |c| wake_placement(dropped(at, c), c, reach));
            *wake = Transform::from_translation(at)
                .with_rotation(yaw)
                .with_scale(Vec3::splat(scale * size));
            *wake_visibility = Visibility::Inherited;
        }
        if let (Some(fly), Some(heights)) = (fly.as_ref(), &kit_heights()[shown.vessel]) {
            let fin = submarine::fin_obstacle(&v.type_id, &v.hull, &pose);
            for o in pose.obstacles(v, heights).into_iter().chain(fin) {
                if o.ground_distance_m(fly.pos_m.xz()) <= OBSTACLE_REACH_M {
                    obstacles.push(o);
                }
            }
        }
    }
    if let Some(fly) = fly.as_ref() {
        for m in &moored {
            let Some(heights) = &kit_heights()[m.vessel] else {
                continue;
            };
            let pose = harbour::moored_pose(grid, m, elapsed);
            for o in pose.obstacles(&vessels[m.vessel], heights) {
                if o.ground_distance_m(fly.pos_m.xz()) <= OBSTACLE_REACH_M {
                    obstacles.push(o);
                }
            }
        }
    }
    if moving.0 != obstacles {
        moving.0 = obstacles;
    }
}
