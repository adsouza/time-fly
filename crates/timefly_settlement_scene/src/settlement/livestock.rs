//! Livestock in farm stockyards. The pen's building owns the animals, so they
//! stream, hide and unload with it. Which animals a farm keeps follows
//! [`herded`]: no pen is laid out where none were herded yet.
use super::tiles::PlacedBuilding;
use crate::scene::TERRAIN_LAYER;
use crate::scene::obstacles::mobile::Body;
use crate::scene::obstacles::mobile::animal_body;
use crate::spotting::Spottable;
use bevy::{
    camera::visibility::{RenderLayers, VisibilityRange},
    light::NotShadowCaster,
    prelude::*,
};
use timefly_core::{
    discoveries::Find,
    region::grid::RegionGrid,
    settlement::{
        farms::Livestock,
        troughs::{Holds, pen_troughs, places, size_for},
    },
};
use timefly_landmarks::geometry::{Builder, oval, profile, shaded_mesh, shaded_mesh_in, taper};
use timefly_settlement::fleece;
use timefly_settlement::solar_flock::{Doing, Sheep};
use timefly_settlement::troughs::{facing, pen_animal, pen_floor_m};

/// Coats per species, mixed by each animal's seed.
const COATS: usize = 3;

/// How an animal holds its head.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pose {
    Standing,
    /// Head down to the grass, or rooting or pecking.
    Grazing,
    /// Drinking or feeding, its muzzle just inside the rim of its kind's trough.
    AtTrough,
}

impl Pose {
    const ALL: [Self; 3] = [Self::Standing, Self::Grazing, Self::AtTrough];
}
const POSES: usize = Pose::ALL.len();
/// How far (m) under a trough's rim the muzzle of an animal at it dips.
const DIP_M: f32 = 0.05;
/// How steeply (radians) a head hangs into a trough, where the neck lets it.
const HANG: f32 = 1.0;

#[derive(Resource)]
pub(super) struct LivestockAssets {
    /// `[kind][coat][pose]`, kinds in [`Livestock::ALL`] order.
    meshes: Vec<[[AnimalMesh; POSES]; COATS]>,
    /// `[kind][coat]`: the tail that swishes on its own, and where it hangs from, for the kinds
    /// that swish ([`Beast::tail`]).
    tails: Vec<[Option<Tail>; COATS]>,
    /// `[kind][coat]`: for the kinds that peck ([`pecks`]), the animal drawn without its neck
    /// and head, and the neck and head that dip on their own.
    heads: Vec<[Option<Heads>; COATS]>,
    hide: Handle<StandardMaterial>,
    /// The sheep's: for their skin and fleece, and for the shells round it.
    wool: [Handle<StandardMaterial>; 2],
    /// `[coat][pose]`: the shells of a sheep's fleece.
    shells: [[Handle<Mesh>; POSES]; COATS],
}

/// A pecking animal in three parts: the body, which stays put, and the neck and head, which
/// the [`Rig`] turns.
struct Heads {
    body: AnimalMesh,
    neck: Handle<Mesh>,
    head: Handle<Mesh>,
    rig: Rig,
}

/// Whether `kind` pecks at the ground now and then ([`crate::scene::peck`]) instead of
/// standing or grazing still: the chickens, which otherwise stood frozen in their yards (the
/// owner's ask, 2026-12-14).
fn pecks(kind: Livestock) -> bool {
    kind == Livestock::Chicken
}

/// How a neck turns about its shoulder and a head about its poll to bring the muzzle (or beak)
/// down to the ground: [`Beast::turns`] for grazing, taken part of the way.
#[derive(Clone, Copy, Debug)]
struct Rig {
    pivot: Vec3,
    poll: Vec3,
    /// The neck's and head's full turns (radians about +z), grazing.
    neck: f32,
    head: f32,
}

impl Rig {
    /// The neck's pose with the head `down` of the way (0 standing, 1 at the ground).
    fn neck(&self, down: f32) -> Transform {
        let bend = Quat::from_rotation_z(self.neck * down);
        Transform::from_translation(self.pivot - bend * self.pivot).with_rotation(bend)
    }

    /// The head's pose with it `down` of the way, riding on the end of the neck.
    fn head(&self, down: f32) -> Transform {
        let bend = Quat::from_rotation_z(self.neck * down);
        let nod = Quat::from_rotation_z(self.head * down);
        let poll = self.pivot + bend * (self.poll - self.pivot);
        Transform::from_translation(poll - nod * self.poll).with_rotation(nod)
    }
}

/// A pecking animal's neck or head, dipped by its own `phase`.
#[derive(Component)]
pub(super) struct Peck {
    rig: Rig,
    phase: f32,
    /// The head, or else the neck.
    head: bool,
}

/// Dip the pecking heads in view. Those out of view keep their last pose, and a bird standing
/// up between bouts leaves its transform unchanged, so it costs nothing to propagate.
pub(super) fn peck_heads(
    time: Res<Time>,
    mut parts: Query<(&Peck, &mut Transform, &ViewVisibility)>,
) {
    let clock = time.elapsed_secs();
    for (peck, mut transform, seen) in &mut parts {
        if !seen.get() {
            continue;
        }
        let down = crate::scene::peck::peck(clock, peck.phase);
        let pose = if peck.head {
            peck.rig.head(down)
        } else {
            peck.rig.neck(down)
        };
        transform.set_if_neq(pose);
    }
}

/// A swishing tail's mesh and the point it hangs from (model metres).
type Tail = (AnimalMesh, Vec3);

struct AnimalMesh(Handle<Mesh>, Body);

impl AnimalMesh {
    fn new(mesh: Mesh, meshes: &mut Assets<Mesh>) -> Self {
        let body = animal_body(&mesh);
        Self(meshes.add(mesh), body)
    }
}

/// A farm animal's tail, swishing about its root now and then
/// ([`crate::scene::tail::swish`]) by the animal's own `phase`.
#[derive(Component)]
pub(super) struct Swish {
    root: Vec3,
    phase: f32,
}

/// Swish the tails in view. Those out of view keep their last pose.
pub(super) fn swish_tails(
    time: Res<Time>,
    mut tails: Query<(&Swish, &mut Transform, &ViewVisibility)>,
) {
    use crate::scene::tail;
    let clock = time.elapsed_secs();
    for (swish, mut transform, seen) in &mut tails {
        if !seen.get() {
            continue;
        }
        let turn = tail::swish(clock, swish.phase, tail::SWISH_RAD);
        transform.set_if_neq(
            Transform::from_translation(tail::shift(swish.root, turn)).with_rotation(turn),
        );
    }
}

pub(super) fn load(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut turn: Option<ResMut<crate::scene::RegionAssetTurn>>,
    frame: Option<Res<bevy::diagnostic::FrameCount>>,
) {
    if !crate::scene::claim_region_asset_turn(turn.as_deref_mut(), frame.map(|f| f.0)) {
        return;
    }
    let beasts: Vec<[Beast; COATS]> = Livestock::ALL
        .iter()
        .map(|&kind| std::array::from_fn(|coat| model(kind, coat)))
        .collect();
    let tails = beasts
        .iter()
        .map(|coats| {
            std::array::from_fn(|coat| {
                let beast = &coats[coat];
                (!beast.tail.is_empty()).then(|| {
                    (
                        AnimalMesh::new(beast.tail_mesh(), &mut meshes),
                        beast.tail_root,
                    )
                })
            })
        })
        .collect();
    let heads = beasts
        .iter()
        .zip(Livestock::ALL)
        .map(|(coats, kind)| {
            std::array::from_fn(|coat| {
                pecks(kind).then(|| {
                    let beast = &coats[coat];
                    let [body, neck, head] = beast.parts();
                    Heads {
                        body: AnimalMesh::new(body, &mut meshes),
                        neck: meshes.add(neck),
                        head: meshes.add(head),
                        rig: beast.rig(),
                    }
                })
            })
        })
        .collect();
    let sheep = &beasts[Livestock::Sheep as usize];
    let shells = std::array::from_fn(|coat| {
        Pose::ALL.map(|pose| {
            let fleece = sheep[coat].fleece(pose).expect("a sheep has a fleece");
            meshes.add(fleece::shells(&fleece))
        })
    });
    let meshes = beasts
        .iter()
        .map(|coats| {
            std::array::from_fn(|coat| {
                Pose::ALL.map(|pose| AnimalMesh::new(coats[coat].mesh(pose, false), &mut meshes))
            })
        })
        .collect();
    commands.insert_resource(LivestockAssets {
        meshes,
        tails,
        heads,
        wool: wool(&mut images).map(|look| materials.add(look)),
        shells,
        // The colours, gradients included, ride in the vertices.
        hide: materials.add(StandardMaterial {
            perceptual_roughness: 0.9,
            emissive: crate::scene::shade_floor_emissive(Color::srgb(0.45, 0.4, 0.35)),
            alpha_mode: crate::scene::FADES,
            ..default()
        }),
    });
}

/// What a sheep is drawn with, and the shells round its fleece ([`fleece`]).
fn wool(images: &mut Assets<Image>) -> [StandardMaterial; 2] {
    use crate::textures::{linear_to_srgb, mip_chain, rgba_layer, texture_array};
    let side = crate::textures::TEXTURE_PX as f32;
    let layer = rgba_layer(|x, y| {
        let (shade, height) = fleece::wool_texel((x as f32 + 0.5) / side, (y as f32 + 0.5) / side);
        let [r, g, b] = shade.map(linear_to_srgb);
        [r, g, b, (height * 255.).round() as u8]
    });
    let format = bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb;
    let picture = texture_array(&[mip_chain(&layer, fleece::wool_mip)], format);
    // Seen edge on, a picture is averaged until every shell is whole and the outline smooth: the
    // shells' is not, or only a little.
    let mut sharp = picture.clone();
    if let bevy::image::ImageSampler::Descriptor(sampler) = &mut sharp.sampler {
        sampler.lod_max_clamp = 1.5;
    }
    [picture, sharp].map(|picture| {
        let picture = images.add(picture);
        StandardMaterial {
            base_color_texture: Some(picture.clone()),
            perceptual_roughness: 0.95,
            reflectance: 0.2,
            emissive: crate::scene::shade_floor_emissive(Color::srgb(0.62, 0.59, 0.54)),
            emissive_texture: Some(picture),
            alpha_mode: AlphaMode::Mask(fleece::CUTOFF),
            ..default()
        }
    })
}

const DARK: [u8; 3] = [36, 30, 27];
const HORN: [u8; 3] = [214, 204, 178];
const PINK: [u8; 3] = [214, 150, 140];

/// The coat of `kind`'s `coat`th variety: hide (or fleece), then the face, legs or mane it
/// pairs with.
fn coat_colours(kind: Livestock, coat: usize) -> ([u8; 3], [u8; 3]) {
    let table: [([u8; 3], [u8; 3]); COATS] = match kind {
        Livestock::Cattle => [
            ([118, 74, 44], [118, 74, 44]),
            ([38, 34, 32], [38, 34, 32]),
            ([222, 212, 190], [222, 212, 190]),
        ],
        Livestock::Zebu => [
            ([214, 208, 196], [120, 116, 110]),
            ([176, 168, 154], [96, 90, 84]),
            ([150, 95, 60], [96, 62, 42]),
        ],
        Livestock::Buffalo => [
            ([62, 60, 60], [62, 60, 60]),
            ([44, 42, 42], [44, 42, 42]),
            ([92, 86, 82], [92, 86, 82]),
        ],
        Livestock::Sheep => [
            ([226, 219, 199], [226, 212, 194]),
            ([214, 205, 182], [48, 42, 40]),
            ([92, 84, 76], [48, 42, 40]),
        ],
        Livestock::Goat => [
            ([232, 226, 214], [232, 226, 214]),
            ([118, 84, 56], [40, 34, 30]),
            ([44, 38, 34], [44, 38, 34]),
        ],
        Livestock::Pig => [
            ([226, 170, 158], [200, 128, 120]),
            ([52, 46, 44], [92, 80, 76]),
            ([158, 90, 56], [120, 66, 44]),
        ],
        Livestock::Chicken => [
            ([240, 236, 226], [222, 168, 60]),
            ([172, 92, 42], [222, 168, 60]),
            ([58, 50, 46], [170, 150, 80]),
        ],
        Livestock::Horse => [
            ([112, 64, 36], [36, 30, 27]),
            ([164, 88, 42], [182, 120, 70]),
            ([206, 202, 194], [170, 164, 156]),
        ],
        Livestock::Llama => [
            ([236, 228, 210], [236, 228, 210]),
            ([146, 98, 62], [146, 98, 62]),
            ([64, 50, 42], [64, 50, 42]),
        ],
    };
    table[coat]
}

/// An animal in coloured layers: the body stays put, the neck turns about the shoulder
/// (`pivot`) and the head about the poll (`poll`), so one model also bows to graze. A long
/// tail that swishes at the flies (cattle, zebu, buffalo, horses) is drawn on its own, turning
/// about `tail_root`.
#[derive(Default)]
struct Beast {
    body: Vec<(Builder, [u8; 3])>,
    neck: Vec<(Builder, [u8; 3])>,
    head: Vec<(Builder, [u8; 3])>,
    tail: Vec<(Builder, [u8; 3])>,
    tail_root: Vec3,
    pivot: Vec3,
    poll: Vec3,
    /// The tip of the muzzle (or beak), standing.
    muzzle: Vec3,
    /// How far the neck turns down to graze (radians).
    bow: f32,
    /// The height the grazing muzzle reaches for (m).
    ground: f32,
    /// The height it reaches for in a trough (m).
    trough: f32,
    /// The colour of the layers that are wool.
    wool: Option<[u8; 3]>,
}

fn layer(layers: &mut Vec<(Builder, [u8; 3])>, colour: [u8; 3]) -> &mut Builder {
    let i = match layers.iter().position(|(_, c)| *c == colour) {
        Some(i) => i,
        None => {
            layers.push((Builder::default(), colour));
            layers.len() - 1
        }
    };
    &mut layers[i].0
}

impl Beast {
    fn body(&mut self, c: [u8; 3]) -> &mut Builder {
        layer(&mut self.body, c)
    }
    fn neck(&mut self, c: [u8; 3]) -> &mut Builder {
        layer(&mut self.neck, c)
    }
    fn head(&mut self, c: [u8; 3]) -> &mut Builder {
        layer(&mut self.head, c)
    }
    fn tail(&mut self, c: [u8; 3]) -> &mut Builder {
        layer(&mut self.tail, c)
    }

    /// The neck's and head's turns (radians, about +z: negative bows forward and down) for
    /// the pose: none standing; grazing, the neck by `bow` and the head on until the muzzle
    /// reaches `ground`, or points straight down if it can't; at a trough, the neck only as far
    /// as leaves the head hanging into it.
    fn turns(&self, pose: Pose) -> (f32, f32) {
        match pose {
            Pose::Standing => (0., 0.),
            Pose::Grazing => (self.bow, self.nod(self.bow, self.ground)),
            Pose::AtTrough => {
                let h = self.muzzle - self.poll;
                let hangs = |neck: f32| h.y.atan2(h.x) + self.nod(neck, self.trough);
                let neck = (0..=20)
                    .map(|i| self.bow * i as f32 / 20.)
                    .min_by(|a, b| {
                        (hangs(*a) + HANG)
                            .abs()
                            .total_cmp(&(hangs(*b) + HANG).abs())
                    })
                    .unwrap_or(self.bow);
                (neck, self.nod(neck, self.trough))
            }
        }
    }

    /// The head's turn that brings the muzzle to the height `to` with the neck turned by `neck`.
    fn nod(&self, neck: f32, to: f32) -> f32 {
        let poll = self.pivot + Quat::from_rotation_z(neck) * (self.poll - self.pivot);
        let h = self.muzzle - self.poll;
        let reach = ((to - poll.y) / h.length()).clamp(-1., 1.).asin();
        reach - h.y.atan2(h.x)
    }

    /// The standing animal's height (m), which its parts drawn on their own are shaded by.
    fn height(&self) -> f32 {
        [&self.body, &self.neck, &self.head, &self.tail]
            .into_iter()
            .flatten()
            .flat_map(|(b, _)| b.positions().iter().map(|p| p.y))
            .fold(0.0f32, f32::max)
    }

    /// The swishing tail on its own, shaded as part of the standing animal.
    fn tail_mesh(&self) -> Mesh {
        shaded_mesh_in(&self.tail, self.height())
    }

    /// The standing animal in three parts, shaded as one: the body (with any tail), the neck
    /// and the head, for the [`Rig`] to turn the last two.
    fn parts(&self) -> [Mesh; 3] {
        let height = self.height();
        let mut body = self.body.clone();
        for (b, c) in &self.tail {
            layer(&mut body, *c).append_with(b, |p| p);
        }
        [&body, &self.neck, &self.head].map(|layers| shaded_mesh_in(layers, height))
    }

    /// How the neck and head turn to graze.
    fn rig(&self) -> Rig {
        let (neck, head) = self.turns(Pose::Grazing);
        Rig {
            pivot: self.pivot,
            poll: self.poll,
            neck,
            head,
        }
    }

    /// The muzzle's tip in the pose.
    #[cfg(test)]
    fn muzzle_at(&self, pose: Pose) -> Vec3 {
        let (neck, head) = self.turns(pose);
        let poll = self.pivot + Quat::from_rotation_z(neck) * (self.poll - self.pivot);
        poll + Quat::from_rotation_z(head) * (self.muzzle - self.poll)
    }

    /// The animal in the pose, with its swishing tail at rest if `tail` (the tail is otherwise
    /// a mesh of its own).
    fn mesh(&self, pose: Pose, tail: bool) -> Mesh {
        let mut skin = self.layers(pose, tail);
        skin.retain(|(_, c)| Some(*c) != self.wool);
        match self.fleece(pose) {
            Some(fleece) => fleece::woolly(shaded_mesh_in(&skin, self.height()), fleece),
            None => shaded_mesh(&skin),
        }
    }

    /// Its wool in the pose, if it has any.
    fn fleece(&self, pose: Pose) -> Option<Mesh> {
        let wool = self.wool?;
        let mut layers = self.layers(pose, false);
        layers.retain(|(_, c)| *c == wool);
        Some(shaded_mesh_in(&layers, self.height()))
    }

    fn layers(&self, pose: Pose, tail: bool) -> Vec<(Builder, [u8; 3])> {
        let (neck, head) = self.turns(pose);
        let (bend, nod) = (Quat::from_rotation_z(neck), Quat::from_rotation_z(head));
        let poll = self.pivot + bend * (self.poll - self.pivot);
        let mut layers: Vec<(Builder, [u8; 3])> = self.body.clone();
        if tail {
            for (b, c) in &self.tail {
                layer(&mut layers, *c).append_with(b, |p| p);
            }
        }
        for (b, c) in &self.neck {
            layer(&mut layers, *c).append_with(b, |p| self.pivot + bend * (p - self.pivot));
        }
        for (b, c) in &self.head {
            layer(&mut layers, *c).append_with(b, |p| poll + nod * (p - self.poll));
        }
        layers
    }
}

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// A leg from `hip` through `knee` to the ground under `foot`, `r` thick at the hip, with a
/// hoof (or foot) of `hoof` half-size in `hoof_colour`.
fn leg(
    beast: &mut Beast,
    coat: [u8; 3],
    hoof_colour: [u8; 3],
    [hip, knee, foot]: [Vec3; 3],
    r: f32,
) {
    let b = beast.body(coat);
    taper(b, hip, knee, r, r * 0.72);
    taper(b, knee, foot + Vec3::Y * r * 0.5, r * 0.66, r * 0.55);
    oval(
        beast.body(hoof_colour),
        foot + Vec3::Y * r * 0.45,
        Vec3::new(r * 0.75, r * 0.5, r * 0.68),
    );
}

/// Four legs: fore at `fore` x, hind at `hind` x, `z` apart from the middle, hips at
/// `hip` height, the hind hock set back.
#[allow(clippy::too_many_arguments)]
fn four_legs(
    beast: &mut Beast,
    coat: [u8; 3],
    hoof: [u8; 3],
    fore: f32,
    hind: f32,
    z: f32,
    hip: f32,
    r: f32,
) {
    for s in [-1., 1.] {
        let knee = hip * 0.42;
        leg(
            beast,
            coat,
            hoof,
            [
                v(fore, hip, s * z),
                v(fore + 0.02, knee, s * z),
                v(fore + 0.02, 0., s * z),
            ],
            r,
        );
        leg(
            beast,
            coat,
            hoof,
            [
                v(hind, hip, s * z),
                v(hind - 0.09 * hip, knee, s * z),
                v(hind - 0.03, 0., s * z),
            ],
            r * 1.05,
        );
    }
}

fn eyes(beast: &mut Beast, at: Vec3, r: f32) {
    for s in [-1., 1.] {
        oval(beast.head(DARK), v(at.x, at.y, s * at.z), Vec3::splat(r));
    }
}

/// Humpless cattle, zebu and water buffalo: one frame, with the hump, dewlap, ears and horns
/// that tell them apart.
fn bovine(kind: Livestock, coat: [u8; 3], face: [u8; 3]) -> Beast {
    let zebu = kind == Livestock::Zebu;
    let buffalo = kind == Livestock::Buffalo;
    let (lift, girth): (f32, f32) = if buffalo {
        (-0.08, 1.12)
    } else if zebu {
        (0.02, 0.9)
    } else {
        (0., 1.)
    };
    let mut b = Beast {
        pivot: v(0.55, 1.1 + lift, 0.),
        poll: v(1.05, 1.24 + lift * 2., 0.),
        muzzle: v(1.52, 0.94 + lift * 2.5, 0.),
        bow: -1.05,
        ground: 0.1,
        ..default()
    };
    let (pivot, poll, muzzle) = (b.pivot, b.poll, b.muzzle);
    let sections: Vec<[f32; 4]> = [
        [-0.98, 1.06, 0.16, 0.14],
        [-0.86, 1.04, 0.34, 0.27],
        [-0.5, 1.0, 0.42, 0.34],
        [0., 0.99, 0.43, 0.36],
        [0.45, 1.02, 0.41, 0.33],
        [0.72, 1.08, 0.32, 0.25],
        [0.86, 1.12, 0.18, 0.15],
    ]
    .map(|[x, y, h, w]| [x, y + lift, h * girth.min(1.06), w * girth])
    .to_vec();
    profile(b.body(coat), &sections, 0.);
    four_legs(
        &mut b,
        coat,
        DARK,
        0.52,
        -0.62,
        0.2 * girth,
        0.92 + lift,
        0.13 * girth,
    );
    // Tail and switch.
    let tail_end = if zebu { 0.32 } else { 0.45 };
    b.tail_root = v(-0.96, 1.16 + lift, 0.);
    let root = b.tail_root;
    taper(b.tail(coat), root, v(-1.02, tail_end, 0.), 0.035, 0.02);
    oval(
        b.tail(DARK),
        v(-1.02, tail_end - 0.03, 0.),
        v(0.045, 0.09, 0.045),
    );
    if zebu {
        oval(b.body(coat), v(0.4, 1.42, 0.), v(0.2, 0.19, 0.15));
        oval(b.neck(coat), v(0.82, 0.86, 0.), v(0.16, 0.24, 0.06));
    } else if !buffalo {
        oval(b.body(PINK), v(-0.38, 0.62, 0.), v(0.14, 0.1, 0.13));
    }
    // Neck, head and muzzle.
    taper(
        b.neck(coat),
        pivot + v(0., 0.04, 0.),
        poll,
        0.27 * girth,
        0.17 * girth,
    );
    oval(b.head(coat), poll, v(0.13, 0.12, 0.14) * girth);
    taper(
        b.head(face),
        poll,
        muzzle - v(0.08, -0.02, 0.),
        0.15 * girth,
        0.1 * girth,
    );
    oval(
        b.head(face),
        muzzle - v(0.06, 0., 0.),
        v(0.09, 0.09, 0.11) * girth,
    );
    oval(
        b.head(DARK),
        muzzle - v(0.01, 0.01, 0.),
        v(0.04, 0.06, 0.08) * girth,
    );
    eyes(&mut b, poll + v(0.12, -0.03, 0.12 * girth), 0.028);
    for s in [-1., 1.] {
        if zebu {
            // Long ears that droop.
            oval(
                b.head(coat),
                poll + v(0.02, -0.12, s * 0.19),
                v(0.06, 0.14, 0.035),
            );
            taper(
                b.head(HORN),
                poll + v(-0.02, 0.09, s * 0.06),
                poll + v(-0.05, 0.25, s * 0.13),
                0.035,
                0.012,
            );
        } else if buffalo {
            // Broad horns sweeping back in a crescent.
            let horn = [DARK[0] + 40, DARK[1] + 38, DARK[2] + 36];
            let points = [
                v(0.02, 0.08, 0.1),
                v(0., 0.2, 0.34),
                v(-0.12, 0.3, 0.48),
                v(-0.3, 0.36, 0.4),
            ];
            let radii = [0.08, 0.06, 0.04, 0.015];
            for i in 0..3 {
                taper(
                    b.head(horn),
                    poll + points[i] * v(1., 1., s),
                    poll + points[i + 1] * v(1., 1., s),
                    radii[i],
                    radii[i + 1],
                );
            }
            oval(
                b.head(coat),
                poll + v(-0.02, -0.04, s * 0.2),
                v(0.05, 0.035, 0.11),
            );
        } else {
            oval(
                b.head(coat),
                poll + v(-0.04, 0.02, s * 0.19),
                v(0.05, 0.035, 0.11),
            );
            taper(
                b.head(HORN),
                poll + v(-0.02, 0.09, s * 0.07),
                poll + v(0.03, 0.22, s * 0.25),
                0.035,
                0.01,
            );
        }
    }
    b
}

fn sheep(wool: [u8; 3], face: [u8; 3]) -> Beast {
    let mut b = Beast {
        pivot: v(0.3, 0.72, 0.),
        poll: v(0.62, 0.9, 0.),
        muzzle: v(0.86, 0.74, 0.),
        bow: -1.2,
        ground: 0.07,
        wool: Some(wool),
        ..default()
    };
    let (poll, muzzle) = (b.poll, b.muzzle);
    // A deep round barrel, full at the rump and the breast.
    fleece::lumpy(
        b.body(wool),
        &[
            [-0.55, 0.62, 0.08, 0.07],
            [-0.5, 0.63, 0.2, 0.18],
            [-0.32, 0.64, 0.28, 0.25],
            [0.05, 0.63, 0.29, 0.27],
            [0.32, 0.65, 0.27, 0.23],
            [0.46, 0.68, 0.18, 0.16],
            [0.5, 0.69, 0.08, 0.07],
        ],
    );
    oval(b.body(wool), v(-0.55, 0.6, 0.), v(0.05, 0.13, 0.05));
    four_legs(&mut b, face, DARK, 0.3, -0.32, 0.13, 0.46, 0.05);
    // Breeches and sleeves of wool.
    for (x, z) in [(0.3, 0.13), (-0.34, 0.14)] {
        for s in [-1., 1.] {
            taper(
                b.body(wool),
                v(x, 0.52, s * z),
                v(x, 0.29, s * z),
                0.1,
                0.06,
            );
        }
    }
    taper(
        b.neck(wool),
        v(0.34, 0.74, 0.),
        v(0.6, 0.88, 0.),
        0.18,
        0.12,
    );
    taper(b.head(face), poll, muzzle, 0.085, 0.05);
    oval(b.head(face), poll + v(0.03, 0., 0.), v(0.09, 0.08, 0.08));
    oval(
        b.head(face),
        muzzle - v(0.02, -0.01, 0.),
        v(0.045, 0.04, 0.045),
    );
    oval(
        b.head(wool),
        poll + v(-0.03, 0.05, 0.),
        v(0.09, 0.06, 0.085),
    );
    for s in [-1., 1.] {
        oval(
            b.head(face),
            poll + v(-0.02, -0.01, s * 0.13),
            v(0.035, 0.022, 0.08),
        );
    }
    eyes(&mut b, poll + v(0.08, 0.01, 0.067), 0.016);
    b
}

fn goat(coat: [u8; 3], legs: [u8; 3]) -> Beast {
    let horn = [86, 74, 62];
    let mut b = Beast {
        pivot: v(0.3, 0.72, 0.),
        poll: v(0.54, 1.02, 0.),
        muzzle: v(0.78, 0.88, 0.),
        bow: -1.9,
        ground: 0.07,
        ..default()
    };
    let (pivot, poll, muzzle) = (b.pivot, b.poll, b.muzzle);
    profile(
        b.body(coat),
        &[
            [-0.46, 0.7, 0.1, 0.08],
            [-0.36, 0.69, 0.2, 0.15],
            [0., 0.67, 0.23, 0.18],
            [0.3, 0.71, 0.22, 0.16],
            [0.44, 0.75, 0.14, 0.12],
        ],
        0.,
    );
    four_legs(&mut b, legs, DARK, 0.3, -0.32, 0.1, 0.64, 0.045);
    // An upright tail.
    taper(
        b.body(coat),
        v(-0.44, 0.76, 0.),
        v(-0.5, 0.9, 0.),
        0.03,
        0.01,
    );
    taper(b.neck(coat), pivot, poll - v(0.02, 0.02, 0.), 0.1, 0.07);
    taper(b.head(coat), poll, muzzle, 0.075, 0.045);
    // A beard under the chin.
    taper(
        b.head(coat),
        muzzle + v(-0.08, -0.02, 0.),
        muzzle + v(-0.1, -0.14, 0.),
        0.03,
        0.005,
    );
    for s in [-1., 1.] {
        oval(
            b.head(coat),
            poll + v(0.02, -0.02, s * 0.09),
            v(0.07, 0.022, 0.03),
        );
        taper(
            b.head(horn),
            poll + v(-0.01, 0.05, s * 0.035),
            poll + v(-0.12, 0.17, s * 0.07),
            0.025,
            0.007,
        );
    }
    eyes(&mut b, poll + v(0.08, 0., 0.055), 0.014);
    b
}

fn pig(coat: [u8; 3], snout: [u8; 3]) -> Beast {
    let mut b = Beast {
        pivot: v(0.42, 0.52, 0.),
        poll: v(0.5, 0.54, 0.),
        muzzle: v(0.82, 0.42, 0.),
        bow: -0.25,
        ground: 0.06,
        ..default()
    };
    let (poll, muzzle) = (b.poll, b.muzzle);
    profile(
        b.body(coat),
        &[
            [-0.56, 0.5, 0.16, 0.16],
            [-0.46, 0.5, 0.28, 0.26],
            [0., 0.5, 0.31, 0.28],
            [0.36, 0.5, 0.29, 0.25],
            [0.5, 0.52, 0.2, 0.19],
        ],
        0.,
    );
    four_legs(&mut b, coat, DARK, 0.34, -0.38, 0.13, 0.36, 0.05);
    // A curly tail.
    taper(
        b.body(coat),
        v(-0.56, 0.58, 0.),
        v(-0.62, 0.64, 0.03),
        0.018,
        0.014,
    );
    taper(
        b.body(coat),
        v(-0.62, 0.64, 0.03),
        v(-0.6, 0.7, -0.02),
        0.014,
        0.008,
    );
    taper(b.head(coat), poll, muzzle - v(0.03, 0., 0.), 0.2, 0.1);
    oval(
        b.head(snout),
        muzzle - v(0.02, 0., 0.),
        v(0.025, 0.07, 0.08),
    );
    for s in [-1., 1.] {
        oval(
            b.head(coat),
            poll + v(0.1, 0.13, s * 0.1),
            v(0.08, 0.025, 0.07),
        );
    }
    eyes(&mut b, poll + v(0.16, 0.06, 0.1), 0.016);
    b
}

fn chicken(coat: [u8; 3], feet: [u8; 3]) -> Beast {
    let red = [196, 40, 34];
    let mut b = Beast {
        pivot: v(0.1, 0.27, 0.),
        poll: v(0.15, 0.39, 0.),
        muzzle: v(0.23, 0.38, 0.),
        bow: -2.,
        ground: 0.03,
        ..default()
    };
    let (poll, muzzle) = (b.poll, b.muzzle);
    oval(b.body(coat), v(0., 0.21, 0.), v(0.16, 0.12, 0.1));
    oval(b.body(coat), v(0.07, 0.23, 0.), v(0.09, 0.1, 0.085));
    // Tail feathers, raised.
    taper(
        b.body(coat),
        v(-0.12, 0.23, 0.),
        v(-0.2, 0.37, 0.),
        0.06,
        0.02,
    );
    for s in [-1., 1.] {
        oval(b.body(coat), v(-0.01, 0.22, s * 0.09), v(0.12, 0.065, 0.02));
        taper(
            b.body(feet),
            v(0.01, 0.12, s * 0.04),
            v(0.02, 0.01, s * 0.045),
            0.014,
            0.01,
        );
        oval(
            b.body(feet),
            v(0.04, 0.008, s * 0.045),
            v(0.04, 0.008, 0.02),
        );
    }
    oval(b.neck(coat), v(0.12, 0.32, 0.), v(0.05, 0.08, 0.05));
    oval(b.head(coat), poll, v(0.045, 0.045, 0.04));
    oval(b.head(red), poll + v(0.0, 0.05, 0.), v(0.04, 0.025, 0.012));
    oval(b.head(red), poll + v(0.03, -0.04, 0.), v(0.015, 0.02, 0.01));
    taper(b.head(feet), poll + v(0.035, 0., 0.), muzzle, 0.015, 0.003);
    eyes(&mut b, poll + v(0.02, 0.01, 0.03), 0.008);
    b
}

fn horse(coat: [u8; 3], mane: [u8; 3]) -> Beast {
    let mut b = Beast {
        pivot: v(0.5, 1.22, 0.),
        poll: v(0.95, 1.86, 0.),
        muzzle: v(1.34, 1.48, 0.),
        bow: -1.75,
        ground: 0.1,
        ..default()
    };
    let (pivot, poll, muzzle) = (b.pivot, b.poll, b.muzzle);
    profile(
        b.body(coat),
        &[
            [-0.76, 1.18, 0.18, 0.16],
            [-0.62, 1.2, 0.3, 0.25],
            [-0.2, 1.17, 0.33, 0.26],
            [0.25, 1.18, 0.33, 0.25],
            [0.55, 1.23, 0.28, 0.22],
            [0.68, 1.28, 0.17, 0.14],
        ],
        0.,
    );
    four_legs(&mut b, coat, DARK, 0.5, -0.6, 0.15, 1.08, 0.09);
    b.tail_root = v(-0.76, 1.32, 0.);
    let root = b.tail_root;
    taper(b.tail(mane), root, v(-0.86, 0.62, 0.), 0.07, 0.045);
    taper(b.neck(coat), pivot, poll - v(0.02, 0.02, 0.), 0.22, 0.12);
    // The mane along the crest of the neck.
    for i in 0..6 {
        let t = i as f32 / 5.;
        let p = pivot.lerp(poll, t) + v(-0.1, 0.12, 0.) * (1. - 0.3 * t);
        oval(b.neck(mane), p, v(0.08, 0.07, 0.035));
    }
    taper(b.head(coat), poll, muzzle - v(0.04, -0.02, 0.), 0.11, 0.075);
    oval(
        b.head(coat),
        muzzle - v(0.05, 0., 0.),
        v(0.08, 0.075, 0.075),
    );
    oval(b.head(mane), poll + v(0.02, 0.06, 0.), v(0.06, 0.03, 0.03));
    for s in [-1., 1.] {
        taper(
            b.head(coat),
            poll + v(-0.02, 0.08, s * 0.05),
            poll + v(-0.04, 0.2, s * 0.06),
            0.03,
            0.006,
        );
    }
    eyes(&mut b, poll + v(0.08, -0.02, 0.08), 0.02);
    b
}

fn llama(coat: [u8; 3]) -> Beast {
    let mut b = Beast {
        pivot: v(0.4, 0.98, 0.),
        poll: v(0.57, 1.72, 0.),
        muzzle: v(0.84, 1.62, 0.),
        bow: -2.2,
        ground: 0.08,
        ..default()
    };
    let (pivot, poll, muzzle) = (b.pivot, b.poll, b.muzzle);
    oval(b.body(coat), v(0., 0.98, 0.), v(0.58, 0.28, 0.24));
    oval(b.body(coat), v(-0.5, 1.0, 0.), v(0.08, 0.1, 0.05));
    four_legs(&mut b, coat, DARK, 0.36, -0.38, 0.15, 0.9, 0.065);
    taper(b.neck(coat), pivot, poll - v(0.02, 0.04, 0.), 0.13, 0.09);
    oval(b.head(coat), poll, v(0.11, 0.09, 0.08));
    taper(b.head(coat), poll, muzzle, 0.07, 0.045);
    oval(
        b.head(DARK),
        muzzle - v(0.01, 0., 0.),
        v(0.025, 0.03, 0.035),
    );
    for s in [-1., 1.] {
        taper(
            b.head(coat),
            poll + v(-0.02, 0.06, s * 0.05),
            poll + v(-0.01, 0.21, s * 0.07),
            0.026,
            0.012,
        );
    }
    eyes(&mut b, poll + v(0.06, 0.01, 0.07), 0.016);
    b
}

/// `kind`'s model in its `coat`th coat.
fn model(kind: Livestock, coat: usize) -> Beast {
    let (hide, trim) = coat_colours(kind, coat);
    let mut beast = match kind {
        Livestock::Cattle | Livestock::Zebu | Livestock::Buffalo => bovine(kind, hide, trim),
        Livestock::Sheep => sheep(hide, trim),
        Livestock::Goat => goat(hide, trim),
        Livestock::Pig => pig(hide, trim),
        Livestock::Chicken => chicken(hide, trim),
        Livestock::Horse => horse(hide, trim),
        Livestock::Llama => llama(hide),
    };
    beast.trough = size_for(kind).height - DIP_M;
    beast
}

/// The animal each stockyard among `buildings` (region-local) keeps on `grid`,
/// by building index.
pub(super) fn pens(
    grid: &RegionGrid,
    buildings: &[PlacedBuilding],
) -> std::collections::BTreeMap<usize, Livestock> {
    buildings
        .iter()
        .enumerate()
        .filter_map(|(i, b)| Some((i, pen_animal(grid, b)?)))
        .collect()
}

fn mix(mut n: u32) -> u32 {
    n = (n ^ (n >> 16)).wrapping_mul(0x7feb352d);
    n = (n ^ (n >> 15)).wrapping_mul(0x846ca68b);
    n ^ (n >> 16)
}

/// Where an animal stands in its pen: its place (x, z in metres from the pen's centre, along its
/// axes) and heading, and whether that is at a trough.
#[derive(Clone, Copy, Debug)]
struct Spot {
    at: Vec2,
    yaw: f32,
    trough: bool,
}

/// The spots of a pen of half-size `half`: a few of the animals at its troughs, and the others
/// kept off the fence, the troughs and each other.
fn spots(kind: Livestock, half: [f32; 2], seed: u32) -> Vec<Spot> {
    let (count, gap, body) = match kind {
        Livestock::Cattle | Livestock::Zebu => (3 + mix(seed) % 3, 2.6, 1.3),
        Livestock::Buffalo => (3 + mix(seed) % 3, 2.8, 1.4),
        Livestock::Horse => (3 + mix(seed) % 2, 3., 1.4),
        Livestock::Sheep => (6 + mix(seed) % 5, 1.3, 0.7),
        Livestock::Goat => (5 + mix(seed) % 5, 1.1, 0.6),
        Livestock::Pig => (3 + mix(seed) % 4, 1.5, 0.8),
        Livestock::Chicken => (8 + mix(seed) % 7, 0.5, 0.25),
        Livestock::Llama => (4 + mix(seed) % 3, 1.6, 0.8),
    };
    let room = Vec2::new(half[0] - body - 0.4, half[1] - body - 0.4);
    if room.min_element() <= 0. {
        return Vec::new();
    }
    let mut out = at_troughs(kind, half, seed);
    // At least one is always loose in the pen.
    out.truncate(count as usize - 1);
    for i in 0..count * 8 {
        if out.len() as u32 >= count {
            break;
        }
        let r = mix(seed.wrapping_add(i * 7919));
        let unit = |shift: u32| ((r >> shift) % 1000) as f32 / 999. * 2. - 1.;
        let at = Vec2::new(unit(0) * room.x, unit(10) * room.y);
        if out.iter().all(|s| s.at.distance(at) > gap) && off_troughs(kind, half, at, body) {
            out.push(Spot {
                at,
                yaw: (r % 628) as f32 * 0.01,
                trough: false,
            });
        }
    }
    out
}

/// The animals drinking (one or two) and feeding (up to two) at a pen's troughs.
fn at_troughs(kind: Livestock, half: [f32; 2], seed: u32) -> Vec<Spot> {
    let r = mix(seed ^ 0x7206);
    pen_troughs(kind, half.map(f64::from))
        .into_iter()
        .flat_map(|t| {
            let count = match t.holds {
                Holds::Water => 1 + r % 2,
                Holds::Feed => (r >> 8) % 3,
            };
            let at = Vec2::new(t.at[0] as f32, t.at[1] as f32);
            let yaw = t.yaw as f32;
            places(kind, t.size.length.into(), count as usize)
                .into_iter()
                .map(move |[along, back]| {
                    let p = Quat::from_rotation_y(yaw) * Vec3::new(along as f32, 0., back as f32);
                    Spot {
                        at: at + p.xz(),
                        yaw: facing(yaw),
                        trough: true,
                    }
                })
        })
        .collect()
}

/// Whether an animal reaching `body` m from its middle, at `p` in the pen, is clear of its troughs.
fn off_troughs(kind: Livestock, half: [f32; 2], p: Vec2, body: f32) -> bool {
    pen_troughs(kind, half.map(f64::from)).iter().all(|t| {
        let from = Vec3::new(p.x - t.at[0] as f32, 0., p.y - t.at[1] as f32);
        let local = Quat::from_rotation_y(-t.yaw as f32) * from;
        let beyond = Vec2::new(
            local.x.abs() - t.size.length / 2.,
            local.z.abs() - t.size.width / 2.,
        );
        beyond.max(Vec2::ZERO).length() > body
    })
}

/// Stand the pen's animals inside `building`'s fence, under a pivot that undoes
/// the building's nonuniform scale so they keep their size in metres. Each stands on the
/// drawn ground at its spot (`ground_at`, region-local x and z in metres): the pen sits at its
/// lowest corner, and on a slope animals higher up the pen had stood sunk to the belly (the
/// owner's Gulf of Fonseca shot, 1929, 2026-12-08). On a raised site they stand on the
/// platform's top.
pub(super) fn stock(
    commands: &mut Commands,
    assets: &LivestockAssets,
    building: Entity,
    b: &PlacedBuilding,
    kind: Livestock,
    ground_at: &impl Fn(f64, f64) -> f32,
) {
    let scale = super::meshes::building_transform(&b.building, b.ground_m).scale;
    // The building stands embedded; the animals stand on its lowest ground.
    let pivot = commands
        .spawn((
            Transform::from_translation(Vec3::Y * super::tiles::BUILDING_EMBED_M / scale.y)
                .with_scale(scale.recip()),
            Visibility::Inherited,
            ChildOf(building),
        ))
        .id();
    let half = b.building.footprint.half.map(|h| h as f32);
    let floor_m = b.ground_m + super::tiles::BUILDING_EMBED_M;
    let turn = Quat::from_rotation_y(b.building.footprint.yaw as f32);
    let centre = b.building.footprint.centre;
    for (i, spot) in spots(kind, half, b.seed).into_iter().enumerate() {
        let p = Vec3::new(spot.at.x, 0., spot.at.y);
        let at = turn * p;
        let ground = ground_at(centre[0] + f64::from(at.x), centre[1] + f64::from(at.z));
        let rise = pen_floor_m(b, ground) - floor_m;
        let r = mix(b.seed ^ i as u32);
        let pose = if spot.trough {
            Pose::AtTrough
        } else {
            loose_pose(r)
        };
        stand(
            commands,
            assets,
            pivot,
            (kind, pose, r),
            Transform::from_translation(p + Vec3::Y * rise)
                .with_rotation(Quat::from_rotation_y(spot.yaw)),
        );
    }
}

/// The pose of an animal loose in its pen, from its `r`.
fn loose_pose(r: u32) -> Pose {
    [Pose::Standing, Pose::Grazing][(r >> 8) as usize % 2]
}

/// Stands the horses at a street's trough ([`Piece::Trough`](timefly_settlement::street_detail::Piece))
/// turned by `yaw`, each at its place in `at` (in `parent`'s own metres).
pub(super) fn stand_at_trough(
    commands: &mut Commands,
    assets: &LivestockAssets,
    parent: Entity,
    at: impl Iterator<Item = Vec3>,
    yaw: f32,
) {
    for p in at {
        let r = mix(p.x.to_bits() ^ p.z.to_bits().rotate_left(16));
        stand(
            commands,
            assets,
            parent,
            (Livestock::Horse, Pose::AtTrough, r),
            Transform::from_translation(p).with_rotation(Quat::from_rotation_y(facing(yaw))),
        );
    }
}

/// Stands a sheep of a solar farm's flock under `root`, which is on the ground there.
pub(super) fn graze(commands: &mut Commands, assets: &LivestockAssets, root: Entity, s: &Sheep) {
    /// Lying, a sheep's legs are folded away under it: its barrel is this much lower (m).
    const LIES_M: f32 = 0.3;
    let (pose, down) = match s.doing {
        Doing::Grazing => (Pose::Grazing, 0.),
        Doing::Standing => (Pose::Standing, 0.),
        Doing::Lying => (Pose::Standing, LIES_M),
    };
    let turn = Quat::from_rotation_y(s.yaw);
    // One in twelve is a black sheep.
    let coat = match s.seed >> 8 {
        r if r % 12 == 0 => 2,
        _ => s.breed,
    };
    let place = Transform::from_xyz(0., -down, 0.).with_rotation(turn);
    stand(
        commands,
        assets,
        root,
        (Livestock::Sheep, pose, coat),
        place,
    );
}

/// Stands one animal of `kind` in `pose` under `pivot` at `place`, its coat and phases from `r`.
fn stand(
    commands: &mut Commands,
    assets: &LivestockAssets,
    pivot: Entity,
    (kind, pose, r): (Livestock, Pose, u32),
    place: Transform,
) {
    let coat = r as usize % COATS;
    let heads = assets.heads[kind as usize][coat].as_ref();
    let AnimalMesh(mesh, body) = match heads {
        Some(heads) => &heads.body,
        None => &assets.meshes[kind as usize][coat][pose as usize],
    };
    let animal = commands.spawn((
        Mesh3d(mesh.clone()),
        body.clone(),
        MeshMaterial3d(if kind == Livestock::Sheep {
            assets.wool[0].clone()
        } else {
            assets.hide.clone()
        }),
        Spottable::new(Find::livestock(kind), if pecks(kind) { 0.5 } else { 1.8 }),
        place,
        ChildOf(pivot),
        RenderLayers::layer(TERRAIN_LAYER),
        VisibilityRange {
            start_margin: 0.0..0.0,
            end_margin: ANIMAL_RANGE_M,
            use_aabb: false,
        },
    ));
    let animal = animal.id();
    if matches!(
        kind,
        Livestock::Sheep | Livestock::Goat | Livestock::Pig | Livestock::Chicken
    ) {
        commands.entity(animal).insert(NotShadowCaster);
    }
    if kind == Livestock::Sheep {
        commands.spawn((
            Mesh3d(assets.shells[coat][pose as usize].clone()),
            MeshMaterial3d(assets.wool[1].clone()),
            Transform::IDENTITY,
            ChildOf(animal),
            RenderLayers::layer(TERRAIN_LAYER),
            VisibilityRange {
                start_margin: 0.0..0.0,
                end_margin: SHELLS_RANGE_M,
                use_aabb: false,
            },
            NotShadowCaster,
        ));
    }
    if let Some(heads) = heads {
        attach_head(commands, assets, animal, heads, r);
    }
    attach_tail(commands, assets, animal, kind, coat, r);
}

/// The neck and head of a pecking bird, which fade with the body, so no bird is ever seen
/// headless.
fn attach_head(
    commands: &mut Commands,
    assets: &LivestockAssets,
    animal: Entity,
    heads: &Heads,
    r: u32,
) {
    let phase = (mix(r ^ 0x9ec4) % 1000) as f32 * 0.01;
    for (mesh, head) in [(&heads.neck, false), (&heads.head, true)] {
        commands.spawn((
            Mesh3d(mesh.clone()),
            MeshMaterial3d(assets.hide.clone()),
            Transform::IDENTITY,
            ChildOf(animal),
            RenderLayers::layer(TERRAIN_LAYER),
            VisibilityRange {
                start_margin: 0.0..0.0,
                end_margin: ANIMAL_RANGE_M,
                use_aabb: false,
            },
            NotShadowCaster,
            Peck {
                rig: heads.rig,
                phase,
                head,
            },
        ));
    }
}

/// The swishing tail of a `kind` in `coat`, if it has one: it fades out sooner than the body,
/// and casts no shadow.
fn attach_tail(
    commands: &mut Commands,
    assets: &LivestockAssets,
    animal: Entity,
    kind: Livestock,
    coat: usize,
    r: u32,
) {
    let Some((AnimalMesh(mesh, body), root)) = &assets.tails[kind as usize][coat] else {
        return;
    };
    commands.spawn((
        Mesh3d(mesh.clone()),
        body.clone(),
        MeshMaterial3d(assets.hide.clone()),
        Transform::IDENTITY,
        ChildOf(animal),
        RenderLayers::layer(TERRAIN_LAYER),
        VisibilityRange {
            start_margin: 0.0..0.0,
            end_margin: TAIL_RANGE_M,
            use_aabb: false,
        },
        NotShadowCaster,
        Swish {
            root: *root,
            phase: (mix(r ^ 0x5157) % 1000) as f32 * 0.01,
        },
    ));
}

/// Where a farm animal fades out (m).
pub(super) const ANIMAL_RANGE_M: std::ops::Range<f32> = 120.0..150.0;

/// Where a farm animal's swishing tail fades out (m): past it the tail is under a pixel or two
/// wide, and the animal draws without it.
const TAIL_RANGE_M: std::ops::Range<f32> = 70.0..90.0;

/// Where the shells of a sheep's fleece fade out (m), before their curls are finer than pixels.
const SHELLS_RANGE_M: std::ops::Range<f32> = 16.0..22.0;

/// A mesh, and what it is drawn with if that isn't the plain hide.
pub type Painted = (Mesh, Option<StandardMaterial>);

/// Every kind in each coat and pose, by name, as the stockyards draw them (the `animal_sheet`
/// example).
pub fn sheet(images: &mut Assets<Image>) -> Vec<(String, Vec<Painted>)> {
    let woolly = wool(images);
    Livestock::ALL
        .iter()
        .flat_map(|&kind| (0..COATS).map(move |coat| (kind, coat)))
        .map(|(kind, coat)| {
            let pose = Pose::ALL[coat % POSES];
            let beast = model(kind, coat);
            let mesh = beast.mesh(pose, true);
            let meshes = match beast.fleece(pose) {
                Some(fleece) => {
                    let [skin, shells] = woolly.clone().map(Some);
                    vec![(mesh, skin), (fleece::shells(&fleece), shells)]
                }
                None => vec![(mesh, None)],
            };
            (format!("farm_{kind:?}_{coat}_{pose:?}"), meshes)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn standing_and_grazing_horses_leave_room_between_the_legs() {
        for pose in Pose::ALL {
            let mut body = animal_body(&model(Livestock::Horse, 0).mesh(pose, false));
            let mut obstacles = vec![];
            body.publish(default(), GlobalTransform::IDENTITY, 0., &mut obstacles);
            let hit = |x, y, z| {
                obstacles
                    .iter()
                    .any(|o| o.holds(bevy::math::DVec3::new(x, y, z), 0.1))
            };
            assert!(hit(0., 1.18, 0.));
            assert!(hit(0.5, 0.5, 0.15));
            assert!(!hit(0., 0.5, 0.));
        }
    }
    /// Each kind stands under its pen with what moves on its own: a tail that swishes, or a bird's
    /// neck and head. The small ones and the parts cast no shadow.
    #[test]
    fn an_animal_stands_with_its_own_moving_parts() {
        use bevy::ecs::system::RunSystemOnce;
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .init_asset::<Image>();
        let world = app.world_mut();
        world.run_system_once(load).unwrap();
        for kind in Livestock::ALL {
            for r in [0, 0x101, 0x9e37_79b9] {
                let pen = world.spawn_empty().id();
                let place = Transform::from_xyz(2.0, 0.5, -1.0);
                world
                    .run_system_once(
                        move |mut commands: Commands, assets: Res<LivestockAssets>| {
                            stand(&mut commands, &assets, pen, (kind, loose_pose(r), r), place);
                        },
                    )
                    .unwrap();
                let animals: Vec<Entity> = world.get::<Children>(pen).unwrap().to_vec();
                let [animal] = animals[..] else {
                    panic!("{kind:?}: {animals:?}");
                };
                assert_eq!(world.get::<Transform>(animal), Some(&place));
                assert_eq!(
                    world.get::<Spottable>(animal).unwrap().find,
                    Find::livestock(kind)
                );
                let small = matches!(
                    kind,
                    Livestock::Sheep | Livestock::Goat | Livestock::Pig | Livestock::Chicken
                );
                assert_eq!(world.get::<NotShadowCaster>(animal).is_some(), small);
                let parts: Vec<Entity> = world
                    .get::<Children>(animal)
                    .map_or(Vec::new(), |parts| parts.to_vec());
                let count =
                    |has: &dyn Fn(Entity) -> bool| parts.iter().filter(|e| has(**e)).count();
                let pecking = count(&|e| world.get::<Peck>(e).is_some());
                let swishing = count(&|e| world.get::<Swish>(e).is_some());
                assert_eq!(pecking, if pecks(kind) { 2 } else { 0 }, "{kind:?}");
                let coat = r as usize % COATS;
                let tail = usize::from(!model(kind, coat).tail.is_empty());
                assert_eq!(swishing, tail, "{kind:?}");
                // Round a sheep's fleece are its shells.
                let shells = usize::from(kind == Livestock::Sheep);
                assert_eq!(parts.len(), pecking + swishing + shells);
                assert!(count(&|e| world.get::<NotShadowCaster>(e).is_some()) == parts.len());
            }
        }
    }

    #[test]
    fn animals_fit_inside_the_fence_and_apart() {
        for kind in Livestock::ALL {
            let gap = spots(kind, [9., 7.], 0)
                .windows(2)
                .map(|w| w[0].at.distance(w[1].at))
                .fold(f32::INFINITY, f32::min)
                .min(0.5);
            for seed in 0..32 {
                let s = spots(kind, [9., 7.], seed);
                assert!(s.len() >= 3, "{kind:?} {seed}");
                for (i, Spot { at: p, .. }) in s.iter().enumerate() {
                    assert!(p.x.abs() < 8.5 && p.y.abs() < 6.5);
                    assert!(s[..i].iter().all(|q| q.at.distance(*p) >= gap));
                }
            }
        }
    }

    /// Cattle, zebu, buffalo and horses draw their tails on their own, hanging from the rump
    /// just under the hide, and the rest keep theirs in the body.
    #[test]
    fn long_tails_swish_on_their_own() {
        for kind in Livestock::ALL {
            let beast = model(kind, 0);
            let swishes = matches!(
                kind,
                Livestock::Cattle | Livestock::Zebu | Livestock::Buffalo | Livestock::Horse
            );
            assert_eq!(!beast.tail.is_empty(), swishes, "{kind:?}");
            if !swishes {
                continue;
            }
            let tail = beast.tail_mesh();
            let Some(bevy::mesh::VertexAttributeValues::Float32x3(p)) =
                tail.attribute(Mesh::ATTRIBUTE_POSITION)
            else {
                panic!("{kind:?}'s tail has no positions");
            };
            // The tail hangs behind the rump, its root its top, and well clear of the ground.
            let top = p.iter().map(|q| q[1]).fold(f32::MIN, f32::max);
            let low = p.iter().map(|q| q[1]).fold(f32::MAX, f32::min);
            let front = p.iter().map(|q| q[0]).fold(f32::MIN, f32::max);
            assert!(
                (top - beast.tail_root.y).abs() < 0.08,
                "{kind:?}: top {top}"
            );
            assert!(low > 0.15, "{kind:?}: tip at {low}");
            assert!(front < -0.6, "{kind:?}: front {front}");
            // The body without its tail is the whole animal less the tail.
            let count = |m: &Mesh| m.count_vertices();
            assert_eq!(
                count(&beast.mesh(Pose::Standing, true)),
                count(&beast.mesh(Pose::Standing, false)) + count(&tail)
            );
        }
    }

    /// A chicken draws as a body, a neck and a head that together make the whole bird, and
    /// pecking takes the head from standing down to the grazing pose with it never coming off
    /// the neck.
    #[test]
    fn chickens_peck_with_a_neck_and_head_of_their_own() {
        assert!(
            Livestock::ALL
                .iter()
                .filter(|k| pecks(**k))
                .eq([&Livestock::Chicken])
        );
        for coat in 0..COATS {
            let beast = model(Livestock::Chicken, coat);
            let parts = beast.parts();
            let whole = beast.mesh(Pose::Standing, true).count_vertices();
            assert_eq!(parts.iter().map(Mesh::count_vertices).sum::<usize>(), whole);
            let rig = beast.rig();
            let near = |a: Vec3, b: Vec3| (a - b).length() < 1e-4;
            assert!(near(
                rig.head(0.).transform_point(beast.muzzle),
                beast.muzzle
            ));
            assert!(near(rig.neck(0.).transform_point(beast.poll), beast.poll));
            let beak = rig.head(1.).transform_point(beast.muzzle);
            assert!(near(beak, beast.muzzle_at(Pose::Grazing)), "{beak}");
            assert!(beak.y < 0.1 && beak.y > -0.01, "{beak}");
            for i in 0..=20 {
                let down = i as f32 / 20.;
                let (neck, head) = (rig.neck(down), rig.head(down));
                assert!(near(neck.transform_point(beast.pivot), beast.pivot));
                assert!(near(
                    head.transform_point(beast.poll),
                    neck.transform_point(beast.poll)
                ));
            }
        }
    }

    #[test]
    fn every_kind_stands_on_the_ground_and_grazes_at_it() {
        for kind in Livestock::ALL {
            for coat in 0..COATS {
                let beast = model(kind, coat);
                for pose in Pose::ALL {
                    let mesh = beast.mesh(pose, true);
                    let Some(bevy::mesh::VertexAttributeValues::Float32x3(p)) =
                        mesh.attribute(Mesh::ATTRIBUTE_POSITION)
                    else {
                        panic!("{kind:?} has no positions");
                    };
                    let low = p.iter().map(|q| q[1]).fold(f32::INFINITY, f32::min);
                    assert!(low.abs() < 0.02, "{kind:?} {coat} {pose:?}: feet at {low}");
                    assert!(mesh.attribute(Mesh::ATTRIBUTE_COLOR).is_some());
                }
                let standing = beast.muzzle_at(Pose::Standing);
                let grazing = beast.muzzle_at(Pose::Grazing);
                assert!(grazing.y < standing.y * 0.5, "{kind:?}: muzzle {grazing}");
                assert!(grazing.y < 0.3, "{kind:?}: muzzle {grazing}");
                assert!(grazing.y > -0.01, "{kind:?}: muzzle {grazing}");
            }
        }
    }

    /// Each kind that comes to a trough reaches into it from where the core stands it, its head
    /// hanging over the rim.
    #[test]
    fn animals_at_a_trough_reach_into_it() {
        use timefly_core::settlement::troughs::standing_room;
        for kind in Livestock::ALL {
            let Some([back, _]) = standing_room(kind) else {
                continue;
            };
            let (size, beast) = (size_for(kind), model(kind, 0));
            let muzzle = beast.muzzle_at(Pose::AtTrough);
            assert!(
                (muzzle.y - size.height + DIP_M).abs() < 0.02,
                "{kind:?}: {muzzle}"
            );
            let off = muzzle.x - back as f32;
            assert!(off.abs() < size.width / 2. - 0.08, "{kind:?}: {off} m off");
            // The feet stay on the animal's side of it.
            let hoof = (beast.body.iter().flat_map(|(b, _)| b.positions()))
                .filter(|p| p.y < size.height)
                .map(|p| p.x)
                .fold(f32::MIN, f32::max);
            assert!(hoof < back as f32 - size.width / 2., "{kind:?}: {hoof}");
        }
    }

    #[test]
    fn some_animals_come_to_the_troughs_and_the_rest_keep_clear() {
        let half = [9., 7.];
        for kind in Livestock::ALL {
            for seed in 0..64 {
                let all = spots(kind, half, seed);
                let at = all.iter().filter(|s| s.trough).count();
                let most = if pecks(kind) { 0 } else { 4 };
                assert!(at <= most && at < all.len(), "{kind:?} {seed}: {at}");
                assert_eq!(at == 0, pecks(kind), "{kind:?} {seed}");
                for s in all.iter().filter(|s| !s.trough) {
                    assert!(off_troughs(kind, half, s.at, 0.2), "{kind:?} {seed}");
                }
                // Each one at a trough faces it.
                for s in all.iter().filter(|s| s.trough) {
                    let ahead = Quat::from_rotation_y(s.yaw) * Vec3::X;
                    let nose = s.at + ahead.xz() * model(kind, 0).muzzle_at(Pose::AtTrough).x;
                    assert!(!off_troughs(kind, half, nose, 0.01), "{kind:?} {seed}");
                }
            }
        }
    }
}
