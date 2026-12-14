//! Wildlife encounters. Ground and tree animals follow vegetation tiles.
//! Aquatic animals follow the ship systems and share their water surface and wakes.
pub(crate) mod aquatic;
mod attention;
pub(crate) mod birds;
use attention::{Attention, Style};
mod bamboo;
mod bears;
mod boughs;
mod cenozoic;
pub(crate) mod coat;
pub(crate) mod colonies;
mod desert;
mod drinking;
mod early;
mod fauna;
mod grazers;
mod herds;
mod llama;
mod mangroves;
pub(crate) mod marks;
mod modern;
pub(crate) mod peck;
pub(crate) mod sightings;
mod snakes;
pub(crate) mod tail;
mod voices;
use crate::geometry::{Builder, oval, profile, taper};
use crate::plants::obstacles::mobile::Body;
use crate::plants::{PlantTiles, PlantView, tiles::PlantTileSystems};
use crate::render_origin::{RenderOrigin, RenderOriginSystems};
use crate::terrain::TERRAIN_LAYER;
use bevy::camera::visibility::{RenderLayers, VisibilityRange};
use bevy::light::NotShadowCaster;
use bevy::math::{DVec2, DVec3};
use bevy::prelude::*;
use bevy::transform::TransformSystems;
use grazers::{BONES, BROWSER, HORNED, PLATED, SLEEPER};
use timefly_core::fauna::Creature;
use timefly_core::terrain::drawn_ground_m;
use timefly_core::vegetation::{
    kinds::SizeClass,
    place::{class_tile_m, near_drawn_water},
};

pub(super) fn install(app: &mut App) {
    birds::install(app);
    desert::install(app);
    app.init_resource::<colonies::Colonies>();
    // The sound plugin reads these; register them here too for launches that make no sound.
    app.add_message::<crate::audio::SoundAt>();
    app.init_resource::<sightings::Sightings>();
    app.add_systems(Startup, setup).add_systems(
        PostUpdate,
        (
            colonies::update.after(PlantTileSystems),
            sightings::update,
            populate.after(PlantTileSystems),
            attention::update,
            llama::animate_spit.after(RenderOriginSystems),
            bears::scratch,
            animate.after(RenderOriginSystems),
        )
            .chain()
            .before(TransformSystems::Propagate),
    );
}

#[derive(Component)]
struct Surveyed;

#[derive(Clone, Copy)]
enum Motion {
    Head(Vec3, Style),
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
    /// An ape's feeding arm, lifting leaves to the mouth once a round (`modern::feed_pose`).
    Feed(modern::Arm),
    /// A jaw that chews what the arm brought, and gapes like `Jaw` when the animal is alert.
    Munch(Vec3, f32),
    /// A tail that swishes about its root now and then ([`tail::swish`]); `true` once spawned
    /// if the body it hangs from breathes, so the root rises and falls with the rump.
    Swish(Vec3, bool),
    /// A reared bear's fore leg raking down a tree's bark about its shoulder, in bouts; the
    /// angle offsets one paw's strokes from the other's.
    Claw(Vec3, f32),
}

#[derive(Component)]
pub(super) struct Pose {
    at: DVec3,
    yaw: f32,
    scale: f32,
    phase: f32,
    motion: Motion,
    attention: Option<Entity>,
}

#[derive(Resource)]
struct Models {
    parts: Vec<Vec<Part>>,
    land_marks: Vec<marks::Look>,
}
/// Keep the lower left and right limbs separate, and split the rest along
/// the animal's long axis. In particular a stretched neck or a trailing tail
/// should not block the whole space underneath it. Tiny details use one box.
pub(crate) fn animal_body(mesh: &Mesh) -> Body {
    let (lo, hi) = mesh
        .attribute(Mesh::ATTRIBUTE_POSITION)
        .unwrap()
        .as_float3()
        .unwrap()
        .iter()
        .fold((Vec3::MAX, Vec3::MIN), |(a, b), &p| {
            (a.min(p.into()), b.max(p.into()))
        });
    let span = hi - lo;
    if span.max_element() < 0.4 {
        return Body::grouped::<1>(mesh, |_| 0);
    }
    Body::from_triangles::<14>(mesh, |[a, b, c]| {
        let p = (a + b + c) / 3.;
        let x = ((p.x - lo.x) / span.x.max(0.001)).clamp(0., 0.999);
        // A hip-to-knee triangle can have its centre above the belly.
        // Classify by the lowest vertex so the knee never expands a torso box.
        if a.y.min(b.y).min(c.y) < lo.y + span.y * 0.38 {
            (x * 4.) as usize * 2 + usize::from(p.z > (lo.z + hi.z) * 0.5)
        } else {
            8 + (x * 6.) as usize
        }
    })
}

struct Part {
    body: Body,
    mesh: Handle<Mesh>,
    paint: Handle<coat::CoatMaterial>,
    motion: Motion,
    /// The whole model's size, shared by all its parts.
    size: Size,
}
#[derive(Clone, Copy)]
enum Size {
    /// An animal's longest extent in model metres.
    Body(f32),
    /// Groves and mangroves draw out as far as the plants around them.
    Plant,
}
impl Size {
    /// Fade out (start, end) in metres. Big animals stay drawn farther, out
    /// toward the shrub tiles' range, so they don't pop in among the plants.
    fn fade(self, scale: f32) -> (f32, f32) {
        let end = match self {
            Size::Body(m) => (110. + 6. * (m * scale - 4.)).clamp(110., 240.),
            Size::Plant => 220.,
        };
        (end - 25., end)
    }
    /// Small animals and props skip the shadow passes, as ground scatter does.
    fn casts_shadow(self, scale: f32) -> bool {
        matches!(self, Size::Body(m) if m * scale >= 1.2)
    }
}

/// A part's smooth-shaded mesh, its colour and the coat painted over it.
struct Painted(Mesh, Color, coat::Coat);

fn painted(b: Builder, [r, g, b8]: [u8; 3]) -> Painted {
    Painted(
        b.smooth_mesh(),
        Color::srgb_u8(r, g, b8),
        coat::Coat::default(),
    )
}

/// The main coat colour, by vertex count.
fn main_colour(model: &Model) -> Option<Color> {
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
fn skinned(mut model: Model, skin: coat::Skin) -> Model {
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
fn skinned_all(mut model: Model, skin: coat::Skin) -> Model {
    use bevy::color::Luminance;
    for (Painted(_, colour, coat), _) in &mut model {
        if colour.to_linear().luminance() >= coat::DARK_PART {
            *coat = coat.with_skin(skin);
        }
    }
    model
}

// Dark bars follow the curvature of the back and narrow down the flanks.
fn bars(b: &mut Builder, sections: &[[f32; 4]]) {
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

type Model = Vec<(Painted, Motion)>;
// Overlap the two profile rings with a rounded joint so turning never exposes an open tube.
fn split_neck(body: &mut Builder, head: &mut Builder, sections: &[[f32; 4]], i: usize) -> Vec3 {
    profile(body, &sections[..=i], 0.);
    profile(head, &sections[i..], 0.);
    let [x, y, h, w] = sections[i];
    let pivot = Vec3::new(x, y, 0.);
    oval(body, pivot, Vec3::new(h.max(w), h, w) * 1.05);
    pivot
}
fn browser() -> Model {
    skinned_all(browser_bare(), coat::Skin::Scales)
}
fn browser_bare() -> Model {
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
    let pivot = split_neck(&mut body, &mut skull, &sections, 14);
    bars(&mut details, &sections[2..13]);
    for side in [-1., 1.] {
        let at = |x, y, z: f32| Vec3::new(x, y, z * side);
        for (x, bend, girth) in [(-1.08, 0.24, 0.48), (0.97, -0.15, 0.38)] {
            let hip = at(x, 1.92, 0.58);
            let knee = at(x + bend + side * 0.07, 1.04, 0.65);
            let ankle = at(x + side * 0.16, 0.29, 0.65);
            oval(&mut body, hip, Vec3::new(girth + 0.05, 0.79, girth));
            taper(&mut body, hip, knee, girth, 0.27);
            oval(&mut body, knee, Vec3::new(0.3, 0.33, 0.28));
            taper(&mut body, knee, ankle, 0.26, 0.21);
            oval(
                &mut body,
                ankle + Vec3::new(0.055, -0.14, 0.),
                Vec3::new(0.34, 0.31, 0.29),
            );
            for toe in [-1., 0., 1.] {
                let base = ankle + Vec3::new(0.27, -0.16, toe * 0.135);
                taper(
                    &mut details,
                    base,
                    base + Vec3::new(0.15, -0.11, toe * 0.04),
                    0.085,
                    0.028,
                );
            }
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
    vec![
        (painted(body, [117, 143, 91]), Motion::Still),
        (painted(details, [53, 65, 47]), Motion::Still),
        (painted(skull, [117, 143, 91]), look),
        (painted(face, [53, 65, 47]), look),
        (
            painted(jaw, [186, 177, 116]),
            Motion::Chew(Vec3::new(3.84, 1., 0.)),
        ),
    ]
}

fn sleeper() -> Model {
    skinned_all(sleeper_bare(), coat::Skin::Scales)
}
fn sleeper_bare() -> Model {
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

fn skull(b: &mut Builder) {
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

fn rib_cage(b: &mut Builder) {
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

fn bones() -> Painted {
    let mut b = Builder::default();
    rib_cage(&mut b);
    skull(&mut b);
    painted(b, [218, 201, 159])
}

/// Every land model by name (groves and mangroves start `x_`), as `setup` draws them.
fn named_models() -> Vec<(String, Model)> {
    let mut all: Vec<(String, Model)> = vec![
        ("dino_sauropod".into(), browser()),
        ("dino_sleeping_carnivore".into(), sleeper()),
        ("dino_skeleton".into(), vec![(bones(), Motion::Still)]),
        ("dino_horned".into(), grazers::horned()),
        ("dino_plated".into(), grazers::plated()),
    ];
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
    all.push((
        "modern_drinking_Zebra".into(),
        modern::drinking_zebra(drinking::NECK),
    ));
    all.push(("desert_Dromedary".into(), desert::camel(false)));
    all.push(("desert_Bactrian".into(), desert::camel(true)));
    all.push((
        "modern_clawing_Grizzly".into(),
        modern::clawing_bear(modern::Animal::Grizzly),
    ));
    all.push(("modern_draped_Leopard".into(), modern::draped_leopard()));
    all.push(("x_bamboo_panda_grove".into(), bamboo::grove()));
    all.push(("x_mangrove".into(), mangroves::model()));
    all
}

/// Every land model by name with its parts' meshes and coat materials, at rest (the
/// `animal_sheet` example). An ape also shows as `<name>_feeding`: the hand at its mouth and
/// the jaw open on the leaves.
pub fn sheet() -> Vec<(String, Vec<(Mesh, coat::CoatMaterial)>)> {
    let mut all = named_models();
    let feeding: Vec<_> = all
        .iter()
        .filter(|(_, m)| {
            m.iter()
                .any(|(_, motion)| matches!(motion, Motion::Feed(_)))
        })
        .map(|(name, model)| (format!("{name}_feeding"), feeding_pose(model)))
        .collect();
    all.extend(feeding);
    all.into_iter()
        .map(|(name, model)| {
            let height = if name.starts_with("x_") {
                0.
            } else {
                model_height(&model)
            };
            let parts = model
                .into_iter()
                .map(|(Painted(mesh, colour, coat), _)| {
                    (mesh, coat::material(colour, coat, height))
                })
                .collect();
            (name, parts)
        })
        .collect()
}

/// An ape's model posed at the top of its feeding round (for the sheet).
fn feeding_pose(model: &Model) -> Model {
    model
        .iter()
        .map(|(Painted(mesh, colour, coat), motion)| {
            let pose = match *motion {
                Motion::Feed(arm) => {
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
fn model_height(model: &Model) -> f32 {
    model
        .iter()
        .filter_map(|(Painted(mesh, ..), _)| mesh.attribute(Mesh::ATTRIBUTE_POSITION)?.as_float3())
        .flatten()
        .map(|v| v[1])
        .fold(0., f32::max)
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<coat::CoatMaterial>>,
) {
    use Motion::*;
    // The coat's gradients follow the whole model's height (by default its own; 0: the
    // groves, which take none).
    let mut colours = Vec::new();
    let mut build = |model: Model, height: Option<f32>| -> Vec<Part> {
        colours.push(main_colour(&model).unwrap_or(Color::WHITE));
        let height = height.unwrap_or_else(|| model_height(&model));
        model
            .into_iter()
            .map(|(Painted(mesh, colour, coat), motion)| Part {
                size: Size::Body(0.),
                body: animal_body(&mesh),
                mesh: meshes.add(mesh),
                paint: materials.add(coat::material(colour, coat, height)),
                motion,
            })
            .collect()
    };
    let mut parts: Vec<Vec<Part>> = [
        browser(),
        sleeper(),
        vec![(bones(), Still)],
        grazers::horned(),
        grazers::plated(),
    ]
    .into_iter()
    .map(|m| build(m, None))
    .collect();
    assert_eq!(parts.len(), PLATED + 1);
    assert_eq!(parts.len(), early::LYSTRO);
    parts.extend(early::models().map(|m| build(m, None)));
    assert_eq!(parts.len(), cenozoic::BASE);
    parts.extend(
        cenozoic::ALL
            .iter()
            .map(|&s| build(cenozoic::model(s), None)),
    );
    assert_eq!(parts.len(), modern::BASE);
    parts.extend(modern::ALL.iter().map(|&s| build(modern::model(s), None)));
    assert_eq!(parts.len(), drinking::BASE);
    let standing = modern::model(modern::Animal::Elephant);
    let mut elephant = build(
        vec![(
            modern::drinking_trunk(drinking::TRUNK),
            Drink(drinking::TRUNK, 0.),
        )],
        Some(model_height(&standing)),
    );
    elephant.extend(
        parts[modern::BASE + modern::Animal::Elephant as usize]
            .iter()
            .filter(|p| !matches!(p.motion, Swing(_)))
            .map(|p| Part {
                size: p.size,
                body: p.body.clone(),
                mesh: p.mesh.clone(),
                paint: p.paint.clone(),
                motion: match p.motion {
                    Head(..) => p.motion,
                    _ => Still,
                },
            }),
    );
    parts.push(elephant);
    let zebra = model_height(&modern::model(modern::Animal::Zebra));
    parts.push(build(modern::drinking_zebra(drinking::NECK), Some(zebra)));
    assert_eq!(parts.len(), bamboo::GROVE);
    parts.push(build(bamboo::grove(), Some(0.)));
    parts.push(build(modern::lioness(), None));
    parts.push(build(mangroves::model(), Some(0.)));
    parts.push(build(desert::camel(false), None));
    parts.push(build(desert::camel(true), None));
    assert_eq!(parts.len(), bears::CLAWING);
    parts.push(build(modern::clawing_bear(modern::Animal::Grizzly), None));
    assert_eq!(parts.len(), boughs::DRAPED);
    parts.push(build(modern::draped_leopard(), None));
    let mut land_marks = Vec::with_capacity(drinking::BASE);
    for (kind, model) in parts.iter_mut().enumerate() {
        let size = if matches!(kind, bamboo::GROVE | mangroves::INDEX) {
            Size::Plant
        } else {
            let (lo, hi) = model
                .iter()
                .filter_map(|p| meshes.get(&p.mesh)?.attribute(Mesh::ATTRIBUTE_POSITION))
                .filter_map(|a| a.as_float3())
                .flatten()
                .fold((Vec3::MAX, Vec3::MIN), |(lo, hi), &v| {
                    (lo.min(v.into()), hi.max(v.into()))
                });
            let extent = hi - lo;
            if kind < drinking::BASE {
                land_marks.push(sightings::model_look(kind, extent, colours[kind]));
            }
            Size::Body(extent.max_element().max(0.))
        };
        for p in model {
            p.size = size;
        }
    }
    commands.insert_resource(Models { parts, land_marks });
}

// The browser is modelled at half size. Use the same multiplier for its
// mesh, jaw pivot, feeding reach, terrain samples and trunk clearance.
const SAUROPOD_SCALE: f32 = 2.;
/// Shrub tiles surveyed for encounters in one frame, nearest first.
const SURVEYS_PER_FRAME: usize = 2;
const MUZZLE: f32 = 4.48;

fn footprint(kind: usize) -> (f32, f32, f32, f64) {
    if kind >= modern::BASE {
        modern::footprint(modern::ALL[kind - modern::BASE])
    } else if kind >= cenozoic::BASE {
        cenozoic::footprint(cenozoic::ALL[kind - cenozoic::BASE])
    } else {
        early::footprint(kind)
    }
}

// Distance from a trunk to the entire animal, including the tail and muzzle.
fn clearance(at: DVec2, axis: DVec2, kind: usize, trees: &[(DVec2, f64)]) -> f64 {
    let (tail, nose) = match kind {
        BROWSER => (
            -6. * f64::from(SAUROPOD_SCALE),
            f64::from(MUZZLE * SAUROPOD_SCALE),
        ),
        SLEEPER => (-3.9, 2.25),
        BONES => (-1.8, 2.05),
        HORNED => (-3.7, 3.4),
        PLATED => (-4.8, 3.1),
        _ => {
            let (a, b, _, _) = footprint(kind);
            (a as f64, b as f64)
        }
    };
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

fn populate(
    mut commands: Commands,
    view: Option<Res<PlantView>>,
    tiles: Option<Res<PlantTiles>>,
    models: Res<Models>,
    settlements: Option<Res<crate::settlement::SettlementTiles>>,
    surveyed: Query<(), With<Surveyed>>,
    (colonies, mut sightings): (Res<colonies::Colonies>, ResMut<sightings::Sightings>),
) {
    let (Some(view), Some(tiles)) = (view, tiles) else {
        return;
    };
    if !timefly_core::fauna::has_land_fauna(view.grid.spec.snapshot)
        || !tiles
            .grid()
            .is_some_and(|g| std::sync::Arc::ptr_eq(g, &view.grid))
    {
        return;
    }
    // Survey the nearest new tiles first, a few per frame: a dive or a date
    // change shows dozens at once, and each survey samples the ground
    // thousands of times.
    let mut waiting: Vec<_> = tiles
        .placed()
        .filter(|t| t.shown && t.key.class == SizeClass::Shrub && !surveyed.contains(t.entity))
        .collect();
    waiting.sort_unstable_by(|a, b| a.distance_m.total_cmp(&b.distance_m));
    let survey_shores = timefly_core::fauna::survey_shores(view.grid.spec.snapshot);
    let mut budget = SURVEYS_PER_FRAME;
    for tile in waiting {
        if budget == 0 {
            break;
        }
        // A shrub tile fits within one tree tile. Wait for its actual trunks
        // and keep the whole encounter inside the shrub tile with a buffer.
        let centre = tile.key.centre();
        let half = class_tile_m(SizeClass::Shrub) * 0.5;
        let Some(forest) = tiles.placed().find(|t| {
            t.key.class == SizeClass::Tree
                && (t.key.centre() - centre).abs().max_element()
                    < class_tile_m(SizeClass::Tree) * 0.5
        }) else {
            continue;
        };
        let age = view.grid.spec.snapshot.0;
        let recent = age <= 50e6;
        // Like the plants, wait while a settlement tile that reaches this one
        // is not placed: an answer of "none" now would let an animal stand in
        // a village for good.
        let field = match settlements
            .as_ref()
            .filter(|_| recent)
            .map(|s| s.field_for(tile.key.rect(), &view.grid))
        {
            None => None,
            Some(Some(field)) => field,
            Some(None) => continue,
        };
        commands.entity(tile.entity).insert(Surveyed);
        budget -= 1;
        let trees: Vec<_> = forest
            .plants
            .iter()
            .filter(|t| (t.local_m.xz() - centre).abs().max_element() <= half)
            .map(|t| {
                use timefly_core::vegetation::kinds::{PlantKind, plant_variant};
                let radius = if t.kind == PlantKind::Baobab {
                    crate::plants::obstacles::trunk_shares(t.kind, plant_variant(t.seed))
                        .unwrap()
                        .0
                        * 1.27
                } else {
                    0.06
                };
                (t.local_m.xz(), f64::from(t.height_m * radius))
            })
            .collect();
        let cleared = |x, z| field.as_ref().is_some_and(|f| f.cleared(x, z));
        let habitat = herds::Habitat {
            view: &view,
            centre,
            forest: &forest.plants,
            trees: &trees,
            cleared: &cleared,
        };
        let companions = |commands: &mut Commands, kind, at, yaw, seed| {
            for (model, pos, heading, size, id) in habitat.members(kind, at, yaw, seed) {
                spawn(
                    commands,
                    &models,
                    tile.entity,
                    model,
                    pos,
                    heading,
                    size,
                    id,
                );
            }
        };
        let grove = |commands: &mut Commands, at, yaw, seed| {
            let clumps = habitat.bamboo(at, yaw, seed);
            for &(pos, angle, size) in &clumps {
                spawn(
                    commands,
                    &models,
                    tile.entity,
                    bamboo::GROVE,
                    pos,
                    angle,
                    size,
                    seed,
                );
            }
            !clumps.is_empty()
        };
        let marked = sightings.in_tile(&habitat);
        if marked.is_some() || survey_shores {
            let seed = (tile.key.ix as u32).wrapping_mul(0x9e3779b9)
                ^ (tile.key.iz as u32).wrapping_mul(0x85ebca6b);
            // A penguin colony's tile always has its groups.
            if let Some(spot) = colonies.in_tile(centre, half)
                && !cleared(spot.x, spot.z)
            {
                let kind = modern::BASE + modern::Animal::Penguin as usize;
                let top = modern::shore_top_m(modern::Animal::Penguin);
                for (i, &(dx, dz)) in colonies::GROUPS.iter().enumerate() {
                    let at = if i == 0 {
                        Some(spot)
                    } else {
                        let (x, z) = (spot.x + dx, spot.z + dz);
                        timefly_core::fauna::colonies::colony_ground(
                            &view.grid,
                            &view.settings,
                            x,
                            z,
                            top,
                        )
                        .map(|h| DVec3::new(x, f64::from(h), z))
                    };
                    let Some(at) = at.filter(|p| (p.xz() - centre).abs().max_element() < half)
                    else {
                        continue;
                    };
                    let id = seed.wrapping_add(i as u32 * 7919);
                    let yaw = (id % 628) as f32 * 0.01;
                    spawn(&mut commands, &models, tile.entity, kind, at, yaw, 1., id);
                    companions(&mut commands, kind, at, yaw, id);
                }
                continue;
            }
            // A rare animal marked from the air is always waiting at its spot.
            if let Some(s) = marked {
                use timefly_core::fauna::sightings::Sight;
                match s.sight {
                    Sight::Land(creature) => {
                        let kind = model_index(creature);
                        if creature == Creature::Living(modern::Animal::Panda) {
                            grove(&mut commands, s.at, s.yaw, seed);
                        }
                        spawn(
                            &mut commands,
                            &models,
                            tile.entity,
                            kind,
                            s.at,
                            s.yaw,
                            animal_scale(kind),
                            seed,
                        );
                        companions(&mut commands, kind, s.at, s.yaw, seed);
                    }
                    Sight::Shore(animal) => {
                        let kind = modern::BASE + animal as usize;
                        spawn(
                            &mut commands,
                            &models,
                            tile.entity,
                            kind,
                            s.at,
                            s.yaw,
                            1.,
                            seed,
                        );
                        companions(&mut commands, kind, s.at, s.yaw, seed);
                    }
                    Sight::Caravan(camel) => {
                        let id = herds::mix(seed);
                        for (model, at, yaw, size) in
                            desert::caravan_at(&habitat, s.at.xz(), id, camel)
                        {
                            spawn(
                                &mut commands,
                                &models,
                                tile.entity,
                                model,
                                at,
                                yaw,
                                size,
                                seed.wrapping_add(yaw.to_bits()),
                            );
                        }
                    }
                    Sight::Scorpion => {}
                }
                continue;
            }
            if age <= 21000. {
                for (model, at, yaw, size) in desert::caravan(&habitat, seed) {
                    spawn(
                        &mut commands,
                        &models,
                        tile.entity,
                        model,
                        at,
                        yaw,
                        size,
                        seed.wrapping_add(yaw.to_bits()),
                    );
                }
                for (at, yaw, size) in mangroves::sites(&habitat, seed) {
                    spawn(
                        &mut commands,
                        &models,
                        tile.entity,
                        mangroves::INDEX,
                        at,
                        yaw,
                        size,
                        seed,
                    );
                }
            }
            if let Some((s, at, yaw)) = fauna::special(&habitat, seed) {
                spawn(
                    &mut commands,
                    &models,
                    tile.entity,
                    modern::BASE + s as usize,
                    at,
                    yaw,
                    1.,
                    seed,
                );
                continue;
            }
            if let Some((kind, at, yaw)) = modern::shore(&view, centre, seed)
                && !cleared(at.x, at.z)
            {
                spawn(&mut commands, &models, tile.entity, kind, at, yaw, 1., seed);
                companions(&mut commands, kind, at, yaw, seed);
                continue;
            }
        }
        let ancient = age >= 250e6;
        let mut candidates: Vec<_> = tile
            .plants
            .iter()
            .filter(|p| recent || ancient || (1.15..=3.5).contains(&p.height_m))
            .collect();
        candidates.sort_unstable_by_key(|p| p.seed.wrapping_mul(2654435761));
        let Some(first) = candidates
            .iter()
            .find(|p| p.height_m <= 2.2)
            .or_else(|| candidates.first())
            .copied()
            .or_else(|| {
                (age <= 21000.)
                    .then(|| {
                        forest
                            .plants
                            .iter()
                            .find(|p| (p.local_m.xz() - centre).abs().max_element() < half)
                    })
                    .flatten()
            })
        else {
            continue;
        };
        let (kind, bamboo) = encounter(&view, first);
        if bamboo {
            grove(&mut commands, first.local_m, first.yaw, first.seed);
        }
        let Some(kind) = kind else {
            continue;
        };
        if kind >= modern::BASE {
            let animal = modern::ALL[kind - modern::BASE];
            use modern::Animal::{Elephant, Giraffe, Moose, Zebra};
            if matches!(animal, Elephant | Zebra)
                && first.seed & 256 == 0
                && let Some(site) = drinking::find(&view, animal, centre, &trees, |x, z| {
                    field.as_ref().is_some_and(|f| f.cleared(x, z))
                })
            {
                spawn_parts(
                    &mut commands,
                    tile.entity,
                    &models.parts[site.model],
                    voices::of_kind(site.model),
                    site.at,
                    site.yaw,
                    1.,
                    first.seed,
                    site.angle,
                );
                companions(&mut commands, kind, site.at, site.yaw, first.seed);
                continue;
            }
            if animal == modern::Animal::Leopard
                && let Some((at, yaw)) =
                    boughs::site(&view, &forest.plants, centre, &trees, first.seed)
            {
                spawn(
                    &mut commands,
                    &models,
                    tile.entity,
                    boughs::DRAPED,
                    at,
                    yaw,
                    1.,
                    first.seed,
                );
                continue;
            }
            if let Some(model) = bears::clawing_model(animal)
                && let Some((at, yaw)) =
                    bears::site(animal, &view, &forest.plants, centre, &trees, |x, z| {
                        field.as_ref().is_some_and(|f| f.cleared(x, z))
                    })
            {
                spawn(
                    &mut commands,
                    &models,
                    tile.entity,
                    model,
                    at,
                    yaw,
                    1.,
                    first.seed,
                );
                continue;
            }
            if matches!(animal, Giraffe | Moose) {
                if let Some((at, yaw)) =
                    modern::browse(animal, &view, &forest.plants, centre, &trees, |x, z| {
                        field.as_ref().is_some_and(|f| f.cleared(x, z))
                    })
                {
                    spawn(
                        &mut commands,
                        &models,
                        tile.entity,
                        kind,
                        at,
                        yaw,
                        1.,
                        first.seed,
                    );
                    companions(&mut commands, kind, at, yaw, first.seed);
                    continue;
                }
                // Moose also browse shrubs. Never aim a giraffe at ground cover.
                if animal == Giraffe {
                    continue;
                }
            }
        }
        let scale = animal_scale(kind);
        let Some((p, at, yaw)) = feeding_site(
            &view,
            field.as_deref(),
            centre,
            half,
            kind,
            candidates,
            &trees,
        ) else {
            continue;
        };
        if kind == modern::BASE + modern::Animal::Panda as usize
            && !grove(&mut commands, at, yaw, p.seed)
        {
            continue;
        }
        companions(&mut commands, kind, at, yaw, p.seed);
        let mut herd = vec![(at, scale)];
        if recent && kind < modern::BASE && cenozoic::ALL[kind - cenozoic::BASE].family() {
            let rot = Quat::from_rotation_y(yaw);
            let axis = (rot * Vec3::X).as_dvec3().xz();
            for (z, size) in [(4., 0.58), (-5., 0.91)] {
                let mut pos = at + (rot * Vec3::new(-1.4, 0., z)).as_dvec3();
                let ground =
                    |x: f64, z: f64| f64::from(drawn_ground_m(&view.grid, &view.settings, x, z, 0));
                pos.y = ground(pos.x, pos.z);
                if (pos.xz() - centre).abs().max_element() > half - 9.
                    || clearance(pos.xz(), axis, kind, &trees) < 1.6
                    || near_drawn_water(&view.grid, pos.x, pos.z)
                    || field.as_ref().is_some_and(|f| f.cleared(pos.x, pos.z))
                {
                    continue;
                }
                if [-1.4, 1.2].into_iter().all(|x| {
                    [-0.85, 0.85].into_iter().all(|w| {
                        let v = pos + (rot * Vec3::new(x, 0., w) * size).as_dvec3();
                        (ground(v.x, v.z) - pos.y).abs() < 0.1 * f64::from(size)
                    })
                }) {
                    herd.push((pos, size));
                }
            }
        }
        for (at, scale) in herd {
            spawn(
                &mut commands,
                &models,
                tile.entity,
                kind,
                at,
                yaw,
                scale,
                p.seed,
            );
        }
    }
}

/// The model an encounter anchored at plant `first` shows, if any, and whether a bamboo grove
/// grows beside it: [`timefly_core::fauna::encounter`] decides, and this maps its animal to the
/// model index.
fn encounter(
    view: &PlantView,
    first: &timefly_core::vegetation::place::Plant,
) -> (Option<usize>, bool) {
    use timefly_core::fauna::Site;
    use timefly_core::geo::{geo_to_latlon, render_to_geo};
    use timefly_core::vegetation::continent::at_plant;
    let (lat, lon) = geo_to_latlon(render_to_geo(
        view.grid
            .spec
            .frame()
            .local_to_dir(first.local_m.x, first.local_m.z),
    ));
    let e = timefly_core::fauna::encounter(Site {
        age: view.grid.spec.snapshot,
        continent: at_plant(&view.grid, first),
        lat,
        lon,
        biome: first.biome,
        elevation_m: first.local_m.y,
        seed: first.seed,
    });
    (e.creature.map(model_index), e.bamboo)
}

fn animal_scale(kind: usize) -> f32 {
    if kind == BROWSER { SAUROPOD_SCALE } else { 1. }
}

fn model_index(creature: Creature) -> usize {
    match creature {
        Creature::Ancient(a) => a as usize,
        Creature::Fossil(s) => cenozoic::BASE + s as usize,
        Creature::Living(a) => modern::BASE + a as usize,
    }
}

/// How far ahead of the body's origin the mouth sits (model metres), so a
/// feeding animal stands with its mouth at the plant.
fn muzzle(kind: usize) -> f32 {
    match kind {
        k if (cenozoic::BASE..modern::BASE).contains(&k)
            && cenozoic::ALL[k - cenozoic::BASE] == cenozoic::Species::GroundSloth =>
        {
            1.32
        }
        k if k >= early::LYSTRO => footprint(k).1 + 0.75,
        HORNED => 3.34,
        PLATED => 3.04,
        _ => MUZZLE,
    }
}

/// Ground probes in model metres and the allowed height difference in world metres.
fn stance_bounds(kind: usize) -> (f32, f32, f32, f64) {
    let scale = animal_scale(kind);
    match kind {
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
fn feeding_site<'a>(
    view: &PlantView,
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
    let turns = if matches!(kind, BROWSER | HORNED | PLATED) {
        12
    } else {
        1
    };
    'sites: for p in candidates {
        if matches!(kind, HORNED | PLATED) && p.height_m > 1.65 {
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
            let ground = |v: DVec3| drawn_ground_m(&view.grid, &view.settings, v.x, v.z, 0) as f64;
            let mut at = point(0., 0.);
            at.y = ground(at);
            let (rear, front, width, tolerance) = stance_bounds(kind);
            if field.is_some_and(|f| f.cleared(at.x, at.z))
                || near_drawn_water(&view.grid, at.x, at.z)
                || [rear, front].into_iter().any(|x| {
                    [-width, width]
                        .into_iter()
                        .any(|z| (ground(point(x, z)) - at.y).abs() > tolerance)
                })
                || (matches!(kind, HORNED | PLATED)
                    && ((ground(p.local_m) - at.y).abs() > 0.16
                        || ground(point(if kind == PLATED { -4.8 } else { -3.7 }, 0.))
                            > at.y + 0.64))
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

#[allow(clippy::too_many_arguments)]
fn spawn(
    commands: &mut Commands,
    models: &Models,
    parent: Entity,
    kind: usize,
    at: DVec3,
    yaw: f32,
    scale: f32,
    seed: u32,
) {
    spawn_parts(
        commands,
        parent,
        &models.parts[kind],
        voices::of_kind(kind),
        at,
        yaw,
        scale,
        seed,
        0.,
    );
}
#[allow(clippy::too_many_arguments)]
fn spawn_parts(
    commands: &mut Commands,
    parent: Entity,
    parts: &[Part],
    voice: Option<crate::audio::Voice>,
    at: DVec3,
    yaw: f32,
    scale: f32,
    seed: u32,
    dip: f32,
) {
    let watcher = Attention::new(parts, at, yaw, scale, voice)
        .map(|a| commands.spawn((ChildOf(parent), a)).id());
    let size = parts.first().map_or(Size::Body(0.), |p| p.size);
    let (fade, end) = size.fade(scale);
    let breathes = parts.iter().any(|p| matches!(p.motion, Motion::Breathe));
    for part in parts {
        if matches!(part.motion, Motion::Spit) {
            if let Some(id) = watcher
                && llama::spits(seed)
            {
                commands.spawn((
                    ChildOf(parent),
                    Mesh3d(part.mesh.clone()),
                    MeshMaterial3d(part.paint.clone()),
                    RenderLayers::layer(TERRAIN_LAYER),
                    Visibility::Hidden,
                    NotShadowCaster,
                    llama::Spit::new(id, scale),
                ));
            }
            continue;
        }
        let mut entity = commands.spawn((
            ChildOf(parent),
            Mesh3d(part.mesh.clone()),
            MeshMaterial3d(part.paint.clone()),
            RenderLayers::layer(TERRAIN_LAYER),
            VisibilityRange {
                start_margin: 0.0..0.0,
                end_margin: fade..end,
                use_aabb: false,
            },
            Pose {
                at,
                yaw,
                scale,
                phase: (seed % 631) as f32 * 0.01 + (scale - 1.) * 5.,
                attention: if matches!(
                    part.motion,
                    Motion::Still
                        | Motion::Breathe
                        | Motion::Forelimbs(_)
                        | Motion::Swish(..)
                        | Motion::Claw(..)
                ) {
                    None
                } else {
                    watcher
                },
                motion: match part.motion {
                    Motion::Drink(p, _) => Motion::Drink(p, dip),
                    Motion::Swish(root, _) => Motion::Swish(root, breathes),
                    other => other,
                },
            },
        ));
        if matches!(size, Size::Body(_)) {
            entity.insert(part.body.clone());
        }
        if !size.casts_shadow(scale) {
            entity.insert(NotShadowCaster);
        }
    }
}
/// How much a breathing body stretches up at `clock` (s), as a share of its height.
fn breath(clock: f32, phase: f32) -> f32 {
    0.036 * (clock * 1.45 + phase).sin()
}
fn animate(
    time: Res<Time>,
    origin: Option<Res<RenderOrigin>>,
    animals: Query<&Attention>,
    mut parts: Query<(&Pose, &mut Transform)>,
) {
    let origin = origin.as_deref().copied().unwrap_or_default();
    for (pose, mut transform) in &mut parts {
        let mut t = Transform::from_translation(origin.to_render(pose.at))
            .with_rotation(Quat::from_rotation_y(pose.yaw))
            .with_scale(Vec3::splat(pose.scale));
        let clock = time.elapsed_secs();
        let watch = pose.attention.and_then(|id| animals.get(id).ok());
        let alert = watch.map_or(0., Attention::weight);
        match pose.motion {
            Motion::Spit
            | Motion::Still
            | Motion::Head(..)
            | Motion::Jaw(..)
            | Motion::Ear(..)
            | Motion::Tongue
            | Motion::Blink(_) => {}
            Motion::Wake(eye) => {
                // Retract into the skull without a singular model matrix.
                let open = alert.max(0.01);
                t.scale *= open;
                t.translation += t.rotation * (eye * pose.scale * (1. - open));
            }
            Motion::Claw(shoulder, offset) => {
                let turn = Quat::from_rotation_z(-0.3 * modern::rake(clock, pose.phase, offset));
                t.translation += t.rotation * (shoulder - turn * shoulder) * pose.scale;
                t.rotation *= turn;
            }
            Motion::Forelimbs(pivot) => {
                let turn = Quat::from_rotation_z(-0.115 * (1. + (clock * 0.82 + pose.phase).sin()));
                t.translation += t.rotation * (pivot - turn * pivot) * pose.scale;
                t.rotation *= turn;
            }
            Motion::Breathe => t.scale.y += breath(clock, pose.phase),
            Motion::Swish(root, breathes) => {
                if breathes {
                    t.scale.y += breath(clock, pose.phase);
                }
                let turn = tail::swish(clock, pose.phase, tail::SWISH_RAD);
                t.translation += t.rotation * (t.scale * tail::shift(root, turn));
                t.rotation *= turn;
            }
            Motion::Tusks(root) => {
                // Short juvenile tusks stay seated at the upper jaw.
                if pose.scale < 0.7 {
                    let shrink = Vec3::new(0.29, 0.47, 0.75);
                    t.translation += t.rotation * (root * (Vec3::ONE - shrink) * pose.scale);
                    t.scale *= shrink;
                }
            }
            Motion::Swing(pivot) | Motion::Nod(pivot, _) | Motion::Drink(pivot, _) => {
                let hinge = pivot * pose.scale;
                let turn = match pose.motion {
                    Motion::Drink(_, angle) => {
                        // Pause at the water, lift, then take another sip.
                        let lift = (clock * 1.17 + pose.phase).sin().max(0.).powi(2);
                        Quat::from_rotation_z((angle + 0.24 * lift) * (1. - alert))
                    }
                    Motion::Nod(_, amplitude) => Quat::from_rotation_z(
                        -amplitude * (1. - alert) * (0.5 + 0.5 * (clock * 0.82 + pose.phase).sin()),
                    ),
                    _ => Quat::from_rotation_x(0.16 * (clock * 1.18 + pose.phase).sin()),
                };
                t.translation += t.rotation * (hinge - turn * hinge);
                t.rotation *= turn;
            }
            Motion::Feed(arm) => {
                let reach = modern::feed_reach(modern::feed_cycle(clock, pose.phase));
                let (turn, shift) = modern::feed_pose(arm, reach * (1. - alert));
                t.translation += t.rotation * shift * pose.scale;
                t.rotation *= turn;
            }
            Motion::Munch(pivot, _) => {
                let chew = modern::feed_chew(modern::feed_cycle(clock, pose.phase));
                let hinge = pivot * pose.scale;
                let turn = Quat::from_rotation_z(
                    -0.08 * chew * (1. - alert) * (1. + (clock * 6. + pose.phase).sin()),
                );
                t.translation += t.rotation * (hinge - turn * hinge);
                t.rotation *= turn;
            }
            Motion::Chew(pivot) => {
                let hinge = pivot * pose.scale;
                let turn = Quat::from_rotation_z(
                    -0.11 * (1. - alert) * (1. + (clock * 5. + pose.phase).sin()),
                );
                t.translation += t.rotation * (hinge - turn * hinge);
                t.rotation *= turn;
            }
        }
        if let Some(a) = watch {
            a.apply(pose, &mut t, origin.to_render(pose.at));
        }
        transform.set_if_neq(t);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::deep_time::YearsBp;
    #[test]
    fn low_grazers_follow_their_snapshots() {
        let encounter = |seed, years: f64, north_america| {
            timefly_core::fauna::ancient::encounter(seed, YearsBp(years), north_america)
                .map(|a| a as usize)
        };
        for (age, kind) in [
            (66., Some(HORNED)),
            (100., None),
            (150., Some(PLATED)),
            (200., None),
        ] {
            assert_eq!(encounter(4, age * 1e6, true), kind);
            let browser = (age < 195.).then_some(BROWSER);
            assert_eq!(encounter(0, age * 1e6, true), browser);
        }
        // Horned grazers stay in North America; plated ones roam wider.
        assert_eq!(encounter(4, 66e6, false), None);
        assert_eq!(encounter(4, 150e6, false), Some(PLATED));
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
    fn painted_geometry() {
        for (Painted(mesh, colour, _), _) in browser()
            .into_iter()
            .chain(sleeper())
            .chain([(bones(), Motion::Still)])
        {
            assert!(mesh.count_vertices() > 0);
            assert!(crate::ships::shade_floor_emissive(colour).red > 0.);
        }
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
                assert_eq!(tails.len(), 1, "{name}");
            }
            if STILL.contains(&name.as_str()) {
                assert!(tails.is_empty(), "{name}");
            }
            for (mesh, root) in tails {
                let p = mesh
                    .attribute(Mesh::ATTRIBUTE_POSITION)
                    .and_then(|a| a.as_float3())
                    .expect("positions");
                let top = p.iter().map(|q| q[1]).fold(f32::MIN, f32::max);
                assert!((top - root.y).abs() < 0.1, "{name}: root {root}, top {top}");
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
