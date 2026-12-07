//! A fixed pool on the same water surface, clock and snapshot as ships.
//! Wildlife is decorative. No route, vessel or moving obstacle is created.
use crate::geometry::{Builder, profile};
use crate::hydro::{HydroCache, HydroStatus};
use crate::plants::PlantView;
use crate::render_origin::RenderOrigin;
use crate::ships::{
    ShipAssets, ShipSystems, Ships, dropped, load_ship_assets, shade_floor_emissive, wake_placement,
};
use crate::terrain::TERRAIN_LAYER;
use bevy::camera::visibility::{RenderLayers, VisibilityRange};
use bevy::color::Mix;
use bevy::light::NotShadowCaster;
use bevy::math::{DVec2, DVec3};
use bevy::prelude::*;
use bevy::transform::TransformSystems;
use std::sync::{Arc, Weak};
use timefly_core::maritime::wildlife::{Animal, CAP, Encounter, Pose, RANGE, nearby};
use timefly_core::worldgen::generate::RegionGrid;

pub(crate) fn install(app: &mut App) {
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
        Animal::Alligator | Animal::Crocodile => &[
            [-1.55, -0.125, 0.012, 0.012],
            [-1.12, -0.075, 0.078, 0.06],
            [-0.64, -0.025, 0.12, 0.135],
            [-0.33, 0., 0.15, 0.21],
            [0.15, 0., 0.155, 0.22],
            [0.49, 0., 0.125, 0.14],
            [0.64, 0.04, 0.11, 0.16],
            [0.83, 0.035, 0.062, 0.136],
            [1.08, 0.04, 0.05, 0.113],
            [1.14, 0.045, 0.043, 0.078],
        ],
        Animal::Basilosaurus => &[
            [-8.6, 0., 0.06, 0.11],
            [-6., 0.13, 0.31, 0.34],
            [-2., 0., 0.54, 0.55],
            [2.8, 0., 0.84, 0.73],
            [5.5, 0., 0.74, 0.66],
            [6.4, 0.03, 0.64, 0.58],
            [7., -0.13, 0.33, 0.35],
            [8.5, -0.16, 0.13, 0.165],
        ],
        Animal::Shark | Animal::Megalodon => &[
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
    // Adjust the shared body sections for the narrower snout or longer beak.
    let mut sections = sections.to_vec();
    for [x, _, _, width] in &mut sections {
        match animal {
            Animal::Crocodile => *width *= 1. - (*x - 0.64).clamp(0., 0.5) * 0.96,
            Animal::Boto | Animal::SouthAsianDolphin => *x += (*x - 0.95).max(0.),
            _ => {}
        }
    }
    profile(&mut b, &sections, 0.);
    let mut fin = |p: [[f32; 3]; 4]| {
        b.add(
            &p.map(Vec3::from),
            &[[0, 1, 2], [0, 2, 3], [0, 3, 1], [1, 3, 2]],
        )
    };
    match animal {
        Animal::Alligator | Animal::Crocodile => crocodilian_details(&mut b, animal),
        Animal::Basilosaurus => {
            for side in [-1., 1.] {
                fin([
                    [-7.5, 0., 0.],
                    [-8.7, 0.14, 0.],
                    [-8.98, 0., 1.32 * side],
                    [-8.7, -0.14, 0.],
                ]);
                fin([
                    [4.7, -0.21, 0.4 * side],
                    [3.75, -0.1, 0.52 * side],
                    [3., -0.52, 1.56 * side],
                    [4., -0.43, 0.54 * side],
                ]);
            }
        }
        Animal::Shark | Animal::Megalodon => {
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

fn crocodilian_details(b: &mut Builder, animal: Animal) {
    for side in [-1., 1.] {
        let at = |x, y, z| Vec3::new(x, y, z * side);
        // Bent, splayed legs with the feet tucked along the bank.
        for (x, reach) in [(-0.34, -0.13), (0.36, 0.11)] {
            let elbow = at(x + reach, -0.075, 0.30);
            let foot = at(x + reach - 0.13, -0.126, 0.38);
            b.prism(at(x, 0., 0.12), elbow, 0.065);
            b.prism(elbow, foot, 0.043);
            b.cuboid(foot, Vec3::new(0.15, 0.05, 0.075), Quat::IDENTITY);
        }
        // Paired eye ridges and nostrils just above the waterline.
        b.prism(at(0.62, 0.117, 0.091), at(0.725, 0.122, 0.091), 0.047);
        let nostril = if animal == Animal::Crocodile {
            0.029
        } else {
            0.056
        };
        b.prism(at(1.02, 0.088, nostril), at(1.08, 0.092, nostril), 0.018);
        for i in 0..15 {
            let x = 0.42 - i as f32 * 0.094;
            let taper = (-x - 0.3).max(0.);
            let y = 0.14 - 0.18 * taper - 0.2 * x.max(0.).powi(2);
            b.cuboid(
                at(x, y, 0.069 - 0.059 * taper),
                Vec3::new(0.07, 0.054, 0.043),
                Quat::from_rotation_z(0.18),
            );
        }
    }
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

/// How pale an animal's belly is: 0 keeps the back's colour, 1 turns it fully pale.
fn belly(animal: Animal) -> f32 {
    match animal {
        Animal::Crocodile | Animal::Alligator => 0.5,
        Animal::Boto => 0.3,
        Animal::SouthAsianDolphin => 0.45,
        _ => 0.7,
    }
}

/// The body smooth shaded and countershaded, as sea animals are: a darker back fading to a
/// pale belly (`belly` of the way to cream), with the colour in the vertices.
fn countershaded(b: &Builder, colour: Color, belly: f32) -> Mesh {
    let mut mesh = b.smooth_mesh();
    let base = colour.to_linear();
    let pale = Color::srgb(0.86, 0.85, 0.8).to_linear();
    let colours: Vec<[f32; 4]> = match mesh.attribute(Mesh::ATTRIBUTE_NORMAL) {
        Some(bevy::mesh::VertexAttributeValues::Float32x3(normals)) => normals
            .iter()
            .map(|n| {
                let up = n[1];
                let under = ((0.1 - up) / 0.8).clamp(0., 1.);
                let under = under * under * (3. - 2. * under) * belly;
                let back = 1. - 0.18 * ((up - 0.3) / 0.6).clamp(0., 1.);
                let c = base.mix(&pale, under) * back;
                [c.red, c.green, c.blue, 1.]
            })
            .collect(),
        _ => Vec::new(),
    };
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colours);
    mesh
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
        (Animal::Crocodile, Color::srgb(0.33, 0.30, 0.18)),
        (Animal::Alligator, Color::srgb(0.20, 0.25, 0.14)),
        (Animal::Megalodon, Color::srgb(0.19, 0.26, 0.31)),
        (Animal::Basilosaurus, Color::srgb(0.32, 0.37, 0.38)),
        (Animal::Shark, Color::srgb(0.17, 0.21, 0.24)),
        (Animal::Whale, Color::srgb(0.17, 0.23, 0.28)),
        (Animal::Boto, Color::srgb(0.76, 0.50, 0.49)),
        (Animal::SouthAsianDolphin, Color::srgb(0.42, 0.40, 0.36)),
        (Animal::Dolphin, Color::srgb(0.34, 0.48, 0.56)),
    ] {
        // The colour rides in the vertices (countershaded); the material keeps the shade floor.
        let material = materials.add(StandardMaterial {
            base_color: Color::WHITE,
            emissive: shade_floor_emissive(colour),
            perceptual_roughness: 0.31,
            double_sided: true,
            cull_mode: None,
            ..default()
        });
        spawn(
            Part::Body(animal),
            meshes.add(countershaded(&body(animal), colour, belly(animal))),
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
                    .with_scale(Vec3::splat(if animal == Animal::Megalodon {
                        4.2 * k
                    } else {
                        k
                    })),
            )
        }
        Part::Foam if p.foam > 0.01 => {
            let size = match animal {
                Animal::Alligator | Animal::Crocodile => return None,
                Animal::Whale | Animal::Basilosaurus | Animal::Megalodon => 0.5,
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
            let p =
                active.map_or_else(|| e.pose(elapsed), |(_, grid)| e.placed_pose(grid, elapsed));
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
            .add_plugins(crate::ships::ShipsPlugin);
        app.update();
        let world = app.world_mut();
        let mut q = world.query_filtered::<&Visibility, With<Slot>>();
        assert_eq!(q.iter(world).count(), 11 * CAP);
        assert!(q.iter(world).all(|v| *v == Visibility::Hidden));
    }
    #[test]
    fn wildlife_crocodilian_waterline_and_bank_contact() {
        for animal in [Animal::Alligator, Animal::Crocodile] {
            let mesh = body(animal);
            let vertices = mesh.positions();
            let bottom = vertices.iter().map(|v| v.y).fold(f32::INFINITY, f32::min);
            assert!((bottom + 0.155).abs() < 0.01);
            let e = Encounter {
                member: 0,
                animal,
                seed: 1,
                centre: DVec2::ZERO,
            };
            for i in 0..60 {
                let p = e.pose(f64::from(i) / 10.);
                let above = |v: &Vec3| v.y + p.height as f32 > 0.;
                assert!(vertices.iter().any(|v| v.x > 1. && above(v)));
                assert!(vertices.iter().any(|v| v.x < 0. && above(v)));
                assert!(vertices.iter().all(|v| v.z.abs() < 0.32 || !above(v)));
            }
        }
    }
    #[test]
    fn wildlife_surfaces_and_dives() {
        for (animal, member) in [
            (Animal::Shark, 0),
            (Animal::Megalodon, 0),
            (Animal::Basilosaurus, 0),
            (Animal::Whale, 0),
            (Animal::Dolphin, 0),
            (Animal::Dolphin, 7),
            (Animal::Boto, 0),
            (Animal::Boto, 1),
            (Animal::SouthAsianDolphin, 0),
            (Animal::SouthAsianDolphin, 2),
        ] {
            let mesh = body(animal);
            let e = Encounter {
                member,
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
