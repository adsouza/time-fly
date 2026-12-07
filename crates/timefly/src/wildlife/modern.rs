//! Representative native ranges for recent snapshots. Boxes subdivide the
//! game's broad biomes. Historical expansions are deliberately approximate.
use super::*;
use Animal::*;
use timefly_core::{vegetation::continent::Continent, worldgen::biome::BiomeClass};
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Animal {
    Dragon,
    Panda,
    Elephant,
    Giraffe,
    Rhino,
    Zebra,
    Moose,
    Roo,
    Tapir,
    Peacock,
    Grizzly,
    Polar,
    Penguin,
    Gorilla,
    Orangutan,
    Walrus,
    Tiger,
    Lion,
    Leopard,
    Tortoise,
    LandIguana,
    MarineIguana,
    Turtle,
    Armadillo,
    Ostrich,
    Llama,
    Dodo,
    Python,
    Boa,
}
pub(super) const ALL: &[Animal] = &[
    Dragon,
    Panda,
    Elephant,
    Giraffe,
    Rhino,
    Zebra,
    Moose,
    Roo,
    Tapir,
    Peacock,
    Grizzly,
    Polar,
    Penguin,
    Gorilla,
    Orangutan,
    Walrus,
    Tiger,
    Lion,
    Leopard,
    Tortoise,
    LandIguana,
    MarineIguana,
    Turtle,
    Armadillo,
    Ostrich,
    Llama,
    Dodo,
    Python,
    Boa,
];
pub(super) const BASE: usize = cenozoic::BASE + cenozoic::ALL.len();
pub(super) fn choose(
    age: f64,
    c: Continent,
    lat: f64,
    lon: f64,
    b: BiomeClass,
    elevation: f64,
    seed: u32,
) -> Option<Animal> {
    use BiomeClass::*;
    use Continent::*;
    if !(0.0..=21000.).contains(&age) || seed % 10 >= 3 {
        return None;
    }
    let within = |a: f64, z: f64, w: f64, e: f64| (a..=z).contains(&lat) && (w..=e).contains(&lon);
    let forest = matches!(
        b,
        TropicalRainforest | TemperateRainforest | TemperateBroadleaf
    );
    let open = matches!(b, MonsoonSavanna | Steppe);
    let india = within(8., 29., 72., 93.);
    let mut choices = Vec::new();
    let mut allow = |s, ok| {
        if ok {
            choices.push(s)
        }
    };
    allow(
        Dragon,
        (open || b == TropicalRainforest) && within(-8.95, -8.3, 119.35, 120.55),
    );
    allow(
        Orangutan,
        b == TropicalRainforest && (within(-3.9, 7., 109., 119.) || within(0.5, 5.8, 95., 100.)),
    );
    match c {
        Africa => {
            let savanna = open && (within(-25., 5., 22., 40.) || within(-23., -16., 14., 22.));
            allow(
                Ostrich,
                open && (within(-34., -15., 14., 34.)
                    || within(-5., 12., 29., 46.)
                    || within(11., 18., -15., 29.)),
            );
            allow(Giraffe, savanna);
            allow(Zebra, savanna);
            allow(Rhino, savanna && (lat < -15. || within(-4., 1., 34., 38.)));
            allow(
                Elephant,
                savanna || b == TropicalRainforest && within(-5., 5., 10., 28.),
            );
            // Barbary lions held the Maghreb into the 1920s.
            allow(
                Lion,
                savanna
                    || age >= 2000. && open && within(6., 16., -16., 37.)
                    || age >= 100. && (open || b == Mediterranean) && within(29., 37., -10., 11.),
            );
            allow(Leopard, (forest || open) && within(-33., 14., -16., 42.));
            allow(
                Gorilla,
                b == TropicalRainforest && (within(-4., 4., 9., 18.) || within(-4., 1., 27., 30.)),
            );
        }
        Eurasia => {
            allow(Panda, forest && within(28., 34.6, 102., 108.5));
            allow(
                Moose,
                matches!(b, Boreal | TemperateBroadleaf)
                    && within(51., 68., 5., 155.)
                    && age <= 10000.,
            );
            allow(Peacock, india && (forest || open));
            // South China tigers were common until the 1950s and Javan and
            // Balinese tigers lasted into the mid-century. Caspian tigers
            // kept to reedbeds and riverine forest on the steppe until about 1970.
            allow(
                Tiger,
                (forest || b == MonsoonSavanna)
                    && (india
                        || within(4., 19., 98., 102.)
                        || within(-6., 6., 95., 106.)
                        || within(42., 50., 130., 139.)
                        || age >= 50. && within(21., 39., 105., 120.)
                        || age >= 60. && within(-9., -6., 105., 115.7))
                    || age >= 60.
                        && matches!(b, Steppe | TemperateBroadleaf)
                        && within(35., 45., 45., 75.),
            );
            // Asiatic lions: Gir today, northern and central India until the
            // 1870s, and Mesopotamia and Persia into the 1920s and 1940s.
            allow(
                Lion,
                (open || forest || b == Mediterranean)
                    && (within(20.4, 21.8, 69.8, 71.5)
                        || age >= 150. && within(20., 30., 68., 82.)
                        || age >= 85. && within(25., 37., 38., 60.)),
            );
            allow(Leopard, (forest || open) && india);
            allow(
                Elephant,
                (forest || b == MonsoonSavanna)
                    && (within(8., 13., 75., 79.)
                        || within(24., 28., 88., 96.)
                        || within(7., 21., 97., 104.)),
            );
        }
        Americas => {
            allow(
                Llama,
                age <= 6000.
                    && matches!(b, Alpine | Steppe | Tundra | MonsoonSavanna)
                    && (2400. ..=4900.).contains(&elevation)
                    && (within(-16., -5., -79., -69.) || within(-26., -14., -73., -64.)),
            );
            allow(
                Armadillo,
                (open || forest)
                    && (within(-33., 9., -72., -36.)
                        || within(8., 26., -106., -77.)
                        || age <= 177. && within(26., 34., -100., -82.)),
            );
            allow(
                Tapir,
                b == TropicalRainforest && within(-23., 16., -91., -46.),
            );
            allow(
                Moose,
                age <= 10000.
                    && matches!(b, Boreal | TemperateBroadleaf)
                    && within(45., 68., -168., -55.),
            );
            allow(
                Grizzly,
                matches!(
                    b,
                    Boreal | TemperateRainforest | TemperateBroadleaf | Tundra | Alpine | Steppe
                ) && (within(49., 69., -168., -113.)
                    || within(43., 49., -116., -109.)
                    || age >= 200. && within(31., 51., -125., -98.)),
            );
        }
        Australia => allow(
            Roo,
            (open || matches!(b, Mediterranean | TemperateBroadleaf))
                && within(-39., -12., 113., 154.),
        ),
        _ => {}
    }
    if (0. ..=1500.).contains(&elevation) && matches!(b, TropicalRainforest | MonsoonSavanna) {
        allow(
            Boa,
            c == Americas
                && (within(-23., 8., -79., -36.)
                    || within(7., 17., -94., -77.)
                    || within(15., 21., -104., -87.)),
        );
        allow(
            Python,
            match c {
                Africa => within(-21., 12., -17., 42.),
                Eurasia => {
                    within(6., 27., 72., 105.)
                        || within(-9., 20., 95., 126.)
                        || within(-9., 0., 130., 151.)
                }
                Australia => within(-21., -10., 122., 147.),
                _ => false,
            },
        );
    }
    let pick = choices
        .get((seed as usize / 10) % choices.len().max(1))
        .copied()?;
    (!pick.sparse() || sparse_roll(seed)).then_some(pick)
}

/// Predators and the biggest animals turn up a third as often as the
/// grazers around them.
pub(super) fn sparse_roll(seed: u32) -> bool {
    (seed / 1000).is_multiple_of(3)
}

impl Animal {
    fn sparse(self) -> bool {
        matches!(
            self,
            Tiger
                | Lion
                | Leopard
                | Grizzly
                | Polar
                | Python
                | Boa
                | Dragon
                | Gorilla
                | Orangutan
                | Panda
                | Rhino
        )
    }
}

fn coastal(age: f64, lat: f64, lon: f64, seed: u32) -> Option<Animal> {
    if age > 21000. || seed % 10 >= 3 {
        return None;
    }
    if lat < -65. {
        return Some(Penguin);
    }
    // Keep the Norwegian mainland, Iceland and Baltic outside the Arctic range.
    if lat >= 74.
        || lat >= 65. && (lon <= -40. || lon >= 45.)
        || lat >= 57. && (-95. ..=-78.).contains(&lon)
    {
        if (lon.abs() > 158. || lat > 71. && (-85. ..=65.).contains(&lon)) && seed & 16 != 0 {
            return Some(Walrus);
        }
        return sparse_roll(seed).then_some(Polar);
    }
    None
}

// Bare coastal tiles have no shrubs. Probe for actual sea water nearby.
pub(super) fn shore(v: &PlantView, centre: DVec2, seed: u32) -> Option<(usize, DVec3, f32)> {
    use timefly_core::{
        geo::{geo_to_latlon, render_to_geo},
        terrain::blended_water,
    };
    let (x, z) = (centre.x, centre.y);
    let (lat, lon) = geo_to_latlon(render_to_geo(v.grid.spec.frame().local_to_dir(x, z)));
    let s = coastal(v.grid.spec.snapshot.0, lat, lon, seed)?;
    let ground = |p: DVec2| drawn_ground_m(&v.grid, &v.settings, p.x, p.y, 0);
    let h = ground(centre);
    if !(0.03..12.).contains(&h) || blended_water(&v.grid, x, z).level_m >= h {
        return None;
    }
    let mut sea = false;
    for i in 0..8 {
        let dir = DVec2::from_angle(i as f64 * std::f64::consts::FRAC_PI_4);
        if (ground(centre + dir * 1.65) - h).abs() > 0.12 {
            return None;
        }
        let p = centre + dir * 160.;
        let w = blended_water(&v.grid, p.x, p.y);
        sea |= w.level_m.abs() < 0.01 && w.thickness_m > 0.1;
    }
    sea.then_some((
        BASE + s as usize,
        DVec3::new(x, h as f64, z),
        (seed % 628) as f32 * 0.01,
    ))
}

pub(super) fn footprint(s: Animal) -> (f32, f32, f32, f64) {
    match s {
        Armadillo => (-0.58, 0.55, 0.21, 0.04),
        Python | Boa => (-0.65, 0.65, 0.65, 0.04),
        Dodo => (-0.52, 0.68, 0.29, 0.06),
        Llama => (-0.79, 0.98, 0.34, 0.082),
        Ostrich => (-0.83, 0.94, 0.49, 0.09),
        Elephant => (-2.5, 3.5, 1.3, 0.16),
        Giraffe => (-1.8, 2.5, 0.7, 0.13),
        Dragon | Peacock | Roo => (-2., 1., 0.45, 0.075),
        Rhino | Moose | Zebra => (-1.85, 2.4, 0.85, 0.12),
        _ => (-1.6, 1.6, 0.65, 0.1),
    }
}

type Model = Vec<(Painted, Motion)>;
const BLACK: [u8; 3] = [32, 26, 24];
const WHITE: [u8; 3] = [238, 229, 205];
const GOLD: [u8; 3] = [231, 157, 44];
use Vec3 as V;
fn blob(b: &mut Builder, p: [f32; 3], r: [f32; 3]) {
    oval(b, p.into(), r.into());
}
fn line(b: &mut Builder, a: [f32; 3], z: [f32; 3], r: f32, t: f32) {
    taper(b, a.into(), z.into(), r, t);
}
fn model_parts(layers: impl IntoIterator<Item = (Builder, [u8; 3])>) -> Model {
    layers
        .into_iter()
        .filter(|(b, _)| !b.is_empty())
        .map(|(b, c)| (painted(b, c), Motion::Breathe))
        .collect()
}
pub(super) fn model(s: Animal) -> Model {
    match s {
        Roo => cenozoic::model(cenozoic::Species::Kangaroo),
        Penguin | Peacock => bird(s),
        Walrus => walrus(),
        Gorilla | Orangutan => ape(s),
        Tortoise | Turtle => fauna::turtle(s == Tortoise),
        LandIguana | MarineIguana => fauna::iguana(s == MarineIguana),
        Armadillo => fauna::armadillo(),
        Ostrich => fauna::ostrich(),
        Llama => llama::model(),
        Dodo => fauna::dodo(),
        Python | Boa => snakes::model(s == Boa),
        Panda => bamboo::panda(),
        _ => quadruped(s, true),
    }
}
fn bird(s: Animal) -> Model {
    let (mut plumage, mut bib, mut accent, mut dark) = (
        Builder::default(),
        Builder::default(),
        Builder::default(),
        Builder::default(),
    );
    let peng = s == Penguin;
    let x = if peng { 0.06 } else { 0.32 };
    blob(
        &mut plumage,
        [0., 0.5, 0.],
        if peng {
            [0.235, 0.505, 0.23]
        } else {
            [0.36, 0.22, 0.21]
        },
    );
    line(&mut plumage, [0.06, 0.54, 0.], [x, 1., 0.], 0.16, 0.088);
    let (mut skull, mut beak, mut eyes) =
        (Builder::default(), Builder::default(), Builder::default());
    blob(&mut skull, [x, 1.04, 0.], [0.148, 0.15, 0.135]);
    line(
        &mut beak,
        [x + 0.1, 1.04, 0.],
        [x + 0.32, 1., 0.],
        0.047,
        0.004,
    );
    for d in [-1., 1.] {
        blob(&mut eyes, [x + 0.088, 1.075, 0.103 * d], [0.019; 3]);
        line(
            &mut dark,
            [0., 0.45, 0.09 * d],
            [0., 0.035, 0.09 * d],
            0.027,
            0.018,
        );
        blob(&mut dark, [0.06, 0.027, 0.09 * d], [0.12, 0.032, 0.055]);
        if peng {
            line(
                &mut plumage,
                [0.01, 0.78, 0.18 * d],
                [-0.12, 0.24, 0.3 * d],
                0.078,
                0.018,
            );
            blob(&mut beak, [0.055, 0.968, 0.119 * d], [0.063, 0.087, 0.025]);
        } else {
            line(
                &mut skull,
                [x, 1.13, 0.],
                [x - 0.07, 1.31, 0.06 * d],
                0.01,
                0.018,
            );
        }
    }
    if peng {
        blob(&mut bib, [0.106, 0.48, 0.], [0.182, 0.422, 0.208]);
        blob(&mut accent, [0.148, 0.843, 0.], [0.079, 0.094, 0.114]);
    } else {
        for i in -12..=12 {
            let a = i as f32 * 0.108;
            let end = V::new(-0.69, 0.44 + 1.35 * a.cos(), 1.35 * a.sin());
            taper(&mut bib, V::new(-0.18, 0.44, 0.), end, 0.027, 0.093);
            oval(&mut accent, end + V::X * 0.049, V::new(0.065, 0.078, 0.074));
            oval(
                &mut plumage,
                end + V::X * 0.098,
                V::new(0.031, 0.052, 0.045),
            );
        }
    }
    let mut parts = model_parts([
        (plumage, if peng { [24, 31, 40] } else { [23, 83, 192] }),
        (bib, if peng { WHITE } else { [24, 126, 86] }),
        (accent, GOLD),
        (dark, BLACK),
    ]);
    parts.extend(head_parts(
        [
            (skull, if peng { [24, 31, 40] } else { [23, 83, 192] }),
            (beak, GOLD),
            (eyes, BLACK),
        ],
        V::new(x, 1., 0.),
        Style::Bird,
    ));
    parts
}
fn walrus() -> Model {
    let (mut hide, mut teeth, mut face, mut eyes) = (
        Builder::default(),
        Builder::default(),
        Builder::default(),
        Builder::default(),
    );
    blob(&mut hide, [-0.23, 0.49, 0.], [1.36, 0.54, 0.65]);
    blob(&mut hide, [0.78, 0.82, 0.], [0.62, 0.68, 0.59]);
    let mut skull = Builder::default();
    blob(&mut skull, [1.09, 1.16, 0.], [0.4, 0.37, 0.43]);
    for d in [-1., 1.] {
        blob(&mut hide, [-1.48, 0.095, d * 0.29], [0.39, 0.095, 0.23]);
        blob(&mut hide, [0.68, 0.11, d * 0.59], [0.49, 0.12, 0.32]);
        blob(&mut face, [1.41, 1.07, d * 0.164], [0.197, 0.197, 0.204]);
        blob(&mut eyes, [1.36, 1.3, d * 0.266], [0.044; 3]);
        line(
            &mut teeth,
            [1.43, 1., d * 0.237],
            [1.57, 0.25, d * 0.31],
            0.078,
            0.014,
        );
        for i in 0..6 {
            let z = d * (0.058 + i as f32 * 0.052);
            line(
                &mut teeth,
                [1.56, 1.12, z],
                [1.67, 0.93, z * 1.2],
                0.009,
                0.002,
            );
        }
    }
    let mut parts = model_parts([(hide, [121, 79, 61])]);
    parts.extend(head_parts(
        [
            (skull, [121, 79, 61]),
            (face, [188, 149, 112]),
            (teeth, WHITE),
            (eyes, BLACK),
        ],
        V::new(0.96, 1.1, 0.),
        Style::Giant,
    ));
    parts
}
fn ape(s: Animal) -> Model {
    let (mut fur, mut skin, mut trim) =
        (Builder::default(), Builder::default(), Builder::default());
    let gor = s == Gorilla;
    blob(&mut fur, [-0.08, 0.76, 0.], [0.46, 0.54, 0.415]);
    blob(&mut fur, [0.12, 1.06, 0.], [0.37, 0.39, 0.55]);
    let (mut skull, mut face, mut eyes) =
        (Builder::default(), Builder::default(), Builder::default());
    blob(&mut skull, [0.32, 1.32, 0.], [0.29, 0.32, 0.28]);
    blob(&mut face, [0.52, 1.32, 0.], [0.146, 0.213, 0.215]);
    blob(&mut face, [0.58, 1.22, 0.], [0.161, 0.115, 0.163]);
    if gor {
        blob(&mut trim, [-0.29, 0.913, 0.], [0.285, 0.357, 0.392]);
    }
    for d in [-1., 1.] {
        if !gor {
            blob(&mut face, [0.49, 1.33, 0.203 * d], [0.1, 0.19, 0.134]);
        }
        blob(&mut eyes, [0.645, 1.382, 0.089 * d], [0.019; 3]);
        line(
            &mut fur,
            [-0.27, 0.73, 0.23 * d],
            [-0.4, 0.09, 0.29 * d],
            0.19,
            0.12,
        );
        line(
            &mut fur,
            [0.05, 1.12, 0.4 * d],
            [0.27, 0.63, 0.57 * d],
            0.209,
            0.154,
        );
        line(
            &mut fur,
            [0.27, 0.63, 0.57 * d],
            [0.61, 0.09, 0.48 * d],
            0.159,
            0.091,
        );
        for x in [-0.34, 0.65] {
            blob(
                &mut skin,
                [x, 0.075, if x < 0. { 0.29 * d } else { 0.48 * d }],
                [0.16, 0.093, 0.112],
            );
        }
    }
    let mut parts = model_parts([
        (fur, if gor { [47, 45, 43] } else { [170, 70, 24] }),
        (skin, [39, 31, 30]),
        (trim, [149, 141, 124]),
    ]);
    parts.extend(head_parts(
        [
            (skull, if gor { [47, 45, 43] } else { [170, 70, 24] }),
            (face, [39, 31, 30]),
            (eyes, [170, 157, 128]),
        ],
        V::new(0.26, 1.29, 0.),
        Style::Ape,
    ));
    if gor {
        jaws(
            &mut parts,
            V::new(0.497, 1.14, 0.),
            0.211,
            [39, 31, 30],
            0.79,
        );
    }
    parts
}

// Half length, barrel height, depth, width, head centre and skull radius in metres.
fn head_parts(
    layers: impl IntoIterator<Item = (Builder, [u8; 3])>,
    pivot: V,
    style: Style,
) -> Model {
    let mut parts = model_parts(layers);
    for (_, motion) in &mut parts {
        *motion = Motion::Head(pivot, style);
    }
    parts
}

fn jaws(parts: &mut Model, hinge: V, size: f32, coat: [u8; 3], angle: f32) {
    let (mut chin, mut inside, mut teeth) =
        (Builder::default(), Builder::default(), Builder::default());
    let at = |x, y, z| hinge + size * V::new(x, y, z);
    oval(
        &mut chin,
        at(0.51, -0.09, 0.),
        size * V::new(0.59, 0.24, 0.55),
    );
    oval(
        &mut inside,
        at(0.54, 0.078, 0.),
        size * V::new(0.52, 0.14, 0.48),
    );
    for d in [-1., 1.] {
        taper(
            &mut teeth,
            at(0.82, 0.1, d * 0.34),
            at(0.76, 0.37, d * 0.34),
            0.092 * size,
            0.012 * size,
        );
    }
    for (b, c) in [(chin, coat), (inside, [115, 43, 47]), (teeth, WHITE)] {
        parts.push((painted(b, c), Motion::Jaw(hinge, angle)));
    }
}

pub(super) fn lioness() -> Model {
    quadruped(Lion, false)
}
fn quadruped(s: Animal, mane: bool) -> Model {
    let (l, h, r, w, x, y, q, coat, mark): (f32, f32, f32, f32, f32, f32, f32, _, _) = match s {
        Elephant => (
            1.78,
            1.97,
            1.12,
            0.98,
            1.54,
            2.34,
            0.78,
            [132, 126, 118],
            WHITE,
        ),
        Rhino => (
            1.35,
            1.12,
            0.73,
            0.66,
            1.49,
            0.92,
            0.43,
            [123, 118, 109],
            WHITE,
        ),
        Giraffe => (
            1.14,
            2.54,
            0.77,
            0.54,
            1.68,
            4.85,
            0.3,
            [234, 193, 118],
            [137, 74, 32],
        ),
        Zebra => (1., 1.1, 0.485, 0.38, 1.17, 1.59, 0.254, WHITE, BLACK),
        Moose => (
            1.13,
            1.43,
            0.55,
            0.46,
            1.34,
            1.78,
            0.32,
            [92, 61, 42],
            [201, 168, 117],
        ),
        Tapir => (
            0.89,
            0.71,
            0.447,
            0.35,
            0.89,
            0.8,
            0.23,
            [91, 66, 56],
            WHITE,
        ),
        Dragon => (
            0.56,
            0.204,
            0.166,
            0.195,
            0.848,
            0.294,
            0.127,
            [112, 111, 74],
            [185, 155, 97],
        ),

        Polar => (
            1.12,
            0.934,
            0.55,
            0.504,
            1.31,
            1.04,
            0.296,
            WHITE,
            [190, 180, 157],
        ),
        Grizzly => (
            0.99,
            0.907,
            0.575,
            0.516,
            1.046,
            1.026,
            0.324,
            [103, 70, 44],
            [166, 123, 81],
        ),
        Lion => (
            0.91,
            0.704,
            0.372,
            0.323,
            0.92,
            0.94,
            0.288,
            [205, 151, 80],
            [106, 58, 29],
        ),
        Tiger => (
            0.96,
            0.72,
            0.367,
            0.31,
            0.983,
            0.91,
            0.259,
            [223, 121, 39],
            BLACK,
        ),
        Leopard => (
            0.712,
            0.54,
            0.26,
            0.23,
            0.716,
            0.73,
            0.195,
            [210, 157, 72],
            BLACK,
        ),
        _ => unreachable!(),
    };
    let (mut body, mut ink, mut trim) =
        (Builder::default(), Builder::default(), Builder::default());
    let cat = matches!(s, Lion | Tiger | Leopard);
    let neck = matches!(s, Giraffe | Moose | Zebra);
    let leg = if neck {
        w * 0.234
    } else if cat {
        w * 0.262
    } else {
        w * 0.365
    };
    blob(&mut body, [0., h, 0.], [l, r, w]);
    line(
        &mut body,
        [l * 0.576, h, 0.],
        [x, y, 0.],
        r * 0.83,
        q * 0.82,
    );
    let torso = body;
    let mut body = Builder::default();
    let mut ears = Builder::default();
    let style = match s {
        Giraffe => Style::Giraffe,
        Elephant => Style::Elephant,
        Rhino => Style::Giant,
        Grizzly | Polar => Style::Bear,
        Lion | Leopard | Tiger | Dragon => Style::Hunter,
        _ => Style::Grazer,
    };
    let pivot = V::new(x - q * 0.36, y, 0.);
    blob(&mut body, [x, y, 0.], [q * 1.08, q, q]);
    let snout = if neck || s == Rhino {
        1.41
    } else if cat {
        0.78
    } else {
        1.09
    };
    let nose = [x + snout * q, y - q * 0.34, 0.];
    if s != Elephant {
        blob(&mut body, nose, [q * 0.78, q * 0.56, q * 0.66]);
        blob(
            &mut ink,
            [nose[0] + q * 0.672, nose[1] + 0.033, 0.],
            [q * 0.164, q * 0.16, q * 0.29],
        );
    }
    let eye_y = y + q * 0.149;
    let mut eyes = Builder::default();
    let blink = matches!(s, Elephant | Rhino | Giraffe | Moose | Zebra | Tapir);
    for d in [-1., 1.] {
        let eye = [x + q * 0.705, eye_y, q * 0.694 * d];
        blob(
            if blink { &mut eyes } else { &mut ink },
            eye,
            [q * 0.126; 3],
        );
        if s != Elephant && s != Dragon {
            let ear = if matches!(s, Zebra | Moose) {
                &mut ears
            } else if matches!(s, Tapir | Polar) {
                &mut trim
            } else {
                &mut body
            };
            blob(
                ear,
                [x - q * 0.28, y + q * 0.768, q * 0.642 * d],
                [
                    q * 0.257,
                    q * if matches!(s, Zebra | Moose | Giraffe) {
                        0.657
                    } else {
                        0.334
                    },
                    q * 0.246,
                ],
            );
        }
    }
    if s == Lion && mane {
        blob(&mut trim, [x - 0.159, y - 0.015, 0.], [0.362, 0.458, 0.426]);
    }
    if s == Tapir {
        line(
            &mut body,
            [1.217, 0.729, 0.],
            [1.29, 0.474, 0.],
            0.093,
            0.05,
        );
    }
    if s == Rhino {
        for (a, b, t) in [(2.204, 1.019, 0.555), (1.883, 1.17, 0.26)] {
            line(&mut trim, [a, b, 0.], [a + 0.093, b + t, 0.], 0.115, 0.008);
        }
    }
    for d in [-1., 1.] {
        match s {
            Moose => {
                line(
                    &mut trim,
                    [x, 2., d * 0.107],
                    [x - 0.2, 2.34, d * 0.82],
                    0.072,
                    0.123,
                );
                blob(&mut trim, [x - 0.22, 2.35, d * 0.724], [0.302, 0.088, 0.23]);
                for i in 0..5 {
                    let a = x - 0.467 + i as f32 * 0.122;
                    line(
                        &mut trim,
                        [a, 2.36, d * 0.719],
                        [a + 0.024, 2.62, d * 0.904],
                        0.046,
                        0.006,
                    );
                }
            }
            Giraffe => {
                line(
                    &mut body,
                    [x, y + 0.18, d * 0.129],
                    [x - 0.09, y + 0.505, d * 0.176],
                    0.063,
                    0.046,
                );
                blob(&mut trim, [x - 0.09, y + 0.505, d * 0.176], [0.061; 3]);
            }
            _ => {}
        }
    }
    if s == Elephant {
        elephant_details(&mut body, &mut trim);
    }
    let mut face = head_parts([(body, coat), (ink, BLACK), (trim, mark)], pivot, style);
    if blink {
        face.push((painted(eyes, BLACK), Motion::Blink(eye_y)));
    }
    if matches!(s, Zebra | Moose) {
        face.push((
            painted(ears, coat),
            Motion::Ear(V::new(x - q * 0.28, y + q * 0.48, 0.)),
        ));
    }
    if cat || matches!(s, Grizzly | Polar) {
        jaws(
            &mut face,
            V::new(nose[0] - q * 0.41, y - q * 0.74, 0.),
            q,
            coat,
            if cat { 0.87 } else { 1.02 },
        );
    }
    let mut body = torso;
    let ink = Builder::default();
    let mut trim = Builder::default();
    if s == Grizzly {
        blob(&mut trim, [0.46, 1.214, 0.], [0.462, 0.371, 0.421]);
    }
    if s == Elephant {
        let mut trunk = Builder::default();
        cenozoic::curve(
            &mut trunk,
            &[
                V::new(2.068, 2.36, 0.),
                V::new(2.42, 1.49, 0.),
                V::new(2.52, 0.41, 0.),
                V::new(2.87, 0.28, 0.),
                V::new(3., 0.49, 0.),
            ],
            0.288,
            0.097,
        );
        let mut parts = model_parts([(trunk, coat)]);
        parts[0].1 = Motion::Swing(V::new(2.068, 2.36, 0.));
        parts.extend(face);
        // The trunk swings independently of the planted legs.
        parts.extend(finish(
            s,
            [body, ink, trim],
            [coat, BLACK, mark],
            [l, h, r, w, x, y, q, leg],
        ));
        return parts;
    }
    if cat || s == Dragon || neck {
        let end = if s == Dragon { -1.87 } else { -1.56 * l };
        let base = V::new(-0.82 * l, h + 0.13 * r, 0.);
        let tip = V::new(end, 0.108, 0.);
        cenozoic::curve(
            &mut body,
            &[base, V::new(-1.13 * l, h * 0.68, 0.), tip],
            if s == Dragon { 0.138 } else { 0.048 },
            0.018,
        );
        if s == Lion {
            oval(&mut trim, tip, V::new(0.093, 0.07, 0.065));
        }
    }
    let mut parts = finish(
        s,
        [body, ink, trim],
        [coat, BLACK, mark],
        [l, h, r, w, x, y, q, leg],
    );
    parts.extend(face);
    if let Some((reach, height)) = bite(s) {
        let mut jaw = Builder::default();
        blob(
            &mut jaw,
            [reach - 0.186, height - 0.105, 0.],
            [0.224, 0.079, 0.143],
        );
        parts.push((
            painted(jaw, coat),
            Motion::Chew(V::new(reach - 0.37, height - 0.09, 0.)),
        ));
        // Keep the muzzle at the leaf instead of stretching the neck with breathing.
        for (_, motion) in &mut parts {
            if matches!(motion, Motion::Breathe) {
                *motion = Motion::Still;
            }
        }
    }
    parts
}
fn elephant_details(body: &mut Builder, trim: &mut Builder) {
    for d in [-1., 1.] {
        blob(body, [1.28, 2.38, d * 0.92], [0.349, 0.853, 0.558]);
        cenozoic::curve(
            trim,
            &[
                V::new(1.968, 2., 0.407 * d),
                V::new(2.47, 1.57, 0.561 * d),
                V::new(3.122, 1.59, 0.666 * d),
                V::new(3.357, 1.849, 0.68 * d),
            ],
            0.112,
            0.009,
        );
    }
}
fn finish(
    s: Animal,
    [mut body, ink, mut trim]: [Builder; 3],
    colors: [[u8; 3]; 3],
    [l, h, r, w, x, y, q, leg]: [f32; 8],
) -> Model {
    for d in [-1., 1.] {
        for sign in [-1., 1.] {
            let a = sign * l * 0.628;
            let knee = [
                a - sign * 0.091 * l,
                h * 0.452,
                w * d * if s == Dragon { 1.61 } else { 0.694 },
            ];
            let foot = [a + sign * l * 0.041, leg * 0.467, knee[2]];
            let fur = &mut body;
            line(fur, [a, h, d * w * 0.454], knee, leg * 1.69, leg);
            line(fur, knee, foot, leg, leg * 0.782);
            blob(fur, foot, [leg * 1.24, leg * 0.597, leg]);
        }
        match s {
            Giraffe => {
                for i in 0..7 {
                    let f = (i as f32 + 0.5) / 7.;
                    blob(
                        &mut trim,
                        [
                            l * 0.576 + (x - l * 0.576) * f,
                            h + (y - h) * f,
                            d * (r * 0.83 * (1. - f) + q * 0.82 * f) * 0.91,
                        ],
                        [0.159, 0.126, 0.081],
                    );
                }
            }
            Dragon => {
                for i in 0..8 {
                    blob(
                        &mut trim,
                        [-0.35 + i as f32 * 0.1, 0.297, d * 0.143],
                        [0.029; 3],
                    );
                }
            }
            _ => {}
        }
    }
    // Place markings on the ellipsoid, following the narrowing flanks.
    if matches!(s, Zebra | Tiger | Giraffe | Leopard) {
        let stripes = matches!(s, Zebra | Tiger);
        let count = if stripes {
            13
        } else if s == Giraffe {
            7
        } else {
            12
        };
        for i in 0..count {
            let u = (i as f32 + 0.5) * 1.86 / count as f32 - 0.93;
            let radius = (1. - u * u).sqrt();
            let n = if stripes {
                24
            } else if s == Giraffe {
                14
            } else {
                22
            };
            for j in 0..n {
                let a = (j as f32 + 0.5 * (i % 2) as f32) * std::f32::consts::TAU / n as f32;
                let at = V::new(l * u, h + r * radius * a.cos(), w * radius * a.sin());
                if stripes {
                    let b = a + std::f32::consts::TAU / n as f32;
                    taper(
                        &mut trim,
                        at,
                        V::new(l * u, h + r * radius * b.cos(), w * radius * b.sin()),
                        l * 0.034,
                        l * 0.034,
                    );
                } else {
                    oval(
                        &mut trim,
                        at,
                        V::splat(if s == Giraffe { 0.119 } else { 0.034 }),
                    );
                }
            }
        }
    }
    model_parts([body, ink, trim].into_iter().zip(colors))
}

// Use the same planted legs, flank markings and proportions as the grazing zebra.
pub(super) fn drinking_zebra(pivot: V) -> Model {
    let (mut body, mut hooves, mut hide, mut ink) = (
        Builder::default(),
        Builder::default(),
        Builder::default(),
        Builder::default(),
    );
    blob(&mut body, [0., 1.1, 0.], [1., 0.485, 0.38]);
    cenozoic::curve(
        &mut body,
        &[
            V::new(-0.82, 1.16, 0.),
            V::new(-1.13, 0.75, 0.),
            V::new(-1.56, 0.108, 0.),
        ],
        0.048,
        0.018,
    );
    for d in [-1., 1.] {
        for sign in [-1., 1.] {
            blob(
                &mut hooves,
                [sign * 0.669, 0.039, d * 0.264],
                [0.113, 0.052, 0.094],
            );
        }
    }
    let mut parts = finish(
        Zebra,
        [body, hooves, Builder::default()],
        [WHITE, BLACK, BLACK],
        [1., 1.1, 0.485, 0.38, 1.17, 1.59, 0.254, 0.38 * 0.234],
    );
    for (_, motion) in &mut parts {
        *motion = Motion::Still;
    }
    let head = V::new(1.34, 0.411, 0.);
    taper(&mut hide, pivot, head, 0.38, 0.201);
    oval(&mut hide, head, V::new(0.256, 0.269, 0.238));
    line(&mut hide, [1.37, 0.38, 0.], [1.62, 0.154, 0.], 0.194, 0.134);
    blob(&mut ink, [1.64, 0.122, 0.], [0.17, 0.122, 0.151]);
    for d in [-1., 1.] {
        blob(&mut ink, [1.47, 0.47, d * 0.19], [0.034; 3]);
        line(
            &mut hide,
            [1.37, 0.54, 0.135 * d],
            [1.48, 0.827, 0.192 * d],
            0.073,
            0.022,
        );
        for i in 0..5 {
            let t = (i as f32 + 1.) / 6.;
            let p = pivot.lerp(head, t);
            let z = d * (0.38 - 0.179 * t);
            taper(
                &mut ink,
                p + V::new(0., 0., z),
                p + V::new(z.abs() * 0.66, z.abs() * 0.74, 0.),
                0.035,
                0.025,
            );
        }
    }
    for (mesh, color) in [(hide, WHITE), (ink, BLACK)] {
        parts.push((painted(mesh, color), Motion::Drink(pivot, 0.)));
    }
    parts
}

pub(super) fn drinking_trunk(pivot: V) -> Painted {
    let mut trunk = Builder::default();
    cenozoic::curve(
        &mut trunk,
        &[
            pivot,
            V::new(2.54, 1.54, 0.),
            V::new(2.93, 0.89, 0.),
            V::new(3.31, 0.43, 0.),
            V::new(3.45, 0., 0.),
        ],
        0.288,
        0.089,
    );
    painted(trunk, [132, 126, 118])
}

fn bite(s: Animal) -> Option<(f32, f32)> {
    match s {
        Giraffe => Some((2.30, 4.74)),
        Moose => Some((2., 1.67)),
        _ => None,
    }
}

/// Face into a real leaf card from the outside of its crown. The mouth
/// stays at its anatomical height even on a slope.
fn approaches(
    tree: &timefly_core::vegetation::place::Plant,
    s: Animal,
) -> impl Iterator<Item = (DVec3, f32)> {
    use timefly_core::vegetation::kinds::plant_variant;
    let (reach, height) = bite(s).unwrap();
    let rotation = Quat::from_rotation_y(tree.yaw);
    crate::plants::meshes::browse_leaves(tree.kind, plant_variant(tree.seed))
        .iter()
        .filter_map(move |leaf| {
            let offset = rotation * *leaf * tree.height_m;
            if (offset.y - height).abs() > 0.85 || offset.xz().length() < 0.65 {
                return None;
            }
            let outward = offset.xz().normalize();
            let yaw = outward.y.atan2(-outward.x);
            let at = tree.local_m + offset.as_dvec3()
                - (Quat::from_rotation_y(yaw) * V::new(reach, height, 0.)).as_dvec3();
            Some((at, yaw))
        })
}

pub(super) fn browse(
    s: Animal,
    view: &PlantView,
    forest: &[timefly_core::vegetation::place::Plant],
    centre: DVec2,
    trees: &[(DVec2, f64)],
    cleared: impl Fn(f64, f64) -> bool,
) -> Option<(DVec3, f32)> {
    use timefly_core::vegetation::kinds::PlantKind;
    let half = class_tile_m(SizeClass::Shrub) * 0.5;
    let ground = |p: DVec2| f64::from(drawn_ground_m(&view.grid, &view.settings, p.x, p.y, 0));
    for tree in forest.iter().filter(|t| {
        matches!(
            t.kind,
            PlantKind::BroadleafTree | PlantKind::Acacia | PlantKind::VineTree
        ) && (t.local_m.xz() - centre).abs().max_element() < half
    }) {
        for (mut at, yaw) in approaches(tree, s) {
            let pos = at.xz();
            if (pos - centre).abs().max_element() > half - 8. {
                continue;
            }
            let h = ground(pos);
            if (h - at.y).abs() > 0.18 {
                continue;
            }
            let axis = (Quat::from_rotation_y(yaw) * V::X).as_dvec3().xz();
            if clearance(pos, axis, BASE + s as usize, trees) < 1.6
                || cleared(pos.x, pos.y)
                || near_drawn_water(&view.grid, pos.x, pos.y)
            {
                continue;
            }
            if [-0.78, 0.78].into_iter().all(|x| {
                [-0.39, 0.39]
                    .into_iter()
                    .all(|z| (ground(pos + axis * x + axis.perp() * z) - h).abs() < 0.085)
            }) {
                at.y = h;
                return Some((at, yaw));
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use BiomeClass::*;
    use Continent::*;
    fn seen(age: f64, c: Continent, lat: f64, lon: f64, b: BiomeClass) -> Vec<Animal> {
        let mut all: Vec<_> = (0..300)
            .filter_map(|s| choose(age, c, lat, lon, b, 200., s))
            .collect();
        all.dedup();
        all.sort_by_key(|a| *a as usize);
        all.dedup();
        all
    }
    #[test]
    fn big_cats_keep_their_historical_ranges() {
        let has = |v: Vec<Animal>, a| v.contains(&a);
        // South China tigers at 1929 but not today; Sumatra's tigers today.
        assert!(has(
            seen(97., Eurasia, 26., 113., TemperateBroadleaf),
            Tiger
        ));
        assert!(!has(
            seen(0., Eurasia, 26., 113., TemperateBroadleaf),
            Tiger
        ));
        assert!(has(seen(0., Eurasia, -1., 102., TropicalRainforest), Tiger));
        // Caspian tigers before 1970 only.
        assert!(has(seen(97., Eurasia, 40., 62., Steppe), Tiger));
        assert!(!has(seen(0., Eurasia, 40., 62., Steppe), Tiger));
        // Asiatic lions in Gir today, in Mesopotamia only before the 1940s.
        assert!(has(seen(0., Eurasia, 21.1, 70.8, MonsoonSavanna), Lion));
        assert!(has(seen(500., Eurasia, 33., 44., Steppe), Lion));
        assert!(!has(seen(0., Eurasia, 33., 44., Steppe), Lion));
        // Barbary lions before the 1920s.
        assert!(has(seen(500., Africa, 34., 3., Mediterranean), Lion));
        assert!(!has(seen(0., Africa, 34., 3., Mediterranean), Lion));
    }
    #[test]
    fn giraffe_muzzle_meets_rotated_canopy() {
        use timefly_core::{
            vegetation::{
                kinds::{PlantKind, plant_variant},
                place::Plant,
            },
            worldgen::biome::VegetationEra,
        };
        for kind in [PlantKind::Acacia, PlantKind::BroadleafTree] {
            for seed in [0, 4096, 8192] {
                let mut tree = Plant {
                    kind,
                    seed,
                    local_m: DVec3::new(32., 1., -12.),
                    yaw: 1.23,
                    height_m: 6.,
                    biome: MonsoonSavanna,
                    era: VegetationEra::Modern,
                };
                // Different crowns carry their first leaves at different heights.
                // Sweep the savanna tree range and check every reachable height.
                let mut reachable = 0;
                for decimetres in 40..=140 {
                    tree.height_m = decimetres as f32 / 10.;
                    let Some((at, yaw)) = approaches(&tree, Giraffe)
                        .find(|(p, _)| (p.y - tree.local_m.y).abs() < 0.18)
                    else {
                        continue;
                    };
                    reachable += 1;
                    let mouth =
                        at + (Quat::from_rotation_y(yaw) * V::new(2.30, 4.74, 0.)).as_dvec3();
                    assert!(
                        crate::plants::meshes::browse_leaves(tree.kind, plant_variant(seed))
                            .iter()
                            .any(|leaf| (tree.local_m
                                + (Quat::from_rotation_y(tree.yaw) * *leaf * tree.height_m)
                                    .as_dvec3())
                            .distance(mouth)
                                < 0.001)
                    );
                }
                assert!(
                    reachable >= 5,
                    "variant {seed} has {reachable} reachable heights"
                );
                for h in [2., 25.] {
                    tree.height_m = h;
                    assert!(approaches(&tree, Giraffe).next().is_none());
                }
            }
        }
    }
    #[test]
    fn modern_ranges_and_models() {
        let mut seen = [false; ALL.len()];
        // These are selected directly from shoreline/terrain samples, including bare tiles.
        for s in fauna::sampled_animals() {
            seen[s as usize] = true;
        }
        for (c, lat, lon, b) in [
            (Australia, -8.56, 119.5, MonsoonSavanna),
            (Eurasia, 31., 104., TemperateBroadleaf),
            (Africa, -19., 25., MonsoonSavanna),
            (Eurasia, 62., 27., Boreal),
            (Australia, -27., 142., Steppe),
            (Americas, -5., -63., TropicalRainforest),
            (Americas, -16., -69., Alpine),
            (Eurasia, 18., 77., MonsoonSavanna),
            (Americas, 58., -126., Boreal),
            (Africa, 0., 14., TropicalRainforest),
            (Eurasia, 1., 114., TropicalRainforest),
        ] {
            let elevation = if b == Alpine { 3800. } else { 300. };
            for seed in 0..100 {
                if let Some(s) = choose(0., c, lat, lon, b, elevation, seed) {
                    seen[s as usize] = true;
                }
                assert_eq!(choose(50000., c, lat, lon, b, elevation, seed), None);
                assert_eq!(choose(0., c, lat, lon, IceCap, elevation, seed), None);
            }
        }
        for (lat, lon, seed, s) in [
            (-72., 45., 0, Penguin),
            (72., -165., 20, Walrus),
            (69., -110., 0, Polar),
        ] {
            assert_eq!(coastal(0., lat, lon, seed), Some(s));
            seen[s as usize] = true;
        }
        assert_eq!(coastal(0., 66., 14., 0), None);
        assert_eq!(choose(0., Americas, 37., -112., Steppe, 1200., 0), None);
        assert_eq!(
            choose(1000., Americas, 37., -112., Steppe, 1200., 0),
            Some(Grizzly)
        );
        for (i, &s) in ALL.iter().enumerate() {
            assert_eq!(i, s as usize);
            assert!(seen[i], "{s:?}");
            for (Painted(mesh, _), _) in model(s) {
                let v = mesh
                    .attribute(Mesh::ATTRIBUTE_POSITION)
                    .unwrap()
                    .as_float3()
                    .unwrap();
                assert!(
                    !v.is_empty() && v.iter().flatten().all(|v| v.is_finite()),
                    "{s:?}"
                );
            }
        }
    }
}
