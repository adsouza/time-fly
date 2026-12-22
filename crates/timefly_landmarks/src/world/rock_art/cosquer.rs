//! The Cosquer cave (Calanques, Marseille): one great chamber in a limestone headland, its hands,
//! black horses, seals and great auks half drowned since the sea came up.
use super::beasts::{DEER, HORSE, IBEX};
use super::cave::{Cave, FLOOR_M, Lining, Side, edges};
use super::figures::{Figure, Ink, Pose, Wall, draw, engrave, fill, line, pose, stencil, trace};
use super::lascaux::MANE;
use super::rock::{Rock, boulder, chance, corner, ease, noise};
use super::*;

const LIMESTONE: [Colour; 3] = [[178, 172, 158], [200, 195, 181], [218, 213, 199]];
/// The headland's top: cold steppe while the sea was away, and pine and rosemary scrub since.
const STEPPE: [Colour; 3] = [[150, 144, 112], [168, 161, 130], [188, 181, 154]];
const SCRUB: [Colour; 3] = [[104, 114, 82], [140, 142, 114], [184, 180, 158]];
const CRUST: [Colour; 3] = [[206, 188, 158], [220, 204, 176], [230, 216, 190]];
const LINING: Lining = Lining {
    bench: [[140, 112, 86], [154, 126, 98], [168, 140, 110]],
    wall: CRUST,
    roof: [[166, 142, 112], [184, 160, 130], [202, 180, 150]],
    floor: [[146, 122, 96], [158, 134, 107], [170, 146, 118]],
};
/// The water in the chamber: the sea outside, still and dim.
const WATER: [Colour; 3] = [[34, 84, 92], [38, 94, 102], [44, 104, 110]];
const DARK: Colour = [44, 40, 36];

const BLACK: Colour = [44, 38, 36];
const RED: Colour = [168, 78, 48];
/// The scored lines of the engravings, paler than the crust they cut.
const CUT: Colour = [246, 238, 220];

/// Where the headland's face stands, and the mouth's half width and height (m).
const FACE_Z: f32 = 31.0;
const MOUTH: Vec2 = Vec2::new(2.7, 5.2);
/// The headland's half length across the way in, and its height (m).
const HILL: Vec2 = Vec2::new(46.0, 21.0);
/// The ends (z) of the chamber's flat walls, from the way in to the far end.
const HALL: [f32; 2] = [15.0, -11.0];
/// The sea's height (m) over the base, once it is in the cave.
const SEA_M: f32 = 2.3;

const CAVE: Cave = Cave {
    front: FACE_Z,
    end: -14.5,
    half: &[
        [-14.5, 3.6],
        [-11.0, 7.0],
        [15.0, 7.0],
        [19.0, 3.0],
        [31.0, 3.4],
    ],
    bench: &[[-14.5, 1.4], [-11.0, 1.7], [15.0, 1.7], [19.0, 1.3]],
    spring: &[[-14.5, 3.4], [-11.0, 5.5], [15.0, 5.5], [19.0, 3.6]],
    ceiling: &[[-14.5, 4.6], [-11.0, 7.9], [15.0, 7.9], [19.0, 5.7]],
    lining: LINING,
    seed: 211,
};

/// The mouth's height at `x`.
fn arch(x: f32) -> f32 {
    MOUTH.y * (1.0 - (x / MOUTH.x).powi(2)).max(0.0).sqrt()
}

pub(super) fn cosquer(s: &mut Site) {
    let open = s.full();
    let section = |x: f32| {
        // Flat round the mouth, where the passage meets it.
        let out = ease((x.abs() - 3.4) / 3.0);
        let wave = |long: f32, seed| noise(Vec2::new(x / long, 0.0), seed);
        let foot = if open { arch(x) } else { 0.0 };
        let turn = FACE_Z - 0.013 * (x.abs() - 5.0).max(0.0).powi(2);
        let front = turn + (1.6 * wave(5.0, 213) + 0.8 * wave(2.1, 214)) * out;
        let share = (1.0 - (x / HILL.x).powi(2)).max(0.02).sqrt();
        let crest = (HILL.y + 1.6 * wave(8.0, 215)) * share;
        let brink = (11.0 + 1.8 * wave(6.0, 216)) * share.powi(2);
        let rise = |t: f32| brink + (crest - brink).max(0.0) * t;
        let back = |z: f32| z * (1.0 - 0.45 * (x / HILL.x).powi(2));
        vec![
            corner(front, foot, 6, 0.8 * out, 0),
            corner(
                front - 0.9 * out,
                0.62 * brink.max(foot + 1.0),
                4,
                0.9 * out,
                0,
            ),
            corner(front - 2.6 * out, brink, 4, 0.9, 0),
            corner(turn - 9.0, rise(0.55), 5, 0.9, 1),
            corner(turn - 19.0, rise(0.93), 6, 0.9, 1),
            corner(-4.0, crest, 6, 0.9, 1),
            corner(back(-18.0), 0.86 * crest, 5, 0.9, 1),
            corner(back(-31.0), 0.5 * crest, 4, 0.9, 1),
            corner(back(-41.0), 0.0, 1, 0.0, 0),
        ]
    };
    let top = if s.phase == Some("painted") {
        STEPPE
    } else {
        SCRUB
    };
    let rock = Rock {
        half_m: HILL.x,
        ends_m: 15.0,
        step_m: 1.0,
        beds_m: Vec2::new(4.0, 1.7),
        palettes: &[LIMESTONE, top],
        seed: 217,
        section: &section,
    };
    rock.build_over(s, Some(CAVE.hollow()));
    neck(s, top);
    CAVE.build(s, &rock);
    let flooded = s.phase == Some("flooded");
    if flooded {
        water(s);
    }
    if !open {
        let edge: Vec<Vec3> = (0..=10)
            .map(|i| MOUTH.x * (i as f32 / 5.0 - 1.0))
            .map(|x| Vec3::new(x, arch(x), FACE_Z + 0.15))
            .collect();
        face(s.m.part(DARK), &edge, Vec3::Z);
        return;
    }
    sill(s);
    dripstone(s);
    let faded = match s.phase {
        Some("painted") => 0.0,
        Some("sealed") => 0.08,
        _ => 0.16,
    };
    let ink = |c: Colour, layer: usize| Ink(blend(c, CRUST[1], faded), layer);
    let [left, right] = [
        CAVE.wall(Side::Left, HALL[0]),
        CAVE.wall(Side::Right, HALL[1]),
    ];
    for (k, wall) in [&left, &right].into_iter().enumerate() {
        fingers(s, wall, ink(CUT, 0), 230 + k as u32);
        let long = HALL[0] - HALL[1];
        edges(s, &CAVE, wall, long, CAVE.band(0.0), 221 + k as u32);
    }
    horses(s, &left, &ink);
    birds(s, &left, &ink);
    hands(s, &right, [ink(BLACK, 0).0, ink(RED, 0).0]);
    seals(s, &right, &ink);
    if flooded {
        for wall in [&left, &right] {
            tide(s, wall, HALL[0] - HALL[1]);
        }
    }
}

/// The low neck of rock that joins the headland to the shore behind it.
fn neck(s: &mut Site, top: [Colour; 3]) {
    let section = |x: f32| {
        let wave = |long: f32, seed| noise(Vec2::new(x / long, 0.0), seed);
        let share = (1.0 - (x / 32.0).powi(2)).max(0.02).sqrt();
        let end = -61.0 + 9.0 * (1.0 - share) + 1.0 * wave(7.0, 219);
        vec![
            corner(-24.0, 0.0, 1, 0.0, 0),
            corner(-25.0, 8.0 * share, 4, 0.8, 1),
            corner(-38.0, (7.4 + wave(6.0, 220)) * share, 6, 0.8, 1),
            corner(end + 7.0, 4.6 * share, 3, 0.8, 0),
            corner(end, 0.0, 1, 0.0, 0),
        ]
    };
    Rock {
        half_m: 32.0,
        ends_m: 9.0,
        step_m: 1.3,
        beds_m: Vec2::new(4.0, 1.7),
        palettes: &[LIMESTONE, top],
        seed: 218,
        section: &section,
    }
    .build(s);
}

/// The rock's lip before the mouth, down to the ground outside.
fn sill(s: &mut Site) {
    let (w, y) = (MOUTH.x + 0.4, FLOOR_M);
    let stone = s.m.part(LINING.floor[1]);
    let ramp = [
        Vec3::new(-w, y, FACE_Z - 0.4),
        Vec3::new(w, y, FACE_Z - 0.4),
        Vec3::new(w + 0.6, 0.0, FACE_Z + 3.2),
        Vec3::new(-w - 0.6, 0.0, FACE_Z + 3.2),
    ];
    face(stone, &ramp, Vec3::Y);
    for x in [-1.0, 1.0] {
        let side = [
            Vec3::new(x * w, y, FACE_Z - 0.4),
            Vec3::new(x * (w + 0.6), 0.0, FACE_Z + 3.2),
            Vec3::new(x * w, 0.0, FACE_Z - 0.4),
        ];
        face(stone, &side, Vec3::X * x);
    }
    for (i, [x, z, r]) in [[-5.6, 32.6, 1.3], [5.2, 33.0, 1.0], [8.8, 31.6, 1.6]]
        .into_iter()
        .enumerate()
    {
        let r = Vec3::new(r, 0.8 * r, r);
        boulder(s, LIMESTONE, Vec3::new(x, 0.0, z), r, 240 + i as u32);
    }
}

/// The sea standing in the passage and the chamber, solid to the fly as the floor is.
fn water(s: &mut Site) {
    let runs = [
        [FACE_Z - 0.2, 19.0],
        [19.0, 15.0],
        [15.0, -11.0],
        [-11.0, -14.4],
    ];
    for [near, far] in runs {
        let half = |z: f32| rock::along(CAVE.half, z) + 0.05;
        if s.full() {
            let steps = ((near - far) / 1.6).ceil() as usize;
            let z = |i: usize| near + (far - near) * i as f32 / steps as f32;
            for i in 0..steps {
                for k in 0..5 {
                    let at = |i: usize, k: usize| {
                        let stray = if k.is_multiple_of(5) {
                            0.0
                        } else {
                            0.7 * noise(Vec2::new(z(i) / 1.3, 9.0 * k as f32), 251)
                        };
                        let share = 2.0 * (k as f32 + stray) / 5.0 - 1.0;
                        Vec3::new(share * half(z(i)), SEA_M, z(i))
                    };
                    let quad = [at(i, k), at(i, k + 1), at(i + 1, k + 1), at(i + 1, k)];
                    let mid = (quad[0] + quad[2]) / 2.0;
                    let ripple = noise(Vec2::new(mid.x / 3.0, mid.z / 2.2), 253);
                    let tone = usize::from(ripple > -0.3) + usize::from(ripple > 0.4);
                    face(s.m.part(WATER[tone]), &quad, Vec3::Y);
                }
            }
        }
        let wide = 2.0 * half(near).min(half(far));
        let deep = SEA_M - 0.05;
        s.m.collide(
            Vec3::new(0.0, deep / 2.0, (near + far) / 2.0),
            Vec3::new(wide, deep, near - far),
        );
    }
}

/// Stalactites under the roof, and the stumps and pillars that grew below them.
fn dripstone(s: &mut Site) {
    let tones = LINING.roof;
    for k in 0..46_usize {
        let r = |salt: usize| chance(6 * k + salt, 257);
        let x = (2.0 * r(0) - 1.0) * 5.4;
        let z = HALL[1] + (HALL[0] - HALL[1]) * r(1);
        // The roof's underside there, less its roughness.
        let roof = 7.9 - 0.55 * (x / 4.2).powi(2);
        let (long, thick) = (0.4 + 1.5 * r(2) * r(3), 0.10 + 0.16 * r(4));
        spike(
            s,
            tones[k % 3],
            Vec3::new(x, roof + 0.35, z),
            thick,
            -long - 0.35,
        );
        if r(5) > 0.72 && x.abs() > 2.2 {
            let high = 0.6 + 1.1 * r(3);
            let foot = Vec3::new(x, FLOOR_M - 0.05, z);
            spike(s, tones[(k + 1) % 3], foot, 0.34, high);
            s.m.collide(foot + Vec3::Y * high / 2.0, Vec3::new(0.4, high, 0.4));
        }
    }
    for (k, [x, z]) in [[-3.6, -8.6], [4.1, -9.4], [3.4, 12.6]]
        .into_iter()
        .enumerate()
    {
        let at = Vec3::new(x, FLOOR_M - 0.1, z);
        spike(s, tones[k], at, 0.75, 6.0);
        spike(s, tones[(k + 1) % 3], Vec3::new(x, 7.9, z), 0.8, -6.2);
        s.m.collide(Vec3::new(x, 4.0, z), Vec3::new(0.7, 7.6, 0.7));
    }
}

/// A cone from its base at `at` to a tip `tall` metres above it, or below it where negative.
fn spike(s: &mut Site, colour: Colour, at: Vec3, r: f32, tall: f32) {
    let tip = at + Vec3::Y * tall;
    let rim = |i: usize| {
        let a = Vec2::from_angle(TAU * i as f32 / 7.0) * r;
        at + Vec3::new(a.x, 0.0, a.y)
    };
    for i in 0..7 {
        let t = [rim(i), rim(i + 1), tip];
        let out = (t[0] + t[1]) / 2.0 - at;
        face(s.m.part(colour), &t, out);
    }
}

/// Runs of three or four fingers drawn through the soft crust, the cave's oldest marks.
fn fingers(s: &mut Site, wall: &Wall, ink: Ink, seed: u32) {
    let ink = Ink(blend(ink.0, CRUST[1], 0.35), 0);
    for k in 0..15_usize {
        let r = |salt: usize| chance(5 * k + salt, seed);
        let at = Vec2::new(0.9 + 1.65 * k as f32 + 0.5 * r(0), 0.5 + 2.4 * r(1));
        let (turn, long) = (Vec2::from_angle(0.5 + 1.9 * r(2)), 0.7 + 0.8 * r(3));
        for finger in 0..3 + usize::from(r(4) > 0.5) {
            let run: Vec<Vec2> = (0..7)
                .map(|i| {
                    let t = i as f32 / 6.0;
                    let sway = 0.09 * (t * 5.0 + 6.0 * r(1)).sin();
                    at + turn.rotate(Vec2::new(long * t, sway + 0.055 * finger as f32))
                })
                .collect();
            line(s, wall, ink, &run, 0.022);
        }
    }
}

/// A beast in charcoal: its outline, a shaded head and mane, and a body left the wall's colour.
fn charcoal(
    s: &mut Site,
    wall: &Wall,
    figure: &Figure,
    at: Pose,
    ink: &dyn Fn(Colour, usize) -> Ink,
    layer: usize,
) {
    let shade = ink(blend(BLACK, CRUST[1], 0.7), layer);
    let black = ink(BLACK, layer + 1);
    draw(s, wall, figure, at, [Some(shade), Some(black)]);
    trace(s, wall, figure, at, black, 0.02);
}

/// The panel of the black horses, with bison and ibex round it.
fn horses(s: &mut Site, wall: &Wall, ink: &dyn Fn(Colour, usize) -> Ink) {
    for (k, [x, y, size]) in [
        [9.3, 1.15, 2.5],
        [7.2, 0.75, 2.6],
        [5.2, 1.25, 2.4],
        [3.4, 0.55, 2.5],
    ]
    .into_iter()
    .enumerate()
    {
        let at = pose(x, y, size);
        charcoal(s, wall, &HORSE, at, ink, 3 * k + 1);
        draw(s, wall, &MANE, at, [Some(ink(BLACK, 3 * k + 3)), None]);
    }
    charcoal(s, wall, &BISON, pose(12.1, 0.7, 2.7), ink, 1);
    charcoal(s, wall, &BISON, pose(3.1, 2.5, 1.35).facing_right(), ink, 1);
    charcoal(s, wall, &IBEX, pose(15.35, 0.75, 1.35), ink, 1);
    charcoal(s, wall, &DEER, pose(0.7, 0.9, 1.7), ink, 1);
}

/// The three great auks, a megaloceros and signs, farther in on the same wall.
fn birds(s: &mut Site, wall: &Wall, ink: &dyn Fn(Colour, usize) -> Ink) {
    let black = ink(BLACK, 3);
    for (x, y, size, right) in [
        (16.95, 1.35, 1.5, false),
        (18.85, 1.6, 1.6, true),
        (19.35, 1.0, 1.35, false),
    ] {
        let at = pose(x, y, size);
        let at = if right { at.facing_right() } else { at };
        charcoal(s, wall, &AUK, at, ink, 1);
        draw(s, wall, &AUK, at, [None, Some(black)]);
    }
    let elk = pose(21.4, 0.35, 2.4);
    engrave(s, wall, &DEER, elk, ink(CUT, 2), 0.014);
    charcoal(s, wall, &IBEX, pose(23.6, 2.6, 1.1).facing_right(), ink, 4);
    // Jellyfish, or signs like them.
    for (i, [x, y]) in [[15.0, 2.95], [15.85, 2.7], [21.0, 3.15]]
        .into_iter()
        .enumerate()
    {
        let at = Vec2::new(x, y);
        let bell: Vec<Vec2> = (0..=8)
            .map(|k| at + Vec2::from_angle(PI * k as f32 / 8.0) * Vec2::new(0.26, 0.2))
            .collect();
        line(s, wall, black, &bell, 0.035);
        for k in 0..4 {
            let top = at + Vec2::new(-0.2 + 0.133 * k as f32, 0.02);
            let sway = 0.06 * chance(k + 4 * i, 263);
            let run = [
                top,
                top + Vec2::new(sway, -0.2),
                top + Vec2::new(-sway, -0.42),
            ];
            line(s, wall, black, &run, 0.03);
        }
    }
}

/// Hands blown round in black and red, some with fingers folded away.
fn hands(s: &mut Site, wall: &Wall, [black, red]: [Colour; 2]) {
    let bare = CRUST[1];
    for k in 0..42_usize {
        let r = |salt: usize| chance(5 * k + salt, 269);
        // Three clusters down the wall, the red ones in the middle.
        let cluster = k % 3;
        let centre = [4.0, 11.5, 22.5][cluster];
        let x = centre + (r(0) - 0.5) * 5.6;
        let y = 0.35 + 2.9 * r(1);
        let pigment = if cluster == 1 { red } else { black };
        let at = pose(x, y, 0.42 + 0.08 * r(2)).turned(0.9 * (r(3) - 0.5));
        let at = if r(4) > 0.5 { at.facing_right() } else { at };
        stencil(s, wall, [pigment, bare], at, 271 + k as u32);
    }
}

/// Seals cut into the crust, each with a long barbed dart, and the "killed man" beside them.
fn seals(s: &mut Site, wall: &Wall, ink: &dyn Fn(Colour, usize) -> Ink) {
    let cut = ink(CUT, 5);
    let dark = ink(blend(BLACK, CRUST[0], 0.45), 4);
    for [x, y, size, tilt] in [
        [6.9, 2.35, 1.9, 0.12],
        [7.3, 1.05, 1.7, -0.08],
        [16.3, 2.5, 1.9, 0.06],
    ] {
        let at = pose(x, y, size).turned(tilt);
        draw(s, wall, &SEAL, at, [Some(dark), None]);
        engrave(s, wall, &SEAL, at, cut, 0.016);
        let [a, b] = [[0.15, 0.62], [0.62, 0.02]].map(|p| at.on(p, 1.0).at);
        line(s, wall, Ink(cut.0, 6), &[a, b], 0.03);
    }
    let man = pose(16.1, 0.75, 2.2);
    draw(s, wall, &KILLED_MAN, man, [Some(dark), None]);
    engrave(s, wall, &KILLED_MAN, man, cut, 0.018);
}

/// The wall's foot washed bare up to a ragged tide line over the water.
fn tide(s: &mut Site, wall: &Wall, long: f32) {
    let step = 0.5;
    let n = (long / step).ceil() as usize;
    let at = |i: usize| long * i as f32 / n as f32;
    let line_m = SEA_M - 1.7;
    let edge = |i: usize, seed: u32| line_m + 0.3 + 0.2 * noise(Vec2::new(at(i) / 0.9, 0.0), seed);
    for i in 0..n {
        for (layer, more, seed, tone) in [
            (20, 0.18, 281, CRUST[0]),
            (21, 0.0, 283, blend(LINING.bench[1], CRUST[0], 0.35)),
        ] {
            let quad = [
                Vec2::new(at(i), 0.0),
                Vec2::new(at(i + 1), 0.0),
                Vec2::new(at(i + 1), edge(i + 1, seed) + more),
                Vec2::new(at(i), edge(i, seed) + more),
            ];
            fill(s, wall, Ink(tone, layer), &quad);
        }
    }
}

/// A bison, its hump high over a low bearded head.
const BISON: Figure = Figure {
    fills: &[&[
        [0.0, 0.34],
        [0.02, 0.46],
        [0.08, 0.56],
        [0.14, 0.66],
        [0.24, 0.80],
        [0.34, 0.84],
        [0.46, 0.76],
        [0.62, 0.66],
        [0.80, 0.64],
        [0.93, 0.58],
        [0.96, 0.44],
        [0.90, 0.28],
        [0.90, 0.12],
        [0.88, 0.0],
        [0.82, 0.0],
        [0.82, 0.14],
        [0.76, 0.28],
        [0.60, 0.28],
        [0.44, 0.22],
        [0.38, 0.12],
        [0.37, 0.0],
        [0.31, 0.0],
        [0.30, 0.14],
        [0.24, 0.24],
        [0.14, 0.26],
        [0.10, 0.16],
        [0.05, 0.26],
    ]],
    lines: &[
        (
            0.026,
            &[[0.10, 0.58], [0.04, 0.63], [0.02, 0.72], [0.06, 0.78]],
        ),
        (
            0.026,
            &[[0.14, 0.64], [0.10, 0.70], [0.10, 0.80], [0.14, 0.85]],
        ),
        (0.018, &[[0.95, 0.54], [1.03, 0.50], [1.05, 0.36]]),
    ],
};

/// A great auk, upright on short legs with its small wings held out.
const AUK: Figure = Figure {
    fills: &[&[
        [0.0, 0.86],
        [0.10, 0.92],
        [0.18, 0.99],
        [0.28, 0.97],
        [0.33, 0.86],
        [0.35, 0.72],
        [0.44, 0.56],
        [0.49, 0.36],
        [0.45, 0.16],
        [0.34, 0.06],
        [0.20, 0.08],
        [0.12, 0.22],
        [0.10, 0.42],
        [0.15, 0.62],
        [0.18, 0.78],
        [0.12, 0.85],
    ]],
    lines: &[
        (0.05, &[[0.16, 0.60], [0.04, 0.50], [-0.06, 0.36]]),
        (0.05, &[[0.42, 0.58], [0.54, 0.48], [0.62, 0.34]]),
        (0.04, &[[0.24, 0.08], [0.22, 0.0], [0.14, -0.01]]),
        (0.04, &[[0.36, 0.08], [0.38, 0.0], [0.30, -0.01]]),
    ],
};

/// A seal, round-headed and thick, its hind flippers together.
const SEAL: Figure = Figure {
    fills: &[&[
        [0.0, 0.36],
        [0.04, 0.44],
        [0.12, 0.48],
        [0.22, 0.46],
        [0.38, 0.50],
        [0.56, 0.46],
        [0.74, 0.36],
        [0.86, 0.28],
        [0.98, 0.33],
        [1.0, 0.27],
        [0.93, 0.22],
        [1.0, 0.14],
        [0.96, 0.10],
        [0.84, 0.18],
        [0.66, 0.16],
        [0.44, 0.14],
        [0.26, 0.20],
        [0.14, 0.28],
        [0.04, 0.30],
    ]],
    lines: &[(
        0.016,
        &[[0.26, 0.24], [0.22, 0.12], [0.30, 0.06], [0.36, 0.16]],
    )],
};

/// The figure fallen on its back with a seal's head, a spear through it.
const KILLED_MAN: Figure = Figure {
    fills: &[&[
        [0.0, 0.42],
        [0.08, 0.50],
        [0.20, 0.48],
        [0.30, 0.44],
        [0.50, 0.44],
        [0.66, 0.40],
        [0.80, 0.50],
        [0.94, 0.62],
        [1.0, 0.58],
        [0.90, 0.44],
        [0.76, 0.26],
        [0.56, 0.22],
        [0.36, 0.22],
        [0.20, 0.28],
        [0.06, 0.32],
    ]],
    lines: &[
        (0.02, &[[0.34, 0.42], [0.30, 0.60], [0.38, 0.74]]),
        (0.026, &[[0.10, 0.02], [0.44, 0.40], [0.74, 0.86]]),
    ],
};

#[cfg(test)]
pub(super) const ALL: &[&Figure] = &[&BISON, &AUK, &SEAL, &KILLED_MAN];
