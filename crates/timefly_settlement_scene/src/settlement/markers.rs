//! Dated settlements and standalone landmarks, one batch for each in the active world.

mod landmarks;
mod spacing;

use crate::scene::GlobeCamera;
use spacing::{GlobeDots, GlobeView};
use std::sync::{Arc, Weak};

use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::{NoFrustumCulling, RenderLayers};
use bevy::mesh::PrimitiveTopology;
use bevy::prelude::*;
use timefly_core::deep_time::{CalendarYear, YearsBp};
use timefly_core::flight::altitudes::{CLOUD_TOP_KM, GLOBE_START_ALTITUDE_KM};
use timefly_core::geo::{EARTH_RADIUS_KM, geo_to_render};
use timefly_core::region::grid::RegionGrid;
use timefly_core::settlement::markers::historical_markers;
use timefly_core::terrain::blended_surface_m;
use timefly_materials::settlement::{MARKER_SHADER as SHADER, MarkerMaterial};

use crate::application::dive::DiveState;
use crate::application::flight::FlyEye;
use crate::application::position::{FlyPlace, ShotWorld};
use crate::cloud::CloudDensity;
use crate::fly_camera::flight_surface_m;
use crate::render_origin::RenderOrigin;
use crate::scene::FLY_LAYER;
use crate::terrain::TerrainScene;
use crate::terrain::view::view_ranges;

const LAST_YEAR_EXCLUSIVE: CalendarYear = CalendarYear(1820);
/// Little castles hide once the fly drops below this height above the ground (m).
const CASTLE_MIN_AGL_M: f64 = 50.0;

pub(super) struct SettlementMarkersPlugin;

impl Plugin for SettlementMarkersPlugin {
    #[tracing::instrument(name = "SettlementMarkersPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        app.world_mut()
            .resource_mut::<Assets<Shader>>()
            .insert(
                SHADER.id(),
                Shader::from_wesl(
                    include_str!("../../../timefly/assets/shaders/settlement_markers.wesl"),
                    "embedded://timefly/settlement_markers.wesl",
                ),
            )
            .expect("fixed shader handle");
        crate::landmarks::eyes::add_shape_shaders(app);
        timefly_materials::settlement::register_marker_material(app);
        app.add_systems(Startup, spawn).add_systems(
            PostUpdate,
            update
                .after(bevy::camera::CameraUpdateSystems)
                .before(bevy::transform::TransformSystems::Propagate),
        );
    }
}

/// A weak reference notices a regenerated terrain grid without retaining it after departure.
#[derive(Component, Default)]
struct MarkerBatch {
    age: Option<YearsBp>,
    grid: Weak<RegionGrid>,
    has_sites: bool,
    globe: GlobeDots,
    landmarks: bool,
    wall_loaded: bool,
    low_agl: bool,
}

fn spawn(mut commands: Commands, mut materials: ResMut<Assets<MarkerMaterial>>) {
    for (name, landmarks) in [
        ("Historical settlement markers", false),
        ("Landmark markers", true),
    ] {
        commands.spawn((
            Name::new(name),
            MarkerBatch {
                landmarks,
                ..default()
            },
            Mesh3d::default(),
            MeshMaterial3d(materials.add(MarkerMaterial { style: Vec4::ZERO })),
            Visibility::Hidden,
            NoFrustumCulling,
            RenderLayers::layer(FLY_LAYER),
        ));
    }
}

/// Logarithmic descent factor from high orbit (`0.0`) to cloud top (`1.0`).
pub(super) fn globe_descent(altitude_m: f64) -> f32 {
    let km = (altitude_m / 1000.).clamp(CLOUD_TOP_KM, GLOBE_START_ALTITUDE_KM);
    ((GLOBE_START_ALTITUDE_KM / km).ln() / (GLOBE_START_ALTITUDE_KM / CLOUD_TOP_KM).ln()) as f32
}

/// Settlement dot radius at 720p on the globe, growing to match [`region_style`] at cloud top.
fn globe_dot_radius_720(altitude_m: f64) -> f32 {
    0.85 + (2.0 - 0.85) * globe_descent(altitude_m)
}

fn region_style(agl_m: f64, sea_level_m: f32) -> Vec4 {
    // Fully clear at regional cruising height. Give way to the buildings near the ground.
    let t =
        ((agl_m.max(1_500.0) / 1_500.0).ln() / (60_000.0_f64 / 1_500.0).ln()).clamp(0., 1.) as f32;
    let fade = t * t * (3. - 2. * t);
    Vec4::new(
        3.0 - fade,
        0.9 * fade,
        (EARTH_RADIUS_KM * 1000.) as f32,
        view_ranges(sea_level_m).fog_end_m,
    )
}

fn regional_centres(age: YearsBp, grid: &RegionGrid) -> Vec<MarkerDot> {
    let frame = grid.spec.frame().basis();
    let mut points: Vec<_> = historical_markers(age)
        .into_iter()
        .filter_map(|marker| {
            let (x, z) = frame.dir_to_local(geo_to_render(marker.centre))?;
            (x.abs().max(z.abs()) <= grid.apron.size_m * 0.5).then(|| {
                MarkerDot::single(Vec3::new(x as f32, blended_surface_m(grid, x, z), z as f32))
                    .with_accent(marker.detailed)
            })
        })
        .collect();
    // Overlapping catalogues can attest the same centre. Draw it once, keeping its accent.
    points.sort_unstable_by(|a, b| {
        a.centre
            .x
            .total_cmp(&b.centre.x)
            .then(a.centre.y.total_cmp(&b.centre.y))
            .then(a.centre.z.total_cmp(&b.centre.z))
            .then(b.glyph.cmp(&a.glyph))
    });
    points.dedup_by(|a, b| a.centre == b.centre);
    points
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct MarkerDot {
    centre: Vec3,
    /// Settlement diameter on the globe, or the distance at which a regional star or square
    /// disappears.
    size: f32,
    glyph: Glyph,
}

/// How a batch draws a mark.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
enum Glyph {
    /// A settlement's red dot, or a landmark's star.
    #[default]
    Plain,
    /// The batch's second look: a high-fidelity historic city's red dot radiates yellow
    /// spikes, and rock art takes a blue square in place of the landmark star.
    Accent,
    /// The black spade of a mine (`spade.wesl`).
    Spade,
    /// The tiny ship of a famous wreck on the bed (`ship.wesl`; owner's request, 2026-12-24).
    Ship,
    /// The tiny statue of sculpture on the bed (`statue.wesl`).
    Statue,
    /// The tiny rowing boat of a boating place (`rowboat.wesl`; owner's request, 2026-12-28).
    Rowboat,
    /// The blue drop of a great waterfall (`droplet.wesl`; owner's request, 2026-12-29).
    Droplet,
    /// The little castle of a castle, a fort or a citadel (`castle.wesl`; owner's request,
    /// 2026-12-29).
    Castle,
}

impl MarkerDot {
    fn single(centre: Vec3) -> Self {
        Self {
            centre,
            size: 1.,
            glyph: Glyph::Plain,
        }
    }

    fn group(centre: Vec3) -> Self {
        Self {
            centre,
            size: 4.,
            glyph: Glyph::Plain,
        }
    }

    fn with_accent(self, accent: bool) -> Self {
        self.with_glyph(if accent { Glyph::Accent } else { Glyph::Plain })
    }

    fn with_glyph(mut self, glyph: Glyph) -> Self {
        self.glyph = glyph;
        self
    }
}

fn marker_mesh(dots: &[MarkerDot]) -> Mesh {
    // Three co-located vertices. UV_0 carries the billboard corner index and signed size
    // (negative marks the accent: a detailed city's yellow-spike halo, or rock art's square).
    // A spade's corners are numbered from 3, a ship's from 6, a statue's from 9 and a rowing
    // boat's from 12, a waterfall's drop's from 15, a castle's from 18.
    let positions: Vec<_> = dots
        .iter()
        .flat_map(|dot| [dot.centre.to_array(); 3])
        .collect();
    let corners: Vec<_> = dots
        .iter()
        .flat_map(|dot| {
            let (first, size) = match dot.glyph {
                Glyph::Plain => (0., dot.size),
                Glyph::Accent => (0., -dot.size),
                Glyph::Spade => (3., dot.size),
                Glyph::Ship => (6., dot.size),
                Glyph::Statue => (9., dot.size),
                Glyph::Rowboat => (12., dot.size),
                Glyph::Droplet => (15., dot.size),
                Glyph::Castle => (18., dot.size),
            };
            [0., 1., 2.].map(|corner| [first + corner, size])
        })
        .collect();
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, corners)
}

// The camera and marker batch both have transforms; the filter keeps their borrows disjoint.
type GlobeCameraFilter = (With<GlobeCamera>, Without<MarkerBatch>);

#[expect(
    clippy::too_many_arguments,
    reason = "active flight view and render assets"
)]
fn update(
    place: Res<FlyPlace>,
    scene: Option<Res<TerrainScene>>,
    fly: FlyEye,
    origin: Res<RenderOrigin>,
    cloud: Res<CloudDensity>,
    dive: Option<Res<DiveState>>,
    cameras: Query<(&Camera, &Transform), GlobeCameraFilter>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<MarkerMaterial>>,
    wall: crate::landmarks::wall_scene::WallData,
    mut batches: Query<(
        &mut MarkerBatch,
        &mut Mesh3d,
        &MeshMaterial3d<MarkerMaterial>,
        &mut Transform,
        &mut Visibility,
    )>,
) {
    let Some(fly) = fly.spot() else {
        return;
    };
    let view = View {
        place: place.0,
        scene: scene.as_deref(),
        eye: fly.pos_m,
        sections: wall.sections(),
        origin: origin.to_render(bevy::math::DVec3::ZERO),
        globe: cameras
            .iter()
            .find_map(|(camera, pose)| GlobeView::from_camera(camera, pose)),
    };
    let under = dive.is_some_and(|d| d.submerged());
    for (mut batch, mut mesh, material, mut transform, mut visibility) in &mut batches {
        // They mark what stands on the land: a nymph under the water sees none of them.
        let Some(draw) = (!under).then(|| batch.plan(&view)).flatten() else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        let mut style = draw.style;
        style.y *= 1. - cloud.0;
        if let Some(points) = draw.points {
            batch.has_sites = !points.is_empty();
            if batch.has_sites {
                mesh.0 = meshes.add(marker_mesh(&points));
            }
        }
        if !batch.has_sites || style.y <= 1. / 255. {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        }
        if let Some(mut m) = materials.get_mut(&material.0)
            && m.style != style
        {
            m.style = style;
        }
        transform.set_if_neq(Transform::from_translation(draw.translation));
        visibility.set_if_neq(Visibility::Visible);
    }
}

/// What the marker batches are drawn for this frame: the place, the region, the fly, the
/// wall, the region's render origin and the globe camera's view.
struct View<'a> {
    place: Option<crate::application::position::Place>,
    scene: Option<&'a TerrainScene>,
    eye: bevy::math::DVec3,
    sections: Option<&'a timefly_core::landmarks::lines::Sections>,
    origin: Vec3,
    globe: Option<GlobeView>,
}

/// How a batch draws this frame: its material style, translation and new dots, if they
/// changed.
struct BatchDraw {
    style: Vec4,
    translation: Vec3,
    points: Option<Vec<MarkerDot>>,
}

impl MarkerBatch {
    /// How this batch draws in `view`, if it shows at all: settlements only before 1820, and
    /// in a region only once its terrain is the place's age.
    fn plan(&mut self, view: &View) -> Option<BatchDraw> {
        let place = view
            .place
            .filter(|p| self.landmarks || YearsBp(p.era_years) > LAST_YEAR_EXCLUSIVE.age())?;
        let age = YearsBp(place.era_years);
        let grid = match place.world {
            ShotWorld::Globe => None,
            ShotWorld::Region => Some(view.scene.filter(|s| s.grid.spec.snapshot == age)?),
        };
        let grid_key = grid.map(|s| Arc::downgrade(&s.grid)).unwrap_or_default();
        let (low_agl, changed) = match grid {
            Some(scene) => {
                let low = self.landmarks && self.below_castle_height(scene, view.eye);
                (
                    low,
                    self.age != Some(age)
                        || !self.grid.ptr_eq(&grid_key)
                        || (self.landmarks
                            && (self.wall_loaded != view.sections.is_some()
                                || self.low_agl != low)),
                )
            }
            None => (
                false,
                self.age != Some(age)
                    || !self.grid.ptr_eq(&grid_key)
                    || (self.landmarks && self.wall_loaded != view.sections.is_some()),
            ),
        };
        let draw = match grid {
            Some(scene) => self.in_region(scene, age, changed, low_agl, view),
            None => self.on_globe(age, place.altitude_m, changed, view)?,
        };
        if changed {
            self.age = Some(age);
            self.grid = grid_key;
            self.wall_loaded = view.sections.is_some();
            self.low_agl = low_agl;
        }
        Some(draw)
    }

    /// Whether the fly is below [`CASTLE_MIN_AGL_M`] above the region's ground.
    fn below_castle_height(&self, scene: &TerrainScene, eye: bevy::math::DVec3) -> bool {
        let foot = flight_surface_m(&scene.grid, &scene.settings, eye.x, eye.z);
        eye.y - foot < CASTLE_MIN_AGL_M
    }

    /// Stars over the region's terrain, fading as the fly descends towards the buildings.
    fn in_region(
        &self,
        scene: &TerrainScene,
        age: YearsBp,
        changed: bool,
        low_agl: bool,
        view: &View,
    ) -> BatchDraw {
        let eye = view.eye;
        let style = if self.landmarks {
            landmarks::region_style(eye.y as f32)
        } else {
            let foot = flight_surface_m(&scene.grid, &scene.settings, eye.x, eye.z);
            region_style(eye.y - foot, eye.y as f32)
        };
        let points = changed.then(|| {
            if self.landmarks {
                landmarks::regional(&scene.grid, view.sections, !low_agl)
            } else {
                regional_centres(age, &scene.grid)
            }
        });
        BatchDraw {
            style,
            translation: view.origin,
            points,
        }
    }

    /// Dots on the globe, spaced apart in the globe camera's view, if there is one.
    fn on_globe(
        &mut self,
        age: YearsBp,
        altitude_m: f64,
        changed: bool,
        view: &View,
    ) -> Option<BatchDraw> {
        let globe = view.globe?;
        if changed {
            self.globe = if self.landmarks {
                landmarks::globe(age, view.sections)
            } else {
                GlobeDots::at(age)
            };
        }
        let scale = if self.landmarks {
            -landmarks::radius_720(altitude_m)
        } else {
            globe_dot_radius_720(altitude_m)
        };
        Some(BatchDraw {
            style: Vec4::new(scale, 0.9, EARTH_RADIUS_KM as f32, 0.),
            translation: Vec3::ZERO,
            points: self.globe.select(globe),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::geo::latlon_to_geo;
    use timefly_core::region::grid::{Field, RegionSpec};

    /// The batches over Kraków in 1795: settlements shown in the region and on the globe,
    /// hidden after 1820.
    #[test]
    fn update_draws_the_batches_for_the_place_and_its_age() {
        use crate::application::position::Place;
        use crate::fly_camera::FlyState;
        use crate::settlement::scene_tests::{region, scene_app};
        use bevy::camera::{ComputedCameraValues, RenderTargetInfo};
        let grid = region(50.06, 19.94, 1795, |_, _| 50.);
        let mut app = scene_app(&grid);
        let place = Place {
            world: ShotWorld::Region,
            lat_deg: 50.06,
            lon_deg: 19.94,
            altitude_m: 60_000.,
            heading_deg: 0.,
            look_pitch_deg: 0.,
            era_years: grid.spec.snapshot.0,
        };
        app.init_asset::<MarkerMaterial>()
            .init_resource::<RenderOrigin>()
            .init_resource::<CloudDensity>()
            .init_resource::<FlyState>()
            .insert_resource(FlyPlace(Some(place)))
            .add_systems(Update, update);
        // The app has already started: spawn the batches directly.
        bevy::ecs::system::RunSystemOnce::run_system_once(app.world_mut(), spawn).unwrap();
        app.world_mut().resource_mut::<FlyState>().pos_m.y = 60_000.;
        let shown = |app: &mut App| {
            let mut shown: Vec<_> = app
                .world_mut()
                .query::<(&MarkerBatch, &Visibility)>()
                .iter(app.world())
                .filter(|(_, v)| **v == Visibility::Visible)
                .map(|(b, _)| b.landmarks)
                .collect();
            shown.sort_unstable();
            shown
        };
        app.update();
        assert!(shown(&mut app).contains(&false), "Kraków in the region");
        app.insert_resource(DiveState {
            dive: timefly_core::flight::dive::Dive::Under { held_s: 0.0 },
            ..default()
        });
        app.update();
        assert!(shown(&mut app).is_empty(), "none from under the Vistula");
        app.insert_resource(DiveState::default());
        // On the globe, seen from 8,000 km over Kraków.
        let eye = geo_to_render(latlon_to_geo(50.06, 19.94)).0.as_vec3()
            * (EARTH_RADIUS_KM as f32 + 8_000.);
        app.world_mut().spawn((
            GlobeCamera,
            Camera {
                computed: ComputedCameraValues {
                    clip_from_view: bevy::camera::CameraProjection::get_clip_from_view(
                        &PerspectiveProjection {
                            fov: 0.9,
                            aspect_ratio: 1.6,
                            near: 1.,
                            ..default()
                        },
                    ),
                    target_info: Some(RenderTargetInfo {
                        physical_size: UVec2::new(1280, 800),
                        scale_factor: 1.,
                    }),
                    ..default()
                },
                ..default()
            },
            Transform::from_translation(eye).looking_at(Vec3::ZERO, Vec3::Y),
        ));
        app.insert_resource(FlyPlace(Some(Place {
            world: ShotWorld::Globe,
            altitude_m: 8_000_000.,
            ..place
        })));
        app.update();
        assert!(
            shown(&mut app).contains(&false),
            "settlement dots on the globe"
        );
        app.insert_resource(FlyPlace(Some(Place {
            world: ShotWorld::Globe,
            altitude_m: 8_000_000.,
            era_years: YearsBp::of_year(1900).0,
            ..place
        })));
        app.update();
        assert!(
            !shown(&mut app).contains(&false),
            "no settlements after 1820"
        );
    }

    #[test]
    fn descent_slightly_enlarges_the_dots_while_fading_them() {
        let high = region_style(230_000., 230_000.);
        let mid = region_style(12_000., 12_000.);
        let low = region_style(1_500., 1_500.);
        assert_eq!(high.xy(), region_style(60_000., 60_000.).xy());
        assert!(high.x < mid.x && mid.x < low.x && low.x <= 1.5 * high.x);
        assert!(high.y > mid.y && mid.y > low.y);
        assert_eq!(low.y, 0.);
        assert_eq!(region_style(0., 0.), low);
    }

    #[test]
    fn globe_markers_match_region_sizes_at_cloud_top() {
        let start = GLOBE_START_ALTITUDE_KM * 1000.;
        let cloud = CLOUD_TOP_KM * 1000.;
        let mid = (start * cloud).sqrt();
        assert_eq!(globe_dot_radius_720(start), 0.85);
        assert!(globe_dot_radius_720(start) < globe_dot_radius_720(mid));
        assert!(globe_dot_radius_720(mid) < globe_dot_radius_720(cloud));
        assert_eq!(
            globe_dot_radius_720(cloud),
            region_style(230_000., 230_000.).x
        );
        assert_eq!(
            landmarks::radius_720(cloud),
            -landmarks::region_style(230_000.).x
        );
    }

    #[test]
    fn dated_ohm_centres_line_up_on_the_globe_and_the_region() {
        // Kraków's mapped footprint changes centre in 1795.
        let old = geo_to_render(latlon_to_geo(50.0593381, 19.937052));
        let new = geo_to_render(latlon_to_geo(50.0601484, 19.9436666));
        let globe_at = |dir: timefly_core::geo::RenderDir| (dir.0 * EARTH_RADIUS_KM).as_vec3();
        let age = YearsBp::of_year(1795);
        let globe = GlobeDots::at(age);
        assert!(globe.candidates().contains(&globe_at(new)));
        assert!(!globe.candidates().contains(&globe_at(old)));
        assert!(
            GlobeDots::at(YearsBp::of_year(1794))
                .candidates()
                .contains(&globe_at(old))
        );

        let field = |size| Field::dry(2, size, vec![100.; 4], vec![[0; 4]; 4]);
        let grid = RegionGrid {
            spec: RegionSpec::new(old, age, 1),
            inner: field(2_000.),
            apron: field(4_000.),
            boulders: Vec::new(),
        };
        let points = regional_centres(age, &grid);
        let (x, z) = grid.spec.frame().dir_to_local(new).unwrap();
        assert!(
            points
                .iter()
                .any(|p| p.centre == Vec3::new(x as f32, 100., z as f32))
        );
        assert!(
            points
                .iter()
                .all(|p| p.centre.x.abs().max(p.centre.z.abs()) <= 2_000.)
        );
    }

    #[test]
    fn suzhou_and_yazd_emit_detailed_regional_dots_and_negative_uv_size() {
        let field = |size| Field::dry(2, size, vec![10.; 4], vec![[0; 4]; 4]);
        let age = YearsBp::of_year(1526);
        for (name, lat, lon) in [("Suzhou", 31.3108, 120.6211), ("Yazd", 31.9005, 54.3685)] {
            let dir = geo_to_render(latlon_to_geo(lat, lon));
            let grid = RegionGrid {
                spec: RegionSpec::new(dir, age, 1),
                inner: field(4_000.),
                apron: field(8_000.),
                boulders: Vec::new(),
            };
            let points = regional_centres(age, &grid);
            let dot = points
                .iter()
                .find(|p| p.centre.x.hypot(p.centre.z) < 500.)
                .unwrap_or_else(|| panic!("{name} dot missing in 1526"));
            assert!(
                dot.glyph == Glyph::Accent,
                "{name} should be detailed in 1526"
            );
        }
        let mesh = marker_mesh(&[
            MarkerDot::single(Vec3::ZERO).with_accent(true),
            MarkerDot::single(Vec3::X),
            MarkerDot::single(Vec3::Y).with_glyph(Glyph::Spade),
            MarkerDot::single(Vec3::Z).with_glyph(Glyph::Ship),
            MarkerDot::single(Vec3::NEG_X).with_glyph(Glyph::Statue),
            MarkerDot::single(Vec3::NEG_Y).with_glyph(Glyph::Rowboat),
            MarkerDot::single(Vec3::NEG_Z).with_glyph(Glyph::Castle),
        ]);
        let Some(bevy::mesh::VertexAttributeValues::Float32x2(uvs)) =
            mesh.attribute(Mesh::ATTRIBUTE_UV_0)
        else {
            panic!("expected Float32x2 UV_0 attribute");
        };
        assert!(uvs[..3].iter().all(|uv| uv[1] == -1.));
        assert!(uvs[3..].iter().all(|uv| uv[1] == 1.));
        let corners: Vec<_> = uvs.iter().map(|uv| uv[0]).collect();
        assert_eq!(
            corners,
            [
                0., 1., 2., 0., 1., 2., 3., 4., 5., 6., 7., 8., 9., 10., 11., 12., 13., 14., 18.,
                19., 20.
            ]
        );
    }
}
