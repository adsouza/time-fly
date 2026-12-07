//! Local airfields. Meshes use +X along the runway, +Z towards the apron.
use crate::{
    fly_camera::FlyState,
    geometry::{Builder, coloured_mesh, oval, profile},
    scatter::ScatterAnchor,
    terrain::{TERRAIN_LAYER, TerrainScene, TerrainSceneSystems},
};
use bevy::{camera::visibility::RenderLayers, math::DVec3, prelude::*};
use std::{
    collections::HashMap,
    sync::{Arc, Weak},
};
use timefly_core::{
    aviation::{self, Flight, Model, Strip},
    flight::obstacles::Obstacle,
    terrain::curvature_drop_m,
    worldgen::grid::RegionGrid,
};

#[derive(Resource, Default)]
pub(crate) struct AirportObstacles(pub Vec<Obstacle>);

pub struct AirportsPlugin;
impl Plugin for AirportsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<AirportObstacles>()
            .add_systems(Update, sync.after(TerrainSceneSystems));
    }
}

fn aircraft(model: Model, gear: bool) -> Mesh {
    let (l, w) = model.size();
    let (l, w) = (l as f32, w as f32);
    let mut white = Builder::default();
    let mut paint = Builder::default();
    let mut dark = Builder::default();
    let mut metal = Builder::default();
    let prop = matches!(
        model,
        Model::Biplane
            | Model::RyanM1
            | Model::FordTrimotor
            | Model::W10
            | Model::Prop
            | Model::Float
    );
    let radius = l * if model == Model::Concorde {
        0.024
    } else if prop {
        0.064
    } else if model == Model::Jet {
        0.052
    } else {
        0.044
    };
    let h = radius * 1.91;
    let wing = if prop { h + radius } else { h - radius * 0.58 };
    profile(
        &mut white,
        &[
            [-0.5 * l, h + radius, 0.06 * radius, 0.08 * radius],
            [-0.32 * l, h, radius, radius],
            [0.36 * l, h, radius, radius],
            [0.45 * l, h, radius * 0.76, radius * 0.8],
            [0.5 * l, h - radius * 0.2, 0.13 * radius, 0.18 * radius],
        ],
        0.,
    );
    if model == Model::Jumbo {
        oval(
            &mut white,
            Vec3::new(l * 0.274, h + radius * 0.71, 0.),
            Vec3::new(l * 0.17, radius * 0.76, radius * 0.81),
        );
    }
    oval(
        &mut dark,
        Vec3::new(0.425 * l, h + radius * 0.4, 0.),
        Vec3::new(0.04 * l, 0.34 * radius, 0.87 * radius),
    );
    let fin = Vec3::new(-0.40 * l, h + l * 0.105, 0.);
    paint.cuboid(
        fin,
        Vec3::new(l * 0.11, l * 0.22, radius * 0.2),
        Quat::from_rotation_z(0.44),
    );
    for side in [-1., 1.] {
        for (x, y, span, chord, sweep) in [
            (
                0.06 * l,
                wing,
                w * 0.5,
                l * 0.18,
                if prop { 0.02 } else { 0.42 },
            ),
            (
                -0.41 * l,
                if model == Model::Classic {
                    h + 0.2 * l
                } else {
                    h + radius
                },
                w * 0.19,
                l * 0.09,
                0.35,
            ),
        ] {
            if model == Model::Concorde {
                if span > w * 0.3 {
                    let a = Vec3::new(l * 0.31, wing, 0.);
                    let b = Vec3::new(-l * 0.38, wing, side * span);
                    let c = Vec3::new(-l * 0.39, wing, 0.);
                    white.add(&[a, b, c], &[[0, 1, 2]]);
                }
                continue;
            }
            let tip = x - span * sweep;
            let z = side * span;
            let corners = [
                Vec3::new(x - chord, y, 0.),
                Vec3::new(x + chord * 0.52, y, 0.),
                Vec3::new(tip + 0.22 * chord, y + span * 0.05, z),
                Vec3::new(tip - 0.24 * chord, y + span * 0.05, z),
            ];
            let top = corners.map(|p| p + Vec3::Y * radius * 0.14);
            metal.add(&corners, &[[0, 1, 2], [0, 2, 3]]);
            metal.add(&top, &[[0, 1, 2], [0, 2, 3]]);
            for i in 0..4 {
                let j = (i + 1) % 4;
                metal.add(
                    &[corners[i], corners[j], top[j], top[i]],
                    &[[0, 1, 2], [0, 2, 3]],
                );
            }
        }
        if matches!(model, Model::Biplane | Model::W10) {
            white.cuboid(
                Vec3::new(0., h - radius, side * w * 0.22),
                Vec3::new(1.7, 0.14, w * 0.44),
                Quat::IDENTITY,
            );
            dark.prism(
                Vec3::new(0., h - radius, side * w * 0.34),
                Vec3::new(0., wing + 0.25, side * w * 0.34),
                0.055,
            );
        }
        for i in 0..(l * 0.73) as usize {
            dark.cuboid(
                Vec3::new(
                    -0.29 * l + i as f32 * 0.86,
                    h + radius * 0.22,
                    side * radius * 0.95,
                ),
                Vec3::new(0.34, 0.36, 0.14),
                Quat::IDENTITY,
            );
        }
        if model == Model::Float {
            oval(
                &mut paint,
                Vec3::new(0., 0.24, side * 1.3),
                Vec3::new(3.4, 0.3, 0.34),
            );
            metal.prism(Vec3::new(0., 0.3, side * 1.3), Vec3::new(0., h, 0.), 0.1);
        } else if gear || prop {
            for (x, z) in [(-l * 0.09, side * w * 0.067), (l * 0.33, side * 0.008 * l)] {
                let wheel = radius * 0.22;
                metal.prism(Vec3::new(x, h, z), Vec3::new(x, wheel, z), wheel * 0.28);
                oval(
                    &mut dark,
                    Vec3::new(x, wheel, z),
                    Vec3::new(wheel, wheel, wheel * 0.6),
                );
            }
        }
        if matches!(model, Model::Biplane | Model::RyanM1) {
            continue;
        }
        for index in 0..if matches!(model, Model::Jumbo | Model::Concorde) {
            2
        } else {
            1
        } {
            let rear = model == Model::Classic;
            let z = if model == Model::Concorde {
                3.3 + index as f32 * 1.65
            } else if rear {
                radius * 1.45
            } else {
                w * (0.18 + index as f32 * 0.14)
            };
            let x = if model == Model::Concorde {
                -l * 0.24
            } else if rear {
                -l * 0.3
            } else {
                l * 0.14 - z * if prop { 0. } else { 0.42 }
            };
            let y = if rear || prop { h } else { radius * 0.8 };
            let r = radius * if prop { 0.38 } else { 0.5 };
            paint.prism(
                Vec3::new(x - l * 0.08, y, side * z),
                Vec3::new(x + 0.04 * l, y, side * z),
                r,
            );
            dark.prism(
                Vec3::new(x + l * 0.04, y, side * z),
                Vec3::new(x + l * 0.042, y, side * z),
                r * 0.8,
            );
        }
    }
    if model == Model::Classic {
        paint.prism(fin, fin + Vec3::new(l * 0.08, 0., 0.), radius * 0.46);
    }
    coloured_mesh([
        (
            white,
            if model == Model::Biplane {
                [214, 173, 101]
            } else {
                [233, 235, 229]
            },
        ),
        (
            paint,
            if model == Model::Jumbo {
                [165, 43, 40]
            } else {
                [29, 72, 115]
            },
        ),
        (dark, [30, 40, 46]),
        (metal, [172, 179, 180]),
    ])
}
fn buildings(r: &Strip) -> (f32, f32, f32) {
    let l = r.length as f32;
    let w = r.width as f32;
    let old = r.year == 1929;
    let len = if old { 38. } else { (l * 0.08).min(210.) };
    let height = if old { 7. } else { 15. };
    let z = if old { (w / 2. + 26.).max(94.) } else { 143. };
    (len, height, z)
}
fn heathrow_blocks(year: i32) -> impl Iterator<Item = (f32, f32, f32, f32)> {
    // Simplified terminal and satellite footprints in the northern strip frame.
    let central = [
        (1960., 745., 115., 390.),
        (2320., 670., 165., 320.),
        (2630., 660., 70., 410.),
    ];
    let later = [
        (560., 735., 150., 640.),
        (865., 745., 60., 570.),
        (1370., 745., 55., 460.),
    ];
    central
        .into_iter()
        // Terminal 4 opened in 1986. Terminal 5 and its satellites came later.
        .chain([(2760., 1760., 285., 90.)])
        .chain(later.into_iter().filter(move |_| year == 2026))
}
fn pavement(r: &Strip) -> Mesh {
    let mut grass = Builder::default();
    let mut base = Builder::default();
    let mut lines = Builder::default();
    let mut hangars = Builder::default();
    let mut glass = Builder::default();
    let l = r.length as f32;
    let w = r.width as f32;
    let rect = |b: &mut Builder, x: f32, y: f32, z: f32, length: f32, width: f32| {
        let n = (length / 120.0_f32).ceil().max(1.) as usize;
        let step = length / n as f32;
        for i in 0..n {
            b.cuboid(
                Vec3::new(x - length / 2. + (i as f32 + 0.5) * step, y, z),
                Vec3::new(step, 0.03, width),
                Quat::IDENTITY,
            );
        }
    };
    rect(
        &mut grass,
        l / 2.,
        -0.045,
        0.,
        l + 80.,
        if r.key == "EGLL" { 1540. } else { 315. },
    );
    rect(&mut base, l / 2., 0., 0., l, w);
    if r.key == "EGLL" && r.primary {
        // The parallel strips enclose the old central area. T5 occupies
        // the western end only in the present layout.
        for z in [235., 1150., 1300.] {
            rect(&mut base, l / 2., 0., z, l * 0.91, 33.);
        }
        for x in [240., 1150., 1650., 2950., 3510.] {
            rect(&mut base, x, 0., 735., 30., 1460.);
        }
        for (x, z, width, depth) in heathrow_blocks(r.year) {
            rect(&mut base, x, 0., z, width + 170., depth + 135.);
            hangars.cuboid(
                Vec3::new(x, 10., z),
                Vec3::new(width, 20., depth),
                Quat::IDENTITY,
            );
            glass.cuboid(
                Vec3::new(x, 14., z),
                Vec3::new(width + 1., 6., depth + 1.),
                Quat::IDENTITY,
            );
            lines.cuboid(
                Vec3::new(x, 21., z),
                Vec3::new(width + 4., 2., depth + 4.),
                Quat::IDENTITY,
            );
            for j in -2..=2 {
                for sign in [-1., 1.] {
                    hangars.cuboid(
                        Vec3::new(x + sign * (width / 2. + 12.), 6., z + j as f32 * depth / 5.),
                        Vec3::new(24., 6., 6.),
                        Quat::IDENTITY,
                    );
                }
            }
        }
    }
    if r.surface == 0 {
        for side in [-1., 1.] {
            rect(&mut lines, l / 2., 0.035, side * (w / 2. - 1.), l, 0.65);
            for j in 0..5 {
                let z = side * (j as f32 + 1.) * w / 13.;
                for x in [24., l - 24.] {
                    rect(&mut lines, x, 0.04, z, 28., w / 23.);
                }
            }
        }
        for i in 1..(l / 60.) as usize {
            rect(&mut lines, i as f32 * 60., 0.04, 0., 28., 0.95);
        }
        rect(&mut base, l / 2., 0., 92., l * 0.88, 23.);
        rect(&mut base, l / 2., 0.003, 50., 155., 110.);
        for q in [0.08, 0.24, 0.5, 0.76, 0.92] {
            rect(&mut base, l * q, 0., 47., 23., 96.);
        }
    }
    if r.primary {
        let old = r.year == 1929;
        let (len, height, z) = buildings(r);
        rect(&mut base, l / 2., 0., z - 30., len * 2., 90.);
        for i in -1..=1 {
            let x = l / 2. + i as f32 * len * 0.72;
            hangars.cuboid(
                Vec3::new(x, height / 2., z),
                Vec3::new(len * 0.6, height, 28.),
                Quat::IDENTITY,
            );
            glass.cuboid(
                Vec3::new(x, height * 0.47, z - 14.),
                Vec3::new(len * 0.53, height * 0.7, 0.4),
                Quat::IDENTITY,
            );
        }
        if !old {
            let x = l / 2. + len * 1.12;
            hangars.cuboid(Vec3::new(x, 16., z), Vec3::new(8., 32., 8.), Quat::IDENTITY);
            glass.cuboid(
                Vec3::new(x, 33., z),
                Vec3::new(15., 5., 15.),
                Quat::IDENTITY,
            );
            lines.cuboid(
                Vec3::new(x, 36., z),
                Vec3::new(16., 1., 16.),
                Quat::IDENTITY,
            );
        }
    }
    let mut mesh = coloured_mesh([
        (
            base,
            if r.surface == 1 {
                [117, 131, 74]
            } else {
                [75, 80, 84]
            },
        ),
        (grass, [108, 131, 73]),
        (lines, [242, 238, 212]),
        (hangars, [183, 177, 160]),
        (glass, [49, 72, 80]),
    ]);
    // The anchor follows the tangent at the strip midpoint. Bend the mesh
    // back to the sphere so wheels meet the threshold on long runways.
    if let Some(bevy::mesh::VertexAttributeValues::Float32x3(vertices)) =
        mesh.attribute_mut(Mesh::ATTRIBUTE_POSITION)
    {
        for p in vertices.iter_mut() {
            p[1] -= curvature_drop_m(f64::from(p[0] - l * 0.5).hypot(p[2] as f64)) as f32;
        }
    }
    mesh
}

#[derive(Default)]
struct Scene {
    grid: Weak<RegionGrid>,
    strips: Vec<Strip>,
    ground: HashMap<usize, Entity>,
    planes: HashMap<(usize, i64), Entity>,
    rotor: Option<Handle<Mesh>>,
    fleet: HashMap<(Model, bool), Handle<Mesh>>,
    material: Option<Handle<StandardMaterial>>,
}
#[derive(Component)]
struct Propeller;
fn propeller() -> Mesh {
    let mut b = Builder::default();
    b.cuboid(Vec3::ZERO, Vec3::new(0.08, 2.25, 0.13), Quat::IDENTITY);
    coloured_mesh([(b, [48, 40, 34])])
}
/// Occupied gates are separate from moving aircraft. Stable negative keys
/// keep the same models as the camera leaves and returns.
fn stands(r: &Strip) -> Vec<Flight> {
    let mut planes = Vec::new();
    if !r.primary || r.surface == 2 {
        return planes;
    }
    let mut park = |x: f32, z: f32, side: f64, model: Model| {
        let p = r.point(x as f64, z as f64);
        planes.push(Flight {
            slot: i64::MIN + planes.len() as i64,
            model,
            position: DVec3::new(p.x, r.height, p.y),
            yaw: -r.dir.y.atan2(r.dir.x) + if side > 0. { std::f64::consts::PI } else { 0. },
            pitch: 0.,
            bank: 0.,
            gear: 1.,
        });
    };
    if r.key == "EGLL" {
        for (n, (x, z, w, d)) in heathrow_blocks(r.year).enumerate() {
            for j in -2..=2 {
                let side = if (n as i32 + j) % 2 == 0 { 1. } else { -1. };
                let wide = d > 390. && j % 2 == 0;
                let model = match (r.year, wide) {
                    (1991, true) => Model::Jumbo,
                    (1991, false) => Model::Classic,
                    (_, true) => Model::Wide,
                    _ => Model::Jet,
                };
                park(
                    x + side as f32 * (w / 2. + if wide { 63. } else { 46. }),
                    z + j as f32 * d / 5.,
                    side,
                    model,
                );
            }
        }
    } else if r.year == 1929 {
        park(
            r.length as f32 / 2. - 33.,
            buildings(r).2 - 29.,
            1.,
            r.mail_model((r.phase * 1000.) as i64),
        );
    } else if r.daily > 12. {
        let model = if r.length < 1750. || r.surface == 1 {
            Model::Prop
        } else if r.year == 1991 {
            Model::Classic
        } else {
            Model::Jet
        };
        for side in [-1., 1.] {
            park(
                r.length as f32 / 2. + side as f32 * buildings(r).0 * 0.72,
                111.,
                side,
                model,
            );
        }
    }
    planes
}

fn sync(
    mut commands: Commands,
    scene: Option<Res<TerrainScene>>,
    fly: Option<Res<FlyState>>,
    time: Res<Time<Virtual>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut state: Local<Scene>,
    mut obstacles: ResMut<AirportObstacles>,
    mut props: Query<&mut Transform, With<Propeller>>,
) {
    for mut t in &mut props {
        t.rotation = Quat::from_rotation_x((time.elapsed_secs_f64() * 42.) as f32);
    }
    obstacles.0.clear();
    let s = &mut *state;
    if scene
        .as_ref()
        .is_none_or(|v| !s.grid.ptr_eq(&Arc::downgrade(&v.grid)))
    {
        for id in s
            .ground
            .drain()
            .map(|(_, e)| e)
            .chain(s.planes.drain().map(|(_, e)| e))
        {
            commands.entity(id).despawn();
        }
        s.strips.clear();
        s.grid = Weak::new();
        if let Some(v) = scene.as_ref() {
            s.grid = Arc::downgrade(&v.grid);
            s.strips = aviation::strips(&v.grid.spec);
        }
    }
    let Some(fly) = fly else { return };
    let eye = fly.pos_m.xz();
    let mat = s.material.get_or_insert_with(|| {
        materials.add(StandardMaterial {
            cull_mode: None,
            perceptual_roughness: 0.78,
            ..default()
        })
    });
    let mut old = std::mem::take(&mut s.planes);
    for (i, r) in s.strips.iter().enumerate() {
        let dist = r.distance(eye);
        if dist > 14000. {
            if let Some(e) = s.ground.remove(&i) {
                commands.entity(e).despawn();
            }
        } else if r.surface != 2 {
            let e = *s.ground.entry(i).or_insert_with(|| {
                commands
                    .spawn((
                        Mesh3d(meshes.add(pavement(r))),
                        MeshMaterial3d(mat.clone()),
                        RenderLayers::layer(TERRAIN_LAYER),
                        Transform::from_rotation(Quat::from_rotation_y(
                            -r.dir.y.atan2(r.dir.x) as f32
                        )),
                    ))
                    .id()
            });
            if r.primary && dist < 2100. {
                let (len, height, z) = buildings(r);
                let mut block = |x: f32, z: f32, length: f32, height: f32, width: f32| {
                    let p = r.point(f64::from(x), f64::from(z));
                    if p.distance(eye) < 200. {
                        obstacles.0.push(Obstacle::OrientedBox {
                            centre_m: DVec3::new(p.x, r.height + f64::from(height) / 2., p.y),
                            half_m: Vec3::new(length, height, width) * 0.5,
                            yaw: -r.dir.y.atan2(r.dir.x) as f32,
                        });
                    }
                };
                if r.key == "EGLL" {
                    for (x, z, w, d) in heathrow_blocks(r.year) {
                        block(x, z, w, 22., d);
                    }
                }
                for j in -1..=1 {
                    block(
                        r.length as f32 * 0.5 + j as f32 * len * 0.72,
                        z,
                        len * 0.6,
                        height,
                        28.,
                    );
                }
                if r.year != 1929 {
                    block(r.length as f32 * 0.5 + len * 1.12, z, 9., 36., 9.);
                }
            }
            let center = r.point(r.length * 0.5, 0.);
            let slope = (center - eye).dot(r.dir) / timefly_core::worldgen::frame::EARTH_RADIUS_M;
            let cross =
                (center - eye).dot(r.dir.perp()) / timefly_core::worldgen::frame::EARTH_RADIUS_M;
            let height =
                r.height + 0.09 - curvature_drop_m(center.distance(eye)) + r.length * 0.5 * slope;
            commands.entity(e).insert((
                ScatterAnchor {
                    local_m: DVec3::new(r.a.x, height, r.a.y),
                },
                Transform::from_rotation(
                    Quat::from_rotation_y(-r.dir.y.atan2(r.dir.x) as f32)
                        * Quat::from_rotation_z(-slope as f32)
                        * Quat::from_rotation_x(cross as f32),
                ),
            ));
        }
        if dist > 24000. {
            continue;
        }
        let parked = if dist < 12500. { stands(r) } else { Vec::new() };
        for f in r.flights(time.elapsed_secs_f64()).into_iter().chain(parked) {
            let d = f.position.xz().distance(eye);
            if d > 11000. {
                continue;
            }
            if d < 100. {
                let (length, span) = f.model.size();
                let h = length * 0.09;
                let centre_m = f.position + DVec3::Y * h;
                for half_m in [
                    Vec3::new(length as f32 * 0.48, h as f32 * 0.55, h as f32 * 0.55),
                    Vec3::new(length as f32 * 0.09, 0.45, span as f32 * 0.5),
                ] {
                    obstacles.0.push(Obstacle::OrientedBox {
                        centre_m,
                        half_m,
                        yaw: f.yaw as f32,
                    });
                }
            }
            let key = (i, f.slot);
            let mesh = s
                .fleet
                .entry((f.model, f.gear > 0.5))
                .or_insert_with(|| meshes.add(aircraft(f.model, f.gear > 0.5)));
            let id = old.remove(&key).unwrap_or_else(|| {
                let mut plane = commands.spawn((
                    MeshMaterial3d(mat.clone()),
                    RenderLayers::layer(TERRAIN_LAYER),
                ));
                if f.slot > i64::MIN + 100
                    && matches!(
                        f.model,
                        Model::Biplane
                            | Model::RyanM1
                            | Model::FordTrimotor
                            | Model::Float
                            | Model::W10
                            | Model::Prop
                    )
                {
                    let rotor = s.rotor.get_or_insert_with(|| meshes.add(propeller()));
                    let (l, w) = f.model.size();
                    let (l, w) = (l as f32, w as f32);
                    let engines: &[f32] = match f.model {
                        Model::Biplane | Model::RyanM1 => &[0.],
                        Model::FordTrimotor => &[-1., 0., 1.],
                        _ => &[-1., 1.],
                    };
                    plane.with_children(|parent| {
                        for &side in engines {
                            parent.spawn((
                                Propeller,
                                Mesh3d(rotor.clone()),
                                MeshMaterial3d(mat.clone()),
                                RenderLayers::layer(TERRAIN_LAYER),
                                Transform::from_xyz(
                                    if side == 0. { 0.51 * l } else { 0.187 * l },
                                    0.064 * l * 1.91,
                                    side * w * 0.18,
                                ),
                            ));
                        }
                    });
                }
                plane.id()
            });
            let rot = Quat::from_rotation_y(f.yaw as f32)
                * Quat::from_rotation_z(f.pitch as f32)
                * Quat::from_rotation_x(f.bank as f32);
            commands.entity(id).insert((
                Mesh3d(mesh.clone()),
                ScatterAnchor {
                    local_m: f.position + DVec3::Y * (0.12 - curvature_drop_m(d)),
                },
                Transform::from_rotation(rot),
            ));
            s.planes.insert(key, id);
        }
    }
    for e in old.into_values() {
        commands.entity(e).despawn();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn built_meshes_are_finite() {
        for m in [
            Model::Biplane,
            Model::FordTrimotor,
            Model::RyanM1,
            Model::W10,
            Model::Concorde,
            Model::Float,
            Model::Prop,
            Model::Classic,
            Model::Jumbo,
            Model::Jet,
            Model::Wide,
        ] {
            for gear in [true, false] {
                let mesh = aircraft(m, gear);
                assert!(mesh.count_vertices() > 100);
                let Some(bevy::mesh::VertexAttributeValues::Float32x3(p)) =
                    mesh.attribute(Mesh::ATTRIBUTE_POSITION)
                else {
                    panic!()
                };
                assert!(p.iter().flatten().all(|v| v.is_finite()));
            }
        }
    }
    #[test]
    fn runway_and_grass_meshes() {
        use timefly_core::{
            deep_time::YearsBp,
            geo::{geo_to_render, latlon_to_geo},
            worldgen::grid::RegionSpec,
        };
        assert_eq!(heathrow_blocks(1991).count(), 4);
        assert_eq!(heathrow_blocks(2026).count(), 7);
        for age in [97., 35., 0.] {
            let r = aviation::strips(&RegionSpec::new(
                geo_to_render(latlon_to_geo(51.47, -0.46)),
                YearsBp(age),
                7,
            ));
            assert!(!r.is_empty());
            for strip in r {
                assert!(pavement(&strip).count_vertices() > 0);
            }
        }
    }
}
