//! The pigeons and crows on the telephone wires. The street pieces of the settlement tiles say
//! where they sit ([`timefly_settlement::street_detail::wire_birds`]) and the country and year
//! which they are ([`timefly_core::settlement::city::wire_birds`]); this spawns the ones near the camera,
//! turns their heads to the fly as it passes, and has a flock's first bird call.
use super::attention::{Response, Style};
use super::*;
use crate::audio::SoundAt;
use crate::settlement::SettlementTiles;
use bevy::asset::RenderAssetUsages;
use bevy::color::Luminance;
use bevy::mesh::VertexAttributeValues;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use std::collections::{HashMap, HashSet};
use timefly_core::geo::render_to_geo;
use timefly_core::region::grid::RegionGrid;
use timefly_core::settlement::city::wire_birds::{WireBird, wire_birds};
use timefly_settlement::street_detail::wire_birds::{Perched, perch};
use timefly_settlement::survey::CHUNK_M;
use timefly_wildlife::wire_birds::{Plumage, model};

/// Birds are drawn within this distance (m) of the camera, and dropped past [`KEEP_M`].
const SPAWN_M: f64 = 170.0;
const KEEP_M: f64 = 185.0;
/// They fade out over this distance (m): a pigeon is a pixel or two by then.
const FADE_M: std::ops::Range<f32> = 135.0..165.0;

/// A street chunk, by its tile's entity and its cell.
type ChunkId = (Entity, i32, i32);
/// A bird, by its chunk and its place among the chunk's birds.
type BirdId = (ChunkId, usize);

pub(super) fn install(app: &mut App) {
    app.add_message::<SoundAt>()
        .add_systems(Startup, setup)
        .add_systems(
            PostUpdate,
            draw.after(PlantTileSystems)
                .after(RenderOriginSystems)
                .before(TransformSystems::Propagate),
        );
}

/// One plumage's meshes and what they need beside them.
struct Look {
    meshes: [Handle<Mesh>; 2],
    bodies: [Body; 2],
    neck: Vec3,
    length_m: f32,
}

#[derive(Resource)]
struct Looks {
    of: HashMap<Plumage, Look>,
    paint: Handle<StandardMaterial>,
}

/// Points each corner of `mesh` at its own colour's brightness on the [`greys`]. A material's
/// shade floor takes no colour from the vertices: with one shade for a whole bird, a white breast
/// was as dark as black wings on the side away from the sun.
fn point_at_greys(mesh: &mut Mesh) {
    let Some(VertexAttributeValues::Float32x4(colours)) = mesh.attribute(Mesh::ATTRIBUTE_COLOR)
    else {
        return;
    };
    let bright = |&[r, g, b, _]: &[f32; 4]| {
        let grey = LinearRgba::rgb(r, g, b).luminance();
        Srgba::from(LinearRgba::gray(grey)).red
    };
    let uvs: Vec<[f32; 2]> = (colours.iter())
        .map(|colour| [(bright(colour) * 255.0 + 0.5) / 256.0, 0.5])
        .collect();
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
}

/// Every grey from black to white, in a row.
fn greys() -> Image {
    Image::new(
        Extent3d {
            width: 256,
            height: 1,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        (0..=255).flat_map(|v| [v, v, v, 255]).collect(),
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    )
}

fn setup(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let of = Plumage::ALL.map(|plumage| {
        let bird = model(plumage);
        let mut parts = [bird.body, bird.head];
        parts.iter_mut().for_each(point_at_greys);
        let look = Look {
            bodies: parts.each_ref().map(animal_body),
            meshes: parts.map(|mesh| meshes.add(mesh)),
            neck: bird.neck,
            length_m: bird.length_m,
        };
        (plumage, look)
    });
    let paint = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        emissive: crate::scene::shade_floor_emissive(Color::WHITE),
        emissive_texture: Some(images.add(greys())),
        alpha_mode: crate::scene::FADES,
        perceptual_roughness: 0.8,
        ..default()
    });
    commands.insert_resource(Looks {
        of: of.into(),
        paint,
    });
}

/// A bird's body or its head.
#[derive(Component)]
struct WireBirdPart;

/// A bird that is drawn: its two entities, and what it makes of the fly.
struct Drawn {
    parts: [Entity; 2],
    response: Response,
}

#[derive(Default)]
struct Flocks {
    /// The birds of each street chunk near the camera.
    chunks: HashMap<ChunkId, Vec<Perched>>,
    drawn: HashMap<BirdId, Drawn>,
}

impl Flocks {
    /// Seats the birds of the chunks that came near, and forgets those of the rest.
    fn follow(&mut self, tiles: &SettlementTiles, grid: &RegionGrid, eye: DVec2) {
        let mut near = HashSet::new();
        for (key, tile) in tiles.shown() {
            if key.distance_m(eye) > KEEP_M + CHUNK_M {
                continue;
            }
            for (&(x, z), chunk) in &*tile.layout.survey.chunks {
                let corner = DVec2::new(f64::from(x), f64::from(z)) * CHUNK_M;
                let nearest = eye.clamp(corner, corner + CHUNK_M);
                if chunk.street.is_empty() || nearest.distance(eye) > KEEP_M {
                    continue;
                }
                let id = (tile.entity, x, z);
                near.insert(id);
                self.chunks.entry(id).or_insert_with(|| {
                    let at = corner + CHUNK_M / 2.0;
                    let geo = render_to_geo(grid.spec.frame().local_to_dir(at.x, at.y));
                    let year = grid.spec.snapshot.date();
                    perch(&chunk.street, wire_birds(geo, year))
                });
            }
        }
        self.chunks.retain(|id, _| near.contains(id));
    }

    /// Despawns the birds that are out of reach of `eye`.
    fn drop_far(&mut self, commands: &mut Commands, eye: DVec3) {
        let chunks = &self.chunks;
        self.drawn.retain(|(chunk, i), drawn| {
            let bird = chunks.get(chunk).and_then(|birds| birds.get(*i));
            let keep = bird.is_some_and(|b| b.at.as_dvec3().distance(eye) <= KEEP_M);
            if !keep {
                for part in drawn.parts {
                    commands.entity(part).try_despawn();
                }
            }
            keep
        });
    }

    /// The birds within [`SPAWN_M`] of `eye` that are not drawn yet.
    fn arriving(&self, eye: DVec3) -> Vec<(BirdId, Perched)> {
        let all = self.chunks.iter().flat_map(|(&chunk, birds)| {
            let ids = (0..birds.len()).map(move |i| (chunk, i));
            ids.zip(birds.iter().copied())
        });
        all.filter(|(id, bird)| {
            bird.at.as_dvec3().distance(eye) <= SPAWN_M && !self.drawn.contains_key(id)
        })
        .collect()
    }
}

fn spawn(commands: &mut Commands, looks: &Looks, bird: &Perched) -> Drawn {
    let look = &looks.of[&Plumage::of(bird.bird, bird.own)];
    let parts = [0, 1].map(|i| {
        let mut collider = look.bodies[i].clone();
        collider.assign(bird.at.as_dvec3());
        let part = commands.spawn((
            WireBirdPart,
            Mesh3d(look.meshes[i].clone()),
            MeshMaterial3d(looks.paint.clone()),
            collider,
            NotShadowCaster,
            RenderLayers::layer(TERRAIN_LAYER),
            VisibilityRange {
                start_margin: 0.0..0.0,
                end_margin: FADE_M,
                use_aabb: false,
            },
        ));
        part.id()
    });
    // The body stands for the whole in the tally.
    let sight = Spottable::new(Find::wire_bird(bird.bird), look.length_m);
    commands.entity(parts[0]).insert(sight);
    Drawn {
        parts,
        response: Response::default(),
    }
}

/// How a bird looks about, and how fast its idle glances go.
fn manner(bird: WireBird) -> (Style, f32) {
    match bird {
        WireBird::Pigeon => (Style::Pigeon, 1.3),
        _ => (Style::Crow, 0.95),
    }
}

/// Where a bird's body and head are at `clock` (s), and whether it has just noticed the fly.
fn pose(
    bird: &Perched,
    neck: Vec3,
    (root, fly): (Vec3, Vec3),
    (clock, dt): (f32, f32),
    response: &mut Response,
) -> ([Transform; 2], bool) {
    let (style, rate) = manner(bird.bird);
    // No two are quite the same size.
    let scale = 0.94 + 0.12 * (bird.own * 7.0).fract();
    let body = Transform::from_translation(root)
        .with_rotation(Quat::from_rotation_y(bird.yaw))
        .with_scale(Vec3::splat(scale));
    let pivot = neck * scale;
    let to_fly = body.rotation.inverse() * (fly - root) - pivot;
    let noticed = response.step(style, to_fly, dt);
    let phase = clock * rate + bird.own * std::f32::consts::TAU * 9.0;
    // Cubed: mostly ahead, with a quick look to either side.
    let idle = Quat::from_rotation_y(0.9 * phase.sin().powi(3))
        * Quat::from_rotation_z(0.12 * (phase * 1.7).sin());
    let turn = response.turn(style) * idle.slerp(Quat::IDENTITY, response.weight);
    let mut head = body;
    head.translation += body.rotation * (pivot - turn * pivot);
    head.rotation *= turn;
    ([body, head], noticed)
}

#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
fn draw(
    mut commands: Commands,
    view: Option<Res<PlantView>>,
    tiles: Option<Res<SettlementTiles>>,
    looks: Option<Res<Looks>>,
    origin: Res<RenderOrigin>,
    time: Res<Time>,
    mut flocks: Local<Flocks>,
    mut calls: MessageWriter<SoundAt>,
    mut parts: Query<&mut Transform, With<WireBirdPart>>,
) {
    let (Some(view), Some(tiles), Some(looks)) = (view, tiles, looks) else {
        flocks.chunks.clear();
        flocks.drop_far(&mut commands, DVec3::ZERO);
        return;
    };
    let eye = view.camera_local_m;
    flocks.follow(&tiles, &view.grid, eye.xz());
    flocks.drop_far(&mut commands, eye);
    let arriving = flocks.arriving(eye);
    for (id, bird) in &arriving {
        let drawn = spawn(&mut commands, &looks, bird);
        flocks.drawn.insert(*id, drawn);
    }
    let fly = origin.to_render(eye);
    let now = (time.elapsed_secs_wrapped(), time.delta_secs());
    let Flocks { chunks, drawn } = &mut *flocks;
    for ((chunk, i), bird) in drawn {
        let perched = &chunks[chunk][*i];
        let look = &looks.of[&Plumage::of(perched.bird, perched.own)];
        let root = origin.to_render(perched.at.as_dvec3());
        let (poses, noticed) = pose(perched, look.neck, (root, fly), now, &mut bird.response);
        for (part, to) in bird.parts.into_iter().zip(poses) {
            match parts.get_mut(part) {
                Ok(mut transform) => {
                    transform.set_if_neq(to);
                }
                // Spawned this frame: its components arrive with it.
                Err(_) => {
                    commands.entity(part).insert(to);
                }
            }
        }
        if noticed && perched.leads {
            calls.write(SoundAt {
                voice: voices::of_wire_bird(perched.bird),
                at_m: perched.at.as_dvec3(),
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn perched(bird: WireBird) -> Perched {
        Perched {
            bird,
            at: Vec3::new(10.0, 8.4, -4.0),
            yaw: 0.0,
            own: 0.4,
            leads: true,
        }
    }

    #[test]
    fn a_bird_keeps_its_feet_on_the_wire_and_turns_its_head_to_the_fly() {
        let root = Vec3::new(1.0, 2.0, 3.0);
        for bird in WireBird::ALL {
            let neck = Vec3::new(0.07, 0.19, 0.0);
            let mut response = Response::default();
            // The fly comes up on its left side, over its head.
            let fly = root + Vec3::new(1.0, 1.0, -2.0);
            let mut noticed = 0;
            let mut last = [Transform::IDENTITY; 2];
            for i in 0..60 {
                let now = (i as f32 * 0.05, 0.05);
                let at = (root, fly);
                let (poses, called) = pose(&perched(bird), neck, at, now, &mut response);
                noticed += u32::from(called);
                last = poses;
            }
            let [body, head] = last;
            assert_eq!(body.translation, root);
            assert_eq!(noticed, 1, "{bird:?} calls once");
            let looks = head.rotation * Vec3::X;
            assert!(looks.z < -0.5 && looks.y > 0.1, "{bird:?} looks {looks}");
            // The neck stays put as the head turns.
            let pivot = neck * body.scale.x;
            assert!((head.translation + head.rotation * pivot - root - pivot).length() < 1e-4);
        }
    }

    #[test]
    fn birds_are_drawn_near_the_camera_and_dropped_when_their_street_is() {
        let mut world = World::new();
        let tile = world.spawn_empty().id();
        let chunk = (tile, 0, 0);
        let mut flocks = Flocks::default();
        let near = perched(WireBird::Pigeon);
        let far = Perched {
            at: near.at + Vec3::X * 200.0,
            ..near
        };
        flocks.chunks.insert(chunk, vec![near, far]);
        let eye = near.at.as_dvec3();
        let ids: Vec<_> = flocks.arriving(eye).into_iter().map(|(id, _)| id).collect();
        assert_eq!(ids, [(chunk, 0)]);

        let parts = [world.spawn_empty().id(), world.spawn_empty().id()];
        let response = Response::default();
        flocks.drawn.insert((chunk, 0), Drawn { parts, response });
        assert!(flocks.arriving(eye).is_empty());
        flocks.drop_far(&mut world.commands(), eye);
        assert_eq!(flocks.drawn.len(), 1);
        flocks.chunks.clear();
        flocks.drop_far(&mut world.commands(), eye);
        world.flush();
        assert!(flocks.drawn.is_empty());
        assert!(parts.iter().all(|p| world.get_entity(*p).is_err()));
    }

    #[test]
    fn a_white_breast_is_paler_in_the_shade_than_black_wings() {
        let mut mesh = model(Plumage::Crow(WireBird::PiedCrow)).body;
        point_at_greys(&mut mesh);
        let Some(VertexAttributeValues::Float32x2(uvs)) = mesh.attribute(Mesh::ATTRIBUTE_UV_0)
        else {
            panic!("the mesh has no uvs");
        };
        let greys = uvs.iter().map(|uv| uv[0]);
        assert!(greys.clone().fold(0.0, f32::max) > 0.8);
        assert!(greys.fold(1.0, f32::min) < 0.15);
    }

    #[test]
    fn every_plumage_has_its_meshes() {
        let mut app = App::new();
        app.init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .init_resource::<Assets<Image>>()
            .add_systems(Startup, setup);
        app.update();
        let looks = app.world().resource::<Looks>();
        assert_eq!(looks.of.len(), Plumage::ALL.len());
        for bird in WireBird::ALL {
            assert!(looks.of.contains_key(&Plumage::of(bird, 0.5)));
        }
    }
}
