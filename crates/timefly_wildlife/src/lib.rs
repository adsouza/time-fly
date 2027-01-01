//! The animals' models and where they stand: the builders that turn the core's fauna
//! ([`timefly_core::fauna`]) into coloured meshes with their motions ([`Model`]), and the
//! survey that decides what a shrub tile shows ([`survey::decide`]). Pure: no ECS. The shell's
//! `wildlife` module spawns, animates and sounds them.
//!
//! The animals stand on the drawn ground of a [`Land`]: the region grid and its LOD lattice,
//! and the plants' leaf cards (`browse_leaves`), which the shell's plant meshes give.

pub mod bamboo;
pub mod bears;
pub mod bitten;
pub mod boughs;
pub mod carcass;
pub mod cenozoic;
pub mod coat;
pub mod colonies;
pub mod desert;
pub mod drinking;
pub mod ducks;
pub mod early;
pub mod fauna;
pub mod giants;
pub mod gila;
pub mod grazers;
pub mod great_birds;
pub mod great_herds;
pub mod herds;
pub mod hippos;
pub mod horses;
pub mod kangaroo;
pub mod legs;
pub mod limbs;
pub mod lizards;
pub mod llama;
pub mod modern;
pub mod monkeys;
pub mod nests;
pub mod on_foot;
pub mod ornithischians;
pub mod pond_turtle;
pub mod raccoons;
pub mod roam;
pub mod sightings;
pub mod snakes;
pub mod spinosaur;
pub mod squirrels;
pub mod style;
pub mod survey;
mod sweep;
#[cfg(any(test, feature = "test-support"))]
pub mod test_support;
pub mod theropods;
pub mod weight;
pub mod wire_birds;
pub mod zebras;

use bevy_color::Color;
use bevy_math::prelude::*;
use bevy_math::{DVec2, DVec3, Vec3Swizzles};
use bevy_mesh::Mesh;
use bevy_transform::components::Transform;
pub use grazers::{BONES, BROWSER, HORNED, PLATED, SLEEPER};
pub use style::Style;
use timefly_core::fauna::Creature;
use timefly_core::region::grid::RegionGrid;
use timefly_core::terrain::{LodSettings, drawn_ground_m};
use timefly_core::vegetation::kinds::PlantKind;
use timefly_core::vegetation::{
    kinds::SizeClass,
    place::{class_tile_m, near_drawn_water},
};
use timefly_geom::{Builder, oval, profile, scutes, taper, tube};

/// Rest positions of a plant mesh's full-detail leaf cards (mesh units), for `kind`'s mesh
/// `variant`: what a browsing giraffe or moose reaches for.
pub type Leaves = fn(PlantKind, usize) -> &'static [Vec3];

/// What the animals stand among: the region grid and its LOD lattice (the drawn ground and
/// water) and the plants' leaf cards, from the shell's plant meshes.
#[derive(Clone, Copy)]
pub struct Land<'a> {
    pub grid: &'a RegionGrid,
    pub settings: &'a LodSettings,
    pub leaves: Leaves,
}

#[derive(Clone, Copy)]
pub enum Motion {
    Head(Vec3, Style),
    /// The neck of a grazer whose head turns about a joint of its own ([`roam::Neck`]).
    Neck,
    Jaw(Vec3, f32),
    Ear(Vec3),
    Blink(f32),
    Tongue,
    Spit,
    Wake(Vec3),
    Forelimbs(Vec3),
    Still,
    Chew(Vec3),
    Swing(Vec3),
    Drink(Vec3, f32),
    Tusks(Vec3),
    Nod(Vec3, f32),
    Breathe,
    /// A body that breathes over legs that move, about the height (m) of its middle.
    Heave(f32),
    /// An ape's feeding arm, lifting leaves to the mouth once a round (`modern::feed_pose`), and a
    /// foreleg when it walks.
    Feed(modern::Arm, limbs::Limb),
    /// A jaw that chews what the arm brought, and gapes like `Jaw` when the animal is alert.
    Munch(Vec3, f32),
    /// A tail that swishes about its root now and then (the shell's `scene::tail::swish`); `true` once spawned
    /// if the body it hangs from breathes, so the root rises and falls with the rump.
    Swish(Vec3, bool),
    /// A reared bear's fore leg raking down a tree's bark about its shoulder, in bouts; the
    /// angle offsets one paw's strokes from the other's.
    Claw(Vec3, f32),
    /// A piece of a leg that walks.
    Leg(limbs::Limb, limbs::Bone),
    /// A long tail that sways about its root as the animal walks and turns.
    Sway(Vec3),
    /// A snake's body, which bends at the joints it is bound to.
    Spine(snakes::Snake),
    /// The skin round one of a carcass's sites ([`bitten::Site`]), or the hole that so many bites
    /// have left there; one that isn't drawn shrinks to the given point inside the body.
    Bitten(u8, u8, Vec3),
    /// Meat in a hunter's jaws, about its middle, drawn while it holds some.
    Morsel(Vec3),
}

impl Motion {
    /// Whether a part with this motion shows on an animal that does nothing.
    pub fn shows_at_rest(self) -> bool {
        !matches!(self, Motion::Morsel(_) | Motion::Bitten(_, 1.., _))
    }
}

#[derive(Clone, Copy)]
pub enum Size {
    /// An animal's longest extent in model metres.
    Body(f32),
    /// Bamboo groves draw out as far as the plants around them.
    Plant,
}
impl Size {
    /// Fade out (start, end) in metres. Big animals stay drawn farther, out
    /// toward the shrub tiles' range, so they don't pop in among the plants.
    pub fn fade(self, scale: f32) -> (f32, f32) {
        let end = match self {
            Size::Body(m) => (110. + 6. * (m * scale - 4.)).clamp(110., 240.),
            Size::Plant => 220.,
        };
        (end - 25., end)
    }
    /// Small animals and props skip the shadow passes, as ground scatter does.
    pub fn casts_shadow(self, scale: f32) -> bool {
        matches!(self, Size::Body(m) if m * scale >= 1.2)
    }
}

/// A part's smooth-shaded mesh, its colour and the coat painted over it.
pub struct Painted(pub Mesh, pub Color, pub coat::Coat);

pub fn painted(b: Builder, [r, g, b8]: [u8; 3]) -> Painted {
    Painted(
        b.smooth_mesh(),
        Color::srgb_u8(r, g, b8),
        coat::Coat::default(),
    )
}

/// The main coat colour, by vertex count.
pub fn main_colour(model: &Model) -> Option<Color> {
    let mut counts: Vec<(Color, usize)> = Vec::new();
    for (Painted(mesh, colour, _), _) in model {
        match counts.iter_mut().find(|(c, _)| c == colour) {
            Some((_, n)) => *n += mesh.count_vertices(),
            None => counts.push((*colour, mesh.count_vertices())),
        }
    }
    counts.into_iter().max_by_key(|(_, n)| *n).map(|(c, _)| c)
}

/// `model` with `skin` laid under its coat colour: the colour covering most of it (by vertex
/// count), so eyes, claws, horns, hooves, tusks and shells keep their plain colour.
pub fn skinned(mut model: Model, skin: coat::Skin) -> Model {
    let Some(coat_colour) = main_colour(&model) else {
        return model;
    };
    for (Painted(_, colour, coat), _) in &mut model {
        if *colour == coat_colour {
            *coat = coat.with_skin(skin);
        }
    }
    model
}

/// `model` with `skin` under every part but the near-black ones (eyes, claws, dark bars): for
/// the dinosaurs and early reptiles, whose limbs, crests and bodies take different colours.
pub fn skinned_all(mut model: Model, skin: coat::Skin) -> Model {
    use bevy_color::Luminance;
    for (Painted(_, colour, coat), _) in &mut model {
        if colour.to_linear().luminance() >= coat::DARK_PART {
            *coat = coat.with_skin(skin);
        }
    }
    model
}

// Dark bars follow the curvature of the back and narrow down the flanks.
pub fn bars(b: &mut Builder, sections: &[[f32; 4]]) {
    for pair in sections.windows(2) {
        let [x, y, h, w] = pair[0];
        let [xx, yy, hh, ww] = pair[1];
        let point = |t: f32, i: i32| {
            let (s, c) = (i as f32 * std::f32::consts::TAU / 10.).sin_cos();
            Vec3::new(
                x + (xx - x) * t,
                y + (yy - y) * t + (h + (hh - h) * t + 0.008) * c,
                (w + (ww - w) * t + 0.008) * s,
            )
        };
        for i in -2i32..2 {
            let edge = |k: i32| 0.52 - 0.18 * k.abs() as f32;
            b.add(
                &[
                    point(0.12, i),
                    point(0.12, i + 1),
                    point(edge(i + 1), i + 1),
                    point(edge(i), i),
                ],
                &[[0, 1, 2], [0, 2, 3]],
            );
        }
    }
}

pub type Model = Vec<(Painted, Motion)>;
// Overlap the two profile rings with a rounded joint so turning never exposes an open tube.
pub fn split_neck(body: &mut Builder, head: &mut Builder, sections: &[[f32; 4]], i: usize) -> Vec3 {
    profile(body, &sections[..=i], 0.);
    profile(head, &sections[i..], 0.);
    joint(body, sections[i])
}
fn joint(b: &mut Builder, [x, y, h, w]: [f32; 4]) -> Vec3 {
    let pivot = Vec3::new(x, y, 0.);
    oval(b, pivot, Vec3::new(h.max(w), h, w) * 1.05);
    pivot
}
/// [`split_neck`] with the tail split off as well: `parts` are the tail, the trunk and the head,
/// `at` the rings the tail and the head turn about. Both pivots, in that order.
pub fn split_body(
    [tail, trunk, head]: [&mut Builder; 3],
    sections: &[[f32; 4]],
    [root, neck]: [usize; 2],
) -> [Vec3; 2] {
    let root = split_neck(tail, trunk, &sections[..=neck], root);
    profile(head, &sections[neck..], 0.);
    [root, joint(trunk, sections[neck])]
}
pub fn browser() -> Model {
    skinned_all(browser_bare(), coat::Skin::Scales)
}
pub fn browser_bare() -> Model {
    let mut body = Builder::default();
    let mut details = Builder::default();
    let sections = [
        [-6., 0.96, 0.022, 0.022],
        [-4.7, 1.16, 0.12, 0.11],
        [-3.5, 1.61, 0.24, 0.22],
        [-2.45, 2.03, 0.4, 0.39],
        [-1.8, 2.18, 0.68, 0.65],
        [-1.2, 2.2, 0.94, 0.84],
        [-0.55, 2.12, 1.04, 0.96],
        [0.12, 2., 1.01, 0.93],
        [0.75, 2.01, 0.89, 0.8],
        [1.25, 2.12, 0.65, 0.59],
        [1.75, 2.26, 0.46, 0.42],
        [2.22, 2.21, 0.38, 0.35],
        [2.72, 1.95, 0.32, 0.29],
        [3.15, 1.55, 0.27, 0.24],
        [3.52, 1.28, 0.22, 0.21],
        [3.73, 1.23, 0.26, 0.24],
        [3.93, 1.24, 0.32, 0.31],
        [4.09, 1.2, 0.27, 0.29],
        [4.25, 1.11, 0.17, 0.24],
        [4.42, 1.09, 0.16, 0.25],
        [4.48, 1.07, 0.11, 0.21],
    ];
    let mut skull = Builder::default();
    let mut face = Builder::default();
    let [mut tail, mut stripes] = [Builder::default(), Builder::default()];
    let [root, pivot] = split_body([&mut tail, &mut body, &mut skull], &sections, [4, 14]);
    bars(&mut stripes, &sections[2..5]);
    bars(&mut details, &sections[4..13]);
    let mut legs = Vec::new();
    for side in [-1., 1.] {
        let at = |x, y, z: f32| Vec3::new(x, y, z * side);
        for (x, bend, girth) in [(-1.08, 0.24, 0.48), (0.97, -0.15, 0.38)] {
            let limb = limbs::Limb {
                hip: at(x, 1.92, 0.58),
                knee: at(x + bend, 1.04, 0.65),
                ankle: at(x, 0.29, 0.65),
                ball: at(x, 0., 0.65),
            };
            oval(&mut body, limb.hip, Vec3::new(girth + 0.05, 0.79, girth));
            let mut leg = limbs::Leg::new(
                limb,
                limbs::Girth {
                    hip: girth,
                    knee: 0.27,
                    ankle: 0.21,
                },
            );
            oval(
                &mut leg.foot,
                limb.ankle + Vec3::new(0.055, -0.14, 0.),
                Vec3::new(0.34, 0.31, 0.29),
            );
            for toe in [-1., 0., 1.] {
                let base = limb.ankle + Vec3::new(0.27, -0.16, toe * 0.135);
                taper(
                    &mut leg.claws,
                    base,
                    base + Vec3::new(0.15, -0.11, toe * 0.04),
                    0.085,
                    0.028,
                );
            }
            legs.push(leg);
        }
        oval(
            &mut skull,
            at(3.96, 1.4, 0.235),
            Vec3::new(0.16, 0.075, 0.084),
        );
        oval(
            &mut face,
            at(3.98, 1.32, 0.29),
            Vec3::new(0.077, 0.073, 0.049),
        );
        oval(
            &mut face,
            at(4.38, 1.16, 0.208),
            Vec3::new(0.05, 0.028, 0.028),
        );
    }
    let mut jaw = Builder::default();
    profile(
        &mut jaw,
        &[
            [3.78, 1.02, 0.1, 0.16],
            [3.97, 0.96, 0.14, 0.25],
            [4.2, 0.91, 0.096, 0.21],
            [4.42, 0.9, 0.071, 0.2],
            [4.46, 0.91, 0.046, 0.16],
        ],
        0.,
    );
    let look = Motion::Head(pivot, Style::Giant);
    let (skin, dark) = ([117, 143, 91], [53, 65, 47]);
    let mut model = vec![
        (painted(body, skin), Motion::Still),
        (painted(details, dark), Motion::Still),
        (painted(skull, skin), look),
        (painted(face, dark), look),
        (
            painted(jaw, [186, 177, 116]),
            Motion::Chew(Vec3::new(3.84, 1., 0.)),
        ),
        (painted(tail, skin), Motion::Sway(root)),
        (painted(stripes, dark), Motion::Sway(root)),
    ];
    for leg in legs {
        leg.onto(&mut model, skin, dark);
    }
    model
}

pub fn sleeper() -> Model {
    skinned_all(sleeper_bare(), coat::Skin::Scales)
}
pub fn sleeper_bare() -> Model {
    let mut body = Builder::default();
    let mut limbs = Builder::default();
    let mut marks = Builder::default();
    let sections = [
        [-3.9, 0.08, 0.025, 0.025],
        [-3.1, 0.13, 0.11, 0.11],
        [-2.45, 0.24, 0.18, 0.18],
        [-1.86, 0.42, 0.29, 0.28],
        [-1.3, 0.59, 0.46, 0.43],
        [-0.87, 0.69, 0.62, 0.58],
        [-0.41, 0.69, 0.72, 0.65],
        [0.05, 0.65, 0.67, 0.62],
        [0.47, 0.61, 0.55, 0.5],
        [0.83, 0.61, 0.38, 0.35],
        [1.12, 0.54, 0.31, 0.3],
        [1.32, 0.48, 0.39, 0.39],
        [1.53, 0.47, 0.44, 0.44],
        [1.73, 0.44, 0.37, 0.4],
        [1.87, 0.39, 0.3, 0.34],
        [2.14, 0.35, 0.26, 0.33],
        [2.25, 0.34, 0.18, 0.26],
    ];
    let mut skull = Builder::default();
    let mut face = Builder::default();
    let pivot = split_neck(&mut body, &mut skull, &sections, 10);
    let mut eyes = Builder::default();
    let mut teeth = Builder::default();
    bars(&mut marks, &sections[1..10]);
    for side in [-1., 1.] {
        let at = |x, y, z: f32| Vec3::new(x, y, z * side);
        // Thigh folds forward, shin returns to the hock, toes spread on the ground.
        let hip = at(-0.55, 0.63, 0.52);
        let knee = at(0.23, 0.36, 0.72);
        let hock = at(-0.95, 0.17, 0.89);
        oval(&mut limbs, hip, Vec3::new(0.61, 0.56, 0.39));
        taper(&mut limbs, hip, knee, 0.39, 0.23);
        oval(&mut limbs, knee, Vec3::new(0.24, 0.23, 0.22));
        taper(&mut limbs, knee, hock, 0.19, 0.11);
        oval(&mut limbs, hock, Vec3::new(0.15, 0.14, 0.13));
        let pad = at(-0.49, 0.11, 1.01);
        taper(&mut limbs, hock, pad, 0.11, 0.095);
        for toe in [-1., 0., 1.] {
            let tip = at(0.06 - 0.1 * toe * toe, 0.068, 1.03 + toe * 0.16);
            taper(&mut limbs, pad, tip, 0.078, 0.043);
            taper(
                &mut limbs,
                tip,
                tip + Vec3::new(0.13, -0.056, 0.),
                0.045,
                0.007,
            );
        }
        let elbow = at(0.53, 0.23, 0.55);
        taper(&mut limbs, at(0.72, 0.62, 0.34), elbow, 0.145, 0.09);
        taper(&mut limbs, elbow, at(1., 0.12, 0.49), 0.09, 0.058);
        for z in [0.45, 0.54] {
            taper(
                &mut limbs,
                at(0.97, 0.12, 0.49),
                at(1.17, 0.036, z),
                0.044,
                0.009,
            );
        }
        oval(
            &mut skull,
            at(1.59, 0.67, 0.36),
            Vec3::new(0.19, 0.095, 0.1),
        );
        oval(
            &mut eyes,
            at(1.59, 0.55, 0.435),
            Vec3::new(0.093, 0.073, 0.046),
        );
        for i in 0..6 {
            let x = 1.71 + 0.085 * i as f32;
            let z = 0.285 - 0.014 * i as f32;
            taper(&mut teeth, at(x, 0.284, z), at(x, 0.142, z), 0.041, 0.005);
        }
        let lid = at(1.59, 0.545, 0.437);
        face.prism(at(1.48, 0.59, 0.417), lid, 0.022);
        face.prism(lid, at(1.71, 0.56, 0.39), 0.022);
        oval(
            &mut face,
            at(2.107, 0.436, 0.309),
            Vec3::new(0.058, 0.034, 0.029),
        );
        let lip = at(1.87, 0.245, 0.31);
        face.prism(at(1.54, 0.31, 0.425), lip, 0.019);
        face.prism(lip, at(2.19, 0.247, 0.291), 0.019);
    }
    let mut jaw = Builder::default();
    profile(
        &mut jaw,
        &[
            [1.44, 0.21, 0.16, 0.3],
            [1.67, 0.155, 0.15, 0.355],
            [2.12, 0.13, 0.12, 0.3],
            [2.22, 0.15, 0.08, 0.24],
        ],
        0.,
    );
    let look = Motion::Head(pivot, Style::Sleeper);
    vec![
        (painted(body, [173, 96, 58]), Motion::Breathe),
        (painted(marks, [74, 39, 28]), Motion::Breathe),
        (painted(limbs, [143, 76, 46]), Motion::Still),
        (painted(skull, [173, 96, 58]), look),
        (painted(face, [74, 39, 28]), look),
        (
            painted(eyes, [241, 178, 53]),
            Motion::Wake(Vec3::new(1.59, 0.55, 0.)),
        ),
        (painted(teeth, [234, 214, 169]), look),
        (
            painted(jaw, [159, 83, 51]),
            Motion::Jaw(Vec3::new(1.41, 0.22, 0.), 0.78),
        ),
    ]
}

pub fn skull(b: &mut Builder) {
    oval(b, Vec3::new(1.08, 0.32, 0.), Vec3::new(0.22, 0.27, 0.32));
    for side in [-1., 1.] {
        let at = |x, y, z: f32| Vec3::new(x, y, z * side);
        let brow = at(1.27, 0.61, 0.285);
        let cheek = at(1.26, 0.24, 0.3);
        let bridge = at(1.49, 0.48, 0.24);
        let nose = at(1.94, 0.31, 0.155);
        let hinge = at(1.06, 0.17, 0.245);
        for (a, c, r) in [
            (at(1.03, 0.47, 0.23), brow, 0.091),
            (brow, bridge, 0.065),
            (bridge, at(1.45, 0.247, 0.26), 0.049),
            (cheek, at(1.09, 0.44, 0.29), 0.059),
            (cheek, nose, 0.06),
            (bridge, nose, 0.049),
            (hinge, cheek, 0.057),
            (hinge, at(1.43, 0.065, 0.23), 0.058),
            (at(1.43, 0.065, 0.23), at(1.93, 0.06, 0.14), 0.047),
            (brow, at(1.28, 0.64, 0.), 0.068),
            (bridge, at(1.49, 0.5, 0.), 0.056),
            (nose, at(1.95, 0.31, 0.), 0.067),
            (at(1.93, 0.06, 0.14), at(1.94, 0.06, 0.), 0.048),
        ] {
            b.prism(a, c, r);
        }
        for i in 0..6 {
            let t = i as f32 / 5.;
            let root = cheek.lerp(nose, 0.32 + 0.64 * t);
            taper(
                b,
                root,
                root + Vec3::new(-0.025, -0.134 - 0.025 * t, 0.),
                0.037,
                0.005,
            );
        }
    }
}

pub fn rib_cage(b: &mut Builder) {
    b.prism(Vec3::new(-1.8, 0.08, 0.), Vec3::new(1., 0.12, 0.), 0.085);
    for i in 0..7 {
        let x = i as f32 * 0.22 - 0.65;
        let r = 0.57 - 0.42 * x * x;
        for side in [-1., 1.] {
            let mut last = Vec3::new(x, 0.1, 0.);
            for j in 1..=5 {
                let (s, c) = (j as f32 * 0.51).sin_cos();
                let next = Vec3::new(x - 0.08 * s, 0.1 + r * (1. - c) * 0.6, side * r * s);
                b.prism(last, next, 0.037);
                last = next;
            }
        }
    }
    for (a, c) in [
        ([-1.3, 0.07, 0.6], [-0.4, 0.07, 1.1]),
        ([0.4, 0.07, -0.9], [1.6, 0.07, -0.56]),
    ] {
        let (a, c) = (Vec3::from(a), Vec3::from(c));
        b.prism(a, c, 0.065);
        for p in [a, c] {
            b.prism(p - Vec3::Z * 0.11, p + Vec3::Z * 0.11, 0.11);
        }
    }
}

pub fn bones() -> Painted {
    let mut b = Builder::default();
    rib_cage(&mut b);
    skull(&mut b);
    painted(b, [218, 201, 159])
}

/// The model of `kind` among the dinosaurs on jointed legs that come after the other animals of the
/// older stops, from the tyrannosaur to the last before [`cenozoic::BASE`]; `None` for any other.
pub fn dinosaur(kind: usize) -> Option<Model> {
    match kind {
        spinosaur::SPINOSAUR => Some(spinosaur::model()),
        k if theropods::ALL.contains(&k) => Some(theropods::model(k)),
        k if ornithischians::ALL.contains(&k) => Some(ornithischians::model(k)),
        _ => None,
    }
}

/// Every land model by name (groves start `x_`), as `setup` draws them.
pub fn named_models() -> Vec<(String, Model)> {
    let mut all: Vec<(String, Model)> = vec![
        ("dino_sauropod".into(), browser()),
        ("dino_sleeping_carnivore".into(), sleeper()),
        ("dino_skeleton".into(), vec![(bones(), Motion::Still)]),
        ("dino_horned".into(), grazers::horned()),
        ("dino_plated".into(), grazers::plated()),
    ];
    for kind in theropods::TYRANNOSAUR..cenozoic::BASE {
        let name = timefly_core::fauna::ancient::Ancient::ALL[kind];
        all.push((format!("dino_{name:?}"), dinosaur(kind).unwrap_or_default()));
    }
    for (i, m) in early::models().into_iter().enumerate() {
        all.push((format!("early_{i}"), m));
    }
    for &s in cenozoic::ALL {
        all.push((format!("cenozoic_{s:?}"), cenozoic::model(s)));
    }
    for &s in modern::ALL {
        all.push((format!("modern_{s:?}"), modern::model(s)));
    }
    all.push(("modern_Lioness".into(), modern::lioness()));
    all.push(("modern_drinking_Zebra".into(), zebras::drinking()));
    all.push(("desert_Dromedary".into(), desert::camel(false)));
    all.push(("desert_Bactrian".into(), desert::camel(true)));
    all.push((
        "modern_clawing_Grizzly".into(),
        modern::clawing_bear(modern::Animal::Grizzly),
    ));
    all.push((
        "modern_clawing_SunBear".into(),
        modern::clawing_bear(modern::Animal::SunBear),
    ));
    all.push(("modern_draped_Leopard".into(), modern::draped_leopard()));
    for coat in 1..horses::COATS.len() {
        all.push((format!("modern_IcelandicHorse_{coat}"), horses::model(coat)));
    }
    for (kind, model) in on_foot::RESTING.into_iter().zip(on_foot::models()) {
        let name = match kind {
            herds::LIONESS => "modern_Lioness".to_owned(),
            k if k >= modern::BASE => format!("modern_{:?}", modern::ALL[k - modern::BASE]),
            k => format!("cenozoic_{:?}", cenozoic::ALL[k - cenozoic::BASE]),
        };
        all.push((format!("{name}_on_foot"), model));
    }
    for (kill, model) in carcass::Kill::ALL.into_iter().zip(carcass::models()) {
        all.push((format!("carcass_{kill:?}"), model));
    }
    all.push(("x_bamboo_panda_grove".into(), bamboo::grove()));
    all
}

/// An ape's model posed at the top of its feeding round (for the sheet).
pub fn feeding_pose(model: &Model) -> Model {
    model
        .iter()
        .map(|(Painted(mesh, colour, coat), motion)| {
            let pose = match *motion {
                Motion::Feed(arm, _) => {
                    let (turn, shift) = modern::feed_pose(arm, 1.);
                    Transform::from_translation(shift).with_rotation(turn)
                }
                Motion::Munch(hinge, _) => {
                    let turn = Quat::from_rotation_z(-0.12);
                    Transform::from_translation(hinge - turn * hinge).with_rotation(turn)
                }
                _ => Transform::IDENTITY,
            };
            (
                Painted(mesh.clone().transformed_by(pose), *colour, *coat),
                *motion,
            )
        })
        .collect()
}

/// A model's height in model metres: the top of its tallest part.
pub fn model_height(model: &Model) -> f32 {
    model
        .iter()
        .filter_map(|(Painted(mesh, ..), _)| mesh.attribute(Mesh::ATTRIBUTE_POSITION)?.as_float3())
        .flatten()
        .map(|v| v[1])
        .fold(0., f32::max)
}

// The browser is modelled at half size. Use the same multiplier for its
// mesh, jaw pivot, feeding reach, terrain samples and trunk clearance.
pub const SAUROPOD_SCALE: f32 = 2.;
pub const MUZZLE: f32 = 4.48;

pub fn footprint(kind: usize) -> (f32, f32, f32, f64) {
    let kind = match on_foot::resting(kind) {
        herds::LIONESS => modern::BASE + modern::Animal::Lion as usize,
        k => k,
    };
    if desert::is_camel(kind) {
        desert::CAMEL
    } else if kind >= modern::BASE {
        modern::footprint(modern::ALL[kind - modern::BASE])
    } else if kind >= cenozoic::BASE {
        cenozoic::footprint(cenozoic::ALL[kind - cenozoic::BASE])
    } else if theropods::ALL.contains(&kind) {
        theropods::footprint(kind)
    } else if ornithischians::ALL.contains(&kind) {
        ornithischians::footprint(kind)
    } else if kind == spinosaur::SPINOSAUR {
        spinosaur::footprint()
    } else {
        early::footprint(kind)
    }
}

/// How far (m) the tail and the nose of an animal of `kind` lie from its middle, along its body.
pub fn clearance_ends(kind: usize) -> (f64, f64) {
    match kind {
        BROWSER => (
            -6. * f64::from(SAUROPOD_SCALE),
            f64::from(MUZZLE * SAUROPOD_SCALE),
        ),
        SLEEPER => (-3.9, 2.25),
        BONES => (-1.8, 2.05),
        HORNED => (-3.7, 3.4),
        PLATED => (-4.8, 3.1),
        _ => {
            let (tail, nose, _, _) = footprint(kind);
            let scale = animal_scale(kind);
            (f64::from(tail * scale), f64::from(nose * scale))
        }
    }
}

// Distance from a trunk to the entire animal, including the tail and muzzle.
pub fn clearance(at: DVec2, axis: DVec2, kind: usize, trees: &[(DVec2, f64)]) -> f64 {
    let (tail, nose) = clearance_ends(kind);
    let mut gap = 6.0_f64;
    for &(centre, radius) in trees {
        let d = centre - at;
        let along = d.dot(axis).clamp(tail, nose);
        // The shoulder and hip are wider than the long neck and tail.
        let extra = if kind == BROWSER {
            (1.0 - (along.abs() - 3.).max(0.) * 0.5).max(0.)
        } else {
            0.
        };
        gap = gap.min((d - axis * along).length() - radius - extra);
        if gap < 1.6 {
            break;
        }
    }
    gap
}

/// Where plant `p` grows, in the era frame (degrees).
fn latlon_of(view: &Land<'_>, p: &timefly_core::vegetation::place::Plant) -> (f64, f64) {
    use timefly_core::geo::{geo_to_latlon, render_to_geo};
    let frame = view.grid.spec.frame();
    geo_to_latlon(render_to_geo(frame.local_to_dir(p.local_m.x, p.local_m.z)))
}

/// The land whose dinosaurs live where plant `p` grows.
pub fn realm(
    view: &Land<'_>,
    p: &timefly_core::vegetation::place::Plant,
) -> timefly_core::fauna::ancient::Realm {
    let continent = timefly_core::vegetation::place::continent_at_plant(view.grid, p);
    timefly_core::fauna::ancient::Realm::at(continent, latlon_of(view, p).0)
}

/// The model an encounter anchored at plant `first` shows, if any, and whether a bamboo grove
/// grows beside it: [`timefly_core::fauna::encounter`] decides, and this maps its animal to the
/// model index.
pub fn encounter(
    view: &Land<'_>,
    first: &timefly_core::vegetation::place::Plant,
) -> (Option<usize>, bool) {
    use timefly_core::fauna::Site;
    use timefly_core::vegetation::place::continent_at_plant;
    let (lat, lon) = latlon_of(view, first);
    let e = timefly_core::fauna::encounter(Site {
        age: view.grid.spec.snapshot,
        continent: continent_at_plant(view.grid, first),
        lat,
        lon,
        biome: first.biome,
        elevation_m: first.local_m.y,
        seed: first.seed,
    });
    (e.creature.map(model_index), e.bamboo)
}

pub fn animal_scale(kind: usize) -> f32 {
    match kind {
        BROWSER => SAUROPOD_SCALE,
        k if theropods::ALL.contains(&k) => theropods::scale(k),
        _ => 1.,
    }
}

pub fn model_index(creature: Creature) -> usize {
    match creature {
        Creature::Ancient(a) => a as usize,
        Creature::Fossil(s) => cenozoic::BASE + s as usize,
        Creature::Living(a) => modern::BASE + a as usize,
    }
}

/// How far ahead of the body's origin the mouth sits (model metres), so a
/// feeding animal stands with its mouth at the plant.
pub fn muzzle(kind: usize) -> f32 {
    match kind {
        k if (cenozoic::BASE..modern::BASE).contains(&k)
            && cenozoic::ALL[k - cenozoic::BASE] == cenozoic::Species::GroundSloth =>
        {
            1.32
        }
        k if ornithischians::ALL.contains(&k) => footprint(k).1 + 0.08,
        // Its snout as it stoops to the water.
        spinosaur::SPINOSAUR => 5.6,
        k if k >= early::LYSTRO => footprint(k).1 + 0.75,
        HORNED => 3.34,
        PLATED => 3.04,
        _ => MUZZLE,
    }
}

/// How tall (m) the plants are that a low browser of the dinosaur stops feeds at, and `None` for
/// any other animal.
pub fn low_browse(kind: usize) -> Option<std::ops::Range<f32>> {
    match kind {
        HORNED | PLATED => Some(0.2..1.65),
        k if ornithischians::ALL.contains(&k) => Some(ornithischians::browse(k)),
        _ => None,
    }
}

/// Ground probes in model metres and the allowed height difference in world metres.
pub fn stance_bounds(kind: usize) -> (f32, f32, f32, f64) {
    let scale = animal_scale(kind);
    match kind {
        k if theropods::ALL.contains(&k) => (-1.2, 1.2, 0.6, 0.18 * f64::from(scale)),
        spinosaur::SPINOSAUR => (-1.2, 1.2, 0.6, 0.5),
        k if ornithischians::ALL.contains(&k) => {
            let (_, _, half, tolerance) = footprint(k);
            (-1.1, 1.1, half.min(0.8), tolerance)
        }
        k if k >= early::LYSTRO => footprint(k),
        BROWSER => (-1.3, 1.2, 0.85, 0.13 * f64::from(scale)),
        HORNED | PLATED => (-1.3, 1.3, 0.88, 0.12),
        SLEEPER => (-1., 2.2, 0.7, 0.075),
        _ => (-1.6, 2.05, 1., 0.06),
    }
}

/// The plant among `candidates` an animal of `kind` feeds at, where it stands
/// and its heading: the clearest fit between trunks, wholly inside the
/// surveyed square (centre, half-size), on level dry ground off any field.
pub fn feeding_site<'a>(
    view: &Land<'_>,
    field: Option<&timefly_core::settlement::SettlementField>,
    centre: DVec2,
    half: f64,
    kind: usize,
    candidates: Vec<&'a timefly_core::vegetation::place::Plant>,
    trees: &[(DVec2, f64)],
) -> Option<(&'a timefly_core::vegetation::place::Plant, DVec3, f32)> {
    let mut best = None;
    let mut best_gap = 1.6;
    let scale = animal_scale(kind);
    let muzzle = muzzle(kind);
    let low = low_browse(kind);
    let turns = if kind == BROWSER || low.is_some() {
        12
    } else {
        1
    };
    'sites: for p in candidates {
        if low.as_ref().is_some_and(|b| p.height_m > b.end) {
            continue;
        }
        if kind == BROWSER && p.height_m < 1.08 * scale {
            continue;
        }
        for turn in 0..turns {
            let yaw = p.yaw + std::f32::consts::TAU * turn as f32 / turns as f32;
            let rotation = Quat::from_rotation_y(yaw);
            let axis = (rotation * Vec3::X).as_dvec3().xz();
            let point = |x: f32, z: f32| {
                p.local_m + (rotation * Vec3::new(x - muzzle, 0., z) * scale).as_dvec3()
            };
            let body = point(0., 0.).xz();
            // Keep both ends inside the surveyed square, including a trunk buffer.
            if kind == BROWSER {
                if [point(-6., 0.), p.local_m]
                    .iter()
                    .any(|end| (end.xz() - centre).abs().max_element() > half - 5.)
                {
                    continue;
                }
            } else if (body - centre).abs().max_element() > half - 11. {
                continue;
            }
            let gap = clearance(body, axis, kind, trees);
            if gap <= best_gap {
                continue;
            }
            let ground = |v: DVec3| drawn_ground_m(view.grid, view.settings, v.x, v.z, 0) as f64;
            let mut at = point(0., 0.);
            at.y = ground(at);
            let (rear, front, width, tolerance) = stance_bounds(kind);
            if field.is_some_and(|f| f.cleared(at.x, at.z))
                || near_drawn_water(view.grid, at.x, at.z)
                || [rear, front].into_iter().any(|x| {
                    [-width, width]
                        .into_iter()
                        .any(|z| (ground(point(x, z)) - at.y).abs() > tolerance)
                })
                || (low.is_some()
                    && ((ground(p.local_m) - at.y).abs() > 0.16
                        || ground(point(clearance_ends(kind).0 as f32, 0.)) > at.y + 0.64))
                || (kind == BROWSER
                    && ((ground(p.local_m) - at.y).abs() > 0.18
                        || ground(point(-6., 0.)) > at.y + 0.85 * f64::from(scale)))
            {
                continue;
            }
            best_gap = gap;
            best = Some((p, at, yaw));
            if gap >= 5. {
                break 'sites;
            }
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::{deep_time::YearsBp, fauna::ancient::Realm};
    #[test]
    fn low_grazers_follow_their_snapshots() {
        let encounter = |seed, years: f64, realm| {
            timefly_core::fauna::ancient::encounter(seed, YearsBp(years), realm).map(|a| a as usize)
        };
        for (age, kind) in [
            (66., Some(HORNED)),
            (100., Some(ornithischians::IGUANODONT)),
            (150., Some(PLATED)),
            (200., None),
        ] {
            assert_eq!(encounter(4, age * 1e6, Realm::NorthAmerica), kind);
            let browser = (age < 195.).then_some(BROWSER);
            assert_eq!(encounter(0, age * 1e6, Realm::NorthAmerica), browser);
        }
        // Horned grazers stay in North America; plated ones roam wider.
        assert_eq!(encounter(4, 66e6, Realm::Asia), None);
        assert_eq!(encounter(4, 150e6, Realm::South), Some(PLATED));
        for model in [grazers::horned(), grazers::plated()] {
            for (Painted(mesh, ..), _) in model {
                assert!(mesh.count_vertices() > 0);
            }
        }
    }
    #[test]
    fn big_animals_draw_farther_and_small_ones_cast_no_shadow() {
        assert_eq!(Size::Body(2.).fade(1.), (85., 110.));
        assert_eq!(Size::Body(10.5).fade(SAUROPOD_SCALE), (187., 212.));
        assert_eq!(Size::Body(40.).fade(1.).1, 240.);
        assert_eq!(Size::Plant.fade(0.7).1, 220.);
        assert!(Size::Body(6.).fade(1.).1 > 110.);
        assert!(!Size::Body(0.5).casts_shadow(1.));
        assert!(Size::Body(3.).casts_shadow(1.));
        assert!(!Size::Plant.casts_shadow(1.));
    }

    #[test]
    fn emu_stands_grounded_shorter_than_ostrich_with_moving_head() {
        let span = |m: &Model| {
            m.iter()
                .filter_map(|(Painted(mesh, ..), _)| {
                    mesh.attribute(Mesh::ATTRIBUTE_POSITION)?.as_float3()
                })
                .flatten()
                .fold((Vec3::MAX, Vec3::MIN), |(lo, hi), &v| {
                    (lo.min(v.into()), hi.max(v.into()))
                })
        };
        let emu = modern::model(modern::Animal::Emu);
        let ostrich = modern::model(modern::Animal::Ostrich);
        let (lo, hi) = span(&emu);
        let (_, ostrich_hi) = span(&ostrich);
        assert!(lo.y.abs() < 0.03, "emu lowest {lo}");
        assert!((1.6..2.0).contains(&hi.y), "emu height {hi}");
        assert!(hi.y < ostrich_hi.y, "emu {hi} vs ostrich {ostrich_hi}");
        assert!(emu.iter().any(|(_, m)| matches!(m, Motion::Head(..))));
    }
    #[test]
    fn skull_has_paired_teeth_and_fits_the_skeleton_footprint() {
        let mut b = Builder::default();
        skull(&mut b);
        for side in [-1., 1.] {
            assert!(
                b.positions()
                    .iter()
                    .any(|v| v.x > 1.7 && v.z * side > 0.1 && (0.12..0.18).contains(&v.y))
            );
        }
        assert!(
            b.positions()
                .iter()
                .all(|v| v.is_finite() && v.x <= 2.05 && v.y >= 0.)
        );
    }

    /// Grazers' tails are parts of their own, hanging from their roots and swishing about
    /// them; a hunter's tail, or a glyptodont's armoured club, lies still in the body.
    #[test]
    fn grazers_swish_their_tails() {
        const GRAZERS: &[&str] = &[
            "modern_IcelandicHorse",
            "modern_Zebra",
            "modern_Giraffe",
            "modern_Moose",
            "modern_drinking_Zebra",
            "cenozoic_Bison",
            "cenozoic_Aurochs",
            "cenozoic_Buffalo",
            "cenozoic_GiantDeer",
            "desert_Dromedary",
            "desert_Bactrian",
        ];
        const STILL: &[&str] = &[
            "modern_Lion",
            "modern_Lioness",
            "modern_Tiger",
            "modern_Leopard",
            "modern_SnowLeopard",
            "cenozoic_Glyptodont",
        ];
        for (name, model) in named_models() {
            let tails: Vec<(&Mesh, Vec3)> = model
                .iter()
                .filter_map(|(Painted(mesh, ..), motion)| match motion {
                    Motion::Swish(root, _) => Some((mesh, *root)),
                    _ => None,
                })
                .collect();
            if GRAZERS.contains(&name.as_str()) {
                assert!(!tails.is_empty(), "{name}");
            }
            if STILL.contains(&name.as_str()) {
                assert!(tails.is_empty(), "{name}");
            }
            // The first is the tail's top, and any other hangs from it.
            for (i, (mesh, root)) in tails.into_iter().enumerate() {
                let p = mesh
                    .attribute(Mesh::ATTRIBUTE_POSITION)
                    .and_then(|a| a.as_float3())
                    .expect("positions");
                let top = p.iter().map(|q| q[1]).fold(f32::MIN, f32::max);
                let hangs = i > 0 && top < root.y;
                assert!(
                    hangs || (top - root.y).abs() < 0.1,
                    "{name}: root {root}, top {top}"
                );
                assert!(
                    p.iter().all(|q| q[0] < root.x + 0.1),
                    "{name}: the tail reaches forward of its root"
                );
            }
        }
    }

    /// Mammals wear fur, reptiles and dinosaurs scales, elephants and the thick-skinned beasts a
    /// hide; birds, bones and the keratin bits (tusks, horns, claws, eyes) stay plain, and the
    /// striped and spotted coats keep their markings over the fur.
    #[test]
    fn skins_suit_the_animals() {
        use coat::{Pattern, Skin};
        let models: std::collections::HashMap<String, Model> = named_models().into_iter().collect();
        let skins = |name: &str| -> Vec<Skin> {
            models[name]
                .iter()
                .map(|(Painted(_, _, coat), _)| coat.skin)
                .collect()
        };
        for (name, skin) in [
            ("modern_Lion", Skin::Fur),
            ("modern_Zebra", Skin::Fur),
            ("modern_Grizzly", Skin::Shag),
            ("modern_Gorilla", Skin::Shag),
            ("modern_Llama", Skin::Shag),
            ("modern_Elephant", Skin::Hide),
            ("modern_Rhino", Skin::Hide),
            ("modern_Dragon", Skin::Scales),
            ("modern_Python", Skin::Scales),
            ("modern_GilaMonster", Skin::Beads),
            ("modern_Perentie", Skin::FineScales),
            ("cenozoic_Megalania", Skin::FineScales),
            ("cenozoic_Woolly", Skin::Shag),
            ("cenozoic_StraightTusk", Skin::Hide),
            ("desert_Bactrian", Skin::Shag),
            ("dino_sauropod", Skin::Scales),
            ("dino_sleeping_carnivore", Skin::Scales),
            ("early_5", Skin::Scales),
        ] {
            assert!(skins(name).contains(&skin), "{name}: {:?}", skins(name));
        }
        for name in [
            "modern_Penguin",
            "modern_Ostrich",
            "modern_Emu",
            "dino_skeleton",
            "cenozoic_TerrorBird",
        ] {
            assert!(skins(name).iter().all(|s| *s == Skin::Smooth), "{name}");
        }
        // The elephant's tusks and eyes stay plain; the zebra keeps its stripes on the fur.
        assert!(skins("modern_Elephant").contains(&Skin::Smooth));
        assert!(
            models["modern_Zebra"]
                .iter()
                .any(|(Painted(_, _, coat), _)| {
                    coat.pattern == Pattern::Zebra && coat.skin == Skin::Fur
                })
        );
        // A tortoise's legs and head are scaly, the plates of its shell smooth.
        for name in ["modern_Tortoise", "modern_Turtle"] {
            let plates = main_colour(&models[name]);
            for (Painted(_, colour, coat), _) in &models[name] {
                let shell = Some(*colour) == plates;
                assert!(!shell || coat.skin == Skin::Smooth, "{name}");
            }
            assert!(skins(name).contains(&Skin::Scales), "{name}");
        }
        // The lion's mane is shaggy.
        assert!(skins("modern_Lion").contains(&Skin::Shag));
        assert!(
            models["modern_SnowLeopard"]
                .iter()
                .any(|(Painted(_, _, coat), _)| {
                    coat.pattern == Pattern::Leopard && coat.skin == Skin::Shag
                })
        );
    }

    /// Big cats and polar bears rest on their bellies, low; grizzlies rear up on their hind
    /// legs, and a clawing grizzly's paws reach to where the site puts the bark. All stand on
    /// the ground.
    #[test]
    fn predators_rest_lying_or_reared() {
        let span = |m: &Model| {
            m.iter()
                .filter_map(|(Painted(mesh, ..), _)| {
                    mesh.attribute(Mesh::ATTRIBUTE_POSITION)?.as_float3()
                })
                .flatten()
                .fold((Vec3::MAX, Vec3::MIN), |(lo, hi), &v| {
                    (lo.min(v.into()), hi.max(v.into()))
                })
        };
        let models: std::collections::HashMap<String, Model> = named_models().into_iter().collect();
        for name in [
            "modern_Lion",
            "modern_Lioness",
            "modern_Tiger",
            "modern_Leopard",
            "modern_SnowLeopard",
            "modern_Polar",
        ] {
            let (lo, hi) = span(&models[name]);
            assert!(lo.y.abs() < 0.05, "{name}: lowest {lo}");
            assert!(hi.y < 1.2, "{name}: stands {hi} high");
            assert!(
                models[name]
                    .iter()
                    .all(|(_, m)| !matches!(m, Motion::Claw(..)))
            );
        }
        assert!(!models.contains_key("modern_clawing_Polar"));
        // A polar bear sprawls, its hind legs stretched out behind it: its rearmost point is a
        // hind foot down on the ice, not its rump.
        let rearmost = models["modern_Polar"]
            .iter()
            .filter_map(|(Painted(mesh, ..), _)| {
                mesh.attribute(Mesh::ATTRIBUTE_POSITION)?.as_float3()
            })
            .flatten()
            .map(|&v| Vec3::from(v))
            .min_by(|a, b| a.x.total_cmp(&b.x))
            .unwrap();
        assert!(rearmost.y < 0.25, "polar rearmost {rearmost}");
        for s in [modern::Animal::Grizzly] {
            for name in [format!("modern_{s:?}"), format!("modern_clawing_{s:?}")] {
                let model = &models[&name];
                let (lo, hi) = span(model);
                assert!(lo.y.abs() < 0.02, "{name}: lowest {lo}");
                assert!(hi.y > 2.2, "{name}: only {hi} high");
                let heads = model
                    .iter()
                    .filter(|(_, m)| matches!(m, Motion::Head(..)))
                    .count();
                assert!(heads > 0, "{name} has no head that turns");
            }
            let clawing = &models[&format!("modern_clawing_{s:?}")];
            let claws = clawing
                .iter()
                .filter(|(_, m)| matches!(m, Motion::Claw(..)))
                .count();
            assert_eq!(claws, 4, "{s:?}: two arms and their claws rake");
            let reach = modern::claw_reach(s);
            let front = span(clawing).1.x;
            assert!(
                (front - reach).abs() < 0.2,
                "{s:?}: paws reach {front}, the bark stands at {reach}"
            );
        }
        // A draped leopard lies on its bough (origin at the bough's top), its paws and tail
        // hanging below, the bough reaching back into the trunk.
        let draped = &models["modern_draped_Leopard"];
        let (lo, hi) = span(draped);
        assert!(lo.y < -0.5 && hi.y < 1.0, "draped leopard spans {lo}..{hi}");
        assert!(
            lo.x < -modern::BOUGH_TRUNK_M,
            "the bough stops short of the trunk at {lo}"
        );
        assert!(draped.iter().any(|(_, m)| matches!(m, Motion::Head(..))));
        // A rake pulls down and lifts back within 0..1, with pauses between bouts.
        let strokes: Vec<f32> = (0..3000)
            .map(|i| modern::rake(i as f32 * 0.01, 0.4, 0.))
            .collect();
        assert!(strokes.iter().all(|r| (0.0..=1.0).contains(r)));
        assert!(strokes.iter().any(|r| *r > 0.9));
        assert!(strokes.iter().filter(|r| **r == 0.).count() > 300);
    }

    #[test]
    fn clearance_includes_tail_neck_and_trunk_width() {
        for y in [-12., -6., 0., 4.48, 8.96] {
            assert!(clearance(DVec2::ZERO, DVec2::Y, BROWSER, &[(DVec2::new(2., y), 0.8)]) < 1.6);
        }
        assert!(clearance(DVec2::ZERO, DVec2::Y, BROWSER, &[(DVec2::new(5., 0.), 0.8)]) > 3.);
    }
}
