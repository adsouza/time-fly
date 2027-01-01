//! The stars and the constellations' lines over a region's night, for its date
//! (`timefly_core::heavens::stars`): one mesh of quads, built when the region is and shown only at
//! night (`stars.wesl`).

use std::sync::Arc;

use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::{NoFrustumCulling, RenderLayers};
use bevy::light::NotShadowCaster;
use bevy::math::DMat3;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use timefly_core::heavens::stars::{Sky, Star, sky_at};
use timefly_core::region::grid::RegionGrid;
pub use timefly_materials::stars::{STARS_SHADER, StarMaterial, StarParams};

use super::{Night, NightSystems, sky_turn};
use crate::scene::{REGION_SUN_DIRECTION, TERRAIN_LAYER};
use crate::terrain::{TerrainScene, TerrainSceneSystems};

/// A constellation's lines' light, faint enough to leave the stars the brighter.
const LINE_LIGHT: Vec3 = Vec3::new(0.075, 0.105, 0.17);
/// A line stops this far (radians) short of its stars.
const LINE_GAP: f32 = 0.011;
/// No star shines through the moon or its glare: within this (radians) of its middle.
const MOON_REACH: f32 = 0.035;

/// The current region's stars.
#[derive(Resource, Debug)]
struct RegionStars {
    grid: Arc<RegionGrid>,
    entity: Entity,
    material: Handle<StarMaterial>,
}

pub struct StarsPlugin;

impl Plugin for StarsPlugin {
    #[tracing::instrument(name = "StarsPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        let mut shaders = app.world_mut().resource_mut::<Assets<Shader>>();
        crate::scene::add_daylight_shader(&mut shaders);
        let stars = Shader::from_wesl(
            include_str!("../../../timefly/assets/shaders/stars.wesl"),
            "embedded://timefly/stars.wesl",
        );
        let _ = shaders.insert(STARS_SHADER.id(), stars);
        timefly_materials::stars::register_star_material(app);
        add_star_systems(app);
    }
}

/// The systems without the render plugin and shader, for headless tests.
fn add_star_systems(app: &mut App) {
    app.add_systems(
        Update,
        sync_stars.after(NightSystems).after(TerrainSceneSystems),
    );
}

/// A star's linear colour from its B-V: blue-white through white to orange. Paler than life, as
/// the eye has it at night.
fn star_colour(b_v: f64) -> Vec3 {
    let k = ((b_v as f32 + 0.3) / 1.9).clamp(0.0, 1.0);
    let (blue, white, orange) = (
        Vec3::new(0.62, 0.76, 1.0),
        Vec3::new(1.0, 0.97, 0.92),
        Vec3::new(1.0, 0.66, 0.38),
    );
    if k < 0.45 {
        blue.lerp(white, k / 0.45)
    } else {
        white.lerp(orange, (k - 0.45) / 0.55)
    }
}

/// A star's light and its radius (pixels of a view 1,080 tall). The range from the faintest to
/// Sirius is far wider than a screen's, so both the light and the size carry it.
fn star_light(star: &Star) -> Vec4 {
    let m = star.magnitude as f32;
    let light = (1.15 * 10f32.powf(-0.17 * (m - 1.0))).clamp(0.12, 1.6);
    let radius = 1.9 + 0.62 * (4.0 - m).clamp(0.0, 5.5);
    (star_colour(star.colour) * light).extend(radius)
}

/// The mesh of `sky`, turned into the region's axes by `turn`.
fn stars_mesh(sky: &Sky, turn: DMat3) -> Mesh {
    let (mut at, mut other, mut corner, mut light, mut indices) =
        (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let mut quad = |ends: [Vec3; 2], corners: [[f32; 2]; 4], l: Vec4| {
        let first = at.len() as u32;
        for (k, c) in corners.into_iter().enumerate() {
            let end = k / 2;
            at.push(ends[end].to_array());
            other.push(ends[1 - end].to_array());
            corner.push(c);
            light.push(l.to_array());
        }
        indices.extend([0, 1, 2, 2, 1, 3].map(|i| first + i));
    };
    const CORNERS: [[f32; 2]; 4] = [[-1.0, -1.0], [1.0, -1.0], [-1.0, 1.0], [1.0, 1.0]];
    let dirs: Vec<Vec3> = sky.stars.iter().map(|s| (turn * s.dir).as_vec3()).collect();
    let moon = REGION_SUN_DIRECTION.normalize();
    for [a, b] in &sky.lines {
        let (a, b) = (dirs[usize::from(*a)], dirs[usize::from(*b)]);
        let apart = a.angle_between(b);
        if apart > 3.0 * LINE_GAP {
            let gap = LINE_GAP / apart;
            let ends = [a.lerp(b, gap).normalize(), b.lerp(a, gap).normalize()];
            quad(ends, CORNERS, LINE_LIGHT.extend(0.0));
        }
    }
    for (star, dir) in sky.stars.iter().zip(&dirs) {
        if dir.angle_between(moon) > MOON_REACH {
            quad([*dir; 2], CORNERS, star_light(star));
        }
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, at)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, other)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, corner)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, light)
    .with_inserted_indices(Indices::U32(indices))
}

/// Builds the stars of the region's date once it is night there, and shows them while it is.
fn sync_stars(
    mut commands: Commands,
    night: Res<Night>,
    scene: Option<Res<TerrainScene>>,
    stars: Option<Res<RegionStars>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StarMaterial>>,
    mut visibilities: Query<&mut Visibility>,
) {
    let current = stars
        .as_ref()
        .zip(scene.as_ref())
        .is_some_and(|(stars, scene)| Arc::ptr_eq(&stars.grid, &scene.grid));
    if let Some(stars) = &stars
        && !current
    {
        commands.entity(stars.entity).despawn();
        commands.remove_resource::<RegionStars>();
    }
    let Some(scene) = scene else { return };
    let params = StarParams {
        state: Vec4::new(night.0, 0.0, 0.0, 0.0),
    };
    if current {
        let stars = stars.expect("the current region's");
        if let Ok(mut visibility) = visibilities.get_mut(stars.entity) {
            visibility.set_if_neq(if night.0 > 0.0 {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            });
        }
        if materials
            .get(&stars.material)
            .is_some_and(|m| m.params != params)
            && let Some(mut m) = materials.get_mut(&stars.material)
        {
            m.params = params;
        }
        return;
    }
    if night.0 <= 0.0 {
        return;
    }
    let spec = &scene.grid.spec;
    let sky = sky_at(spec.snapshot);
    let material = materials.add(StarMaterial { params });
    let entity = commands
        .spawn((
            Name::new("Stars"),
            Mesh3d(meshes.add(stars_mesh(&sky, sky_turn(spec)))),
            MeshMaterial3d(material.clone()),
            Transform::IDENTITY,
            NoFrustumCulling,
            NotShadowCaster,
            RenderLayers::layer(TERRAIN_LAYER),
        ))
        .id();
    info!(
        age = spec.snapshot.0,
        stars = sky.stars.len(),
        lines = sky.lines.len(),
        "stars built"
    );
    commands.insert_resource(RegionStars {
        grid: scene.grid.clone(),
        entity,
        material,
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::deep_time::YearsBp;

    #[test]
    fn brighter_stars_are_larger_and_brighter() {
        let sky = sky_at(YearsBp(0.0));
        let lights: Vec<Vec4> = sky.stars.iter().map(star_light).collect();
        assert!(lights.is_sorted_by(|a, b| a.w >= b.w));
        let (sirius, faintest) = (lights[0], *lights.last().unwrap());
        assert!(sirius.w > 2.0 * faintest.w);
        assert!(sirius.truncate().max_element() > 5.0 * faintest.truncate().max_element());
        assert!(faintest.truncate().max_element() > 0.05);
        // Betelgeuse (B-V 1.85) is orange, Rigel (-0.03) blue-white.
        let (red, blue) = (star_colour(1.85), star_colour(-0.03));
        assert!(red.x > 1.5 * red.z && blue.z >= blue.x);
    }

    #[test]
    fn the_mesh_draws_the_figures_while_there_are_any() {
        let quads = |age: f64| {
            let sky = sky_at(YearsBp(age));
            let mesh = stars_mesh(&sky, DMat3::IDENTITY);
            let light = mesh.attribute(Mesh::ATTRIBUTE_COLOR).unwrap();
            let bevy::mesh::VertexAttributeValues::Float32x4(light) = light else {
                panic!("four floats a corner")
            };
            let lines = light.iter().filter(|l| l[3] == 0.0).count() / 4;
            (light.len() / 4 - lines, lines)
        };
        let (stars, lines) = quads(0.0);
        assert!(stars > 2_800 && lines > 600, "{stars} {lines}");
        let (stars, lines) = quads(66.0e6);
        assert!(stars > 2_800 && lines == 0, "{stars} {lines}");
    }

    #[test]
    fn sync_stars_builds_toggles_and_replaces_stars() {
        use crate::terrain::testkit;
        use bevy::asset::AssetPlugin;
        let grid_a = testkit::region(40.0, -74.0, 2026, |_, _| 0.0);
        let grid_b = testkit::region(51.5, -0.1, 2026, |_, _| 0.0);
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Image>()
            .init_asset::<Mesh>()
            .init_asset::<bevy::render::storage::ShaderBuffer>()
            .init_asset::<crate::terrain::material::TerrainMaterial>()
            .init_asset::<StandardMaterial>()
            .init_asset::<StarMaterial>()
            .init_resource::<Night>();
        crate::terrain::add_terrain_systems(&mut app);
        app.add_systems(Update, sync_stars);

        // No TerrainScene -> no RegionStars.
        app.update();
        assert!(app.world().get_resource::<RegionStars>().is_none());

        // Enter grid_a during daytime -> still no RegionStars.
        testkit::enter(&mut app, &grid_a);
        app.update();
        assert!(app.world().get_resource::<RegionStars>().is_none());

        // Night -> spawns RegionStars.
        app.insert_resource(Night(0.5));
        app.update();
        let ent_a = app.world().resource::<RegionStars>().entity;
        let mat_a = app.world().resource::<RegionStars>().material.clone();
        assert_eq!(
            app.world()
                .resource::<Assets<StarMaterial>>()
                .get(&mat_a)
                .unwrap()
                .params
                .state
                .x,
            0.5
        );

        // Brighter night -> updates material and stays visible.
        app.world_mut()
            .entity_mut(ent_a)
            .insert(Visibility::Inherited);
        app.insert_resource(Night(1.0));
        app.update();
        assert_eq!(
            app.world().get::<Visibility>(ent_a).copied(),
            Some(Visibility::Inherited)
        );
        assert_eq!(
            app.world()
                .resource::<Assets<StarMaterial>>()
                .get(&mat_a)
                .unwrap()
                .params
                .state
                .x,
            1.0
        );

        // Dawn -> hides existing entity.
        app.insert_resource(Night(0.0));
        app.update();
        assert_eq!(
            app.world().get::<Visibility>(ent_a).copied(),
            Some(Visibility::Hidden)
        );

        // Entering grid_b at night despawns old stars and builds new ones.
        app.insert_resource(Night(1.0));
        testkit::enter(&mut app, &grid_b);
        app.update();
        let ent_b = app.world().resource::<RegionStars>().entity;
        assert_ne!(ent_a, ent_b);
        assert!(app.world().get_entity(ent_a).is_err());
    }
}
