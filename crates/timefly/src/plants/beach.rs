//! Small details on the lower sandy foreshore, visible only within eight metres.
use crate::render_origin::{RenderOrigin, RenderOriginSystems};
use crate::scene::PlantView;
use crate::scene::{TERRAIN_LAYER, shade_floor_emissive};
use bevy::{
    camera::visibility::{RenderLayers, VisibilityRange},
    math::DVec3,
    prelude::*,
    transform::TransformSystems,
};
use std::sync::{Arc, Weak};
use timefly_core::{
    deep_time::YearsBp,
    region::grid::RegionGrid,
    terrain::{blended_water, drawn_ground_m},
    vegetation::place::beach_sand,
};
use timefly_landmarks::geometry::{Builder, oval, taper};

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
            alpha_mode: crate::scene::FADES,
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
/// One detail on the sand: where it lies, how it is turned, and its size.
type Item = (DVec3, Quat, f32);

impl Patch {
    fn refresh(&mut self, v: &PlantView) {
        let cell = (v.camera_local_m.xz() / 3.).floor().as_ivec2();
        if self.cell == cell && std::ptr::eq(self.grid.as_ptr(), Arc::as_ptr(&v.grid)) {
            return;
        }
        self.grid = Arc::downgrade(&v.grid);
        self.cell = cell;
        let age = v.grid.spec.snapshot;
        self.items = if age.0 > 500e6 {
            Default::default()
        } else {
            items_round(v, cell, age)
        };
    }
}

/// The details of the cells round `cell`: three whole cells beyond it cover the entire fade
/// radius.
fn items_round(v: &PlantView, cell: IVec2, age: YearsBp) -> [Vec<Item>; 3] {
    let mut items: [Vec<Item>; 3] = Default::default();
    for dz in -3..=3 {
        for dx in -3..=3 {
            if let Some((kind, item)) = item_in(v, cell + IVec2::new(dx, dz), age) {
                items[kind].push(item);
            }
        }
    }
    items
}

/// The detail in cell `c` (its kind and placing), if one lies on dry, level beach sand there.
fn item_in(v: &PlantView, c: IVec2, age: YearsBp) -> Option<(usize, Item)> {
    let mut random = cell_random(c);
    let x = (f64::from(c.x) + random()) * 3.;
    let z = (f64::from(c.y) + random()) * 3.;
    if !beach_sand(&v.grid, x, z) {
        return None;
    }
    let ground = |x, z| drawn_ground_m(&v.grid, &v.settings, x, z, 0);
    let h = ground(x, z);
    if h <= blended_water(&v.grid, x, z).level_m.max(0.) {
        return None;
    }
    let normal = Vec3::new(
        ground(x - 0.1, z) - ground(x + 0.1, z),
        0.2,
        ground(x, z - 0.1) - ground(x, z + 0.1),
    )
    .normalize();
    if normal.y < 0.97 {
        return None;
    }
    let kind = kind_of(random(), age);
    let rot = Quat::from_rotation_arc(Vec3::Y, normal)
        * Quat::from_rotation_y(random() as f32 * std::f32::consts::TAU);
    let size = 0.65 + random() as f32 * 0.55;
    Some((kind, (DVec3::new(x, h as f64, z), rot, size)))
}

/// Cell `c`'s stream of uniform numbers in 0..1.
fn cell_random(c: IVec2) -> impl FnMut() -> f64 {
    let mut seed = (c.x as u32).wrapping_mul(0x9e3779b9) ^ (c.y as u32).wrapping_mul(0x85ebca6b);
    move || {
        seed = seed.wrapping_add(0x9e3779b9);
        let mut n = seed;
        n = (n ^ (n >> 16)).wrapping_mul(0x7feb352d);
        n = (n ^ (n >> 15)).wrapping_mul(0x846ca68b);
        f64::from(n ^ (n >> 16)) / 4294967296.
    }
}

/// The detail a `roll` (0..1) gives: a crab (2) from the Cretaceous on, else a pale or a pink
/// shell (0, 1).
fn kind_of(roll: f64, age: YearsBp) -> usize {
    if roll < 0.14 && age.0 <= 150e6 {
        2
    } else if roll < 0.46 {
        1
    } else {
        0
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn setup_spawns_49_hidden_pieces_of_each_kind() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .add_systems(Startup, setup);
        app.update();
        let mut counts = [0; 3];
        for (piece, vis) in app
            .world_mut()
            .query::<(&Piece, &Visibility)>()
            .iter(app.world())
        {
            counts[piece.kind] += 1;
            assert_eq!(*vis, Visibility::Hidden);
        }
        // Two shells and a crab; the crab's eyes are a second piece of its kind.
        assert_eq!(counts, [49, 49, 98]);
    }

    #[test]
    fn crabs_scuttle_only_from_the_cretaceous_on() {
        assert_eq!(kind_of(0.1, YearsBp(100e6)), 2);
        assert_eq!(kind_of(0.1, YearsBp(200e6)), 1);
        assert_eq!(kind_of(0.3, YearsBp(100e6)), 1);
        assert_eq!(kind_of(0.5, YearsBp(100e6)), 0);
    }

    #[test]
    fn a_cells_stream_is_uniform_and_its_own() {
        let mut a = cell_random(IVec2::new(3, -7));
        let draws: Vec<f64> = (0..2000).map(|_| a()).collect();
        assert!(draws.iter().all(|r| (0.0..1.0).contains(r)));
        let mean = draws.iter().sum::<f64>() / draws.len() as f64;
        assert!((mean - 0.5).abs() < 0.03, "{mean}");
        let mut again = cell_random(IVec2::new(3, -7));
        assert_eq!(again(), draws[0]);
        let mut other = cell_random(IVec2::new(4, -7));
        assert_ne!(other(), draws[0]);
    }
}
