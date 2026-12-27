//! Small details on the lower foreshore, visible only within eight metres: shells on sand,
//! patches of pebbles on shingle. The crabs walk ([`crate::underwater`]).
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
    region::grid::RegionGrid,
    terrain::{blended_water, drawn_ground_m},
    vegetation::place::{beach_sand, beach_shingle},
};
use timefly_landmarks::geometry::{Builder, oval, taper};

pub(super) fn install(app: &mut App) {
    app.add_systems(Startup, setup).add_systems(
        PostUpdate,
        draw.after(RenderOriginSystems)
            .before(TransformSystems::Propagate),
    );
}
/// The kinds of detail: a pale shell, a pink one and a patch of pebbles.
const KINDS: usize = 3;
const PEBBLES: usize = 2;
/// The pebbles in a patch, and its half-width (m): a little over half a cell, so patches meet.
const PEBBLE_COUNT: i32 = 110;
const PEBBLE_REACH_M: f32 = 1.7;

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
    for (tone, color) in [
        Color::srgb_u8(146, 139, 128),
        Color::srgb_u8(104, 104, 106),
        Color::srgb_u8(163, 128, 100),
    ]
    .into_iter()
    .enumerate()
    {
        add(PEBBLES, pebbles(tone as i32), color);
    }
}

/// One tone's share of a patch of pebbles: rounded, flattened stones 6 to 26 cm long, small ones
/// the most, bedded shallowly enough to show over the ground's own unevenness.
fn pebbles(tone: i32) -> Builder {
    let mut b = Builder::default();
    for i in (tone..PEBBLE_COUNT).step_by(3) {
        let mut random = cell_random(IVec2::new(i, 0x5b1e));
        let mut unit = || random() as f32;
        let half = 0.03 + 0.1 * unit() * unit();
        let at = |u: f32| (2.0 * u - 1.0) * PEBBLE_REACH_M;
        let radii = Vec3::new(
            half,
            half * (0.45 + 0.25 * unit()),
            half * (0.6 + 0.4 * unit()),
        );
        let centre = Vec3::new(at(unit()), radii.y * 0.6, at(unit()));
        oval(&mut b, centre, radii);
    }
    b
}

#[derive(Default)]
struct Patch {
    grid: Weak<RegionGrid>,
    cell: IVec2,
    items: [Vec<(DVec3, Quat, f32)>; KINDS],
}
/// One detail on the shore: where it lies, how it is turned, and its size.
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
            items_round(v, cell)
        };
    }
}

/// The details of the cells round `cell`: three whole cells beyond it cover the entire fade
/// radius.
fn items_round(v: &PlantView, cell: IVec2) -> [Vec<Item>; KINDS] {
    let mut items: [Vec<Item>; KINDS] = Default::default();
    for dz in -3..=3 {
        for dx in -3..=3 {
            if let Some((kind, item)) = item_in(v, cell + IVec2::new(dx, dz)) {
                items[kind].push(item);
            }
        }
    }
    items
}

/// The detail in cell `c` (its kind and placing), if one lies on dry, level sand or on shingle
/// there.
fn item_in(v: &PlantView, c: IVec2) -> Option<(usize, Item)> {
    let mut random = cell_random(c);
    let x = (f64::from(c.x) + random()) * 3.;
    let z = (f64::from(c.y) + random()) * 3.;
    let shingle = beach_shingle(&v.grid, x, z);
    if !shingle && !beach_sand(&v.grid, x, z) {
        return None;
    }
    let ground = |x, z| drawn_ground_m(&v.grid, &v.settings, x, z, 0);
    let h = ground(x, z);
    // Pebbles lie under the water's edge too.
    if !shingle && h <= blended_water(&v.grid, x, z).level_m.max(0.) {
        return None;
    }
    // A patch of pebbles lies along the beach, a shell on the ground under it.
    let span = if shingle { 1.2 } else { 0.1 };
    let normal = Vec3::new(
        ground(x - span, z) - ground(x + span, z),
        2.0 * span as f32,
        ground(x, z - span) - ground(x, z + span),
    )
    .normalize();
    if normal.y < 0.97 {
        return None;
    }
    let roll = random();
    let kind = if shingle { PEBBLES } else { kind_of(roll) };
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

/// The detail a `roll` (0..1) gives: a pale or a pink shell (0, 1).
fn kind_of(roll: f64) -> usize {
    usize::from(roll < 0.46)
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
        let mut counts = [0; KINDS];
        for (piece, vis) in app
            .world_mut()
            .query::<(&Piece, &Visibility)>()
            .iter(app.world())
        {
            counts[piece.kind] += 1;
            assert_eq!(*vis, Visibility::Hidden);
        }
        // Two shells, and the pebbles' three tones.
        assert_eq!(counts, [49, 49, 147]);
    }

    #[test]
    fn a_patch_of_pebbles_lies_low_and_within_its_reach() {
        let patches = [0, 1, 2].map(pebbles);
        for p in patches.iter().flat_map(|b| b.positions()) {
            assert!(p.x.abs() < PEBBLE_REACH_M + 0.14 && p.z.abs() < PEBBLE_REACH_M + 0.14);
            assert!((-0.05..0.16).contains(&p.y), "{p}");
        }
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

    #[test]
    fn item_in_places_shells_on_sand_and_pebbles_on_shingle() {
        use timefly_core::deep_time::YearsBp;
        use timefly_core::geo::RenderDir;
        use timefly_core::region::grid::{
            Field, RegionSpec, SURFACE_SHORE, encode_continent_shore,
        };
        use timefly_core::region::shore::ShoreLevels;
        use timefly_core::terrain::LodSettings;
        let make_view = |elev: f32, water: f32, shore: u8, shingle: u8| {
            let res = 8u32;
            let n = (res * res) as usize;
            let mut f = Field::dry(res, 64.0, vec![elev; n], vec![[0, 0, 0, shore]; n]);
            f.water_level_m_mut().fill(water);
            if shingle > 0 {
                let b = encode_continent_shore(0, ShoreLevels { rock: 0, shingle });
                for e in f.ecology_mut() {
                    e[1] = b;
                }
            }
            PlantView {
                grid: Arc::new(RegionGrid {
                    spec: RegionSpec::new(RenderDir(DVec3::Y), YearsBp(0.0), 0),
                    inner: f.clone(),
                    apron: f,
                    boulders: Vec::new(),
                }),
                settings: LodSettings::region(),
                camera_local_m: DVec3::new(0.0, 2.0, 0.0),
                heading: bevy::math::DVec2::Y,
            }
        };
        let sand = make_view(0.5, 0.0, SURFACE_SHORE, 0);
        let found_sand = item_in(&sand, IVec2::ZERO).expect("shell on dry sand");
        assert!(found_sand.0 < PEBBLES);
        let shingle = make_view(0.5, 0.0, SURFACE_SHORE, 3);
        let found_pebbles = item_in(&shingle, IVec2::ZERO).expect("pebbles on shingle");
        assert_eq!(found_pebbles.0, PEBBLES);
        let dry_inland = make_view(10.0, 0.0, 0, 0);
        assert!(item_in(&dry_inland, IVec2::ZERO).is_none());
        let wet_sand = make_view(0.5, 1.0, SURFACE_SHORE, 0);
        assert!(item_in(&wet_sand, IVec2::ZERO).is_none());
    }
}
