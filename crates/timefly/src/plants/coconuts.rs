//! One ripe fruit on a subset of coastal coconut palms. The owning tree
//! tile keeps the fallen husk in place until the beach is unloaded.
use super::{
    PlantTiles, PlantView,
    material::{SWAY_AMPLITUDE, sway_offset},
    meshes::trees::coconut_socket,
    tiles::PlantTileSystems,
};
use crate::geometry::{Builder, oval};
use crate::{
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
    deep_time::PRESENT_YEAR_CE,
    geo::{geo_to_latlon, render_to_geo},
    terrain::{drawn_ground_m, swash::swash_crest_m},
    vegetation::{
        kinds::{PlantKind, plant_variant},
        place::{Plant, beach_sand},
    },
};

const RANGE: f64 = 38.;
const RADIUS: f64 = 0.143;
const G: f64 = 9.81;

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

#[derive(Resource)]
struct Husk(Handle<Mesh>, Handle<StandardMaterial>);
#[derive(Component)]
struct Checked;

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let mut b = Builder::default();
    oval(&mut b, Vec3::ZERO, Vec3::new(0.148, RADIUS as f32, 0.144));
    for i in 0..6 {
        let radial = Quat::from_rotation_y(i as f32 * std::f32::consts::FRAC_PI_3) * Vec3::X;
        oval(&mut b, radial * 0.097, Vec3::new(0.057, 0.122, 0.057));
    }
    let color = Color::srgb_u8(148, 94, 42);
    commands.insert_resource(Husk(
        meshes.add(b.mesh()),
        materials.add(StandardMaterial {
            base_color: color,
            emissive: shade_floor_emissive(color),
            perceptual_roughness: 0.94,
            ..default()
        }),
    ));
}

#[derive(Component)]
pub(super) struct Coconut {
    socket: DVec3,
    yaw: Quat,
    seed: u32,
    sway: f32,
    phase: Phase,
}
/// Coconut palms grow within about 26° of the equator. Before the Portuguese
/// and Spanish carried them west (about 1550) they lined only the Indian Ocean
/// and the Pacific, including the Pacific coast of Panama, Colombia and Ecuador.
fn coconut_coast(age: f64, lat: f64, lon: f64) -> bool {
    let pacific_america = lon <= -79. && (-20.0..=15.).contains(&lat);
    lat.abs() <= 26.
        && (f64::from(PRESENT_YEAR_CE) - age >= 1550.
            || lon >= 30.
            || lon <= -100.
            || pacific_america)
}

#[derive(Clone, Copy)]
enum Phase {
    Attached,
    Released { from: DVec3, floor: f64, start: f64 },
    Resting(DVec3),
}

fn sand(view: &PlantView, p: DVec3) -> Option<f64> {
    let (x, z) = (p.x, p.z);
    if !beach_sand(&view.grid, x, z) || swash_crest_m(&view.grid, x, z) > 0. {
        return None;
    }
    let y = drawn_ground_m(&view.grid, &view.settings, x, z, 0);
    (y > 0.).then_some(f64::from(y) + RADIUS)
}

impl Coconut {
    pub(super) fn new(view: &PlantView, p: &Plant) -> Option<Self> {
        if p.kind != PlantKind::Palm
            || !p.seed.is_multiple_of(3)
            || view.grid.spec.snapshot.0 > 21000.
        {
            return None;
        }
        let (lat, lon) = geo_to_latlon(render_to_geo(
            view.grid
                .spec
                .frame()
                .local_to_dir(p.local_m.x, p.local_m.z),
        ));
        if !coconut_coast(view.grid.spec.snapshot.0, lat, lon) {
            return None;
        }
        let (offset, weight) = coconut_socket(plant_variant(p.seed), p.height_m)?;
        let yaw = Quat::from_rotation_y(p.yaw);
        let socket = p.local_m + (yaw * offset).as_dvec3();
        if socket.y - sand(view, socket)? < 2. {
            return None;
        }
        Some(Self {
            socket,
            yaw,
            seed: p.seed & 0xffffff,
            sway: weight * weight * p.height_m,
            phase: Phase::Attached,
        })
    }
    pub(super) fn position(&mut self, view: &PlantView, now: f64, clock: f32) -> DVec3 {
        match self.phase {
            Phase::Attached => {
                let bend = sway_offset(clock, self.seed, 1., SWAY_AMPLITUDE * self.sway);
                let from = self.socket + (self.yaw * Vec3::new(bend.x, 0., bend.y)).as_dvec3();
                let eye = view.camera_local_m;
                // Let a fly passing under a tall tree trigger it as well as one near the fronds.
                if eye.xz().distance_squared(from.xz()) < 8. * 8.
                    && eye.y < from.y + 4.
                    && let Some(floor) = sand(view, from)
                    && eye.y >= floor - 1.
                    && from.y > floor
                {
                    self.phase = Phase::Released {
                        from,
                        floor,
                        start: now,
                    };
                }
                from
            }
            Phase::Released { from, floor, start } => {
                let t = now - start;
                let hit = (2. * (from.y - floor) / G).sqrt();
                if t < hit {
                    return from - DVec3::Y * (0.5 * G * t * t);
                }
                // Soft sand absorbs most of the impact. Evaluate the bounce analytically
                // so even a long frame cannot send the fruit below the terrain.
                let rebound = (0.13 * G * hit).min(1.65);
                let dt = t - hit;
                let rest = DVec3::new(from.x, floor, from.z);
                if dt >= 2. * rebound / G {
                    self.phase = Phase::Resting(rest);
                    return rest;
                }
                rest + DVec3::Y * (dt * (rebound - 0.5 * G * dt))
            }
            Phase::Resting(at) => at,
        }
    }
}

fn attach(
    mut commands: Commands,
    view: Option<Res<PlantView>>,
    tiles: Res<PlantTiles>,
    checked: Query<(), With<Checked>>,
    husk: Res<Husk>,
) {
    let Some(v) = view else { return };
    if v.grid.spec.snapshot.0 > 21000.
        || v.camera_local_m.y > 68.
        || !tiles
            .grid()
            .is_some_and(|g| std::sync::Arc::ptr_eq(g, &v.grid))
    {
        return;
    }
    for t in tiles
        .placed()
        .filter(|t| t.nearby_tree(&v, RANGE) && !checked.contains(t.entity))
    {
        commands.entity(t.entity).insert(Checked);
        for fruit in t.plants.iter().filter_map(|p| Coconut::new(&v, p)) {
            commands.spawn((
                ChildOf(t.entity),
                fruit,
                Mesh3d(husk.0.clone()),
                MeshMaterial3d(husk.1.clone()),
                RenderLayers::layer(TERRAIN_LAYER),
                VisibilityRange {
                    start_margin: 0.0..0.0,
                    end_margin: 28.0..RANGE as f32,
                    use_aabb: false,
                },
            ));
        }
    }
}
fn animate(
    view: Option<Res<PlantView>>,
    origin: Res<RenderOrigin>,
    time: Res<Time>,
    mut fruit: Query<(&mut Coconut, &mut Transform)>,
) {
    let Some(v) = view else { return };
    for (mut c, mut t) in &mut fruit {
        let p = c.position(&v, time.elapsed_secs_f64(), time.elapsed_secs_wrapped());
        t.set_if_neq(Transform::from_translation(origin.to_render(p)).with_rotation(c.yaw));
    }
}
