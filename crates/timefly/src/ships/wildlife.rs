//! A fixed pool on the same water surface, clock and snapshot as ships.
//! Wildlife is decorative. No route, vessel or moving obstacle is created.
use super::{
    ShipAssets, ShipSystems, Ships, dropped, load_ship_assets, meshes::Builder,
    shade_floor_emissive, wake_placement,
};
use crate::hydro::{HydroCache, HydroStatus};
use crate::plants::PlantView;
use crate::render_origin::RenderOrigin;
use crate::terrain::TERRAIN_LAYER;
use bevy::camera::visibility::{RenderLayers, VisibilityRange};
use bevy::light::NotShadowCaster;
use bevy::math::{DVec2, DVec3};
use bevy::prelude::*;
use bevy::transform::TransformSystems;
use std::sync::{Arc, Weak};
use timefly_core::maritime::wildlife::{Animal, CAP, Encounter, Pose, RANGE, nearby};
use timefly_core::worldgen::generate::RegionGrid;

pub(super) fn install(app: &mut App) {
    app.add_systems(Startup, setup.after(load_ship_assets))
        .add_systems(
            PostUpdate,
            animate
                .after(ShipSystems)
                .before(TransformSystems::Propagate),
        );
}

#[derive(Component, Copy, Clone)]
struct Slot {
    index: usize,
    part: Part,
}

#[derive(Copy, Clone)]
enum Part {
    Body(Animal),
    Spray,
    Foam,
}

// Profiles from tail to nose, in metres. The forward axis is +X.
// Each section gives x, vertical centre, vertical radius and half beam.
fn body(animal: Animal) -> Builder {
    let mut b = Builder::default();
    let sections: &[[f32; 4]] = match animal {
        Animal::Shark => &[
            [-1.7, -0.45, 0.06, 0.04],
            [-0.3, -0.31, 0.27, 0.29],
            [0.7, -0.32, 0.25, 0.26],
            [1.7, -0.34, 0.03, 0.04],
        ],
        Animal::Whale => &[
            [-6., -0.9, 0.19, 0.21],
            [-3.3, -0.45, 0.85, 0.91],
            [0., -0.18, 1.27, 1.38],
            [3.6, -0.25, 1.13, 1.18],
            [5.5, -0.51, 0.65, 0.84],
            [6.3, -0.6, 0.16, 0.2],
        ],
        Animal::Dolphin | Animal::Boto | Animal::SouthAsianDolphin => &[
            [-1.38, 0., 0.04, 0.055],
            [-0.86, -0.04, 0.12, 0.12],
            [-0.15, 0., 0.285, 0.25],
            [0.48, 0.01, 0.27, 0.23],
            [0.86, 0.02, 0.2, 0.17],
            [0.98, -0.04, 0.08, 0.1],
            [1.28, -0.055, 0.035, 0.048],
        ],
    };
    let ring = |[x, y, h, w]: [f32; 4]| {
        std::array::from_fn::<_, 10, _>(|i| {
            let (s, c) = (std::f32::consts::TAU * i as f32 / 10.).sin_cos();
            let nose = if matches!(animal, Animal::Boto | Animal::SouthAsianDolphin) {
                (x - 0.95).max(0.)
            } else {
                0.
            };
            Vec3::new(x + nose, y + h * c, w * s)
        })
    };
    for pair in sections.windows(2) {
        let (a, c) = (ring(pair[0]), ring(pair[1]));
        for i in 0..10 {
            let j = (i + 1) % 10;
            b.add(&[a[i], a[j], c[j], c[i]], &[[0, 1, 2], [0, 2, 3]]);
        }
    }
    for (k, section) in [sections[0], sections[sections.len() - 1]]
        .into_iter()
        .enumerate()
    {
        let points = ring(section);
        for i in 1..9 {
            b.add(
                &points,
                &[if k == 0 { [0, i + 1, i] } else { [0, i, i + 1] }],
            );
        }
    }
    let mut fin = |p: [[f32; 3]; 4]| {
        b.add(
            &p.map(Vec3::from),
            &[[0, 1, 2], [0, 2, 3], [0, 3, 1], [1, 3, 2]],
        )
    };
    match animal {
        Animal::Shark => {
            fin([
                [0.31, -0.16, 0.],
                [-0.44, -0.16, 0.105],
                [-0.34, 0.62, 0.],
                [-0.44, -0.16, -0.105],
            ]);
            fin([
                [-1.32, -0.36, 0.],
                [-1.68, -0.45, 0.05],
                [-2., 0.18, 0.],
                [-1.68, -0.45, -0.05],
            ]);
        }
        Animal::Whale => fin([
            [-2., 0.5, 0.],
            [-3.3, 0.25, 0.16],
            [-3.05, 0.94, 0.],
            [-3.3, 0.25, -0.16],
        ]),
        Animal::Dolphin | Animal::Boto | Animal::SouthAsianDolphin => {
            fin([
                [0.03, 0.21, 0.],
                [-0.4, 0.2, 0.065],
                [
                    -0.41,
                    if animal == Animal::Dolphin {
                        0.56
                    } else {
                        0.33
                    },
                    0.,
                ],
                [-0.4, 0.2, -0.065],
            ]);
            for z in [-1., 1.] {
                fin([
                    [-1.12, 0., 0.],
                    [-1.41, 0.04, 0.],
                    [-1.56, 0., 0.42 * z],
                    [-1.41, -0.04, 0.],
                ]);
                fin([
                    [0.51, -0.1, 0.12 * z],
                    [0.22, -0.07, 0.16 * z],
                    [-0.04, -0.33, 0.47 * z],
                    [0.22, -0.16, 0.15 * z],
                ]);
            }
        }
    }
    b
}

/// A loose expanding plume of droplets, with a narrower stem.
fn plume() -> Mesh {
    let mut b = Builder::default();
    for i in 0..56 {
        let t = (i as f32 + 0.5) / 56.;
        let (s, c) = (i as f32 * 2.4).sin_cos();
        let r = t * t * (0.17 + 0.13 * (i % 3) as f32);
        let p = Vec3::new(c * r, t, s * r);
        let w = 0.022 + 0.055 * t;
        b.add(
            &[
                p + Vec3::Y * w * 1.9,
                p - Vec3::Y * w,
                p + Vec3::X * w,
                p + Vec3::Z * w,
            ],
            &[[0, 1, 2], [0, 2, 3], [0, 3, 1], [1, 3, 2]],
        );
    }
    b.mesh()
}

fn setup(
    mut commands: Commands,
    ships: Res<ShipAssets>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let mut spawn = |part, mesh: Handle<Mesh>, material: Handle<StandardMaterial>| {
        for index in 0..CAP {
            commands.spawn((
                Slot { index, part },
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material.clone()),
                Transform::default(),
                Visibility::Hidden,
                RenderLayers::layer(TERRAIN_LAYER),
                NotShadowCaster,
                VisibilityRange {
                    start_margin: 0.0..0.0,
                    end_margin: (RANGE - 200.) as f32..RANGE as f32,
                    use_aabb: false,
                },
            ));
        }
    };
    for (animal, colour) in [
        (Animal::Shark, Color::srgb(0.17, 0.21, 0.24)),
        (Animal::Whale, Color::srgb(0.17, 0.23, 0.28)),
        (Animal::Boto, Color::srgb(0.76, 0.50, 0.49)),
        (Animal::SouthAsianDolphin, Color::srgb(0.42, 0.40, 0.36)),
        (Animal::Dolphin, Color::srgb(0.34, 0.48, 0.56)),
    ] {
        let material = materials.add(StandardMaterial {
            base_color: colour,
            emissive: shade_floor_emissive(colour),
            perceptual_roughness: 0.31,
            double_sided: true,
            cull_mode: None,
            ..default()
        });
        spawn(
            Part::Body(animal),
            meshes.add(body(animal).mesh()),
            material,
        );
    }
    let mist = materials.add(StandardMaterial {
        base_color: Color::srgba(0.88, 0.96, 1., 0.52),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        cull_mode: None,
        ..default()
    });
    spawn(Part::Spray, meshes.add(plume()), mist);
    spawn(Part::Foam, ships.wake.clone(), ships.foam.clone());
}

#[derive(Default)]
struct School {
    grid: Weak<RegionGrid>,
    centre: DVec2,
    encounters: Vec<Encounter>,
}

fn transform(
    part: Part,
    animal: Animal,
    p: Pose,
    origin: &RenderOrigin,
    camera: Vec3,
) -> Option<Transform> {
    let at = |pos: DVec2, y| {
        dropped(
            origin.to_render(DVec3::new(pos.x, p.surface + y, pos.y)),
            camera,
        )
    };
    let yaw = Quat::from_rotation_y((-p.heading.y).atan2(p.heading.x) as f32);
    match part {
        Part::Body(kind) if kind == animal => {
            let (point, k) = wake_placement(at(p.position, p.height), camera, 0.2);
            Some(
                Transform::from_translation(point)
                    .with_rotation(yaw * Quat::from_rotation_z(p.pitch as f32))
                    .with_scale(Vec3::splat(k)),
            )
        }
        Part::Foam if p.foam > 0.01 => {
            let size = match animal {
                Animal::Whale => 0.5,
                Animal::Shark => 0.23,
                Animal::Dolphin | Animal::Boto | Animal::SouthAsianDolphin => 0.14,
            } * p.foam as f32;
            let (point, k) = wake_placement(at(p.position, 0.035), camera, size);
            Some(
                Transform::from_translation(point)
                    .with_rotation(yaw)
                    .with_scale(Vec3::splat(size * k)),
            )
        }
        Part::Spray => {
            let t = p.spray? as f32;
            let whale = animal == Animal::Whale;
            let length = if whale { 5.5 } else { 1.25 };
            let offset = if whale {
                3. - 2. * f64::from(t)
            } else {
                -6.5 * 0.45 * f64::from(t)
            };
            let base = if whale {
                0.62 + 2.3 * f64::from(t * t)
            } else {
                0.
            };
            let (point, k) =
                wake_placement(at(p.position + p.heading * offset, base), camera, 0.15);
            let rise = (1. - (1. - t).powi(5)) * (1. - t * t);
            if rise < 0.01 {
                return None;
            }
            let width = length * rise * (0.3 + t);
            Some(
                Transform::from_translation(point)
                    .with_scale(Vec3::new(width, length * rise, width) * k),
            )
        }
        _ => None,
    }
}

fn animate(
    time: Res<Time<Virtual>>,
    ships: Res<Ships>,
    hydro: Option<Res<HydroCache>>,
    view: Option<Res<PlantView>>,
    origin: Option<Res<RenderOrigin>>,
    mut school: Local<School>,
    mut slots: Query<(&Slot, &mut Transform, &mut Visibility)>,
) {
    let origin = origin.as_deref().copied().unwrap_or_default();
    let active = view
        .as_deref()
        .zip(ships.grid())
        .filter(|(v, g)| Arc::ptr_eq(g, &v.grid) && v.camera_local_m.y.abs() < RANGE);
    let mut camera = Vec3::ZERO;
    if let Some((v, g)) = active {
        camera = origin.to_render(v.camera_local_m);
        let centre = v.camera_local_m.xz();
        if !school.grid.ptr_eq(&Arc::downgrade(g))
            || centre.distance_squared(school.centre) > 150. * 150.
        {
            school.encounters.clear();
            school.grid = Weak::new();
            if let Some(HydroStatus::Ready(era)) =
                hydro.as_deref().map(|h| h.status(g.spec.snapshot))
            {
                school.encounters = nearby(g, &era, centre);
                school.grid = Arc::downgrade(g);
                school.centre = centre;
            }
        }
    } else if school.grid.strong_count() != 0 || !school.encounters.is_empty() {
        *school = School::default();
    }
    let elapsed = time.elapsed_secs_f64();
    let poses: [Option<_>; CAP] = std::array::from_fn(|i| {
        school.encounters.get(i).map(|e| {
            let mut p = e.pose(elapsed);
            if let Some((_, grid)) = active
                && matches!(e.animal, Animal::Boto | Animal::SouthAsianDolphin)
            {
                p.surface = f64::from(
                    timefly_core::terrain::blended_water(grid, p.position.x, p.position.y).level_m,
                );
            }
            (e.animal, p)
        })
    });
    for (slot, mut pose, mut visibility) in &mut slots {
        let target = poses[slot.index]
            .and_then(|(animal, p)| transform(slot.part, animal, p, &origin, camera));
        if let Some(t) = target {
            *pose = t;
            visibility.set_if_neq(Visibility::Inherited);
        } else {
            visibility.set_if_neq(Visibility::Hidden);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wildlife_pool_is_hidden_outside_flight() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .add_plugins(super::super::ShipsPlugin);
        app.update();
        let world = app.world_mut();
        let mut q = world.query_filtered::<&Visibility, With<Slot>>();
        assert_eq!(q.iter(world).count(), 7 * CAP);
        assert!(q.iter(world).all(|v| *v == Visibility::Hidden));
    }
    #[test]
    fn wildlife_surfaces_and_dives() {
        for animal in [
            Animal::Shark,
            Animal::Whale,
            Animal::Dolphin,
            Animal::Boto,
            Animal::SouthAsianDolphin,
        ] {
            let mesh = body(animal);
            let e = Encounter {
                animal,
                seed: 1,
                centre: DVec2::ZERO,
            };
            let mut visible = false;
            let mut submerged = false;
            for i in 0..250 {
                let p = e.pose(i as f64 / 10.);
                let t = transform(
                    Part::Body(animal),
                    animal,
                    p,
                    &RenderOrigin::default(),
                    Vec3::Y * 5.,
                )
                .unwrap();
                let high = mesh
                    .positions()
                    .iter()
                    .map(|v| t.transform_point(*v).y)
                    .fold(f32::NEG_INFINITY, f32::max);
                visible |= high > 0.35;
                submerged |= high < 0.;
                if p.spray.is_none() {
                    assert!(
                        transform(
                            Part::Spray,
                            animal,
                            p,
                            &RenderOrigin::default(),
                            Vec3::Y * 5.
                        )
                        .is_none()
                    );
                }
            }
            assert!(visible && submerged, "{animal:?}");
        }
    }
}
