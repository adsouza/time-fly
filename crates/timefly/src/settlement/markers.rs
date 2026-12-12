//! Date-specific settlement centres, batched into one mesh in the active world's coordinates.

mod spacing;

use crate::globe::GlobeCamera;
use spacing::{GlobeDots, GlobeView};
use std::sync::{Arc, Weak};

use bevy::asset::{RenderAssetUsages, uuid_handle};
use bevy::camera::visibility::{NoFrustumCulling, RenderLayers};
use bevy::mesh::PrimitiveTopology;
use bevy::prelude::*;
use bevy::render::render_resource::AsBindGroup;
use bevy::shader::ShaderRef;
use timefly_core::deep_time::YearsBp;
use timefly_core::geo::{EARTH_RADIUS_KM, geo_to_render};
use timefly_core::region::grid::RegionGrid;
use timefly_core::settlement::documented::historical_centres;
use timefly_core::terrain::blended_surface_m;

use crate::application::position::{FlyPlace, ShotWorld};
use crate::cloud::CloudDensity;
use crate::creature::FLY_LAYER;
use crate::fly_camera::{FlyState, flight_surface_m};
use crate::render_origin::RenderOrigin;
use crate::terrain::TerrainScene;
use crate::terrain::view::view_ranges;

const SHADER: Handle<Shader> = uuid_handle!("bb686f8f-4214-4432-b637-56442b4acdf4");
const LAST_YEAR_EXCLUSIVE: i32 = 1820;

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
struct MarkerMaterial {
    /// Globe pixel scale or regional radius at 720p, opacity, Earth radius, regional fog end.
    #[uniform(0)]
    style: Vec4,
}

impl Material for MarkerMaterial {
    fn vertex_shader() -> ShaderRef {
        SHADER.into()
    }
    fn fragment_shader() -> ShaderRef {
        SHADER.into()
    }
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
}

pub(super) struct SettlementMarkersPlugin;

impl Plugin for SettlementMarkersPlugin {
    fn build(&self, app: &mut App) {
        app.world_mut()
            .resource_mut::<Assets<Shader>>()
            .insert(
                SHADER.id(),
                Shader::from_wesl(
                    include_str!("../../assets/shaders/settlement_markers.wesl"),
                    "embedded://timefly/settlement_markers.wesl",
                ),
            )
            .expect("fixed shader handle");
        app.add_plugins(MaterialPlugin::<MarkerMaterial>::default())
            .add_systems(Startup, spawn)
            .add_systems(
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
}

fn spawn(mut commands: Commands, mut materials: ResMut<Assets<MarkerMaterial>>) {
    commands.spawn((
        Name::new("Historical settlement markers"),
        MarkerBatch::default(),
        Mesh3d::default(),
        MeshMaterial3d(materials.add(MarkerMaterial { style: Vec4::ZERO })),
        Visibility::Hidden,
        NoFrustumCulling,
        RenderLayers::layer(FLY_LAYER),
    ));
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

fn regional_centres(age: YearsBp, grid: &RegionGrid) -> Vec<Vec3> {
    let frame = grid.spec.frame().basis();
    let mut points: Vec<_> = historical_centres(age)
        .filter_map(|site| {
            let (x, z) = frame.dir_to_local(geo_to_render(site))?;
            (x.abs().max(z.abs()) <= grid.apron.size_m * 0.5)
                .then(|| Vec3::new(x as f32, blended_surface_m(grid, x, z), z as f32))
        })
        .collect();
    // Overlapping catalogues can attest the same centre. Draw it at normal opacity.
    points.sort_unstable_by(|a, b| {
        a.x.total_cmp(&b.x)
            .then(a.y.total_cmp(&b.y))
            .then(a.z.total_cmp(&b.z))
    });
    points.dedup();
    points
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct MarkerDot {
    centre: Vec3,
    globe_diameter_px: f32,
}

impl MarkerDot {
    fn single(centre: Vec3) -> Self {
        Self {
            centre,
            globe_diameter_px: 1.,
        }
    }

    fn group(centre: Vec3) -> Self {
        Self {
            centre,
            globe_diameter_px: 4.,
        }
    }
}

fn marker_mesh(dots: &[MarkerDot]) -> Mesh {
    // Three co-located vertices. UV_0 carries the billboard corner index and globe diameter.
    let positions: Vec<_> = dots
        .iter()
        .flat_map(|dot| [dot.centre.to_array(); 3])
        .collect();
    let corners: Vec<_> = dots
        .iter()
        .flat_map(|dot| [0., 1., 2.].map(|corner| [corner, dot.globe_diameter_px]))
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
    fly: Res<FlyState>,
    origin: Res<RenderOrigin>,
    cloud: Res<CloudDensity>,
    cameras: Query<(&Camera, &Transform), GlobeCameraFilter>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<MarkerMaterial>>,
    batch: Single<(
        &mut MarkerBatch,
        &mut Mesh3d,
        &MeshMaterial3d<MarkerMaterial>,
        &mut Transform,
        &mut Visibility,
    )>,
) {
    let (mut batch, mut mesh, material, mut transform, mut visibility) = batch.into_inner();
    let Some(place) = place
        .0
        .filter(|p| YearsBp(p.era_years) > YearsBp::of_year(LAST_YEAR_EXCLUSIVE))
    else {
        visibility.set_if_neq(Visibility::Hidden);
        return;
    };
    let age = YearsBp(place.era_years);
    let (grid, mut style, translation) = match place.world {
        ShotWorld::Globe => (
            None,
            Vec4::new(1., 0.9, EARTH_RADIUS_KM as f32, 0.),
            Vec3::ZERO,
        ),
        ShotWorld::Region => {
            let Some(scene) = scene.as_deref() else {
                visibility.set_if_neq(Visibility::Hidden);
                return;
            };
            let foot = flight_surface_m(&scene.grid, &scene.settings, fly.pos_m.x, fly.pos_m.z);
            (
                Some(&scene.grid),
                region_style(fly.pos_m.y - foot, fly.pos_m.y as f32),
                origin.to_render(bevy::math::DVec3::ZERO),
            )
        }
    };
    style.y *= 1. - cloud.0;
    if style.y <= 1. / 255. {
        visibility.set_if_neq(Visibility::Hidden);
        return;
    }

    let grid_key = grid.map(Arc::downgrade).unwrap_or_default();
    let changed = batch.age != Some(age) || !batch.grid.ptr_eq(&grid_key);
    let points = if let Some(grid) = grid {
        changed.then(|| {
            regional_centres(age, grid)
                .into_iter()
                .map(MarkerDot::single)
                .collect()
        })
    } else {
        let Some((view, pixel_scale)) = cameras.iter().find_map(|(camera, pose)| {
            Some((
                GlobeView::from_camera(camera, pose)?,
                camera.target_scaling_factor()?,
            ))
        }) else {
            visibility.set_if_neq(Visibility::Hidden);
            return;
        };
        style.x = pixel_scale;
        if changed {
            batch.globe = GlobeDots::at(age);
        }
        batch.globe.select(view)
    };
    if let Some(points) = points {
        batch.has_sites = !points.is_empty();
        if batch.has_sites {
            mesh.0 = meshes.add(marker_mesh(&points));
        }
    }
    if changed {
        batch.age = Some(age);
        batch.grid = grid_key;
    }
    if !batch.has_sites {
        visibility.set_if_neq(Visibility::Hidden);
        return;
    }
    if let Some(mut m) = materials.get_mut(&material.0)
        && m.style != style
    {
        m.style = style;
    }
    transform.set_if_neq(Transform::from_translation(translation));
    visibility.set_if_neq(Visibility::Visible);
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::geo::latlon_to_geo;
    use timefly_core::region::grid::{Field, RegionSpec};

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
        assert!(points.contains(&Vec3::new(x as f32, 100., z as f32)));
        assert!(points.iter().all(|p| p.x.abs().max(p.z.abs()) <= 2_000.));
    }
}
