//! Sculptures put on the bed for divers. Each is carved ([`timefly_landmarks::sculpt`]) from the
//! distance to its surface, as is a cast of someone who stands in a crowd many times over.
//!
//! [`figure`] is a person with a face and clothes, [`christ`] and [`atlas`] are single figures, and
//! [`museum`] is the works off Cancún.

mod atlas;
mod christ;
mod figure;
mod museum;

use std::f32::consts::{PI, TAU};
use std::sync::Arc;

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use timefly_core::landmarks::wrecks::Ship;
use timefly_core::vegetation::bed_life::Grown;
use timefly_geom::Builder;
use timefly_landmarks::sculpt::{Carving, carve, egg, quick_surface};

use self::figure::{Body, v};
use super::hulk::{Grain, Hulk, Sea, Stuff, chance, colours};
use super::{Job, Made, Part};
use crate::underwater::growth_models::{Shapes, Stand};

type Shape = Arc<dyn Fn(Vec3) -> f32 + Send + Sync>;

/// A box of a shape, carved in cells of its own size (m).
struct Cut {
    shape: Shape,
    within: [Vec3; 2],
    cell_m: f32,
}

fn cut(shape: impl Fn(Vec3) -> f32 + Send + Sync + 'static, within: [Vec3; 2], cell_m: f32) -> Cut {
    Cut {
        shape: Arc::new(shape),
        within,
        cell_m,
    }
}

impl Cut {
    fn carved(&self, cell_m: f32) -> Carving {
        let [lo, hi] = self.within;
        quick_surface(|p| (self.shape)(p), lo, hi, cell_m)
    }
}

/// One figure or thing, and everywhere it stands.
struct Piece {
    cuts: Vec<Cut>,
    stuff: Stuff,
    grain: Grain,
    at: Vec<Transform>,
    /// What is drawn of it from afar, if it is not alone.
    far: Option<Cut>,
    /// What stops the nymph: its own shape in cells of this size (m), or a post as high and as thick
    /// (m) as someone who stands.
    solid: Solid,
}

#[derive(Clone, Copy)]
enum Solid {
    Carved(f32),
    Post([f32; 2]),
}

/// From this far off (m) one can't tell the faces in a crowd.
const FACES_M: f32 = 7.0;

impl Piece {
    fn new(cuts: Vec<Cut>, stuff: Stuff, grain: Grain, coarse_m: f32) -> Piece {
        Piece {
            cuts,
            stuff,
            grain,
            at: vec![Transform::IDENTITY],
            far: None,
            solid: Solid::Carved(coarse_m),
        }
    }

    fn at(mut self, places: impl IntoIterator<Item = Transform>) -> Piece {
        self.at = places.into_iter().collect();
        self
    }

    fn made(self, sea: &Sea, seed: usize) -> Made {
        let skin = |cuts: &[Cut]| {
            let mut whole: Option<Mesh> = None;
            for cut in cuts {
                let mesh = painted(cut, self.stuff, self.grain, sea, seed);
                match &mut whole {
                    Some(whole) => whole.merge(&mesh).expect("the cuts share attributes"),
                    None => whole = Some(mesh),
                }
            }
            whole
        };
        let near = skin(&self.cuts).map(|mesh| Part {
            mesh,
            at: self.at.clone(),
            seen_m: self.far.is_some().then_some([0.0, FACES_M]),
        });
        let far = self.far.as_ref().and_then(|far| {
            Some(Part {
                mesh: skin(std::slice::from_ref(far))?,
                at: self.at.clone(),
                seen_m: Some([FACES_M, 1_000.0]),
            })
        });
        let mut plates = Vec::new();
        match self.solid {
            Solid::Carved(cell_m) => {
                for cut in &self.cuts {
                    let c = cut.carved(cell_m);
                    plates.extend(c.triangles.iter().map(|t| t.map(|i| c.points[i])));
                }
            }
            Solid::Post([high, thick]) => {
                let mut post = Builder::default();
                post.prism(Vec3::ZERO, Vec3::Y * high, thick);
                plates.extend(post.faces());
            }
        }
        let solid = self
            .at
            .iter()
            .flat_map(|at| plates.iter().map(|t| t.map(|p| at.transform_point(p))))
            .collect();
        Made {
            parts: near.into_iter().chain(far).collect(),
            solid,
        }
    }
}

/// The skin of `cut` in its paint, darker in its hollows, where the light from above is shut out.
fn painted(cut: &Cut, stuff: Stuff, grain: Grain, sea: &Sea, seed: usize) -> Mesh {
    let carving = cut.carved(cut.cell_m);
    let mut normals = vec![Vec3::ZERO; carving.points.len()];
    for t in &carving.triangles {
        let [a, b, c] = t.map(|i| carving.points[i]);
        let across = (b - a).cross(c - a);
        for i in t {
            normals[*i] += across;
        }
    }
    for n in &mut normals {
        *n = n.normalize_or(Vec3::Y);
    }
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, carving.points.clone())
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals.clone())
    .with_inserted_indices(Indices::U32(
        carving
            .triangles
            .iter()
            .flatten()
            .map(|i| *i as u32)
            .collect(),
    ));
    let mut colours = colours(&mesh, stuff, grain, sea, seed);
    let reach = 2.0 * cut.cell_m;
    for ((colour, p), n) in colours.iter_mut().zip(&carving.points).zip(&normals) {
        let open = (cut.shape)(*p + *n * reach) / reach;
        let shade = 0.45 + 0.55 * (open / 0.9).clamp(0.0, 1.0);
        for c in &mut colour[..3] {
            *c *= shade;
        }
    }
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colours);
    mesh
}

/// A body, its head in finer cells than the rest.
fn cast(body: Body, body_m: f32, head_m: f32) -> Vec<Cut> {
    let middle = body.chin() + body.face * Vec3::Y * 0.45 * body.head_m;
    let round = Vec3::splat(0.95 * body.head_m);
    vec![
        cut(move |p| body.trunk(p), body.bounds(), body_m),
        cut(
            move |p| body.bust(p),
            [middle - round, middle + round],
            head_m,
        ),
    ]
}

fn stand(x: f32, z: f32, yaw: f32) -> Transform {
    Transform::from_xyz(x, 0.0, z).with_rotation(Quat::from_rotation_y(yaw))
}

/// The coral and fans set on, or grown on, what stands here.
#[derive(Default)]
struct Garden(Shapes);

impl Garden {
    fn plant(&mut self, kind: Grown, foot: Vec3, tall_m: f32, yaw: f32, seed: usize) {
        self.0.grow(
            kind,
            &Stand {
                foot,
                tall_m,
                yaw,
                shade: chance(seed),
                drift: Vec2::ZERO,
                slope: Vec2::ZERO,
            },
        );
    }

    fn made(self) -> Made {
        let part = (!self.0.is_empty()).then(|| Part::whole(self.0.mesh()));
        Made {
            parts: part.into_iter().collect(),
            solid: Vec::new(),
        }
    }
}

/// What there is to build of `ship`, each part a task of its own, about its middle on the bed.
pub(super) fn jobs(ship: Ship, sea: Sea, seed: usize) -> Vec<Job> {
    let mut jobs: Vec<Job> = Vec::new();
    let mut piece = |k: usize, make: fn() -> Piece| {
        jobs.push(Box::new(move || make().made(&sea, seed + k)));
    };
    match ship {
        Ship::ChristOfTheAbyss => {
            piece(0, || christ_figure(PLINTH_M, Stuff::Verdigris));
            piece(0, || christ_face(PLINTH_M, Stuff::Verdigris));
        }
        Ship::ChristOfKeyLargo => {
            piece(0, || christ_figure(BLOCK_M, Stuff::Verdigris));
            piece(0, || christ_face(BLOCK_M, Stuff::Verdigris));
        }
        Ship::ChristOfMolinere => {
            piece(0, || christ_figure(FOOTING_M, Stuff::Cement));
            piece(0, || christ_face(FOOTING_M, Stuff::Cement));
        }
        Ship::OceanAtlas => {
            piece(0, || atlas_block(0));
            piece(0, || atlas_block(1));
            piece(0, || atlas_block(2));
            piece(0, atlas_face);
            piece(1, reef_balls);
        }
        Ship::MusaNizuc => {
            piece(0, gardener);
            piece(1, inertia);
            piece(2, listener);
            piece(3, || {
                let cuts = cast(museum::angel(), 0.026, 0.0095);
                Piece::new(cuts, Stuff::Cement, Grain::MAN, 0.14).at([on_slab(ANGEL)])
            });
            piece(4, || {
                let cuts = cast(museum::burning(), 0.026, 0.0095);
                Piece::new(cuts, Stuff::Cement, Grain::MAN, 0.14).at([on_slab(BURNING)])
            });
            piece(5, houses);
        }
        Ship::MusaManchones => {
            piece(0, beetle);
            piece(1, child);
            piece(2, bankers);
            piece(3, collector);
            let crowd = museum::crowd();
            for k in 0..museum::CASTS {
                let of = crowd.people.iter().filter(|(who, _)| *who == k);
                let at: Vec<Transform> = of.map(|(_, at)| *at).collect();
                jobs.push(Box::new(move || {
                    let body = museum::cast(k);
                    let all = move |p| body.trunk(p).min(body.bust(p));
                    let piece = Piece {
                        far: Some(cut(all, body.bounds(), 0.065)),
                        solid: Solid::Post([1.7, 0.24]),
                        ..Piece::new(cast(body, 0.03, 0.0098), Stuff::Cement, Grain::MAN, 0.0)
                    };
                    piece.at(at).made(&sea, seed + 100 + k)
                }));
            }
        }
        _ => {}
    }
    jobs.push(Box::new(move || {
        let mut ground = Hulk::default();
        let mut garden = Garden::default();
        lay_ground(ship, &mut ground, &mut garden, sea, seed);
        let settled = ground.painted(|p| p, &sea, seed);
        let planted = garden.made();
        Made {
            parts: settled.parts.into_iter().chain(planted.parts).collect(),
            solid: settled.solid,
        }
    }));
    jobs
}

/// The slabs, plinths and stones, and the coral on them.
fn lay_ground(ship: Ship, ground: &mut Hulk, garden: &mut Garden, sea: Sea, seed: usize) {
    let mut slab = |x: f32, z: f32, yaw: f32, size: Vec3| {
        let middle = v(x, 0.5 * size.y - 0.2, z);
        let size = size + Vec3::Y * 0.4;
        ground.block(Stuff::Cement, middle, size, Quat::from_rotation_y(yaw));
    };
    match ship {
        Ship::ChristOfTheAbyss => {
            slab(0.0, 0.0, 0.0, v(2.4, 0.22, 2.4));
            slab(0.0, 0.0, 0.0, v(1.1, PLINTH_M, 1.1));
            // The plaque to Duilio Marcante, whose idea it was.
            let lean = Quat::from_rotation_z(0.5);
            let at = v(1.45, 0.2, 0.75);
            ground.block(Stuff::Stone, at, v(0.6, 0.35, 0.7), lean);
            let face = at + lean * v(0.0, 0.18, 0.0);
            ground.block(Stuff::Bronze, face, v(0.42, 0.03, 0.52), lean);
        }
        Ship::ChristOfKeyLargo => {
            slab(0.0, 0.0, 0.0, v(2.4, BLOCK_M, 2.4));
            block_garden(garden, sea, seed);
        }
        Ship::ChristOfMolinere => slab(0.0, 0.0, 0.0, v(1.5, FOOTING_M, 1.5)),
        Ship::OceanAtlas => {
            // The girl kneels on the slab she was lowered on.
            slab(-0.1, -0.1, 0.0, v(6.0, 0.16, 5.0));
        }
        Ship::MusaNizuc => {
            for [x, z, yaw] in [LISTENER, ANGEL, BURNING] {
                slab(x, z, yaw, v(1.5, museum::SLAB_M, 1.5));
            }
            let [x, z, yaw] = INERTIA;
            let middle = stand(x, z, yaw).transform_point(v(0.8, 0.0, 0.0));
            slab(middle.x, middle.z, yaw, v(3.6, museum::SLAB_M, 2.8));
            nizuc_garden(garden, sea, seed);
        }
        Ship::MusaManchones => {
            let [x, z, yaw] = COLLECTOR;
            let middle = stand(x, z, yaw).transform_point(v(0.4, 0.0, 0.0));
            slab(middle.x, middle.z, yaw, v(2.6, museum::SLAB_M, 2.6));
            let crowd = museum::crowd();
            let wide = museum::SLAB_WIDE_M - 0.03;
            for (at, yaw) in &crowd.slabs {
                slab(at.x, at.z, *yaw, v(wide, museum::SLAB_M, wide));
            }
            // Sponges and fans have settled on some heads and shoulders.
            for (k, (_, at)) in crowd.people.iter().enumerate() {
                let seed = seed + 17 * k;
                if chance(seed + 1) > 0.12 * sea.stands {
                    continue;
                }
                let side = if chance(seed + 2) < 0.5 { -0.15 } else { 0.15 };
                let (kind, foot) = match (chance(seed + 3) * 4.0) as usize {
                    0 => (Grown::SeaFan, v(-0.02, 1.4, side)),
                    1 => (Grown::Sponge, v(0.0, 1.41, side)),
                    2 => (Grown::BrainCoral, v(-0.02, 1.69, 0.0)),
                    _ => (Grown::StaghornCoral, v(-0.02, 1.4, side)),
                };
                let tall = match kind {
                    Grown::SeaFan => 0.3 + 0.3 * chance(seed + 4),
                    Grown::BrainCoral => 0.1,
                    _ => 0.12 + 0.12 * chance(seed + 4),
                };
                let foot = at.transform_point(foot);
                garden.plant(kind, foot, tall, TAU * chance(seed + 5), seed + 6);
            }
        }
        _ => {}
    }
}

/// How high (m) Christ stands off the bed: on his plinth at San Fruttuoso, on twenty tonnes of
/// concrete off Key Largo, and on a footing in Molinere Bay.
const PLINTH_M: f32 = 0.55;
const BLOCK_M: f32 = 1.35;
const FOOTING_M: f32 = 0.3;

fn raised(base_m: f32) -> Transform {
    Transform::from_xyz(0.0, base_m - 0.01, 0.0)
}

fn christ_figure(base_m: f32, stuff: Stuff) -> Piece {
    let cuts = vec![cut(christ::robe, christ::ROBE, 0.02)];
    Piece::new(cuts, stuff, Grain::MAN, 0.12).at([raised(base_m)])
}

fn christ_face(base_m: f32, stuff: Stuff) -> Piece {
    let (middle, half) = christ::BUST;
    let mut cuts = vec![cut(christ::bust, [middle - half, middle + half], 0.0095)];
    cuts.extend(christ::hand_boxes().map(|within| cut(christ::hands, within, 0.0095)));
    Piece::new(cuts, stuff, Grain::MAN, 0.07).at([raised(base_m)])
}

/// The coral that has come from the reef round Key Largo's Christ on to the rim of his block.
fn block_garden(garden: &mut Garden, sea: Sea, seed: usize) {
    let grown = 0.4 + 0.6 * (sea.stands / Sea::CORAL.stands);
    let kinds = [
        (Grown::BrainCoral, 0.2),
        (Grown::SeaFan, 0.5),
        (Grown::Sponge, 0.28),
        (Grown::StaghornCoral, 0.3),
    ];
    for k in 0..11 {
        let seed = seed + 60 + 5 * k;
        let (s, c) = (TAU * (k as f32 + 0.6 * chance(seed)) / 11.0).sin_cos();
        // Out to the edge of the square, a hand's breadth in.
        let out = (0.95 + 0.12 * chance(seed + 1)) / s.abs().max(c.abs());
        let (kind, tall) = kinds[k % 4];
        let tall = tall * (0.7 + 0.6 * chance(seed + 2)) * grown;
        garden.plant(
            kind,
            v(out * c, BLOCK_M - 0.02, out * s),
            tall,
            TAU * chance(seed + 3),
            seed,
        );
    }
}

/// One of the three blocks Ocean Atlas was cast in, from the foot up. They meet at her seams, where
/// a cell of each overlaps.
fn atlas_block(k: usize) -> Piece {
    const CELL_M: f32 = 0.05;
    let [mut lo, mut hi] = atlas::BODY;
    if k > 0 {
        lo.y = atlas::SEAMS_M[k - 1] - CELL_M;
    }
    if k < 2 {
        hi.y = atlas::SEAMS_M[k] + CELL_M;
    }
    let cuts = vec![cut(atlas::body, [lo, hi], CELL_M)];
    Piece::new(cuts, Stuff::Cement, Grain::GIANT, 0.3).at([on_slab([0.0; 3])])
}

fn atlas_face() -> Piece {
    let (middle, half) = atlas::bust_box();
    let cuts = vec![cut(atlas::bust, [middle - half, middle + half], 0.032)];
    Piece::new(cuts, Stuff::Cement, Grain::GIANT, 0.3).at([on_slab([0.0; 3])])
}

/// The hollow balls set out round her feet for the fish.
fn reef_balls() -> Piece {
    let ball = |p: Vec3| {
        let dome = egg(p, Vec3::ZERO, v(0.55, 0.62, 0.55)).max(-0.1 - p.y);
        let hollow = egg(p, Vec3::ZERO, v(0.45, 0.52, 0.45));
        let holes = [0.2, 0.4, 0.2, 0.4, 0.3]
            .into_iter()
            .enumerate()
            .map(|(k, up)| {
                let (s, c) = (TAU * k as f32 / 5.0).sin_cos();
                let out = v(0.55 * c, up, 0.55 * s);
                egg(p, out, Vec3::splat(0.17))
            });
        let holes = holes.fold(f32::INFINITY, f32::min);
        carve(carve(dome, hollow, 0.02), holes, 0.03)
    };
    let cuts = vec![cut(ball, [v(-0.7, -0.15, -0.7), v(0.7, 0.75, 0.7)], 0.035)];
    let at = [[3.6, 1.3, 0.3], [2.9, 3.0, 2.0], [3.7, -2.2, 1.1]];
    let at = at.map(|[x, z, yaw]| stand(x, z, yaw));
    Piece::new(cuts, Stuff::Cement, Grain::MAN, 0.12).at(at)
}

/// Where the single works stand off Punta Nizuc, and how they are turned.
const GARDENER: [f32; 3] = [0.0, 0.0, 0.5];
const INERTIA: [f32; 3] = [-10.0, 5.0, -0.5];
const LISTENER: [f32; 3] = [7.5, -6.0, 2.2];
const ANGEL: [f32; 3] = [8.0, 6.0, -2.3];
const BURNING: [f32; 3] = [-9.0, -6.5, 0.9];
const HOUSES: [[f32; 3]; 4] = [
    [17.0, -1.5, 0.3],
    [18.8, 0.9, -0.5],
    [16.6, 2.0, 1.4],
    [19.6, -2.6, 2.4],
];
/// And at Manchones, beside the crowd.
const BEETLE: [f32; 3] = [13.5, -9.0, 0.7];
const COLLECTOR: [f32; 3] = [22.0, 0.0, -2.6];
const BANKERS: [[f32; 3]; 6] = [
    [12.5, 8.5, 0.4],
    [14.2, 10.6, 1.9],
    [16.6, 9.6, 3.3],
    [16.4, 7.2, 4.4],
    [14.0, 6.2, 5.6],
    [18.4, 11.6, 2.5],
];

fn on_slab([x, z, yaw]: [f32; 3]) -> Transform {
    let mut at = stand(x, z, yaw);
    at.translation.y = museum::SLAB_M;
    at
}

fn on_sand([x, z, yaw]: [f32; 3]) -> Transform {
    stand(x, z, yaw)
}

fn gardener() -> Piece {
    let within = [v(-1.0, -0.05, -1.32), v(1.02, 1.4, 1.32)];
    let cuts = vec![cut(museum::gardener(), within, 0.028)];
    Piece::new(cuts, Stuff::Cement, Grain::MAN, 0.12).at([on_sand(GARDENER)])
}

fn inertia() -> Piece {
    let within = [v(-0.72, -0.05, -1.22), v(2.35, 1.45, 1.22)];
    let cuts = vec![cut(museum::inertia(), within, 0.03)];
    Piece::new(cuts, Stuff::Cement, Grain::MAN, 0.14).at([on_slab(INERTIA)])
}

fn listener() -> Piece {
    let within = [v(-0.4, -0.05, -0.55), v(0.45, 1.85, 0.55)];
    let cuts = vec![cut(museum::listener(), within, 0.015)];
    Piece::new(cuts, Stuff::Cement, Grain::MAN, 0.14).at([on_slab(LISTENER)])
}

fn houses() -> Piece {
    let within = [v(-0.95, -0.05, -0.8), v(0.95, 1.95, 0.8)];
    let cuts = vec![cut(museum::house, within, 0.035)];
    Piece::new(cuts, Stuff::Cement, Grain::MAN, 0.12).at(HOUSES.map(on_sand))
}

fn beetle() -> Piece {
    let within = [v(-2.3, -0.05, -0.95), v(2.25, 1.65, 0.95)];
    let cuts = vec![cut(museum::beetle, within, 0.04)];
    Piece::new(cuts, Stuff::Cement, Grain::MAN, 0.2).at([on_sand(BEETLE)])
}

fn child() -> Piece {
    let within = [v(0.15, 0.7, -0.75), v(1.5, 1.8, 0.75)];
    let cuts = vec![cut(museum::child(), within, 0.018)];
    Piece::new(cuts, Stuff::Cement, Grain::MAN, 0.12).at([on_sand(BEETLE)])
}

fn bankers() -> Piece {
    let within = [v(-0.75, -0.05, -0.5), v(0.6, 0.85, 0.75)];
    let cuts = vec![cut(museum::banker(), within, 0.024)];
    Piece::new(cuts, Stuff::Cement, Grain::MAN, 0.14).at(BANKERS.map(on_sand))
}

fn collector() -> Piece {
    let within = [v(-0.6, -0.05, -1.05), v(1.32, 1.85, 1.15)];
    let cuts = vec![cut(museum::collector(), within, 0.028)];
    Piece::new(cuts, Stuff::Cement, Grain::MAN, 0.14).at([on_slab(COLLECTOR)])
}

/// The coral in the gardener's pots, the angel's wings and the flames of the man on fire.
fn nizuc_garden(garden: &mut Garden, sea: Sea, seed: usize) {
    let grown = 0.4 + 0.6 * (sea.stands / Sea::CORAL.stands);
    let at = on_sand(GARDENER);
    let kinds = [Grown::StaghornCoral, Grown::Sponge, Grown::SeaFan];
    for (k, pot) in museum::POTS.into_iter().enumerate() {
        let foot = at.transform_point(pot + Vec3::Y * (museum::POT_M - 0.06));
        let tall = (0.22 + 0.2 * chance(seed + k)) * grown;
        garden.plant(kinds[k % 3], foot, tall, k as f32, seed + 40 + k);
    }
    // Each wing is of three fans, the highest in the middle, spread across her back.
    let (at, across) = (on_slab(ANGEL), 0.5 * PI - ANGEL[2]);
    for side in [-1.0, 1.0] {
        for (out, up, tall) in [(0.06, 1.24, 1.15), (0.14, 1.17, 1.0), (0.2, 1.05, 0.85)] {
            let foot = at.transform_point(v(-0.15, up, side * out));
            garden.plant(Grown::SeaFan, foot, tall * grown, across, 3);
        }
    }
    let at = on_slab(BURNING);
    for k in 0..46 {
        let seed = seed + 300 + 9 * k;
        let (height, round) = (0.55 + 0.85 * chance(seed), TAU * chance(seed + 1));
        let foot = v(0.11 * round.cos(), height, 0.17 * round.sin());
        let tall = (0.14 + 0.16 * chance(seed + 2)) * grown;
        let foot = at.transform_point(foot);
        garden.plant(Grown::StaghornCoral, foot, tall, round, seed + 3);
    }
}
