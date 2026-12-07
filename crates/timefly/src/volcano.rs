//! Dated activity follows the region grid, including swaps between stops.
use crate::{
    fly_camera::FlyState,
    scatter::ScatterAnchor,
    terrain::{TERRAIN_LAYER, TerrainScene, TerrainSceneSystems},
};
use bevy::{
    asset::RenderAssetUsages, camera::visibility::RenderLayers, light::NotShadowCaster,
    math::DVec3, mesh::PrimitiveTopology, prelude::*,
};
use std::sync::{Arc, Weak};
use timefly_core::{
    region::{
        grid::RegionGrid,
        volcano::{ActivityKind, activity},
        wind::wind_axis,
    },
    terrain::{curvature_drop_m, drawn_ground_m},
};

pub struct VolcanoPlugin;
impl Plugin for VolcanoPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, sync.after(TerrainSceneSystems));
    }
}

#[derive(Default)]
struct Effects {
    grid: Weak<RegionGrid>,
    vents: Vec<Effect>,
}

struct Effect {
    entity: Entity,
    material: Handle<StandardMaterial>,
    light: Option<Entity>,
    night_only: bool,
    point: DVec3,
}

// A single mesh of softly fading radial fans. Distribute the fans around the
// plume axis in world space so their silhouette survives every approach.
fn plume(wind: Vec2) -> Mesh {
    let mut positions = Vec::new();
    let mut colors = Vec::new();
    for i in 0..24 {
        let t = i as f32 / 24.;
        let phase = 2.4 * i as f32;
        let drift = wind * (460. * t * t) + wind.perp() * (phase.sin() * 32. * t);
        let center = Vec3::new(drift.x, 720. * t, drift.y);
        let radius = 30. + t * (155. + 34. * phase.cos());
        for turn in [0., 1.57] {
            let axis = Vec3::new((phase + turn).cos(), 0., (phase + turn).sin());
            let edge = |k: usize| {
                let (s, c) = (std::f32::consts::TAU * k as f32 / 12.).sin_cos();
                center + radius * (axis * c + Vec3::Y * s)
            };
            for k in 0..12 {
                positions.extend([
                    center.to_array(),
                    edge(k).to_array(),
                    edge(k + 1).to_array(),
                ]);
                colors.extend([
                    [1., 1., 1., 0.33 * (1. - t)],
                    [1., 1., 1., 0.],
                    [1., 1., 1., 0.],
                ]);
            }
        }
    }
    let normals = vec![[0_f32, 1., 0.]; positions.len()];
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
}

fn sync(
    mut commands: Commands,
    scene: Option<Res<TerrainScene>>,
    fly: Option<Res<FlyState>>,
    mut effects: Local<Effects>,
    (mut meshes, mut materials): (ResMut<Assets<Mesh>>, ResMut<Assets<StandardMaterial>>),
    sun: Query<&DirectionalLight>,
) {
    if scene
        .as_ref()
        .is_none_or(|s| !effects.grid.ptr_eq(&Arc::downgrade(&s.grid)))
    {
        for effect in effects.vents.drain(..) {
            commands.entity(effect.entity).despawn();
            if let Some(light) = effect.light {
                commands.entity(light).despawn();
            }
        }
        effects.grid = Weak::new();
        let Some(scene) = scene.as_ref() else {
            return;
        };
        effects.grid = Arc::downgrade(&scene.grid);
        let wind = wind_axis(&scene.grid.spec.frame()).0.as_vec2();
        let mut plumes = 0;
        for v in activity(scene.grid.spec) {
            let sulfur = v.kind == ActivityKind::Sulfur;
            let lake = v.kind == ActivityKind::LavaLake || sulfur;
            if !lake {
                if plumes == 8 {
                    continue;
                }
                plumes += 1;
            }
            let bed = drawn_ground_m(&scene.grid, &scene.settings, v.x, v.z, 0);
            let point = DVec3::new(v.x, f64::from(bed) + 0.5, v.z);
            let mesh = if lake {
                meshes.add(Cylinder::new(if sulfur { 10. } else { v.radius }, 1.))
            } else {
                meshes.add(plume(wind))
            };
            let material = materials.add(StandardMaterial {
                base_color: if sulfur {
                    Color::srgb(0.07, 0.18, 1.)
                } else if lake {
                    Color::srgb(1., 0.18, 0.01)
                } else {
                    Color::srgb(0.75, 0.74, 0.72)
                },
                emissive: if sulfur {
                    LinearRgba::rgb(0.18, 0.6, 14.)
                } else if lake {
                    LinearRgba::rgb(25., 2., 0.05)
                } else {
                    LinearRgba::BLACK
                },
                unlit: !lake,
                alpha_mode: AlphaMode::Blend,
                cull_mode: None,
                ..default()
            });
            let entity = commands
                .spawn((
                    Mesh3d(mesh),
                    MeshMaterial3d(material.clone()),
                    NotShadowCaster,
                    RenderLayers::layer(TERRAIN_LAYER),
                    ScatterAnchor { local_m: point },
                ))
                .id();
            let light = lake.then(|| {
                commands
                    .spawn((
                        PointLight {
                            color: if sulfur {
                                Color::srgb(0.08, 0.2, 1.)
                            } else {
                                Color::srgb(1., 0.19, 0.025)
                            },
                            intensity: 2_000_000.,
                            range: v.radius * 4.,
                            ..default()
                        },
                        RenderLayers::layer(TERRAIN_LAYER),
                        ScatterAnchor { local_m: point },
                    ))
                    .id()
            });
            effects.vents.push(Effect {
                entity,
                material,
                point,
                light,
                night_only: sulfur,
            });
        }
    }
    let Some(scene) = scene else {
        return;
    };
    let dusk = sun.get(scene.sun).is_ok_and(|s| s.illuminance < 3000.);
    let eye = fly.as_ref().map_or(DVec3::ZERO, |f| f.pos_m);
    for v in &effects.vents {
        let distance = eye.xz().distance(v.point.xz());
        let alpha = ((45_000. - distance) / 15_000.).clamp(0., 1.) as f32;
        let local_m = v.point - DVec3::Y * curvature_drop_m(distance);
        commands.entity(v.entity).insert((
            ScatterAnchor { local_m },
            if alpha > 0. && (!v.night_only || dusk) {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            },
        ));
        if let Some(mut m) = materials.get_mut(&v.material)
            && m.base_color.alpha() != alpha
        {
            m.base_color.set_alpha(alpha);
        }
        if let Some(light) = v.light {
            commands.entity(light).insert((
                ScatterAnchor {
                    local_m: local_m + DVec3::Y * 10.,
                },
                if dusk && alpha > 0. {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                },
            ));
        }
    }
}

#[test]
fn volcano_plume_follows_wind() {
    let mesh = plume(Vec2::X);
    let Some(bevy::mesh::VertexAttributeValues::Float32x3(vertices)) =
        mesh.attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        panic!("missing plume positions");
    };
    assert!(vertices.iter().all(|p| p.iter().all(|v| v.is_finite())));
    assert!(vertices.iter().any(|p| p[1] > 650. && p[0] > 400.));
}
