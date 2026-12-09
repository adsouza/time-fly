//! Penguin colonies in the region: where each charted colony's penguins gather
//! ([`timefly_core::fauna::colonies`]), the large group the survey always puts there, and the
//! black dots that mark it from altitude.
//!
//! Wildlife exists only within a few hundred metres of the camera and a penguin draws only within
//! about 110 m, so from the air a colony is invisible. Its dots ([`draw`]) are a gizmo of their own
//! group on the terrain's layer: a cluster of small black discs on the ground at the colony, a
//! constant size on screen ([`SPREAD_DEG`], [`DOT_DEG`]), from [`FAR_M`] down to [`NEAR_M`],
//! where the penguins themselves take over.

use super::*;
use timefly_core::fauna::colonies::colony_spots;
use timefly_core::fauna::modern::Animal;
use timefly_core::region::grid::RegionGrid;

/// The colonies' spots in the current region (region-local m), worked out once per region.
#[derive(Resource, Default)]
pub(crate) struct Colonies {
    grid: Option<std::sync::Arc<RegionGrid>>,
    pub spots: Vec<DVec3>,
}

impl Colonies {
    /// The spot of a colony inside the square `half` metres either side of `centre`, if any.
    pub fn in_tile(&self, centre: DVec2, half: f64) -> Option<DVec3> {
        self.spots
            .iter()
            .copied()
            .find(|s| (s.xz() - centre).abs().max_element() <= half)
    }
}

/// Finds the region's colony spots when the region changes.
pub(super) fn update(view: Option<Res<PlantView>>, mut colonies: ResMut<Colonies>) {
    let Some(view) = view else {
        return;
    };
    if colonies
        .grid
        .as_ref()
        .is_some_and(|g| std::sync::Arc::ptr_eq(g, &view.grid))
    {
        return;
    }
    let top = modern::shore_top_m(Animal::Penguin);
    colonies.spots = colony_spots(&view.grid, &view.settings, top)
        .map(|(_, p)| p)
        .collect();
    colonies.grid = Some(view.grid.clone());
}

/// Where a colony's groups stand around its spot (m east, m south), each with its companions.
pub(super) const GROUPS: [(f64, f64); 4] = [(0., 0.), (9., 3.), (-7., 6.), (2., -9.)];

/// The colony's dots, from this far away (m)...
pub const FAR_M: f64 = 60_000.0;
/// ...to this near, where the penguins draw themselves (m).
pub const NEAR_M: f64 = 140.0;
/// The cluster's radius as seen from the eye (degrees), so it keeps its size on screen...
pub const SPREAD_DEG: f64 = 0.7;
/// ...and each dot's (degrees), drawn as a gizmo circle [`DOT_WIDTH_PX`] wide.
pub const DOT_DEG: f64 = 0.05;
pub const DOT_WIDTH_PX: f32 = 4.0;
/// The dots draw this far toward the eye in depth, as the landing mark does, so far terrain
/// drawn coarser than the finest LOD doesn't hide them.
const DOT_DEPTH_BIAS: f32 = -0.05;
/// The dots' places in the cluster (unit disc), loosely clumped like birds on the ice.
const DOTS: [[f64; 2]; 18] = [
    [0.0, 0.0],
    [0.32, 0.12],
    [-0.28, 0.2],
    [0.1, -0.34],
    [-0.12, -0.18],
    [0.55, -0.1],
    [-0.5, -0.3],
    [0.22, 0.48],
    [-0.36, 0.56],
    [0.7, 0.32],
    [-0.74, 0.08],
    [0.44, -0.52],
    [-0.08, 0.82],
    [0.02, -0.7],
    [0.86, -0.36],
    [-0.62, -0.66],
    [0.6, 0.7],
    [-0.9, 0.4],
];
const DOT_COLOR: Srgba = Srgba::new(0.02, 0.02, 0.03, 0.95);

/// The colony dots' own gizmo group, so their line settings and layer touch no other gizmos.
#[derive(Default, Reflect, GizmoConfigGroup)]
pub struct ColonyGizmos;

/// Draws the colonies' dots; needs the gizmo plugin, so headless apps leave it out.
pub struct ColonyMarkPlugin;
impl Plugin for ColonyMarkPlugin {
    fn build(&self, app: &mut App) {
        let mut config = GizmoConfig {
            render_layers: RenderLayers::layer(TERRAIN_LAYER),
            depth_bias: DOT_DEPTH_BIAS,
            ..default()
        };
        config.line.width = DOT_WIDTH_PX;
        app.insert_gizmo_config(ColonyGizmos, config);
        app.add_systems(PostUpdate, draw.after(RenderOriginSystems));
    }
}

/// A colony's dots seen from `eye` (region-local m): each dot's centre (region-local m) and
/// radius (m). None nearer than [`NEAR_M`] or farther than [`FAR_M`].
pub fn dots(spot: DVec3, eye: DVec3, ground: impl Fn(f64, f64) -> f64) -> Vec<(DVec3, f64)> {
    let d = eye.distance(spot);
    if !(NEAR_M..=FAR_M).contains(&d) {
        return Vec::new();
    }
    // Never smaller than a real colony's few tens of metres.
    let spread = (d * SPREAD_DEG.to_radians().tan()).max(25.0);
    let radius = d * DOT_DEG.to_radians().tan();
    DOTS.iter()
        .map(|&[u, v]| {
            let (x, z) = (spot.x + u * spread, spot.z + v * spread);
            let lift = 0.05 * spread + radius;
            (DVec3::new(x, ground(x, z) + lift, z), radius)
        })
        .collect()
}

/// Draws every colony's dots for the region camera.
fn draw(
    colonies: Res<Colonies>,
    view: Option<Res<PlantView>>,
    origin: Res<RenderOrigin>,
    mut gizmos: Gizmos<ColonyGizmos>,
) {
    let Some(view) = view else {
        return;
    };
    if colonies.spots.is_empty() {
        return;
    }
    let eye = view.camera_local_m;
    let ground = |x: f64, z: f64| f64::from(drawn_ground_m(&view.grid, &view.settings, x, z, 0));
    let eye_render = origin.to_render(eye);
    for &spot in &colonies.spots {
        for (centre, radius) in dots(spot, eye, ground) {
            let at = origin.to_render(centre);
            let facing = Quat::from_rotation_arc(Vec3::Z, (eye_render - at).normalize_or(Vec3::Y));
            gizmos
                .circle(Isometry3d::new(at, facing), radius as f32, DOT_COLOR)
                .resolution(8);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dots_keep_their_size_on_screen_and_give_way_to_the_birds() {
        let spot = DVec3::new(100., 20., -50.);
        let flat = |_: f64, _: f64| 20.;
        assert!(dots(spot, spot + DVec3::Y * 100., flat).is_empty());
        assert!(dots(spot, spot + DVec3::Y * 70_000., flat).is_empty());
        let near = dots(spot, spot + DVec3::new(0., 2_000., 0.), flat);
        let far = dots(spot, spot + DVec3::new(0., 20_000., 0.), flat);
        assert_eq!(near.len(), DOTS.len());
        // Ten times as far, ten times as big: the same size on screen.
        let ratio = far[0].1 / near[0].1;
        assert!((ratio - 10.).abs() < 1e-6, "{ratio}");
        // The cluster stays round the spot and above the ground.
        for (p, r) in &far {
            assert!(p.y > 20. + r);
            assert!((p.xz() - spot.xz()).length() <= 20_000. * SPREAD_DEG.to_radians().tan() + 1.);
        }
    }

    #[test]
    fn a_colony_spot_belongs_to_one_tile() {
        let colonies = Colonies {
            grid: None,
            spots: vec![DVec3::new(30., 1., 70.)],
        };
        assert!(colonies.in_tile(DVec2::new(0., 60.), 32.).is_some());
        assert!(colonies.in_tile(DVec2::new(64., 60.), 32.).is_none());
    }
}
