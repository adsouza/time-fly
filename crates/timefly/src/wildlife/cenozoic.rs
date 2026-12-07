//! Representative fossil assemblages for the existing stops. Continent follows
//! the crust. Coordinates subdivide it into broad ranges, not fossil localities.
use super::*;
use Species::*;
use timefly_core::vegetation::continent::Continent;
use timefly_core::worldgen::biome::BiomeClass;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Species {
    Gastornis,
    Megacerops,
    Daeodon,
    Moropus,
    Deinotherium,
    GroundSloth,
    TerrorBird,
    EarlyMammoth,
    SteppeMammoth,
    StraightTusk,
    GiantDeer,
    Woolly,
    Rhino,
    CaveLion,
    Diprotodon,
    Kangaroo,
    Smilodon,
    Glyptodont,
    Aurochs,
    Bison,
    Mastodon,
    Columbian,
    CaveBear,
    Buffalo,
    MarsupialLion,
    MammothBones,
    HornedBones,
    BirdBones,
    CatBones,
}
pub(super) const ALL: &[Species] = &[
    Gastornis,
    Megacerops,
    Daeodon,
    Moropus,
    Deinotherium,
    GroundSloth,
    TerrorBird,
    EarlyMammoth,
    SteppeMammoth,
    StraightTusk,
    GiantDeer,
    Woolly,
    Rhino,
    CaveLion,
    Diprotodon,
    Kangaroo,
    Smilodon,
    Glyptodont,
    Aurochs,
    Bison,
    Mastodon,
    Columbian,
    CaveBear,
    Buffalo,
    MarsupialLion,
    MammothBones,
    HornedBones,
    BirdBones,
    CatBones,
];
pub(super) const BASE: usize = early::SAIL + 1;

pub(super) fn choose(
    age: f64,
    continent: Continent,
    lat: f64,
    lon: f64,
    biome: BiomeClass,
    seed: u32,
) -> Option<Species> {
    use BiomeClass::*;
    use Continent::*;
    if matches!(biome, IceCap | HotDesert | Alpine) || seed % 10 >= 4 {
        return None;
    }
    let cold = matches!(biome, Tundra | ColdDesert | Boreal | Steppe);
    let west = lon < 45.;
    let north = lat >= 9.;
    let ka = age / 1000.;
    // Wrangel straddles the antimeridian. Water and ice are filtered separately.
    let wrangel = (70.75..=71.65).contains(&lat) && (lon >= 178.5 || lon <= -177.3);
    // Plains bison until the slaughter of the 1870s, then only Yellowstone's herd.
    let plains = (30.0..=55.).contains(&lat) && (-110.0..=-90.).contains(&lon);
    let yellowstone = (44.1..=45.1).contains(&lat) && (-111.2..=-109.8).contains(&lon);
    let choices: &[Species] = match continent {
        _ if wrangel && (4.0..=10.).contains(&ka) => &[Woolly],
        Americas
            if ka <= 10.
                && matches!(biome, Steppe | MonsoonSavanna | TemperateBroadleaf)
                && (plains && age >= 140. || yellowstone) =>
        {
            &[Bison]
        }
        Americas | Eurasia
            if age == 50e6
                && (continent == Americas && north
                    || continent == Eurasia && west && lat >= 35.) =>
        {
            &[Gastornis]
        }
        Americas if age == 35e6 && north => &[Megacerops],
        Americas if age == 20e6 && north => &[Daeodon, Moropus],
        Africa if age == 5e6 && lat < 10. => &[EarlyMammoth, Deinotherium],
        Africa | Eurasia if (5e6..=10e6).contains(&age) && lat < 56. => &[Deinotherium],
        Americas if (3e6..=5e6).contains(&age) && !north => &[GroundSloth, TerrorBird],
        Americas if (3e6..=5e6).contains(&age) && lat < 35. => &[TerrorBird, GroundSloth],

        Eurasia if (500.0..=1000.).contains(&ka) && lat >= 35. && cold => &[SteppeMammoth],
        Eurasia if (100.0..=500.).contains(&ka) && west && lat >= 36. && !cold => {
            &[StraightTusk, GiantDeer]
        }
        Eurasia if (50.0..=100.).contains(&ka) && west && lat >= 38. && !cold => {
            &[CaveBear, GiantDeer, CaveLion, Aurochs]
        }
        Eurasia if (21.0..=100.).contains(&ka) && lat >= 38. && cold => {
            &[Woolly, Rhino, CaveLion, Woolly]
        }
        Eurasia if ka == 10. && lat >= 68. && lon > 80. => &[Woolly],
        Eurasia if ka == 10. && lat >= 42. && (35.0..=95.).contains(&lon) => &[GiantDeer, Aurochs],
        Eurasia if (5.0..=21.).contains(&ka) && west && (38.0..=61.).contains(&lat) => {
            &[Aurochs, Bison]
        }
        Americas if (21.0..=100.).contains(&ka) && lat >= 57. && cold => &[Woolly, CaveLion],
        Americas if (21.0..=1000.).contains(&ka) && !north => &[GroundSloth, Glyptodont, Smilodon],
        Americas if (21.0..=1000.).contains(&ka) && lat < 57. => {
            &[Columbian, Mastodon, GroundSloth, Smilodon]
        }
        Australia if (50.0..=500.).contains(&ka) && lat < -11. => {
            &[Diprotodon, Kangaroo, MarsupialLion]
        }
        Africa if (21.0..=100.).contains(&ka) => &[Buffalo],
        _ => return None,
    };
    let animal = choices[(seed as usize / 10) % choices.len()];
    if matches!(animal, CaveLion | Smilodon | MarsupialLion | CaveBear)
        && !modern::sparse_roll(seed)
    {
        return None;
    }
    if !(seed / 100).is_multiple_of(9) {
        return Some(animal);
    }
    Some(match animal {
        Woolly | SteppeMammoth | Columbian | EarlyMammoth | Mastodon => MammothBones,
        Gastornis | TerrorBird => BirdBones,
        Buffalo | Aurochs | Bison => HornedBones,
        Smilodon => CatBones,
        _ => animal,
    })
}

impl Species {
    pub(super) fn family(self) -> bool {
        matches!(
            self,
            Woolly
                | SteppeMammoth
                | Columbian
                | EarlyMammoth
                | Mastodon
                | StraightTusk
                | Deinotherium
        )
    }
    pub(super) fn footprint(self) -> (f32, f32, f32, f64) {
        match self {
            MammothBones => (-1.9, 4.25, 1.35, 0.08),
            HornedBones | BirdBones | CatBones => (-1.9, 2.3, 1.1, 0.075),
            GroundSloth => (-2.3, 1.55, 0.9, 0.14),
            Gastornis | TerrorBird | Kangaroo => (-1.85, 1.4, 0.55, 0.09),
            Smilodon | CaveLion | MarsupialLion => (-2.1, 1.62, 0.84, 0.09),
            s if s.family() => (-2.55, 4.8, 1.3, 0.16),
            _ => (-2.3, 2.85, 1.25, 0.13),
        }
    }
}

type Model = Vec<(Painted, Motion)>;
const IVORY: [u8; 3] = [226, 210, 168];
const DARK: [u8; 3] = [45, 34, 30];
pub(super) fn curve(b: &mut Builder, points: &[Vec3], radius: f32, end: f32) {
    let step = (end - radius) / (points.len() - 1) as f32;
    for (i, p) in points.windows(2).enumerate() {
        taper(
            b,
            p[0],
            p[1],
            radius + i as f32 * step,
            radius + (i + 1) as f32 * step,
        );
    }
}
fn tusks(b: &mut Builder, s: Species, root: Vec3) {
    for side in [-1., 1.] {
        let p = |x, y, z: f32| root + Vec3::new(x, y, z * side);
        let path = match s {
            Deinotherium => vec![
                p(0., 0., 0.24),
                p(0.05, -0.47, 0.31),
                p(-0.22, -0.81, 0.36),
                p(-0.61, -0.97, 0.38),
            ],
            StraightTusk => vec![p(0., 0., 0.34), p(1.2, -0.58, 0.58), p(2.58, -0.85, 0.83)],
            Mastodon => vec![
                p(0., 0., 0.32),
                p(0.73, -0.38, 0.5),
                p(1.36, -0.25, 0.57),
                p(1.78, 0.11, 0.55),
            ],
            _ => vec![
                p(0., 0., 0.35),
                p(0.55, -0.51, 0.68),
                p(1.21, -0.72, 0.92),
                p(1.92, -0.61, 0.96),
                p(2.39, -0.15, 0.69),
                p(2.57, 0.54, 0.31),
            ],
        };
        curve(b, &path, 0.157, 0.012);
    }
}
fn legs(b: &mut Builder, x: f32, h: f32, w: f32, r: f32) {
    for side in [-1., 1.] {
        let a = Vec3::new(x, h, w * side);
        let k = Vec3::new(x - x.signum() * 0.17, h * 0.49, w * side);
        let f = Vec3::new(x + 0.12 * side, 0.13, w * side);
        let shoulder = (h * 0.46).min(w * 0.82);
        oval(
            b,
            a - Vec3::Y * 0.11,
            Vec3::new(1.78 * r, shoulder, 1.25 * r),
        );
        taper(b, a, k, r * 1.27, r * 0.81);
        taper(b, k, f, r * 0.84, r * 0.67);
        oval(b, f, Vec3::new(r, (r + 0.055).min(0.26), r * 0.84));
    }
}
fn elephant(s: Species) -> Model {
    let (mut hide, mut dark, mut ivory, mut trunk) = (
        Builder::default(),
        Builder::default(),
        Builder::default(),
        Builder::default(),
    );
    let mut skull = Builder::default();
    let shaggy = matches!(s, Woolly | Mastodon);
    let h = match s {
        SteppeMammoth | StraightTusk | Deinotherium => 2.68,
        Mastodon | EarlyMammoth => 1.91,
        _ => 2.27,
    };
    oval(
        &mut hide,
        Vec3::new(-0.23, h, 0.),
        Vec3::new(1.95, 1.26, 1.09),
    );
    oval(
        &mut hide,
        Vec3::new(0.61, h + 0.42, 0.),
        Vec3::new(0.96, 1.17, 0.97),
    );
    oval(
        &mut skull,
        Vec3::new(1.56, h + 0.42, 0.),
        Vec3::new(0.82, 0.98, 0.78),
    );
    for x in [-1.24, 0.98] {
        legs(&mut hide, x, h, 0.63, 0.43);
    }
    curve(
        &mut hide,
        &[
            Vec3::new(-1.94, h, 0.),
            Vec3::new(-2.26, h - 0.48, 0.),
            Vec3::new(-2.22, h - 1.34, 0.),
        ],
        0.084,
        0.042,
    );
    for side in [-1., 1.] {
        oval(
            &mut dark,
            Vec3::new(2.12, h + 0.48, 0.56 * side),
            Vec3::splat(0.078),
        );
        oval(
            &mut skull,
            Vec3::new(1.24, h + 0.43, 0.74 * side),
            Vec3::new(0.48, if shaggy { 0.54 } else { 0.81 }, 0.21),
        );
        if shaggy {
            for i in 0..14 {
                let x = i as f32 * 0.19 - 1.48;
                taper(
                    &mut hide,
                    Vec3::new(x, h - 0.4, side * 0.72),
                    Vec3::new(x - 0.12, h - 1.23 - 0.08 * (i % 3) as f32, side * 0.72),
                    0.26,
                    0.085,
                );
            }
        }
    }
    let socket = Vec3::new(2.01, h - 0.07, 0.);
    tusks(&mut ivory, s, socket);
    let pivot = Vec3::new(2.08, h + 0.43, 0.);
    curve(
        &mut trunk,
        &[
            pivot,
            Vec3::new(2.46, h - 0.04, 0.),
            Vec3::new(2.58, h * 0.5, 0.),
            Vec3::new(2.59, 0.43, 0.),
            Vec3::new(2.87, 0.27, 0.),
            Vec3::new(3.09, 0.47, 0.),
        ],
        0.31,
        0.083,
    );
    let colour = match s {
        Woolly => [126, 74, 45],
        Mastodon => [87, 58, 43],
        SteppeMammoth => [145, 113, 88],
        Columbian => [153, 130, 109],
        Deinotherium => [107, 120, 112],
        _ => [128, 122, 115],
    };
    let look = Motion::Head(Vec3::new(1.27, h + 0.42, 0.), Style::Elephant);
    vec![
        (painted(skull, colour), look),
        (painted(hide, colour), Motion::Still),
        (painted(dark, DARK), look),
        (painted(ivory, IVORY), Motion::Tusks(socket)),
        (painted(trunk, colour), Motion::Swing(pivot)),
    ]
}

fn upright(s: Species) -> Model {
    let (mut body, mut head, mut trim, mut limbs) = (
        Builder::default(),
        Builder::default(),
        Builder::default(),
        Builder::default(),
    );
    let bird = matches!(s, Gastornis | TerrorBird);
    let tall = s == GroundSloth;
    let h = if tall {
        1.73
    } else if s == TerrorBird {
        1.37
    } else {
        1.16
    };
    let w = if tall { 0.79 } else { 0.41 };
    oval(
        &mut body,
        Vec3::new(-0.18, h, 0.),
        Vec3::new(w + 0.28, h * 0.62, w),
    );
    let pivot = Vec3::new(0.18, h + 0.27, 0.);
    let skull = Vec3::new(0.65, h * 1.68, 0.);
    taper(&mut head, pivot, skull, w * 0.76, w * 0.49);
    oval(&mut head, skull, Vec3::new(w * 0.67, w * 0.64, w * 0.59));
    if bird {
        let beak = skull + Vec3::X * 0.17;
        taper(
            &mut trim,
            beak,
            beak + Vec3::new(0.42, -0.03, 0.),
            0.194,
            0.095,
        );
        taper(
            &mut trim,
            beak + Vec3::new(0.4, 0., 0.),
            beak + Vec3::new(0.42, -0.22, 0.),
            0.103,
            0.008,
        );
    } else {
        let snout = skull + Vec3::new(w * 0.62, -0.085, 0.);
        oval(&mut head, snout, Vec3::new(0.27, 0.16, 0.16));
        oval(&mut trim, snout + Vec3::X * 0.22, Vec3::splat(0.084));
        curve(
            &mut body,
            &[
                Vec3::new(-0.43, h, 0.),
                Vec3::new(-1., 0.51, 0.),
                Vec3::new(if tall { -2.15 } else { -1.82 }, 0.07, 0.),
            ],
            w * 0.63,
            0.056,
        );
    }
    for side in [-1., 1.] {
        let at = |x, y, z: f32| Vec3::new(x, y, z * side);
        oval(
            &mut trim,
            skull + at(0.116, 0.069, w * 0.53),
            Vec3::splat(0.05),
        );
        let foot = at(-0.2, 0.086, w * 0.74);
        let knee = at(if tall { 0.23 } else { -0.46 }, h * 0.43, w * 0.72);
        let r = if tall { 0.31 } else { 0.089 };
        oval(
            &mut body,
            at(-0.16, h * 0.77, w * 0.64),
            Vec3::new(w * 0.85, h * 0.49, w * 0.55),
        );
        taper(&mut body, at(-0.02, h, w * 0.65), knee, r * 1.53, r);
        taper(&mut body, knee, foot, r, r * 0.79);
        oval(&mut body, foot + Vec3::X * 0.17, Vec3::new(0.37, 0.135, r));
        if bird {
            oval(&mut body, at(-0.21, h, 0.36), Vec3::new(0.39, 0.31, 0.13));
            for z in [-0.12, 0., 0.12] {
                taper(&mut body, foot, foot + at(0.57, -0.072, z), 0.05, 0.009);
            }
        } else if tall {
            curve(
                &mut limbs,
                &[
                    at(0.14, 2.21, 0.54),
                    at(0.61, 1.94, 0.7),
                    at(1.17, 2.72, 0.58),
                ],
                0.234,
                0.144,
            );
            for z in [0.48, 0.59, 0.7] {
                taper(
                    &mut limbs,
                    at(1.17, 2.72, z),
                    at(1.34, 2.98, z),
                    0.069,
                    0.007,
                );
            }
        } else {
            taper(
                &mut head,
                skull + at(0., 0.1, 0.11),
                skull + at(-0.12, 0.39, 0.18),
                0.08,
                0.025,
            );
            curve(
                &mut limbs,
                &[
                    at(0.16, 1.51, 0.24),
                    at(0.24, 1.19, 0.26),
                    at(0.56, 1.02, 0.2),
                ],
                0.082,
                0.039,
            );
        }
    }
    let coat = match s {
        Gastornis => [79, 72, 64],
        TerrorBird => [112, 78, 57],
        Kangaroo => [177, 112, 69],
        _ => [118, 91, 63],
    };
    let nod = Motion::Nod(pivot, if bird { 0.86 } else { 0.18 });
    let mut parts = vec![
        (painted(body, coat), Motion::Still),
        (painted(head, coat), nod),
        (painted(trim, if bird { [203, 140, 46] } else { DARK }), nod),
    ];
    if !bird {
        parts.push((painted(limbs, coat), Motion::Forelimbs(pivot)));
    }
    parts
}

fn sleeper(s: Species) -> Model {
    let (mut fur, mut dark, mut teeth) =
        (Builder::default(), Builder::default(), Builder::default());
    let bear = s == CaveBear;
    let h = if bear { 0.79 } else { 0.51 };
    let r = h * 0.93;
    oval(&mut fur, Vec3::new(-0.21, h, 0.), Vec3::new(1.27, h, r));
    oval(
        &mut fur,
        Vec3::new(0.68, h, 0.),
        Vec3::new(0.59, h * 1.1, r),
    );
    if s == MarsupialLion {
        for x in [-0.94, -0.69, -0.44, -0.19, 0.06] {
            oval(
                &mut dark,
                Vec3::new(x, h + 0.15, 0.),
                Vec3::new(0.059, 0.37, 0.44),
            );
        }
    }
    let stripes = dark;
    let mut eyes = Builder::default();
    let mut dark = Builder::default();
    let mut skull = Builder::default();
    let face = Vec3::new(1.04, h * 0.92, 0.);
    oval(&mut skull, face, Vec3::new(0.4, 0.381, 0.39));
    oval(
        &mut skull,
        face + Vec3::new(0.27, -0.1, 0.),
        Vec3::new(0.23, 0.17, 0.28),
    );
    oval(
        &mut dark,
        face + Vec3::new(0.47, -0.053, 0.),
        Vec3::new(0.082, 0.063, 0.114),
    );
    for side in [-1., 1.] {
        let at = |x, y, z: f32| Vec3::new(x, y, z * side);
        oval(
            &mut skull,
            face + at(-0.135, 0.29, 0.23),
            Vec3::new(0.115, 0.145, 0.102),
        );
        oval(&mut eyes, face + at(0.21, 0.06, 0.319), Vec3::splat(0.052));
        dark.prism(
            face + at(0.15, 0.068, 0.355),
            face + at(0.29, 0.035, 0.265),
            0.02,
        );
        oval(
            &mut fur,
            at(-0.66, h * 0.68, r * 0.76),
            Vec3::new(0.566, h * 0.68, 0.266),
        );
        oval(&mut fur, at(0.84, 0.154, 0.34), Vec3::new(0.72, 0.18, 0.18));
        if s == Smilodon {
            taper(
                &mut teeth,
                face + at(0.33, -0.081, 0.24),
                face + at(0.27, -0.389, 0.221),
                0.06,
                0.009,
            );
        }
    }
    if !bear {
        curve(
            &mut fur,
            &[
                Vec3::new(-1.19, h, 0.),
                Vec3::new(-1.56, 0.18, 0.18),
                Vec3::new(-1.77, 0.08, 0.48),
            ],
            0.1,
            0.046,
        );
    }
    let coat = match s {
        CaveBear => [79, 57, 42],
        MarsupialLion => [148, 126, 87],
        CaveLion => [191, 151, 91],
        _ => [185, 121, 58],
    };
    let look = Motion::Head(face - Vec3::X * 0.19, Style::Sleeper);
    let mut parts = vec![
        (
            painted(eyes, [217, 156, 66]),
            Motion::Wake(face + Vec3::new(0.21, 0.06, 0.)),
        ),
        (painted(skull, coat), look),
        (painted(fur, coat), Motion::Breathe),
        (painted(dark, DARK), look),
    ];
    if s == Smilodon {
        parts.push((painted(teeth, IVORY), look));
    }
    if !stripes.is_empty() {
        parts.push((painted(stripes, DARK), Motion::Breathe));
    }
    parts
}

fn horns(b: &mut Builder, s: Species, root: Vec3) {
    for side in [-1., 1.] {
        let p = |x, y, z: f32| root + Vec3::new(x, y, z * side);
        let span = match s {
            Buffalo => 1.62,
            Aurochs => 0.92,
            _ => 0.59,
        };
        curve(
            b,
            &[
                p(0., 0., 0.19),
                p(-0.08, 0.11, span * 0.67),
                p(0.09, 0.24, span),
                p(0.32, 0.61, span * 0.93),
            ],
            0.118,
            0.018,
        );
    }
}
fn beast(s: Species) -> Model {
    let (mut body, mut head, mut marks, mut trim) = (
        Builder::default(),
        Builder::default(),
        Builder::default(),
        Builder::default(),
    );
    let (h, w, coat) = match s {
        Megacerops => (1.77, 0.88, [128, 112, 97]),
        Daeodon => (1.31, 0.62, [147, 88, 62]),
        Moropus => (1.52, 0.62, [159, 121, 79]),
        Rhino => (1.32, 0.82, [114, 80, 54]),
        GiantDeer => (1.45, 0.48, [140, 88, 43]),
        Diprotodon => (1.18, 0.86, [162, 133, 104]),
        Glyptodont => (0.74, 0.85, [140, 109, 79]),
        Bison => (1.36, 0.65, [81, 57, 38]),
        Buffalo => (1.47, 0.69, [84, 70, 58]),
        Aurochs => (1.33, 0.59, [71, 53, 44]),
        _ => unreachable!(),
    };
    let shell = s == Glyptodont;
    let lean = matches!(s, GiantDeer | Moropus);
    let r = if lean { 0.135 } else { 0.31 * w };
    oval(
        &mut body,
        Vec3::new(-0.16, h, 0.),
        Vec3::new(1.41, w * 1.11, w),
    );
    for x in [-0.91, 0.79] {
        legs(&mut body, x, h, w * 0.61, r);
    }
    if matches!(s, Bison | Daeodon | Rhino | Moropus) {
        oval(
            &mut body,
            Vec3::new(0.61, h + 0.27, 0.),
            Vec3::new(0.73, w * 1.25, w * 1.09),
        );
    }
    if shell {
        for i in -5..=5 {
            for j in -3..=3 {
                let x = i as f32 * 0.23;
                let z = j as f32 * 0.204;
                let q = 1. - (x / 1.41).powi(2) - (z / w).powi(2);
                if q > 0.02 {
                    oval(
                        &mut body,
                        Vec3::new(x - 0.16, h + w * 1.11 * q.sqrt(), z),
                        Vec3::new(0.147, 0.076, 0.127),
                    );
                }
            }
        }
    }
    curve(
        &mut body,
        &[
            Vec3::new(-1.34, h, 0.),
            Vec3::new(-1.65, h * 0.5, 0.),
            Vec3::new(if shell { -2.22 } else { -1.64 }, 0.19, 0.),
        ],
        if shell { 0.21 } else { 0.062 },
        0.041,
    );
    let pivot = Vec3::new(0.78, h, 0.);
    let face = Vec3::new(
        if shell { 1.42 } else { 1.59 },
        if lean {
            h + 0.71
        } else if shell {
            0.46
        } else {
            h - 0.13
        },
        0.,
    );
    taper(&mut head, pivot, face, w * 0.84, w * 0.48);
    let size = if lean || shell { 0.282 } else { 0.421 };
    oval(&mut head, face, Vec3::new(size * 1.14, size * 1.14, size));
    let nose = face
        + Vec3::new(
            if s == Daeodon { 0.81 } else { size * 1.46 },
            -size * 0.55,
            0.,
        );
    taper(&mut head, face, nose, size * 0.92, size * 0.64);
    oval(&mut marks, nose, Vec3::new(0.119, size * 0.55, size * 0.65));
    for side in [-1., 1.] {
        let p = |x, y, z: f32| face + Vec3::new(x, y, z * side);
        oval(
            &mut marks,
            p(size * 0.38, size * 0.16, size * 0.931),
            Vec3::splat(0.054),
        );
        if !shell {
            taper(
                &mut head,
                p(-0.1, size * 0.6, size * 0.53),
                p(-0.25, size * 1.16, size * 1.12),
                0.105,
                0.038,
            );
        }
        match s {
            GiantDeer => {
                let a = p(-0.1, 0.22, 0.1);
                let c = p(-0.56, 1.21, 1.71);
                curve(&mut trim, &[a, p(-0.29, 0.58, 0.53), c], 0.089, 0.038);
                // A broad palm with uneven tines fanning out from its rim.
                let base = p(-0.29, 0.58, 0.53);
                let mut last = base;
                for i in 1..=6 {
                    let t = i as f32 / 6.;
                    let edge = base.lerp(c, t);
                    let rim = edge + Vec3::new(0.15, 0.35 * (t * std::f32::consts::PI).sin(), 0.);
                    let hub = base.lerp(c, 0.48) + Vec3::Y * 0.015;
                    trim.add(&[hub, last, rim], &[[0, 1, 2], [2, 1, 0]]);
                    let reach = 0.23 + 0.14 * (t * 7.).sin().abs();
                    taper(
                        &mut trim,
                        rim,
                        rim + Vec3::new(0.24 - t * 0.3, reach, side * (t - 0.38) * 0.44),
                        0.071,
                        0.009,
                    );
                    last = rim;
                }
                taper(&mut trim, base, p(0.36, 0.78, 0.6), 0.071, 0.01);
            }
            Megacerops => taper(
                &mut trim,
                p(0.42, 0.01, 0.052),
                p(0.54, 0.48, 0.27),
                0.17,
                0.048,
            ),
            Daeodon | Diprotodon => taper(
                &mut trim,
                nose + Vec3::new(0., -0.1, 0.13 * side),
                nose + Vec3::new(0.12, if s == Daeodon { 0.14 } else { -0.24 }, 0.17 * side),
                0.058,
                0.012,
            ),
            Moropus => {
                for z in [-0.087, 0., 0.087] {
                    taper(
                        &mut body,
                        Vec3::new(0.79 + 0.12 * side, 0.18, side * w * 0.61 + z),
                        Vec3::new(1.03 + 0.12 * side, 0.02, side * w * 0.61 + z),
                        0.057,
                        0.012,
                    );
                }
            }
            _ => {}
        }
    }
    if s == Rhino {
        taper(
            &mut trim,
            nose + Vec3::Y * 0.11,
            nose + Vec3::new(0.48, 1.15, 0.),
            0.173,
            0.012,
        );
        taper(
            &mut trim,
            face + Vec3::new(0.26, 0.19, 0.),
            face + Vec3::new(0.29, 0.68, 0.),
            0.142,
            0.012,
        );
    }
    if matches!(s, Bison | Buffalo | Aurochs) {
        horns(&mut trim, s, face + Vec3::Y * 0.24);
    }
    let nod = Motion::Nod(
        pivot,
        if s == GiantDeer {
            1.24
        } else if lean {
            0.73
        } else if shell {
            0.19
        } else {
            0.5
        },
    );
    let mut parts = vec![
        (painted(body, coat), Motion::Still),
        (painted(head, coat), nod),
        (painted(marks, DARK), nod),
    ];
    if !trim.is_empty() {
        parts.push((painted(trim, IVORY), nod));
    }
    parts
}

fn remains(s: Species) -> Model {
    let mut b = Builder::default();
    rib_cage(&mut b);
    let root = Vec3::new(1.29, if s == MammothBones { 0.83 } else { 0.36 }, 0.);
    let size = if s == MammothBones { 0.69 } else { 0.332 };
    oval(&mut b, root, Vec3::splat(size));
    for side in [-1., 1.] {
        let p = |x, y, z: f32| root + Vec3::new(x, y, side * z) * size;
        curve(
            &mut b,
            &[
                p(0.09, 0.51, 0.66),
                p(0.77, 0.75, 0.79),
                p(1.17, 0.06, 0.71),
                p(0.61, -0.38, 0.87),
                p(0., -0.4, 0.68),
            ],
            size * 0.16,
            size * 0.145,
        );
        if s == CatBones {
            taper(&mut b, p(1., 0., 0.46), p(1., -1., 0.47), 0.052, 0.006);
        }
    }
    match s {
        MammothBones => tusks(&mut b, Woolly, root + Vec3::X * 0.32),
        HornedBones => horns(&mut b, Aurochs, root + Vec3::Y * 0.18),
        BirdBones => taper(&mut b, root, root + Vec3::new(0.91, -0.25, 0.), 0.24, 0.022),
        _ => {}
    }
    vec![(painted(b, IVORY), Motion::Still)]
}

pub(super) fn model(s: Species) -> Model {
    match s {
        MammothBones | HornedBones | BirdBones | CatBones => remains(s),
        Gastornis | TerrorBird | GroundSloth | Kangaroo => upright(s),
        Smilodon | CaveLion | CaveBear | MarsupialLion => sleeper(s),
        s if s.family() => elephant(s),
        _ => beast(s),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use BiomeClass::*;
    use Continent::*;
    #[test]
    fn plains_bison_until_the_1870s_then_yellowstone() {
        let bison = |age, lat, lon| {
            (0..400).any(|s| choose(age, Americas, lat, lon, Steppe, s) == Some(Bison))
        };
        assert!(bison(500., 40., -100.));
        assert!(bison(10000., 40., -100.));
        assert!(!bison(97., 40., -100.));
        assert!(bison(0., 44.6, -110.5));
        assert!(!bison(21000., 40., -100.));
    }
    #[test]
    fn geographic_and_temporal_limits() {
        for lon in [-179., 179.5] {
            for age in [5000., 4500.] {
                assert_eq!(choose(age, Eurasia, 71.2, lon, Tundra, 100), Some(Woolly));
            }
            assert_eq!(choose(3000., Eurasia, 71.2, lon, Tundra, 100), None);
        }
        assert_eq!(choose(5000., Eurasia, 69., 170., Tundra, 100), None);
        assert_eq!(
            choose(50_000., Australia, -25., 135., Steppe, 120),
            Some(Diprotodon)
        );
        assert_eq!(choose(21_000., Australia, -25., 135., Steppe, 120), None);
        assert_eq!(
            choose(35e6, Americas, 44., -103., Steppe, 100),
            Some(Megacerops)
        );
        assert_eq!(choose(35e6, Africa, 20., 10., Steppe, 100), None);
        assert_eq!(choose(21_000., Eurasia, 60., 80., IceCap, 100), None);
    }
    #[test]
    fn each_model_is_reachable_and_has_finite_geometry() {
        let mut seen = [false; ALL.len()];
        for age in timefly_core::deep_time::STANDARD_SNAPSHOTS {
            for (c, lat, lon) in [
                (Americas, 40., -98.),
                (Americas, -24., -52.),
                (Eurasia, 49., 12.),
                (Africa, -15., 24.),
                (Australia, -28., 144.),
            ] {
                for biome in [Steppe, TemperateBroadleaf] {
                    for seed in 0..160 {
                        if let Some(s) = choose(age, c, lat, lon, biome, seed) {
                            seen[s as usize] = true;
                        }
                    }
                }
            }
        }
        for (i, &s) in ALL.iter().enumerate() {
            assert_eq!(i, s as usize);
            assert!(seen[i], "{s:?}");
            for (Painted(mesh, _), _) in model(s) {
                let vertices = mesh
                    .attribute(Mesh::ATTRIBUTE_POSITION)
                    .unwrap()
                    .as_float3()
                    .unwrap();
                assert!(
                    !vertices.is_empty() && vertices.iter().flatten().all(|v| v.is_finite()),
                    "{s:?}"
                );
            }
        }
    }
}
