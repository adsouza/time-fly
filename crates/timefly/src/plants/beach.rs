//! Small details on the lower sandy foreshore, visible only within eight metres.
use super::{
    PlantView,
    dinosaurs::{oval, taper},
};
use crate::{
    render_origin::{RenderOrigin, RenderOriginSystems},
    ships::{meshes::Builder, shade_floor_emissive},
    terrain::TERRAIN_LAYER,
};
use bevy::{
    camera::visibility::{RenderLayers, VisibilityRange},
    math::DVec3,
    prelude::*,
    transform::TransformSystems,
};
use std::sync::{Arc, Weak};
use timefly_core::{
    terrain::{blended_water, drawn_ground_m},
    vegetation::place::beach_sand,
    worldgen::generate::RegionGrid,
};

pub(super) fn install(app: &mut App) {
    app.add_systems(Startup, setup).add_systems(
        PostUpdate,
        draw.after(RenderOriginSystems)
            .before(TransformSystems::Propagate),
    );
}
#[derive(Component)]
struct Piece {
    kind: usize,
    index: usize,
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let mut add = |kind: usize, b: Builder, color: Color| {
        let mesh = meshes.add(b.mesh());
        let mat = materials.add(StandardMaterial {
            base_color: color,
            emissive: shade_floor_emissive(color),
            ..default()
        });
        for index in 0..49 {
            commands.spawn((
                Piece { kind, index },
                Mesh3d(mesh.clone()),
                MeshMaterial3d(mat.clone()),
                Visibility::Hidden,
                RenderLayers::layer(TERRAIN_LAYER),
                VisibilityRange {
                    start_margin: 0.0..0.0,
                    end_margin: 5.5..8.0,
                    use_aabb: false,
                },
            ));
        }
    };
    // Ribbed fan, with the narrow hinge just buried in the sand.
    for (kind, color) in [Color::srgb_u8(252, 231, 194), Color::srgb_u8(224, 153, 125)]
        .into_iter()
        .enumerate()
    {
        let mut b = Builder::default();
        oval(
            &mut b,
            Vec3::new(0., 0.005, 0.01),
            Vec3::new(0.064, 0.023, 0.052),
        );
        for i in -5..=5 {
            let a = i as f32 * 0.19;
            taper(
                &mut b,
                Vec3::new(0., 0.012, -0.044),
                Vec3::new(a.sin() * 0.088, 0.018, a.cos() * 0.105 - 0.044),
                0.005,
                0.011,
            );
        }
        add(kind, b, color);
    }
    let mut crab = Builder::default();
    let mut eyes = Builder::default();
    oval(&mut crab, Vec3::Y * 0.05, Vec3::new(0.085, 0.039, 0.064));
    for s in [-1., 1.] {
        let p = |x: f32, y, z| Vec3::new(s * x, y, z);
        for i in 0..4 {
            let z = i as f32 * 0.029 - 0.052;
            let knee = p(0.118, 0.059, z * 1.6);
            taper(&mut crab, p(0.056, 0.045, z), knee, 0.012, 0.009);
            taper(&mut crab, knee, p(0.156, 0., z * 2.1), 0.009, 0.003);
        }
        taper(
            &mut crab,
            p(0.05, 0.04, 0.035),
            p(0.104, 0.07, 0.09),
            0.013,
            0.018,
        );
        oval(
            &mut crab,
            p(0.104, 0.07, 0.09),
            Vec3::new(0.031, 0.025, 0.029),
        );
        for d in [-1., 1.] {
            taper(
                &mut crab,
                p(0.104 + d * 0.016, 0.07, 0.101),
                p(0.085 + d * 0.009, 0.085, 0.147),
                0.013,
                0.003,
            );
        }
        taper(
            &mut crab,
            p(0.03, 0.065, 0.039),
            p(0.035, 0.095, 0.05),
            0.008,
            0.006,
        );
        oval(&mut eyes, p(0.035, 0.095, 0.05), Vec3::splat(0.011));
    }
    add(2, crab, Color::srgb_u8(189, 76, 42));
    add(2, eyes, Color::srgb_u8(28, 20, 16));
}

#[derive(Default)]
struct Patch {
    grid: Weak<RegionGrid>,
    cell: IVec2,
    items: [Vec<(DVec3, Quat, f32)>; 3],
}
impl Patch {
    fn refresh(&mut self, v: &PlantView) {
        let cell = (v.camera_local_m.xz() / 3.).floor().as_ivec2();
        if self.cell == cell && std::ptr::eq(self.grid.as_ptr(), Arc::as_ptr(&v.grid)) {
            return;
        }
        self.grid = Arc::downgrade(&v.grid);
        self.cell = cell;
        for list in &mut self.items {
            list.clear();
        }
        let age = v.grid.spec.snapshot.0;
        if age > 500e6 {
            return;
        }
        // Three whole cells beyond the camera cell cover the entire fade radius.
        for dz in -3..=3 {
            for dx in -3..=3 {
                let c = cell + IVec2::new(dx, dz);
                let mut seed =
                    (c.x as u32).wrapping_mul(0x9e3779b9) ^ (c.y as u32).wrapping_mul(0x85ebca6b);
                let mut random = || {
                    seed = seed.wrapping_add(0x9e3779b9);
                    let mut n = seed;
                    n = (n ^ (n >> 16)).wrapping_mul(0x7feb352d);
                    n = (n ^ (n >> 15)).wrapping_mul(0x846ca68b);
                    f64::from(n ^ (n >> 16)) / 4294967296.
                };
                let x = (f64::from(c.x) + random()) * 3.;
                let z = (f64::from(c.y) + random()) * 3.;
                if !beach_sand(&v.grid, x, z) {
                    continue;
                }
                let ground = |x, z| drawn_ground_m(&v.grid, &v.settings, x, z, 0);
                let h = ground(x, z);
                if h <= blended_water(&v.grid, x, z).level_m.max(0.) {
                    continue;
                }
                let normal = Vec3::new(
                    ground(x - 0.1, z) - ground(x + 0.1, z),
                    0.2,
                    ground(x, z - 0.1) - ground(x, z + 0.1),
                )
                .normalize();
                if normal.y < 0.97 {
                    continue;
                }
                let roll = random();
                let kind = if roll < 0.14 && age <= 150e6 {
                    2
                } else if roll < 0.46 {
                    1
                } else {
                    0
                };
                let rot = Quat::from_rotation_arc(Vec3::Y, normal)
                    * Quat::from_rotation_y(random() as f32 * std::f32::consts::TAU);
                self.items[kind].push((
                    DVec3::new(x, h as f64, z),
                    rot,
                    0.65 + random() as f32 * 0.55,
                ));
            }
        }
    }
}
fn draw(
    view: Option<Res<PlantView>>,
    origin: Res<RenderOrigin>,
    mut patch: Local<Patch>,
    mut pieces: Query<(&Piece, &mut Transform, &mut Visibility)>,
) {
    let active = view.filter(|v| v.camera_local_m.y.abs() < 12.);
    if let Some(v) = &active {
        patch.refresh(v);
    }
    for (piece, mut t, mut vis) in &mut pieces {
        if let Some(&(p, rotation, size)) = active
            .as_ref()
            .and_then(|_| patch.items[piece.kind].get(piece.index))
        {
            t.set_if_neq(Transform {
                translation: origin.to_render(p),
                rotation,
                scale: Vec3::splat(size),
            });
            vis.set_if_neq(Visibility::Inherited);
        } else {
            vis.set_if_neq(Visibility::Hidden);
        }
    }
}
