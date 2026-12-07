//! Close-up Venus flytraps. A ground tile owns its rosette and all three
//! independently triggered traps, including across render-origin shifts.
use super::{PlantTiles, PlantView, tiles::PlantTileSystems};
use crate::geometry::{Builder, coloured_mesh, oval, taper};
use crate::{
    fly_camera::FlyState,
    render_origin::{RenderOrigin, RenderOriginSystems},
    ships::shade_floor_emissive,
    terrain::TERRAIN_LAYER,
};
use bevy::{
    camera::visibility::{RenderLayers, VisibilityRange},
    math::DVec3,
    prelude::*,
    transform::TransformSystems,
};
use timefly_core::{
    geo::{geo_to_latlon, render_to_geo},
    terrain::{blended_water, drawn_ground_m, swash::swash_crest_m},
    vegetation::{
        kinds::{PlantKind, SizeClass},
        place::Plant,
    },
    worldgen::biome::BiomeClass,
};

const RANGE: f32 = 12.;
const SNAP: f64 = 0.12;
const RELEASE: f64 = 2.5;
const OPEN: f64 = 4.;
const HEADS: [Vec3; 3] = [
    Vec3::new(0., 0.236, -0.087),
    Vec3::new(-0.142, 0.132, 0.065),
    Vec3::new(0.137, 0.166, 0.073),
];

pub(super) fn install(app: &mut App) {
    app.add_systems(Startup, setup).add_systems(
        PostUpdate,
        (
            attach.after(PlantTileSystems),
            animate.after(RenderOriginSystems),
        )
            .chain()
            .before(TransformSystems::Propagate),
    );
}

#[derive(Default)]
struct Snap {
    start: Option<f64>,
    waiting_for_exit: bool,
}
impl Snap {
    fn step(&mut self, now: f64, distance: f64) -> f32 {
        if distance > 1.15 {
            self.waiting_for_exit = false;
        }
        if self.start.is_none() && !self.waiting_for_exit && distance < 0.78 {
            self.start = Some(now);
            self.waiting_for_exit = true;
        }
        let Some(start) = self.start else { return 0. };
        let age = now - start;
        let t = if age < SNAP {
            age / SNAP
        } else if age < RELEASE {
            1.
        } else if age < OPEN {
            (OPEN - age) / (OPEN - RELEASE)
        } else {
            self.start = None;
            0.
        };
        (t * t * (3. - 2. * t)) as f32
    }
}

#[derive(Component)]
struct Checked;
#[derive(Component)]
pub(super) struct Rosette {
    pub(super) at: DVec3,
    snaps: [Snap; 3],
    pub(super) closed: [f32; 3],
}
#[derive(Component)]
struct Lobe {
    root: Entity,
    head: usize,
    opposite: bool,
}
#[derive(Resource)]
struct Art {
    leaves: Handle<Mesh>,
    lobe: Handle<Mesh>,
    green: Handle<StandardMaterial>,
    coloured: Handle<StandardMaterial>,
}

fn leaves() -> Mesh {
    let mut b = Builder::default();
    for i in 0..7 {
        let dir = Quat::from_rotation_y(i as f32 * std::f32::consts::TAU / 7.) * Vec3::X;
        let tip = dir * 0.137 + Vec3::Y * 0.042;
        taper(&mut b, Vec3::ZERO, tip, 0.009, 0.018);
        oval(&mut b, tip, Vec3::new(0.053, 0.014, 0.048));
    }
    for hinge in HEADS {
        let knee = hinge * Vec3::new(0.79, 0.36, 0.79);
        taper(&mut b, Vec3::ZERO, knee, 0.018, 0.014);
        taper(&mut b, knee, hinge, 0.014, 0.008);
        oval(&mut b, hinge, Vec3::new(0.014, 0.009, 0.014));
    }
    b.mesh()
}

// Half an oval with a green lip, red inner face and interleaving marginal
// spines. Bake colours into one mesh so each moving half needs one entity.
fn lobe() -> Mesh {
    let mut b = Builder::default();
    let rim = |t: f32| {
        let (s, c) = (std::f32::consts::PI * t).sin_cos();
        Vec3::new(0.073 * s, 0.009 * s, 0.088 * c)
    };
    let mut red = Builder::default();
    let mut teeth = Builder::default();
    for i in 0..16 {
        let a = rim(i as f32 / 16.);
        let z = rim((i + 1) as f32 / 16.);
        let inset = |p: Vec3| p * 0.86;
        b.add(&[a, z, inset(a), inset(z)], &[[0, 1, 2], [2, 1, 3]]);
        b.add(&[Vec3::new(0., -0.006, 0.), z, a], &[[0, 1, 2]]);
        red.add(&[Vec3::ZERO, inset(a), inset(z)], &[[0, 1, 2]]);
        if i % 2 == 0 {
            let p = rim((i as f32 + 0.5) / 16.);
            taper(
                &mut teeth,
                p,
                p + Vec3::new(0.014, 0.022, p.z * 0.12),
                0.0026,
                0.00045,
            );
        }
    }
    coloured_mesh([
        (b, [119, 182, 47]),
        (red, [202, 51, 54]),
        (teeth, [227, 226, 130]),
    ])
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let green = Color::srgb_u8(83, 150, 42);
    commands.insert_resource(Art {
        leaves: meshes.add(leaves()),
        lobe: meshes.add(lobe()),
        green: materials.add(StandardMaterial {
            base_color: green,
            emissive: shade_floor_emissive(green),
            ..default()
        }),
        coloured: materials.add(StandardMaterial {
            double_sided: true,
            cull_mode: None,
            ..default()
        }),
    });
}

fn in_range(lat: f64, lon: f64) -> bool {
    // Approximate the Carolina coastal plain around Wilmington.
    ((lat - 34.23) / 1.08).powi(2) + ((lon + 77.95) / 1.38).powi(2) <= 1.
}

fn site(view: &PlantView, p: &Plant) -> Option<DVec3> {
    // Short moss cover and flat low ground proxy damp, open patches.
    if p.kind != PlantKind::Moss
        || !matches!(
            p.biome,
            BiomeClass::TemperateBroadleaf | BiomeClass::TemperateRainforest
        )
        || !(0.6..=85.).contains(&p.local_m.y)
    {
        return None;
    }
    let g = &view.grid;
    let (x, z) = (p.local_m.x, p.local_m.z);
    let y = drawn_ground_m(g, &view.settings, x, z, 0);
    let water = blended_water(g, x, z);
    if water.ribbon_m >= 0. && (water.level_m >= y || swash_crest_m(g, x, z) > 0.) {
        return None;
    }
    for (dx, dz) in [(0.24, 0.), (-0.24, 0.), (0., 0.24), (0., -0.24)] {
        if (drawn_ground_m(g, &view.settings, x + dx, z + dz, 0) - y).abs() > 0.019 {
            return None;
        }
    }
    Some(DVec3::new(x, f64::from(y), z))
}

fn attach(
    mut commands: Commands,
    view: Option<Res<PlantView>>,
    tiles: Res<PlantTiles>,
    checked: Query<(), With<Checked>>,
    art: Res<Art>,
) {
    let Some(v) = view else { return };
    if v.grid.spec.snapshot.0 > 21000.
        || v.camera_local_m.y > 115.
        || !tiles
            .grid()
            .is_some_and(|g| std::sync::Arc::ptr_eq(g, &v.grid))
    {
        return;
    }
    let frame = v.grid.spec.frame();
    let (lat, lon) = geo_to_latlon(render_to_geo(
        frame.local_to_dir(v.camera_local_m.x, v.camera_local_m.z),
    ));
    if !timefly_core::ranges::any(&super::ranges::RANGES.venus_flytrap, 0., lat, lon) {
        return;
    }
    let visibility = || VisibilityRange {
        start_margin: 0.0..0.0,
        end_margin: 8.0..RANGE,
        use_aabb: false,
    };
    for tile in tiles.placed().filter(|t| {
        t.shown
            && t.key.class == SizeClass::Ground
            && t.distance_m < 20.
            && !checked.contains(t.entity)
    }) {
        commands.entity(tile.entity).insert(Checked);
        let centre = tile.key.centre();
        let (lat, lon) = geo_to_latlon(render_to_geo(frame.local_to_dir(centre.x, centre.y)));
        if !in_range(lat, lon) {
            continue;
        }
        let Some((p, at)) = tile
            .plants
            .iter()
            .filter(|p| p.seed.is_multiple_of(9))
            .find_map(|p| site(&v, p).map(|at| (p, at)))
        else {
            continue;
        };
        let root = commands
            .spawn((
                ChildOf(tile.entity),
                Rosette {
                    at,
                    snaps: default(),
                    closed: default(),
                },
                Mesh3d(art.leaves.clone()),
                MeshMaterial3d(art.green.clone()),
                Transform::from_rotation(Quat::from_rotation_y(p.yaw)),
                RenderLayers::layer(TERRAIN_LAYER),
                visibility(),
            ))
            .id();
        for head in 0..3 {
            for opposite in [false, true] {
                commands.spawn((
                    ChildOf(root),
                    Lobe {
                        root,
                        head,
                        opposite,
                    },
                    Mesh3d(art.lobe.clone()),
                    MeshMaterial3d(art.coloured.clone()),
                    RenderLayers::layer(TERRAIN_LAYER),
                    visibility(),
                ));
            }
        }
    }
}

fn animate(
    origin: Res<RenderOrigin>,
    time: Res<Time>,
    fly: Option<Res<FlyState>>,
    mut roots: Query<(&mut Rosette, &mut Transform), Without<Lobe>>,
    mut lobes: Query<(&Lobe, &mut Transform)>,
) {
    for (mut plant, mut transform) in &mut roots {
        let at = origin.to_render(plant.at);
        if transform.translation != at {
            transform.translation = at;
        }
        for (i, hinge) in HEADS.into_iter().enumerate() {
            let at = plant.at + (transform.rotation * hinge).as_dvec3();
            let distance = fly.as_ref().map_or(f64::INFINITY, |f| f.pos_m.distance(at));
            plant.closed[i] = plant.snaps[i].step(time.elapsed_secs_f64(), distance);
        }
    }
    for (lobe, mut t) in &mut lobes {
        let Ok((plant, _)) = roots.get(lobe.root) else {
            continue;
        };
        let i = lobe.head;
        let yaw = [0., -1.1, 1.1][i]
            + if lobe.opposite {
                std::f32::consts::PI
            } else {
                0.
            };
        let angle = 0.32 + plant.closed[i] * 1.12;
        t.set_if_neq(
            Transform::from_translation(HEADS[i])
                .with_rotation(Quat::from_rotation_y(yaw) * Quat::from_rotation_z(angle))
                .with_scale(Vec3::splat([1., 0.76, 0.85][i])),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn snap_hold_release_and_rearm() {
        let mut s = Snap::default();
        assert_eq!(s.step(0., 2.), 0.);
        assert_eq!(s.step(1., 0.4), 0.);
        assert!(s.step(1.06, 0.4) > 0.45);
        assert_eq!(s.step(1.13, 2.), 1.);
        assert_eq!(s.step(3., 2.), 1.);
        assert!((s.step(4.25, 2.) - 0.5).abs() < 0.001);
        assert_eq!(s.step(5., 2.), 0.);
        s.step(6., 0.4);
        assert_eq!(s.step(6.2, 0.4), 1.);
        assert_eq!(s.step(10.1, 0.4), 0.);
        assert_eq!(s.step(11., 0.4), 0.);
        s.step(12., 2.);
        s.step(13., 0.4);
        assert_eq!(s.step(13.2, 0.4), 1.);
    }
    #[test]
    fn coastal_range_and_coloured_lobes() {
        assert!(in_range(34.23, -77.95) && in_range(33.9, -78.7));
        assert!(!in_range(32.78, -79.93) && !in_range(27., -81.));
        let mesh = lobe();
        assert!(mesh.count_vertices() > 200);
        assert_eq!(
            mesh.attribute(Mesh::ATTRIBUTE_COLOR).unwrap().len(),
            mesh.count_vertices()
        );
    }
}
