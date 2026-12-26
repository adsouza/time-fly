//! Procedural sandcastles on dry, modern-era sandy beaches.
use crate::render_origin::{RenderOrigin, RenderOriginSystems};
use crate::scene::{PlantView, TERRAIN_LAYER, shade_floor_emissive};
use crate::settlement::SettlementTiles;
use bevy::{
    camera::visibility::{RenderLayers, VisibilityRange},
    math::DVec3,
    prelude::*,
    transform::TransformSystems,
};
use std::sync::{Arc, Weak};
use timefly_core::{
    deep_time::{CalendarYear, YearsBp},
    region::grid::RegionGrid,
    terrain::{blended_water, drawn_ground_m},
    vegetation::{lattice::TileRect, place::dry_beach_sand},
};
use timefly_geom::{Builder, coloured_mesh, taper};

const CELL_M: f64 = 22.0;
const RADIUS_CELLS: i32 = 3;
const SLOTS_PER_KIND: usize = 49;
const OCCUPANCY: f64 = 0.38;
const ACTIVE_HEIGHT_M: f64 = 65.0;
const VISIBILITY_END_RANGE: std::ops::Range<f32> = 38.0..52.0;
const SEASIDE_START: CalendarYear = CalendarYear(1850);

const CASTLE_SAND: [u8; 3] = [198, 168, 116];
const MOUND_SAND: [u8; 3] = [174, 145, 96];
const RECESS_SAND: [u8; 3] = [120, 95, 62];
const STICK: [u8; 3] = [118, 86, 56];
const FLAG_RED: [u8; 3] = [216, 56, 46];
const FLAG_YELLOW: [u8; 3] = [234, 184, 42];
const FLAG_BLUE: [u8; 3] = [44, 122, 210];
const TOY_CORAL: [u8; 3] = [218, 72, 58];

pub(super) fn install(app: &mut App) {
    app.add_systems(Startup, setup).add_systems(
        PostUpdate,
        draw.after(RenderOriginSystems)
            .before(TransformSystems::Propagate),
    );
}

#[derive(Component)]
struct Sandcastle {
    kind: usize,
    index: usize,
}

/// One placed sandcastle: world-local anchor, yaw rotation, and uniform scale.
type Item = (DVec3, Quat, f32);

enum CellOutcome {
    Empty,
    Pending,
    Placed(usize, Item),
}

fn sandcastle_era(age: YearsBp) -> bool {
    age.year() >= SEASIDE_START
}

/// Broad tamped base mound extending below `y = 0` so slopes never leave the castle floating.
fn mound(b: &mut Builder, r_bot: f32, r_top: f32, top_y: f32) {
    taper(b, Vec3::Y * -0.14, Vec3::Y * top_y, r_bot, r_top);
}

/// `count` merlon blocks arranged evenly around a circle at `centre`.
fn merlons_ring(b: &mut Builder, centre: Vec3, radius: f32, count: usize, size: Vec3) {
    for i in 0..count {
        let a = std::f32::consts::TAU * i as f32 / count as f32;
        let pos = centre + Vec3::new(a.sin() * radius, size.y * 0.5, a.cos() * radius);
        b.cuboid(pos, size, Quat::from_rotation_y(a));
    }
}

/// `count` merlon blocks spaced evenly along the straight line from `start` to `end`.
fn merlons_line(b: &mut Builder, start: Vec3, end: Vec3, count: usize, size: Vec3) {
    let dir = (end - start).normalize_or(Vec3::X);
    let rot = Quat::from_rotation_y(dir.x.atan2(dir.z));
    for i in 0..count {
        let t = if count > 1 {
            i as f32 / (count - 1) as f32
        } else {
            0.5
        };
        let pos = start.lerp(end, t) + Vec3::Y * (size.y * 0.5);
        b.cuboid(pos, size, rot);
    }
}

/// Driftwood flagstick with a thin closed pennant near the top.
fn pennant(stick: &mut Builder, flag: &mut Builder, base: Vec3, height: f32) {
    let top = base + Vec3::Y * height;
    taper(stick, base, top, 0.009, 0.006);
    // Use a thin 3D wedge/cuboid pair so the pennant stays visible from both sides.
    let mid_y = top.y - 0.036;
    flag.cuboid(
        Vec3::new(base.x + 0.045, mid_y, base.z),
        Vec3::new(0.088, 0.056, 0.009),
        Quat::IDENTITY,
    );
    flag.cuboid(
        Vec3::new(base.x + 0.105, mid_y, base.z),
        Vec3::new(0.038, 0.032, 0.008),
        Quat::IDENTITY,
    );
}

/// Small tapered beach pail, either upright (with a dark interior recess) or upturned.
fn bucket(toy: &mut Builder, dark: &mut Builder, pos: Vec3, upright: bool) {
    let (r_bot, r_top) = if upright {
        (0.062, 0.090)
    } else {
        (0.090, 0.062)
    };
    let top = pos + Vec3::Y * 0.17;
    taper(toy, pos - Vec3::Y * 0.02, top, r_bot, r_top);
    if upright {
        taper(
            dark,
            pos + Vec3::Y * 0.145,
            pos + Vec3::Y * 0.174,
            0.072,
            0.075,
        );
    }
}

/// Small angled toy spade planted into the sand mound.
fn spade(toy: &mut Builder, pos: Vec3) {
    let tilt = Quat::from_rotation_z(-0.28) * Quat::from_rotation_y(0.45);
    let grip = pos + tilt * (Vec3::Y * 0.30);
    taper(toy, pos + Vec3::Y * 0.04, grip, 0.011, 0.010);
    toy.cuboid(
        grip + tilt * (Vec3::Y * 0.02),
        Vec3::new(0.072, 0.018, 0.020),
        tilt,
    );
    toy.cuboid(
        pos + tilt * (Vec3::Y * 0.045),
        Vec3::new(0.095, 0.105, 0.014),
        tilt,
    );
}

fn fortress_mesh() -> Mesh {
    let (mut sand, mut mound_b, mut dark) =
        (Builder::default(), Builder::default(), Builder::default());
    let (mut stick, mut flag, mut toy) =
        (Builder::default(), Builder::default(), Builder::default());
    mound(&mut mound_b, 0.72, 0.56, 0.06);

    // Square curtain walls with merlons.
    let wall_y = 0.12;
    let wall_h = 0.24;
    let wall_t = 0.11;
    let span = 0.68;
    let wall_defs = [
        (
            Vec3::new(0.0, wall_y, 0.34),
            Vec3::new(span, wall_h, wall_t),
            Vec3::new(-0.22, 0.24, 0.34),
            Vec3::new(0.22, 0.24, 0.34),
        ),
        (
            Vec3::new(0.0, wall_y, -0.34),
            Vec3::new(span, wall_h, wall_t),
            Vec3::new(-0.22, 0.24, -0.34),
            Vec3::new(0.22, 0.24, -0.34),
        ),
        (
            Vec3::new(0.34, wall_y, 0.0),
            Vec3::new(wall_t, wall_h, span),
            Vec3::new(0.34, 0.24, -0.22),
            Vec3::new(0.34, 0.24, 0.22),
        ),
        (
            Vec3::new(-0.34, wall_y, 0.0),
            Vec3::new(wall_t, wall_h, span),
            Vec3::new(-0.34, 0.24, -0.22),
            Vec3::new(-0.34, 0.24, 0.22),
        ),
    ];
    for (centre, size, a, b) in wall_defs {
        sand.cuboid(centre, size, Quat::IDENTITY);
        merlons_line(&mut sand, a, b, 3, Vec3::new(0.068, 0.056, 0.068));
    }

    // Four tapered corner turrets.
    for sx in [-1.0f32, 1.0] {
        for sz in [-1.0f32, 1.0] {
            let base = Vec3::new(sx * 0.36, -0.06, sz * 0.36);
            taper(
                &mut sand,
                base,
                Vec3::new(sx * 0.36, 0.44, sz * 0.36),
                0.14,
                0.115,
            );
            merlons_ring(
                &mut sand,
                Vec3::new(sx * 0.36, 0.44, sz * 0.36),
                0.082,
                4,
                Vec3::new(0.052, 0.055, 0.052),
            );
        }
    }

    // Central keep and red pennant.
    sand.cuboid(
        Vec3::new(0.0, 0.29, 0.0),
        Vec3::new(0.30, 0.58, 0.30),
        Quat::IDENTITY,
    );
    for sx in [-1.0f32, 1.0] {
        for sz in [-1.0f32, 1.0] {
            sand.cuboid(
                Vec3::new(sx * 0.115, 0.61, sz * 0.115),
                Vec3::new(0.068, 0.06, 0.068),
                Quat::IDENTITY,
            );
        }
    }
    pennant(&mut stick, &mut flag, Vec3::new(0.0, 0.58, 0.0), 0.24);

    // Gatehouse doorway recess on +Z wall and upright blue bucket beside the castle.
    dark.cuboid(
        Vec3::new(0.0, 0.11, 0.398),
        Vec3::new(0.11, 0.16, 0.02),
        Quat::IDENTITY,
    );
    bucket(&mut toy, &mut dark, Vec3::new(0.54, 0.0, 0.40), true);

    coloured_mesh([
        (sand, CASTLE_SAND),
        (mound_b, MOUND_SAND),
        (dark, RECESS_SAND),
        (stick, STICK),
        (flag, FLAG_RED),
        (toy, FLAG_BLUE),
    ])
}

fn turret_mesh() -> Mesh {
    let (mut sand, mut mound_b, mut dark) =
        (Builder::default(), Builder::default(), Builder::default());
    let (mut stick, mut flag, mut toy) =
        (Builder::default(), Builder::default(), Builder::default());
    mound(&mut mound_b, 0.64, 0.48, 0.07);

    // Tall central tapered tower with conical spire.
    taper(&mut sand, Vec3::Y * -0.04, Vec3::Y * 0.52, 0.23, 0.17);
    taper(&mut sand, Vec3::Y * 0.52, Vec3::Y * 0.78, 0.19, 0.015);
    pennant(&mut stick, &mut flag, Vec3::new(0.0, 0.76, 0.0), 0.20);

    // Three flanking turrets with conical caps.
    let heights = [0.34f32, 0.40, 0.30];
    for (i, h) in heights.into_iter().enumerate() {
        let a = std::f32::consts::TAU * i as f32 / 3.0 + 0.52;
        let x = a.sin() * 0.30;
        let z = a.cos() * 0.30;
        taper(
            &mut sand,
            Vec3::new(x, -0.04, z),
            Vec3::new(x, h, z),
            0.125,
            0.095,
        );
        taper(
            &mut sand,
            Vec3::new(x, h, z),
            Vec3::new(x, h + 0.16, z),
            0.11,
            0.014,
        );
    }

    // Arched doorway recess and narrow upper windows on the central tower.
    dark.cuboid(
        Vec3::new(0.0, 0.14, 0.215),
        Vec3::new(0.10, 0.16, 0.025),
        Quat::IDENTITY,
    );
    dark.cuboid(
        Vec3::new(0.0, 0.40, 0.185),
        Vec3::new(0.042, 0.075, 0.022),
        Quat::IDENTITY,
    );
    dark.cuboid(
        Vec3::new(0.185, 0.36, 0.0),
        Vec3::new(0.022, 0.070, 0.042),
        Quat::IDENTITY,
    );
    dark.cuboid(
        Vec3::new(-0.185, 0.36, 0.0),
        Vec3::new(0.022, 0.070, 0.042),
        Quat::IDENTITY,
    );

    // Toy spade stuck into the mound.
    spade(&mut toy, Vec3::new(-0.44, 0.02, 0.28));

    coloured_mesh([
        (sand, CASTLE_SAND),
        (mound_b, MOUND_SAND),
        (dark, RECESS_SAND),
        (stick, STICK),
        (flag, FLAG_YELLOW),
        (toy, TOY_CORAL),
    ])
}

fn bucket_castle_mesh() -> Mesh {
    let (mut sand, mut mound_b, mut dark) =
        (Builder::default(), Builder::default(), Builder::default());
    let (mut stick, mut flag, mut toy) =
        (Builder::default(), Builder::default(), Builder::default());
    mound(&mut mound_b, 0.54, 0.40, 0.05);

    // Low outer ring of bastions with an open front gap (+Z).
    for i in 0..6 {
        let a = std::f32::consts::PI * 0.26 + i as f32 * (std::f32::consts::TAU * 0.74 / 5.0);
        let p = Vec3::new(a.sin() * 0.34, 0.08, a.cos() * 0.34);
        let rot = Quat::from_rotation_y(a);
        sand.cuboid(p, Vec3::new(0.15, 0.14, 0.09), rot);
        sand.cuboid(p + Vec3::Y * 0.095, Vec3::new(0.068, 0.055, 0.068), rot);
    }

    // Twin upturned-bucket towers linked by a short wall with a dark doorway recess.
    taper(
        &mut sand,
        Vec3::new(-0.16, -0.04, -0.02),
        Vec3::new(-0.16, 0.48, -0.02),
        0.15,
        0.11,
    );
    taper(
        &mut sand,
        Vec3::new(0.16, -0.04, 0.02),
        Vec3::new(0.16, 0.38, 0.02),
        0.145,
        0.11,
    );
    merlons_ring(
        &mut sand,
        Vec3::new(-0.16, 0.48, -0.02),
        0.082,
        4,
        Vec3::new(0.048, 0.048, 0.048),
    );
    merlons_ring(
        &mut sand,
        Vec3::new(0.16, 0.38, 0.02),
        0.080,
        4,
        Vec3::new(0.046, 0.046, 0.046),
    );
    sand.cuboid(
        Vec3::new(0.0, 0.15, 0.0),
        Vec3::new(0.24, 0.26, 0.12),
        Quat::IDENTITY,
    );
    dark.cuboid(
        Vec3::new(0.0, 0.10, 0.064),
        Vec3::new(0.085, 0.13, 0.02),
        Quat::IDENTITY,
    );

    pennant(&mut stick, &mut flag, Vec3::new(-0.16, 0.48, -0.02), 0.20);
    bucket(&mut toy, &mut dark, Vec3::new(0.42, 0.0, -0.22), false);

    coloured_mesh([
        (sand, CASTLE_SAND),
        (mound_b, MOUND_SAND),
        (dark, RECESS_SAND),
        (stick, STICK),
        (flag, FLAG_BLUE),
        (toy, FLAG_YELLOW),
    ])
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let mat = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        emissive: shade_floor_emissive(Color::srgb(0.48, 0.41, 0.30)),
        perceptual_roughness: 0.96,
        alpha_mode: crate::scene::FADES,
        ..default()
    });
    let variants = [fortress_mesh(), turret_mesh(), bucket_castle_mesh()];
    for (kind, mesh) in variants.into_iter().enumerate() {
        let handle = meshes.add(mesh);
        for index in 0..SLOTS_PER_KIND {
            commands.spawn((
                Sandcastle { kind, index },
                Mesh3d(handle.clone()),
                MeshMaterial3d(mat.clone()),
                Visibility::Hidden,
                RenderLayers::layer(TERRAIN_LAYER),
                VisibilityRange {
                    start_margin: 0.0..0.0,
                    end_margin: VISIBILITY_END_RANGE.clone(),
                    use_aabb: false,
                },
            ));
        }
    }
}

#[derive(Default)]
struct Patch {
    grid: Weak<RegionGrid>,
    cell: IVec2,
    settled: bool,
    items: [Vec<Item>; 3],
}

impl Patch {
    fn refresh(&mut self, v: &PlantView, settlements: Option<&SettlementTiles>) {
        let cell = (v.camera_local_m.xz() / CELL_M).floor().as_ivec2();
        if self.settled
            && self.cell == cell
            && std::ptr::eq(self.grid.as_ptr(), Arc::as_ptr(&v.grid))
        {
            return;
        }
        self.grid = Arc::downgrade(&v.grid);
        self.cell = cell;
        if !sandcastle_era(v.grid.spec.snapshot) {
            self.items = Default::default();
            self.settled = true;
            return;
        }
        let mut items: [Vec<Item>; 3] = Default::default();
        let mut pending = false;
        for dz in -RADIUS_CELLS..=RADIUS_CELLS {
            for dx in -RADIUS_CELLS..=RADIUS_CELLS {
                match castle_in(v, settlements, cell + IVec2::new(dx, dz)) {
                    CellOutcome::Empty => {}
                    CellOutcome::Pending => pending = true,
                    CellOutcome::Placed(kind, item) => items[kind].push(item),
                }
            }
        }
        self.items = items;
        self.settled = !pending;
    }
}

fn castle_in(v: &PlantView, settlements: Option<&SettlementTiles>, c: IVec2) -> CellOutcome {
    let mut random = cell_random(c);
    if random() >= OCCUPANCY {
        return CellOutcome::Empty;
    }
    let x = (f64::from(c.x) + 0.15 + random() * 0.70) * CELL_M;
    let z = (f64::from(c.y) + 0.15 + random() * 0.70) * CELL_M;
    if !dry_beach_sand(&v.grid, x, z) {
        return CellOutcome::Empty;
    }
    let rect = TileRect {
        min_m: [x - 1.0, z - 1.0],
        size_m: 2.0,
    };
    match settlements.map(|t| t.field_for(rect, &v.grid)) {
        Some(None) => return CellOutcome::Pending,
        Some(Some(Some(f))) if f.reserved(x, z) => return CellOutcome::Empty,
        _ => {}
    }
    let ground = |px, pz| drawn_ground_m(&v.grid, &v.settings, px, pz, 0);
    let h = ground(x, z);
    if h <= blended_water(&v.grid, x, z).level_m.max(0.0) + 0.05 {
        return CellOutcome::Empty;
    }
    let normal = Vec3::new(
        ground(x - 0.5, z) - ground(x + 0.5, z),
        1.0,
        ground(x, z - 0.5) - ground(x, z + 0.5),
    )
    .normalize();
    if normal.y < 0.975 {
        return CellOutcome::Empty;
    }
    let kind = (random() * 3.0).floor().min(2.0) as usize;
    let rot = Quat::from_rotation_y(random() as f32 * std::f32::consts::TAU);
    let size = 0.80 + random() as f32 * 0.45;
    CellOutcome::Placed(kind, (DVec3::new(x, f64::from(h), z), rot, size))
}

/// Cell `c`'s deterministic stream of uniform numbers in `0..1`.
fn cell_random(c: IVec2) -> impl FnMut() -> f64 {
    let mut seed = 0x5a4d_ca57u32
        ^ (c.x as u32).wrapping_mul(0x9e37_79b9)
        ^ (c.y as u32).wrapping_mul(0x85eb_ca6b);
    move || {
        seed = seed.wrapping_add(0x9e37_79b9);
        let mut n = seed;
        n = (n ^ (n >> 16)).wrapping_mul(0x7feb_352d);
        n = (n ^ (n >> 15)).wrapping_mul(0x846c_a68b);
        f64::from(n ^ (n >> 16)) / 4_294_967_296.0
    }
}

fn draw(
    view: Option<Res<PlantView>>,
    settlements: Option<Res<SettlementTiles>>,
    origin: Res<RenderOrigin>,
    mut patch: Local<Patch>,
    mut castles: Query<(&Sandcastle, &mut Transform, &mut Visibility)>,
) {
    let active = view.filter(|v| v.camera_local_m.y.abs() < ACTIVE_HEIGHT_M);
    if let Some(v) = &active {
        patch.refresh(v, settlements.as_deref());
    }
    for (castle, mut t, mut vis) in &mut castles {
        if let Some(&(p, rotation, size)) = active
            .as_ref()
            .and_then(|_| patch.items[castle.kind].get(castle.index))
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
    use bevy::math::DVec2;
    use bevy::mesh::VertexAttributeValues;
    use timefly_core::{
        region::{biome::BiomeClass, grid::SURFACE_SHORE},
        terrain::LodSettings,
    };

    #[test]
    fn setup_spawns_49_hidden_sandcastles_of_each_variant() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .add_systems(Startup, setup);
        app.update();
        let mut counts = [0usize; 3];
        let mut checked = [false; 3];
        let items: Vec<(usize, Visibility, Handle<Mesh>)> = app
            .world_mut()
            .query::<(&Sandcastle, &Visibility, &Mesh3d)>()
            .iter(app.world())
            .map(|(castle, vis, mesh3d)| (castle.kind, *vis, mesh3d.0.clone()))
            .collect();
        let meshes = app.world().resource::<Assets<Mesh>>();
        for (kind, vis, handle) in items {
            counts[kind] += 1;
            assert_eq!(vis, Visibility::Hidden);
            if !checked[kind] {
                checked[kind] = true;
                let mesh = meshes.get(&handle).expect("variant mesh present");
                let Some(VertexAttributeValues::Float32x3(pos)) =
                    mesh.attribute(Mesh::ATTRIBUTE_POSITION)
                else {
                    panic!("missing positions");
                };
                let Some(VertexAttributeValues::Float32x3(norm)) =
                    mesh.attribute(Mesh::ATTRIBUTE_NORMAL)
                else {
                    panic!("missing normals");
                };
                assert!(!pos.is_empty());
                assert!(mesh.attribute(Mesh::ATTRIBUTE_COLOR).is_some());
                let (mut min_y, mut max_y) = (f32::INFINITY, f32::NEG_INFINITY);
                for (p, n) in pos.iter().zip(norm) {
                    let pv = Vec3::from(*p);
                    let nv = Vec3::from(*n);
                    assert!(pv.is_finite() && nv.is_finite());
                    assert!((nv.length() - 1.0).abs() < 1e-3, "bad normal {nv:?}");
                    min_y = min_y.min(pv.y);
                    max_y = max_y.max(pv.y);
                }
                assert!(min_y < -0.05, "variant {} missing skirt: {min_y}", kind);
                assert!(
                    (0.55..=1.10).contains(&max_y),
                    "variant {} peak out of range: {max_y}",
                    kind
                );
            }
        }
        assert_eq!(counts, [SLOTS_PER_KIND; 3]);
    }

    #[test]
    fn sandcastles_appear_only_in_the_modern_seaside_era() {
        assert!(sandcastle_era(YearsBp(0.0)));
        for year in [1991, 1950, 1929, 1857, 1850] {
            assert!(sandcastle_era(CalendarYear(year).age()), "{year}");
        }
        for year in [1849, 1776] {
            assert!(!sandcastle_era(CalendarYear(year).age()), "{year}");
        }
        assert!(!sandcastle_era(YearsBp(10_000.0)));
        assert!(!sandcastle_era(YearsBp(100e6)));
    }

    #[test]
    fn cell_stream_is_deterministic_and_keeps_neighbors_apart() {
        let mut a = cell_random(IVec2::new(5, -9));
        let draws: Vec<f64> = (0..2000).map(|_| a()).collect();
        assert!(draws.iter().all(|r| (0.0..1.0).contains(r)));
        let mean = draws.iter().sum::<f64>() / draws.len() as f64;
        assert!((mean - 0.5).abs() < 0.03, "{mean}");
        let mut again = cell_random(IVec2::new(5, -9));
        assert_eq!(again(), draws[0]);
        let mut other = cell_random(IVec2::new(6, -9));
        assert_ne!(other(), draws[0]);

        let min_pos = (0.0 + 0.15) * CELL_M;
        let max_pos = (0.0 + 0.85) * CELL_M;
        let next_min_pos = (1.0 + 0.15) * CELL_M;
        assert!(next_min_pos - max_pos >= 6.0);
        assert!(max_pos - min_pos > 10.0);
    }

    #[test]
    fn draw_places_sandcastles_on_dry_sandy_beach_and_hides_when_high_or_past() {
        let beach_grid = |age: YearsBp| {
            let mut grid =
                crate::plants::tiles::tests::finland(age, BiomeClass::TemperateBroadleaf);
            let g = Arc::get_mut(&mut grid).unwrap();
            for f in [&mut g.inner, &mut g.apron] {
                f.elevation_m_mut().fill(0.7);
                f.water_level_m_mut().fill(0.0);
                for s in f.surface_mut() {
                    s[2] = 0;
                    s[3] = SURFACE_SHORE;
                }
                for e in f.ecology_mut() {
                    e[3] = 0;
                }
            }
            grid
        };
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .init_resource::<RenderOrigin>()
            .insert_resource(PlantView {
                grid: beach_grid(YearsBp(0.0)),
                settings: LodSettings::region(),
                camera_local_m: DVec3::new(0.0, 4.0, 0.0),
                heading: DVec2::X,
            })
            .add_systems(Startup, setup)
            .add_systems(PostUpdate, draw);
        app.update();

        let visible_grounded = |app: &mut App| {
            app.world_mut()
                .query::<(&Sandcastle, &Transform, &Visibility)>()
                .iter(app.world())
                .filter(|(_, t, vis)| {
                    **vis == Visibility::Inherited && (t.translation.y - 0.7).abs() < 0.05
                })
                .count()
        };
        let visible_total = |app: &mut App| {
            app.world_mut()
                .query::<(&Sandcastle, &Visibility)>()
                .iter(app.world())
                .filter(|(_, vis)| **vis == Visibility::Inherited)
                .count()
        };

        let placed = visible_grounded(&mut app);
        assert!(placed > 0, "expected sandcastles on dry sandy beach");
        assert_eq!(placed, visible_total(&mut app));

        // High camera hides all sandcastles.
        app.world_mut().resource_mut::<PlantView>().camera_local_m.y = 80.0;
        app.update();
        assert_eq!(visible_total(&mut app), 0);

        // Low camera in 1776 hides all sandcastles.
        {
            let mut view = app.world_mut().resource_mut::<PlantView>();
            view.camera_local_m.y = 4.0;
            view.grid = beach_grid(CalendarYear(1776).age());
        }
        app.update();
        assert_eq!(visible_total(&mut app), 0);
    }
}
