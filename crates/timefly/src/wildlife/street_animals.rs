//! What the small animals that a settlement's street pieces place have in common: the pigeons and
//! crows on the wires ([`super::wire_birds`]) and the raccoons in the dumpsters
//! ([`super::raccoons`]). Each is a body and a head in one paint, drawn while the camera is near.
use super::attention::Response;
use super::*;
use crate::settlement::SettlementTiles;
use bevy::asset::RenderAssetUsages;
use bevy::mesh::VertexAttributeValues;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use std::collections::{HashMap, HashSet};
use timefly_core::cell_map::CellMap;
use timefly_settlement::survey::{CHUNK_M, Chunk};
use timefly_settlement::tiles::SettlementTileKey;

/// A street chunk, by its tile's entity and its cell.
pub(super) type ChunkId = (Entity, i32, i32);
/// An animal, by its chunk and its place among the chunk's.
pub(super) type AnimalId = (ChunkId, usize);

/// How near (m) the camera an animal is first drawn, and how far off it is dropped.
#[derive(Clone, Copy)]
pub(super) struct Reach {
    pub spawn_m: f64,
    pub keep_m: f64,
}

/// An animal that is drawn: its body's and its head's entities, and what it makes of the fly.
pub(super) struct Drawn {
    pub parts: [Entity; 2],
    pub response: Response,
}

impl Drawn {
    pub fn despawn(&self, commands: &mut Commands) {
        for part in self.parts {
            commands.entity(part).try_despawn();
        }
    }
}

/// The animals of a kind near the camera, `at` telling where one is (region-local, m).
pub(super) struct Crowd<T> {
    pub reach: Reach,
    pub at: fn(&T) -> Vec3,
    /// Those of each street chunk near the camera.
    pub chunks: HashMap<ChunkId, Vec<T>>,
    pub drawn: HashMap<AnimalId, Drawn>,
}

impl<T: Copy> Crowd<T> {
    pub fn new(reach: Reach, at: fn(&T) -> Vec3) -> Self {
        Self {
            reach,
            at,
            chunks: HashMap::new(),
            drawn: HashMap::new(),
        }
    }

    pub fn follow_tiles<'a>(
        &mut self,
        tiles: impl IntoIterator<Item = (SettlementTileKey, Entity, &'a CellMap<(i32, i32), Chunk>)>,
        eye: DVec2,
        seat: impl Fn(&Chunk, DVec2) -> Vec<T>,
    ) {
        let mut near = HashSet::new();
        for (key, entity, chunks) in tiles {
            if key.distance_m(eye) > self.reach.keep_m + CHUNK_M {
                continue;
            }
            for (&(x, z), chunk) in chunks.iter() {
                let corner = DVec2::new(f64::from(x), f64::from(z)) * CHUNK_M;
                let nearest = eye.clamp(corner, corner + CHUNK_M);
                if chunk.street.is_empty() || nearest.distance(eye) > self.reach.keep_m {
                    continue;
                }
                let id = (entity, x, z);
                near.insert(id);
                let seated = self.chunks.entry(id);
                seated.or_insert_with(|| seat(chunk, corner + CHUNK_M / 2.0));
            }
        }
        self.chunks.retain(|id, _| near.contains(id));
    }

    /// Seats the animals of the chunks that came near, as `seat` does by the chunk and its
    /// middle, and forgets those of the rest.
    pub fn follow(
        &mut self,
        tiles: &SettlementTiles,
        eye: DVec2,
        seat: impl Fn(&Chunk, DVec2) -> Vec<T>,
    ) {
        self.follow_tiles(
            tiles
                .shown()
                .map(|(&k, t)| (k, t.entity, &*t.layout.survey.chunks)),
            eye,
            seat,
        );
    }

    /// Despawns the animals that are out of reach of `eye`.
    pub fn drop_far(&mut self, commands: &mut Commands, eye: DVec3) {
        let (chunks, at, keep_m) = (&self.chunks, self.at, self.reach.keep_m);
        self.drawn.retain(|(chunk, i), drawn| {
            let animal = chunks.get(chunk).and_then(|all| all.get(*i));
            let keep = animal.is_some_and(|a| at(a).as_dvec3().distance(eye) <= keep_m);
            if !keep {
                drawn.despawn(commands);
            }
            keep
        });
    }

    /// The animals that are near enough `eye` and not drawn yet.
    pub fn arriving(&self, eye: DVec3) -> Vec<(AnimalId, T)> {
        let all = self.chunks.iter().flat_map(|(&chunk, animals)| {
            let ids = (0..animals.len()).map(move |i| (chunk, i));
            ids.zip(animals.iter().copied())
        });
        all.filter(|(id, animal)| {
            let off = (self.at)(animal).as_dvec3().distance(eye);
            off <= self.reach.spawn_m && !self.drawn.contains_key(id)
        })
        .collect()
    }
}

/// A body's and a head's meshes and what the fly bumps into.
pub(super) struct Look {
    pub meshes: [Handle<Mesh>; 2],
    pub bodies: [Body; 2],
}

impl Look {
    pub fn new(mut parts: [Mesh; 2], meshes: &mut Assets<Mesh>) -> Self {
        parts.iter_mut().for_each(point_at_swatches);
        Self {
            bodies: parts.each_ref().map(animal_body),
            meshes: parts.map(|mesh| meshes.add(mesh)),
        }
    }

    /// Spawns an animal at `at` with `part` on its body and its head, drawn until `fade` m away.
    /// The body stands for the whole in the tally.
    pub fn spawn(
        &self,
        commands: &mut Commands,
        part: impl Component + Copy,
        paint: &Handle<StandardMaterial>,
        at: DVec3,
        fade: std::ops::Range<f32>,
        sight: Spottable,
    ) -> Drawn {
        let parts = [0, 1].map(|i| {
            let mut collider = self.bodies[i].clone();
            collider.assign(at);
            let drawn = drawn_part(self.meshes[i].clone(), paint, fade.clone());
            commands.spawn((part, drawn, collider)).id()
        });
        commands.entity(parts[0]).insert(sight);
        Drawn {
            parts,
            response: Response::default(),
        }
    }
}

/// What every part of a small animal is drawn with.
pub(super) fn drawn_part(
    mesh: Handle<Mesh>,
    paint: &Handle<StandardMaterial>,
    fade: std::ops::Range<f32>,
) -> impl Bundle {
    (
        Mesh3d(mesh),
        MeshMaterial3d(paint.clone()),
        NotShadowCaster,
        RenderLayers::layer(TERRAIN_LAYER),
        VisibilityRange {
            start_margin: 0.0..0.0,
            end_margin: fade,
            use_aabb: false,
        },
    )
}

/// Moves `part` to `to`.
pub(super) fn put<F: bevy::ecs::query::QueryFilter>(
    commands: &mut Commands,
    parts: &mut Query<&mut Transform, F>,
    part: Entity,
    to: Transform,
) {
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

/// `body` with a head turned by `turn` about `neck`, a point of the body.
pub(super) fn head_on(body: Transform, neck: Vec3, turn: Quat) -> Transform {
    let mut head = body;
    head.translation += body.rotation * (neck - turn * neck);
    head.rotation *= turn;
    head
}

/// How many steps each of red, green and blue has on the [`swatches`], and how many texels a row of
/// them holds.
const STEPS: u32 = 32;
const ROW: u32 = STEPS * 8;

/// Points each face of `mesh` at its own colour on the [`swatches`]. A material's shade floor
/// takes no colour from the vertices: with one shade for a whole bird, a white breast was as dark
/// as black wings on the side away from the sun.
pub(super) fn point_at_swatches(mesh: &mut Mesh) {
    let Some(VertexAttributeValues::Float32x4(colours)) = mesh.attribute(Mesh::ATTRIBUTE_COLOR)
    else {
        return;
    };
    assert!(mesh.indices().is_none(), "faces share no corners");
    // One place for a whole face: between two colours' places lie other colours.
    let faces = colours.chunks(3).flat_map(|face| {
        let mean = |k: usize| face.iter().map(|c| c[k]).sum::<f32>() / face.len() as f32;
        let colour = Srgba::from(LinearRgba::rgb(mean(0), mean(1), mean(2)));
        let step = |v: f32| (v.clamp(0.0, 1.0) * (STEPS - 1) as f32).round() as u32;
        let [r, g, b] = [colour.red, colour.green, colour.blue].map(step);
        let texel = (r * STEPS + g) * STEPS + b;
        let at = |k: u32, side: u32| (k as f32 + 0.5) / side as f32;
        let uv = [at(texel % ROW, ROW), at(texel / ROW, STEPS.pow(3) / ROW)];
        std::iter::repeat_n(uv, face.len())
    });
    let uvs: Vec<[f32; 2]> = faces.collect();
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
}

/// Every colour, in [`STEPS`] steps of red, of green and of blue.
fn swatches() -> Image {
    let step = |k: u32| (k * 255 / (STEPS - 1)) as u8;
    let texel = |k: u32| {
        let [r, g, b] = [k / (STEPS * STEPS), k / STEPS % STEPS, k % STEPS].map(step);
        [r, g, b, 255]
    };
    Image::new(
        Extent3d {
            width: ROW,
            height: STEPS.pow(3) / ROW,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        (0..STEPS.pow(3)).flat_map(texel).collect(),
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    )
}

/// The material of meshes whose colours are in their vertices ([`point_at_swatches`]).
pub(super) fn fur_or_feathers(images: &mut Assets<Image>) -> StandardMaterial {
    StandardMaterial {
        base_color: Color::WHITE,
        emissive: crate::scene::shade_floor_emissive(Color::WHITE),
        emissive_texture: Some(images.add(swatches())),
        alpha_mode: crate::scene::FADES,
        perceptual_roughness: 0.8,
        ..default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::settlement::city::wire_birds::WireBird;
    use timefly_wildlife::wire_birds::{Plumage, model};

    #[test]
    fn animals_are_drawn_near_the_camera_and_dropped_when_their_street_is() {
        let mut world = World::new();
        let tile = world.spawn_empty().id();
        let chunk = (tile, 0, 0);
        let reach = Reach {
            spawn_m: 170.0,
            keep_m: 185.0,
        };
        let mut crowd = Crowd::<Vec3>::new(reach, |at| *at);
        let near = Vec3::new(10.0, 8.4, -4.0);
        let far = near + Vec3::X * 200.0;
        crowd.chunks.insert(chunk, vec![near, far]);
        let eye = near.as_dvec3();
        let ids: Vec<_> = crowd.arriving(eye).into_iter().map(|(id, _)| id).collect();
        assert_eq!(ids, [(chunk, 0)]);

        let parts = [world.spawn_empty().id(), world.spawn_empty().id()];
        let response = Response::default();
        crowd.drawn.insert((chunk, 0), Drawn { parts, response });
        assert!(crowd.arriving(eye).is_empty());
        crowd.drop_far(&mut world.commands(), eye);
        assert_eq!(crowd.drawn.len(), 1);
        crowd.chunks.clear();
        crowd.drop_far(&mut world.commands(), eye);
        world.flush();
        assert!(crowd.drawn.is_empty());
        assert!(parts.iter().all(|p| world.get_entity(*p).is_err()));
    }

    /// The colour each corner of `mesh` reads.
    fn read(mesh: &Mesh) -> Vec<[u8; 3]> {
        let Some(VertexAttributeValues::Float32x2(uvs)) = mesh.attribute(Mesh::ATTRIBUTE_UV_0)
        else {
            panic!("the mesh has no uvs");
        };
        let image = swatches();
        let pixels = image.data.as_ref().unwrap();
        let (wide, high) = (image.width() as f32, image.height() as f32);
        let at = |[u, v]: &[f32; 2]| {
            let texel = (v * high) as usize * wide as usize + (u * wide) as usize;
            std::array::from_fn(|k| pixels[texel * 4 + k])
        };
        uvs.iter().map(at).collect()
    }

    #[test]
    fn a_white_breast_is_paler_in_the_shade_than_black_wings() {
        let mut mesh = model(Plumage::Crow(WireBird::PiedCrow)).body;
        point_at_swatches(&mut mesh);
        let read = read(&mesh);
        assert!(read.iter().any(|c| c.iter().all(|v| *v > 200)));
        assert!(read.iter().any(|c| c.iter().all(|v| *v < 40)));
    }

    #[test]
    fn a_red_squirrel_is_red_in_the_shade() {
        use timefly_core::settlement::city::Squirrel;
        use timefly_wildlife::squirrels::{Coat, model};
        let mut mesh = model(Coat::Usual(Squirrel::Red)).bodies[0].clone();
        point_at_swatches(&mut mesh);
        let read = read(&mesh);
        let red = read.iter().filter(|[r, g, b]| *r / 3 * 2 > *g.max(b));
        assert!(red.count() * 2 > read.len());
    }

    #[test]
    fn follow_and_follow_tiles_filter_cache_and_evict_chunks() {
        use std::cell::Cell;
        use timefly_settlement::street_detail::Piece;

        let mut crowd: Crowd<u32> = Crowd::new(
            Reach {
                spawn_m: 100.0,
                keep_m: 150.0,
            },
            |_| Vec3::ZERO,
        );
        // Calling follow on empty SettlementTiles succeeds.
        crowd.follow(&SettlementTiles::default(), DVec2::ZERO, |_, _| vec![1]);
        assert!(crowd.chunks.is_empty());

        let near_key = SettlementTileKey::containing(DVec2::ZERO);
        let far_key = SettlementTileKey::containing(DVec2::new(50_000.0, 0.0));
        let mut chunks: CellMap<(i32, i32), Chunk> = CellMap::default();
        chunks.insert((1, 0), Chunk::default()); // empty street -> skipped
        let mut far_chunk = Chunk::default();
        far_chunk.street.push(Piece::Paint {
            corners: [Vec3::ZERO; 4],
            colour: [0; 3],
        });
        chunks.insert((500, 500), far_chunk.clone()); // far chunk -> skipped
        chunks.insert((0, 0), far_chunk); // non-empty & near
        let empty_chunks: CellMap<(i32, i32), Chunk> = CellMap::default();

        let seated = Cell::new(0u32);
        let tile_a = Entity::from_raw_u32(1).unwrap();
        let tile_b = Entity::from_raw_u32(2).unwrap();
        let run = |crowd: &mut Crowd<u32>, eye: DVec2| {
            crowd.follow_tiles(
                [
                    (far_key, tile_b, &empty_chunks),
                    (near_key, tile_a, &chunks),
                ],
                eye,
                |_, _| {
                    seated.set(seated.get() + 1);
                    vec![42]
                },
            );
        };
        run(&mut crowd, DVec2::ZERO);
        assert_eq!(crowd.chunks.len(), 1);
        assert_eq!(seated.get(), 1);

        // Second call caches without re-seating.
        run(&mut crowd, DVec2::ZERO);
        assert_eq!(seated.get(), 1);

        // Moving eye far away evicts the chunk.
        run(&mut crowd, DVec2::new(10_000.0, 0.0));
        assert!(crowd.chunks.is_empty());
    }
}
