//! What flight and navigation need from presentation and what they ask it
//! to show. The active region can change before the drawn region does.
use std::sync::Arc;

use bevy::math::{DVec2, DVec3};
use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use timefly_core::flight::bed::BedGround;
use timefly_core::flight::obstacles::Obstacle;
use timefly_core::flight::underground::Cavity;
use timefly_core::flight::years_here::YearsHere;
use timefly_core::landmarks::canals::Piece;
use timefly_core::landmarks::channels::Channels;
use timefly_core::region::grid::RegionGrid;
use timefly_core::terrain::LodSettings;

use super::position::ShotWorld;

#[derive(Resource)]
pub struct DrawnRegion {
    pub grid: Arc<RegionGrid>,
    pub camera: Entity,
    pub settings: LodSettings,
    pub holds_cloud: bool,
}

/// The camera on screen, in its world's frame (globe: km from the centre, render frame;
/// region: local metres, not the render space it is drawn in, `crate::render_origin`): the eye, a target one unit ahead along the view, the up vector and
/// the rotation itself (`[x, y, z, w]`), so a repro restores it exactly.
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CameraShot {
    pub eye: [f64; 3],
    pub target: [f64; 3],
    pub up: [f64; 3],
    pub rotation: [f64; 4],
}

/// The camera held at a shot's pose until the player's first input (keys other than
/// `session::snapshot::SHOT_KEY` and `MODIFIER_KEYS`, a mouse button or the scroll wheel).
#[derive(Resource, Copy, Clone, Debug, PartialEq)]
pub struct HeldCamera {
    pub world: ShotWorld,
    pub camera: CameraShot,
}

/// None while the tiles are settling. An absent resource means no plants.
#[derive(Resource, Default)]
pub struct PlantReadiness(pub Option<Arc<RegionGrid>>);

impl PlantReadiness {
    pub fn ready_for(&self, grid: &Arc<RegionGrid>) -> bool {
        self.0.as_ref().is_some_and(|g| Arc::ptr_eq(g, grid))
    }
}

/// The trunks, boulders, buildings and hulls near the fly, nearest first.
#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub struct NearObstacles(pub Vec<Obstacle>);

/// The corals and trunks on the bed that are near the nymph.
#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub struct BedObstacles(pub Vec<Obstacle>);

/// The lit rooms of the landmarks near the fly, as boxes to just inside their walls: where it is
/// indoors ([`crate::fly_camera`]), though a dome or a vault over it may have no boxes of its own.
#[derive(Resource, Default)]
pub struct LandmarkRooms(pub Vec<Obstacle>);

/// The rooms under the region's ground, and in its houses, that the fly may enter, each kind
/// written by what draws it.
#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub struct Underground {
    /// The landmarks' mines, published with their boxes.
    pub mines: Cavity,
    /// The subway stations near the fly.
    pub stations: Cavity,
    /// The subway car it is in, which may be over the street as well.
    pub car: Cavity,
    /// That car is in a tunnel between two stations. There is nothing to see but the tunnel,
    /// though its way is made up and may cross other rooms, or dip out of a slope.
    pub dark: bool,
    /// The rooms of the homes that stand open near the fly. They are over the ground, but as in
    /// a mine their floors are not the terrain's; the street outside is still near, so
    /// [`Self::holds`] leaves them out.
    pub homes: Cavity,
}

impl Underground {
    /// [`Cavity::floor_from`] for a system whose region may have no landmarks.
    pub fn floor_from<'a>(
        this: Option<&'a Self>,
        from: DVec3,
        surface: impl Fn(f64, f64) -> f64 + 'a,
    ) -> impl Fn(f64, f64) -> f64 + 'a {
        static SOLID: Cavity = Cavity(Vec::new());
        let hollow = this.map_or(&SOLID, |u| {
            if u.car.contains(from) {
                &u.car
            } else if Self::at_home(this, from) {
                &u.homes
            } else if u.stations.contains(from) {
                &u.stations
            } else {
                &u.mines
            }
        });
        hollow.floor_from(from, surface)
    }

    /// Whether the fly at `p` is in one of them.
    pub fn holds(this: Option<&Self>, p: DVec3) -> bool {
        this.is_some_and(|u| {
            [&u.mines, &u.stations, &u.car]
                .iter()
                .any(|c| c.contains(p))
        })
    }

    /// Whether the fly at `p` is in someone's home: over its floor, not in the open under a
    /// house on stilts.
    pub fn at_home(this: Option<&Self>, p: DVec3) -> bool {
        let mut rooms = this.into_iter().flat_map(|u| &u.homes.0);
        rooms.any(|r| p.y >= r.ends[0].y - 0.05 && r.contains(p))
    }
}

/// The sea ice drawn round the fly, each floe's middle (region-local, m) and radius (m): the
/// nymph never goes under it.
#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub struct IceFloes(pub Vec<(DVec2, f64)>);

/// The region's canals as they stand at its year.
#[derive(Resource, Clone, Debug, Default)]
pub struct Canals {
    /// Those the nymph can dive into though the terrain only paints them.
    pub channels: Channels,
    /// All of them: which one the nymph is in tells how far back it can go in it.
    pub pieces: Vec<Piece>,
}

/// Which years the player can go to from where the fly is: all of them, but for a nymph in a
/// river, a lake or a canal.
#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub struct OpenYears(pub YearsHere);

/// What the bed is made of round the nymph; `None` in the air.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub struct BedHere(pub Option<BedView>);

/// The bed's make-up, and how it is painted.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BedView {
    pub ground: BedGround,
    /// The way the sand's ripples run (radians).
    pub ripples: f32,
    /// How green its stones grow where light reaches (0 to 1).
    pub algae: f32,
}

/// The system that rebuilds [`NearObstacles`]: after navigation has placed the fly, before
/// the fly steps.
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ObstacleSystems;

/// From this density every pixel of the cloud is opaque (its alpha in `cloud.wesl`).
pub const OPAQUE_FROM: f32 = 0.999;

/// The cloud's density this frame, from 0 (clear) to 1 (opaque). Transitions raise it from
/// `Update`; it is cleared in `First`.
#[derive(Resource, Copy, Clone, Debug, Default, PartialEq)]
pub struct CloudDensity(pub f32);

impl CloudDensity {
    /// Raises the density to `density` (clamped to `0..=1`; a non-finite value is ignored): the
    /// frame takes the largest of its sources.
    pub fn raise(&mut self, density: f32) {
        if density.is_finite() {
            let want = density.clamp(0.0, 1.0);
            if want > self.0 {
                self.0 = want;
            }
        }
    }
}

/// Adds [`CloudDensity`] and its clearing at the start of each frame, once (navigation adds it
/// too, so it runs headless without the cloud).
pub fn add_cloud_density(app: &mut App) {
    if !app.world().contains_resource::<CloudDensity>() {
        app.init_resource::<CloudDensity>()
            .add_systems(First, clear_cloud_density);
    }
}

fn clear_cloud_density(mut density: ResMut<CloudDensity>) {
    if density.0 != 0.0 {
        density.0 = 0.0;
    }
}

/// Systems that build, replace and tear down the `TerrainScene`. The sky and the water order
/// themselves after it.
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TerrainSceneSystems;

/// The system that switches between the globe and region cameras (`TerrainSettings::visible`).
/// Whatever writes the fly's pose for the active camera (`crate::fly_camera::FlySystems::Apply`,
/// `crate::globe_flight::GlobeFlightSystems::Apply`) runs after it, so on a swap frame the pose
/// is the newly active world's.
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct RegionViewSystems;

/// What the terrain shows. Tasks 8 and 9 hide the terrain (and give the view back to the globe
/// camera) with `visible = false`.
#[derive(Resource, Copy, Clone, Debug, PartialEq, Eq)]
pub struct TerrainSettings {
    pub visible: bool,
    pub wireframe: bool,
    /// While set, a replaced `ActiveRegion` waits: the scene keeps drawing the grid it has.
    /// Region navigation holds a snapshot change's new region until the fade fully covers the
    /// view, then releases it in the frame it moves the camera, so terrain and camera change
    /// together.
    pub hold_swap: bool,
}

impl Default for TerrainSettings {
    fn default() -> Self {
        TerrainSettings {
            visible: true,
            wireframe: false,
            hold_swap: false,
        }
    }
}

/// The camera that views a region. Spawned with the terrain scene, inactive until the view
/// switches to it.
///
/// Its `Projection` has two writers, each owning one plane: the chase camera
/// (`fly_camera::chase`) sets the near plane from the eye's distance to the fly, and
/// `apply_view_ranges` sets the far plane from the fly's height. Nothing else writes it.
#[derive(Component, Copy, Clone, Debug, Default)]
pub struct RegionCamera;

/// Marks the camera that shows the globe. Globe flight (`crate::globe_flight`) drives it.
///
/// Its `Projection` has one owner: `globe_flight::fit_globe_projection` sets the field of view
/// and the far plane. `crate::globe::GlobeCameraSync` only copies it to the bridge cameras.
#[derive(Component)]
pub struct GlobeCamera;

/// How far the globe is from being interactive, for the loading UI (Task 10) and diagnostics.
#[derive(Resource, Clone, Debug, PartialEq, Default)]
pub enum GlobeRenderStatus {
    /// The globe data is loading or its plate geometry is being built.
    #[default]
    LoadingData,
    /// The plate geometry is ready and the scene is being assembled.
    SettingUpScene,
    /// The scene is staged while the loading UI draws the graphics message.
    WaitingForGraphics,
    /// The scene is ready; GPU assets and pipelines are being prepared.
    PreparingGpu,
    /// The first interactive globe frame has been drawn (at this frame count).
    Interactive { first_frame: u32 },
    /// Loading or rendering failed; the message is for the user.
    Failed(String),
}

/// The relief exaggeration the globe draws with (`GlobeParams.shape.y`): written each frame
/// by globe flight from the fly's altitude (`globe_exaggeration`), applied to the surfaces in
/// [`GlobeExaggerationSync`]. The CPU's own uses of `ELEVATION_EXAGGERATION` (ranking, the
/// recent displacement) are unaffected.
#[derive(Resource, Copy, Clone, Debug, PartialEq)]
pub struct GlobeExaggeration(pub f32);

impl Default for GlobeExaggeration {
    fn default() -> Self {
        GlobeExaggeration(timefly_core::globe::ELEVATION_EXAGGERATION as f32)
    }
}

/// The system that copies [`GlobeExaggeration`] into the globe surfaces' uniforms, after the
/// view for the age is applied (which rebuilds them). Whatever writes it runs before.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct GlobeExaggerationSync;

/// The system that copies the globe camera's `Transform` and projection to the bridge cameras.
/// Anything that moves the globe camera runs before it, so the bridge views never lag a frame.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct GlobeCameraSync;

/// The region camera's vertical field of view.
pub const REGION_FOV_DEG: f32 = 60.0;
/// Near plane (m), but high up, where WebGL's depth needs it farther out (`region_near_m`).
pub const REGION_NEAR_M: f32 = 1.0;

/// A window position (logical pixels) in a view whose logical size differs from the window's:
/// the region camera's while it draws into the scaled image.
pub fn window_to_view(position: Vec2, window_logical: Vec2, view_logical: Vec2) -> Vec2 {
    if window_logical.x <= 0.0 || window_logical.y <= 0.0 {
        return position;
    }
    position * view_logical / window_logical
}
