//! Black dots on the ground that mark rare animals from the air: penguin colonies
//! ([`super::colonies`]) and the rare animals on snow, ice and sand ([`super::sightings`]).
//!
//! Wildlife exists only within a few hundred metres of the camera and draws only within about
//! 110 m, so from the air these animals are invisible. Their dots ([`draw`]) are a gizmo of their
//! own group on the terrain's layer: a cluster of small black discs on the ground at the spot, a
//! constant size on screen ([`SPREAD_DEG`], [`DOT_DEG`]), from [`FAR_M`] down to each look's
//! `near_m`, where the animals themselves take over. How many dots a cluster has tells a colony
//! from a herd from a lone animal.

use super::*;

/// How a spot's dots look: how many, the cluster's least radius (m) and how near the dots still
/// draw (m) before the animals themselves show.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    pub dots: usize,
    pub floor_m: f64,
    pub near_m: f64,
}

/// A penguin colony: a crowd, never smaller than a real colony's few tens of metres.
pub const COLONY: Look = Look {
    dots: 18,
    floor_m: 25.0,
    near_m: 140.0,
};

/// Every mark's dots, from this far away (m).
pub const FAR_M: f64 = 60_000.0;
/// The cluster's radius as seen from the eye (degrees), so it keeps its size on screen...
pub const SPREAD_DEG: f64 = 0.7;
/// ...and each dot's (degrees), drawn as a gizmo circle [`DOT_WIDTH_PX`] wide.
pub const DOT_DEG: f64 = 0.05;
pub const DOT_WIDTH_PX: f32 = 4.0;
/// The dots draw this far toward the eye in depth, as the landing mark does, so far terrain
/// drawn coarser than the finest LOD doesn't hide them.
const DOT_DEPTH_BIAS: f32 = -0.05;
/// The dots' places in the cluster (unit disc), loosely clumped like animals on the ice; a look
/// with fewer dots takes the first, nearest the middle.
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

/// The marks' own gizmo group, so their line settings and layer touch no other gizmos.
#[derive(Default, Reflect, GizmoConfigGroup)]
pub struct MarkGizmos;

/// Draws the marks' dots; needs the gizmo plugin, so headless apps leave it out.
pub struct WildlifeMarkPlugin;
impl Plugin for WildlifeMarkPlugin {
    fn build(&self, app: &mut App) {
        let mut config = GizmoConfig {
            render_layers: RenderLayers::layer(TERRAIN_LAYER),
            depth_bias: DOT_DEPTH_BIAS,
            ..default()
        };
        config.line.width = DOT_WIDTH_PX;
        app.insert_gizmo_config(MarkGizmos, config);
        app.add_systems(PostUpdate, draw.after(RenderOriginSystems));
    }
}

/// A spot's dots seen from `eye` (region-local m): each dot's centre (region-local m) and radius
/// (m). None nearer than the look's `near_m` or farther than [`FAR_M`].
pub fn dots(
    spot: DVec3,
    eye: DVec3,
    look: Look,
    ground: impl Fn(f64, f64) -> f64,
) -> Vec<(DVec3, f64)> {
    let d = eye.distance(spot);
    if !(look.near_m..=FAR_M).contains(&d) {
        return Vec::new();
    }
    let spread = (d * SPREAD_DEG.to_radians().tan()).max(look.floor_m);
    let radius = d * DOT_DEG.to_radians().tan();
    DOTS.iter()
        .take(look.dots)
        .map(|&[u, v]| {
            let (x, z) = (spot.x + u * spread, spot.z + v * spread);
            let lift = 0.05 * spread + radius;
            (DVec3::new(x, ground(x, z) + lift, z), radius)
        })
        .collect()
}

/// Draws every colony's and rare animal's dots for the region camera.
fn draw(
    colonies: Res<colonies::Colonies>,
    sightings: Res<sightings::Sightings>,
    view: Option<Res<PlantView>>,
    origin: Res<RenderOrigin>,
    mut gizmos: Gizmos<MarkGizmos>,
) {
    let Some(view) = view else {
        return;
    };
    let eye = view.camera_local_m;
    let ground = |x: f64, z: f64| f64::from(drawn_ground_m(&view.grid, &view.settings, x, z, 0));
    let eye_render = origin.to_render(eye);
    let marks = (colonies.spots.iter().map(|&s| (s, COLONY)))
        .chain(sightings.all().map(|s| (s.at, sightings::look(s.sight))));
    for (spot, look) in marks {
        for (centre, radius) in dots(spot, eye, look, ground) {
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
    fn dots_keep_their_size_on_screen_and_give_way_to_the_animals() {
        let spot = DVec3::new(100., 20., -50.);
        let flat = |_: f64, _: f64| 20.;
        assert!(dots(spot, spot + DVec3::Y * 100., COLONY, flat).is_empty());
        assert!(dots(spot, spot + DVec3::Y * 70_000., COLONY, flat).is_empty());
        let near = dots(spot, spot + DVec3::new(0., 2_000., 0.), COLONY, flat);
        let far = dots(spot, spot + DVec3::new(0., 20_000., 0.), COLONY, flat);
        assert_eq!(near.len(), DOTS.len());
        // Ten times as far, ten times as big: the same size on screen.
        let ratio = far[0].1 / near[0].1;
        assert!((ratio - 10.).abs() < 1e-6, "{ratio}");
        // The cluster stays round the spot and above the ground.
        for (p, r) in &far {
            assert!(p.y > 20. + r);
            assert!((p.xz() - spot.xz()).length() <= 20_000. * SPREAD_DEG.to_radians().tan() + 1.);
        }
        // A lone animal is one dot, still there as close as it is too small to see.
        let lone = Look {
            dots: 1,
            floor_m: 0.,
            near_m: 6.,
        };
        let one = dots(spot, spot + DVec3::new(0., 0., 10.), lone, flat);
        assert_eq!(one.len(), 1);
        assert_eq!(one[0].0.xz(), spot.xz());
    }
}
