//! The hippos of Africa's lakes and slow rivers. The core says where a pod keeps and how each lies
//! in the water, and how they dance on its bed ([`timefly_core::fauna::hippos`]); this looks for
//! the pods of the tiles near the camera and draws the ones that are near. From above they rest
//! with their eyes, ears and backs out of the water. Once the fly is a nymph under the water they
//! sink to the bed and dance, round the nymph if it is in their ring.
use super::aquatic::unseen_tiles;
use super::attention::{Response, Style};
use super::street_animals::{Reach, drawn_part, fur_or_feathers, point_at_swatches, put};
use super::*;
use crate::application::dive::{ClearPool, ClearPools, DiveState, Waters};
use crate::application::view::Canals;
use crate::audio::SoundAt;
use crate::ships::{dropped, over_water};
use crate::sky::RegionSky;
use bevy::math::Vec3Swizzles;
use std::collections::HashMap;
use std::sync::{Arc, Weak};
use timefly_core::fauna::ducks::gives_way;
use timefly_core::fauna::hippos::{Hippo, Land as Shores, Pod, TILE_M, Wet, frame, pod};
use timefly_core::fauna::ranges::Spot;
use timefly_core::geo::{geo_to_latlon, render_to_geo};
use timefly_core::region::grid::RegionGrid;
use timefly_core::terrain::blended_height_m;
use timefly_core::vegetation::continent::continent_of_present;
use timefly_wildlife::hippos::{Coat, PARTS, parts, placed};

const REACH: Reach = Reach {
    spawn_m: 260.0,
    keep_m: 285.0,
};
/// They fade out over this distance (m).
const FADE_M: std::ops::Range<f32> = 210.0..250.0;
/// How many tiles are looked at in a frame: the nine round the camera within a tenth of a second.
const TILES_PER_FRAME: usize = 2;
/// The pods are told once those within this distance (m) are all found.
const SOUGHT_M: f64 = 200.0;
/// How long (s) they take to sink to the bed and begin once the fly is under the water.
const SINKS_S: f64 = 3.5;
/// How far a hippo keeps from the nymph: a share of its length and so much more (m), and how fast
/// it gives way.
const CLEAR: f64 = 0.45;
const CLEAR_M: f64 = 0.5;
const GIVES_WAY_PER_S: f64 = 2.0;
/// How far (m) round a pod's ring its water is clear.
const CLEAR_WATER_M: f64 = 15.0;

pub(super) fn install(app: &mut App) {
    app.add_message::<SoundAt>()
        .init_resource::<Hippos>()
        .init_resource::<ClearPools>()
        .add_systems(Startup, setup)
        .add_systems(
            PostUpdate,
            (seek, clear_the_water, draw)
                .chain()
                .after(PlantTileSystems)
                .after(RenderOriginSystems)
                .before(TransformSystems::Propagate),
        );
}

/// The pods of the tiles near the camera, in the shown region.
#[derive(Resource, Default)]
pub struct Hippos {
    grid: Option<Weak<RegionGrid>>,
    tiles: HashMap<IVec2, Option<Pod>>,
    /// Whether every tile within [`SOUGHT_M`] of the camera has been looked at.
    sought: bool,
}

impl Hippos {
    /// The pods, once all those near the camera are found.
    pub fn pods(&self) -> impl Iterator<Item = &Pod> {
        self.tiles.values().flatten().filter(|_| self.sought)
    }
}

/// Holds every hippo where it is at this time (s), for region_tour's pictures.
#[derive(Resource, Clone, Copy)]
pub struct HoldHippos(pub f64);

/// Looks for the pods of the tiles near the camera not yet looked at, nearest first, and forgets
/// the tiles left behind.
fn seek(
    view: Option<Res<PlantView>>,
    sky: Option<Res<RegionSky>>,
    canals: Option<Res<Canals>>,
    mut hippos: ResMut<Hippos>,
) {
    let scene = view.zip(sky).filter(|(v, s)| Arc::ptr_eq(&v.grid, &s.grid));
    let Some((view, sky)) = scene else {
        if hippos.grid.is_some() {
            *hippos = default();
        }
        return;
    };
    let grid = Arc::downgrade(&view.grid);
    if hippos.grid.as_ref().is_none_or(|g| !g.ptr_eq(&grid)) {
        *hippos = Hippos {
            grid: Some(grid),
            ..default()
        };
    }
    let eye = view.camera_local_m.xz();
    let ground_m = |p: DVec2| f64::from(blended_height_m(&view.grid, p.x, p.y));
    if view.camera_local_m.y - ground_m(eye) > REACH.keep_m {
        return;
    }
    let Hippos { tiles, sought, .. } = &mut *hippos;
    let todo = unseen_tiles(tiles, eye, REACH.keep_m, TILE_M);
    let nearest_m = |t: &IVec2| {
        let corner = t.as_dvec2() * TILE_M;
        eye.clamp(corner, corner + TILE_M).distance(eye)
    };
    *sought = todo.iter().all(|t| nearest_m(t) > SOUGHT_M);
    if todo.is_empty() {
        return;
    }
    let spec = view.grid.spec;
    let frame = spec.frame();
    let waters = Waters::new(&view.grid, None, eye).with_canals(canals.as_deref());
    let spot = |p: DVec2| {
        let (lat, lon) = geo_to_latlon(render_to_geo(frame.local_to_dir(p.x, p.y)));
        Spot {
            age: spec.snapshot,
            continent: continent_of_present(lat, lon),
            lat,
            lon,
            biome: sky.biome,
            elevation: ground_m(p),
        }
    };
    let water = |p: DVec2| {
        let column = waters.living(p)?;
        Some(Wet {
            water: waters.kind(p),
            level_m: column.level_m,
            depth_m: column.depth_m(),
        })
    };
    let land = Shores {
        spot: &spot,
        water: &water,
    };
    for tile in todo.into_iter().take(TILES_PER_FRAME) {
        tiles.insert(tile, pod(tile, &land));
    }
}

/// The water round a pod is as clear as a spring's, or nobody would see the dance: most of their
/// rivers hide a hippo a few metres off.
fn clear_the_water(hippos: Res<Hippos>, mut pools: ResMut<ClearPools>) {
    if !hippos.is_changed() {
        return;
    }
    let pods = hippos.tiles.values().flatten();
    let clear = pods.map(|pod| ClearPool {
        at: pod.home.xz(),
        radius_m: pod.reach_m() + CLEAR_WATER_M,
    });
    pools.set_if_neq(ClearPools(clear.collect()));
}

#[derive(Resource)]
struct Looks {
    /// The parts of those met so far.
    of: HashMap<Coat, [Handle<Mesh>; PARTS]>,
    paint: Handle<StandardMaterial>,
}

impl Looks {
    fn of(&mut self, coat: Coat, meshes: &mut Assets<Mesh>) -> &[Handle<Mesh>; PARTS] {
        self.of.entry(coat).or_insert_with(|| {
            parts(coat).map(|mut mesh| {
                point_at_swatches(&mut mesh);
                meshes.add(mesh)
            })
        })
    }
}

fn setup(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // Wet hide.
    let paint = StandardMaterial {
        perceptual_roughness: 0.5,
        ..fur_or_feathers(&mut images)
    };
    commands.insert_resource(Looks {
        of: HashMap::new(),
        paint: materials.add(paint),
    });
}

#[derive(Component, Clone, Copy)]
struct HippoPart;

/// A hippo, by its pod's tile and its place in the pod.
type HippoId = (IVec2, usize);

struct Bather {
    parts: [Entity; PARTS],
    response: Response,
    /// How far (m) it has moved out of the nymph's way.
    aside: DVec2,
}

impl Bather {
    fn despawn(&self, commands: &mut Commands) {
        for part in self.parts {
            commands.entity(part).try_despawn();
        }
    }
}

/// Whether the hippo `i` of `pod` is its calf.
fn is_calf(pod: &Pod, i: usize) -> bool {
    pod.members[i].long_m < 0.7 * f64::from(pod.kind.length_m())
}

fn coat(pod: &Pod, i: usize) -> Coat {
    if pod.kind == Hippo::Common && is_calf(pod, i) {
        Coat::Calf
    } else {
        Coat::Grown(pod.kind)
    }
}

/// How far (radians) an ear is turned at `t` (s) by a hippo whose own number is `own`: it flicks
/// the water off, a few quick turns every few seconds.
fn ear_rad(t: f64, own: f64, side: usize) -> f32 {
    let every = 4.3 + own + 0.7 * side as f64;
    let now = (t + 9.0 * own).rem_euclid(every);
    let flick = (now / 0.7).min(1.0);
    let much = (std::f64::consts::PI * flick).sin();
    (0.9 * much * (std::f64::consts::TAU * 5.0 * now).sin()) as f32
}

#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
fn draw(
    mut commands: Commands,
    view: Option<Res<PlantView>>,
    looks: Option<ResMut<Looks>>,
    hippos: Res<Hippos>,
    origin: Res<RenderOrigin>,
    time: Res<Time<Virtual>>,
    held: Option<Res<HoldHippos>>,
    dive: Option<Res<DiveState>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut calls: MessageWriter<SoundAt>,
    (mut bathers, mut sunk): (Local<HashMap<HippoId, Bather>>, Local<f64>),
    mut parts: Query<&mut Transform, With<HippoPart>>,
) {
    let (Some(view), Some(mut looks)) = (view, looks) else {
        for (_, hippo) in bathers.drain() {
            hippo.despawn(&mut commands);
        }
        return;
    };
    let eye = view.camera_local_m;
    let away = |pod: &Pod| pod.home.distance(eye) - pod.reach_m();
    bathers.retain(|(tile, i), hippo| {
        let pod = hippos.tiles.get(tile).and_then(Option::as_ref);
        let keep = pod.is_some_and(|p| *i < p.members.len() && away(p) <= REACH.keep_m);
        if !keep {
            hippo.despawn(&mut commands);
        }
        keep
    });
    for (tile, pod) in &hippos.tiles {
        let Some(pod) = pod.as_ref().filter(|p| away(p) <= REACH.spawn_m) else {
            continue;
        };
        for (i, member) in pod.members.iter().enumerate() {
            bathers.entry((*tile, i)).or_insert_with(|| {
                let meshes = looks.of(coat(pod, i), &mut meshes).clone();
                let parts = meshes.map(|mesh| {
                    let drawn = drawn_part(mesh, &looks.paint, FADE_M);
                    commands.spawn((HippoPart, drawn)).id()
                });
                // The barrel stands for the whole in the tally.
                let sight = Spottable::new(Find::hippo(pod.kind), member.long_m as f32);
                let name = if is_calf(pod, i) {
                    "Hippo calf"
                } else {
                    "Hippo"
                };
                commands.entity(parts[0]).insert((sight, Name::new(name)));
                Bather {
                    parts,
                    response: Response::default(),
                    aside: DVec2::ZERO,
                }
            });
        }
    }
    // They sink once the fly is under; from above they are at the surface at once.
    let dt = time.delta_secs();
    *sunk = match dive.and_then(|dive| dive.view()) {
        None => 0.0,
        Some(_) if held.is_some() => 1.0,
        Some(_) => (*sunk + f64::from(dt) / SINKS_S).min(1.0),
    };
    if bathers.is_empty() {
        return;
    }
    let t = held.map_or(time.elapsed_secs_f64(), |held| held.0);
    let down = *sunk * *sunk * (3.0 - 2.0 * *sunk);
    let waters = Waters::new(&view.grid, None, eye.xz());
    let bed = |p: DVec2| waters.living(p).map(|column| column.bed_m);
    let camera = origin.to_render(eye);
    let gives = 1.0 - (-GIVES_WAY_PER_S * f64::from(dt)).exp();
    for ((tile, i), hippo) in bathers.iter_mut() {
        let Some(pod) = hippos.tiles.get(tile).and_then(Option::as_ref) else {
            continue;
        };
        let member = &pod.members[*i];
        let mut pose = pod.rests(*i, t);
        if *sunk > 0.0 {
            pose = pose.toward(pod.dances(*i, t, bed), down);
            let near = (eye.y - pose.at.y).abs() < 0.7 * member.long_m;
            let clear_m = CLEAR * member.long_m + CLEAR_M;
            let wants = if near {
                gives_way(pose.at.xz(), [eye.xz(); 2], clear_m)
            } else {
                DVec2::ZERO
            };
            hippo.aside += (wants - hippo.aside) * gives;
        } else {
            hippo.aside = DVec2::ZERO;
        }
        pose.at += DVec3::new(hippo.aside.x, 0.0, hippo.aside.y);
        let at = dropped(origin.to_render(pose.at), camera);
        let long_m = member.long_m as f32;
        let neck = frame::NECK.as_vec3() * long_m;
        let to_fly = pose.turn.as_quat().inverse() * (camera - at) - neck;
        let noticed = hippo.response.step(Style::Giant, to_fly, dt);
        let ears = [0, 1].map(|side| ear_rad(t, member.own, side));
        let ears = ears.map(|turn| turn * (1.0 - down as f32));
        let looks = hippo.response.turn(Style::Giant);
        let mut places = placed(&pose, long_m, at, looks, ears);
        // From above, the water is drawn nearer to the eye than it is.
        if *sunk == 0.0 {
            let (_, k) = over_water(at, camera, long_m);
            for part in &mut places {
                part.translation = camera + (part.translation - camera) * k;
                part.scale *= k;
            }
        }
        for (part, to) in hippo.parts.into_iter().zip(places) {
            put(&mut commands, &mut parts, part, to);
        }
        if noticed {
            calls.write(SoundAt {
                voice: voices::of_hippo(pod.kind, is_calf(pod, *i)),
                at_m: pose.at,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_ear_flicks_now_and_then_and_is_mostly_still() {
        let turns: Vec<f32> = (0..2_000)
            .map(|k| ear_rad(0.01 * f64::from(k), 0.4, 0))
            .collect();
        let flicked = turns.iter().filter(|t| t.abs() > 0.3).count();
        let still = turns.iter().filter(|t| t.abs() < 1e-3).count();
        assert!(flicked > 100 && still > 1_000, "{flicked} {still}");
    }
}
