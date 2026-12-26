//! Lascaux (Dordogne): the entrance passage, the Hall of the Bulls and the Axial Gallery, at
//! ground level inside a low limestone hill.
use super::beasts::{AUROCHS, DEER, HORSE, IBEX};
use super::cave::{Cave, Lining, Side, edges};
use super::figures::{Figure, Ink, Pose, Wall, dab, draw, fill, line, pose, rounded, trace};
use super::rock::{Rock, boulder, corner, ease, noise};
use super::*;

const LIMESTONE: [Colour; 3] = [[168, 158, 136], [188, 178, 154], [204, 194, 170]];
/// The hill's turf: the cold steppe of the Ice Age, and the green since.
const STEPPE: [Colour; 3] = [[140, 132, 92], [152, 144, 102], [164, 155, 112]];
const TURF: [Colour; 3] = [[92, 108, 60], [104, 120, 68], [116, 130, 78]];
const CALCITE: [Colour; 3] = [[214, 194, 154], [226, 208, 170], [234, 218, 184]];
const LINING: Lining = Lining {
    bench: [[116, 90, 64], [128, 101, 73], [140, 112, 82]],
    wall: CALCITE,
    roof: [[134, 108, 78], [150, 122, 88], [166, 138, 102]],
    floor: [[122, 100, 76], [132, 109, 83], [141, 118, 91]],
};
const DARK: Colour = [44, 38, 34];
const BRONZE: [Colour; 2] = [[104, 78, 48], [84, 62, 40]];

const BLACK: Colour = [40, 34, 32];
const RED: Colour = [164, 76, 42];
const BROWN: Colour = [112, 66, 46];
const OCHRE: Colour = [208, 158, 78];
const WHITE: Colour = [240, 230, 206];

/// Where the rock's face stands, and the mouth's height and half width (m).
const FACE_Z: f32 = 27.0;
const MOUTH: Vec2 = Vec2::new(2.2, 3.4);
/// The hill's half length across the way in, and its height (m): deep enough over the hall for
/// its shadow to hold there, a shadow map's texel being metres wide.
const HILL: Vec2 = Vec2::new(34.0, 13.5);
/// The ends (z) of the hall's flat walls, from the way in to the far end.
const HALL: [f32; 2] = [13.5, -3.5];

/// The same of the gallery's.
const GALLERY: [f32; 2] = [-9.0, -23.0];

const CAVE: Cave = Cave {
    front: FACE_Z,
    end: -25.5,
    half: &[
        [-25.5, 0.5],
        [-23.0, 1.7],
        [-9.0, 1.7],
        [-6.5, 2.0],
        [-3.5, 3.2],
        [13.5, 3.2],
        [16.5, 2.4],
        [27.0, 3.0],
    ],
    bench: &[
        [-25.5, 0.9],
        [-23.0, 1.2],
        [-9.0, 1.2],
        [-3.5, 1.7],
        [13.5, 1.7],
        [16.5, 1.2],
    ],
    spring: &[
        [-25.5, 1.3],
        [-23.0, 3.9],
        [-9.0, 3.9],
        [-3.5, 5.2],
        [13.5, 5.2],
        [16.5, 2.8],
    ],
    ceiling: &[
        [-25.5, 1.7],
        [-23.0, 4.9],
        [-9.0, 4.9],
        [-3.5, 7.3],
        [13.5, 7.3],
        [16.5, 3.95],
    ],
    lining: LINING,
    seed: 61,
};

/// The mouth's height at `x`.
fn arch(x: f32) -> f32 {
    MOUTH.y * (1.0 - (x / MOUTH.x).powi(2)).max(0.0).sqrt()
}

pub(super) fn lascaux(s: &mut Site) {
    let fresh = s.phase == Some("painted");
    let open = s.full();
    let section = |x: f32| {
        // Flat round the mouth, where the passage meets it.
        let out = ease((x.abs() - 3.0) / 3.0);
        let rough = 0.6 * out;
        let foot = if open { arch(x) } else { 0.0 };
        // The outcrop round the mouth sinks into the turf on both sides, and the hill's front
        // falls back from it.
        let wander = noise(Vec2::new(x / 2.6, 0.0), 83);
        let turf = FACE_Z - 0.016 * (x.abs() - 4.0).max(0.0).powi(2);
        let brink = 5.3 - 4.3 * ease((x.abs() - 5.0) / 10.0);
        // Only the bare rock wanders: carried up the turf, it would crease the hill.
        let (face, cliff) = (turf + 0.7 * wander * out, brink + 0.7 * wander);
        let crest = HILL.y * (1.0 - (x / HILL.x).powi(2)).max(0.02).sqrt();
        // The hill's back is rounded in plan too.
        let back = |z: f32| z * (1.0 - 0.5 * (x / HILL.x).powi(2));
        let rise = |share: f32| brink + (crest - brink).max(0.0) * share;
        vec![
            corner(face, foot, 5, rough, 0),
            corner(face - 0.5 * out, cliff, 2, 0.35, 1),
            corner(turf - 3.5, rise(0.42), 3, 0.5, 1),
            corner(turf - 8.0, rise(0.74), 4, 0.5, 1),
            corner(turf - 15.0, rise(0.96), 6, 0.5, 1),
            corner(-4.0, crest, 7, 0.5, 1),
            corner(back(-20.0), crest * 0.86, 5, 0.5, 1),
            corner(back(-31.0), crest * 0.52, 4, 0.5, 1),
            corner(back(-42.0), 0.0, 1, 0.0, 1),
        ]
    };
    let rock = Rock {
        half_m: HILL.x,
        ends_m: 16.0,
        step_m: 0.85,
        beds_m: Vec2::new(6.0, 2.5),
        palettes: &[LIMESTONE, if fresh { STEPPE } else { TURF }],
        seed: 71,
        section: &section,
    };
    rock.build_over(s, Some(CAVE.hollow()));
    CAVE.build(s, &rock);
    mouth(s);
    if s.full() {
        let faded = match s.phase {
            Some("painted") => 0.0,
            Some("choked") => 0.07,
            Some("shown") => 0.11,
            _ => 0.14,
        };
        let ink = Inks {
            faded: |c| blend(c, CALCITE[1], faded),
        };
        for (side, z, long) in [
            (Side::Left, HALL[0], HALL[0] - HALL[1]),
            (Side::Right, HALL[1], HALL[0] - HALL[1]),
            (Side::Left, GALLERY[0], GALLERY[0] - GALLERY[1]),
            (Side::Right, GALLERY[1], GALLERY[0] - GALLERY[1]),
        ] {
            edges(
                s,
                &CAVE,
                &CAVE.wall(side, z),
                long,
                CAVE.band(z),
                90 + z.abs() as u32,
            );
        }
        hall_left(s, &ink);
        hall_right(s, &ink);
        gallery(s, &ink);
    }
}

/// The ground before the mouth, and what each stage puts in the way.
fn mouth(s: &mut Site) {
    if !s.full() {
        let edge: Vec<Vec3> = (0..=10)
            .map(|i| MOUTH.x * (i as f32 / 5.0 - 1.0))
            .map(|x| Vec3::new(x, arch(x), FACE_Z + 0.15))
            .collect();
        face(s.m.part(DARK), &edge, Vec3::Z);
        return;
    }
    // A ramp of trodden earth up to the floor.
    let (w, y) = (MOUTH.x + 0.3, cave::FLOOR_M);
    let ramp = [
        Vec3::new(-w, y, FACE_Z - 0.4),
        Vec3::new(w, y, FACE_Z - 0.4),
        Vec3::new(w + 0.5, 0.0, FACE_Z + 3.0),
        Vec3::new(-w - 0.5, 0.0, FACE_Z + 3.0),
    ];
    let earth = s.m.part(LINING.floor[1]);
    face(earth, &ramp, Vec3::Y);
    for x in [-1.0, 1.0] {
        let side = [
            Vec3::new(x * w, y, FACE_Z - 0.4),
            Vec3::new(x * (w + 0.5), 0.0, FACE_Z + 3.0),
            Vec3::new(x * w, 0.0, FACE_Z - 0.4),
        ];
        face(earth, &side, Vec3::X * x);
    }
    match s.phase {
        Some("choked") => rubble(s),
        Some("shown") => {
            steps(s);
            door(s, false);
        }
        Some("closed") => {
            steps(s);
            door(s, true);
        }
        _ => {}
    }
}

/// Blocks fallen across the mouth, with a gap over them that a fly can pass.
fn rubble(s: &mut Site) {
    for (i, [x, y, z, l, h, w]) in [
        [-1.6, 0.4, 27.4, 1.1, 0.9, 1.0],
        [0.1, 0.4, 27.9, 1.2, 0.85, 1.0],
        [1.7, 0.4, 27.3, 1.0, 0.95, 1.1],
        [-0.8, 1.1, 27.0, 0.9, 0.55, 0.8],
        [0.9, 1.1, 27.0, 0.9, 0.6, 0.8],
        [-2.9, 0.0, 28.8, 0.9, 0.7, 0.8],
        [2.6, 0.0, 29.3, 0.8, 0.6, 0.7],
        [0.6, 0.0, 30.2, 0.7, 0.5, 0.6],
    ]
    .into_iter()
    .enumerate()
    {
        let (at, r) = (Vec3::new(x, y, z), Vec3::new(l, h, w));
        boulder(s, LIMESTONE, at, r, 140 + i as u32);
    }
}

/// The visitors' stone steps and their side walls.
fn steps(s: &mut Site) {
    for k in 0..4 {
        let k = k as f32;
        let y = cave::FLOOR_M * (1.0 - k / 4.0) + 0.06;
        s.block(
            LIMESTONE[2],
            [0.0, FACE_Z + 0.35 + 0.75 * k, 3.6, 0.8],
            -0.3,
            y,
        );
    }
    for x in [-2.6, 2.6] {
        s.block(LIMESTONE[0], [x, FACE_Z + 1.6, 0.4, 3.2], -0.3, 1.5);
    }
}

/// The bronze door hung in 1947: its leaves swung back for visitors, or shut to a gap that a fly
/// can pass.
fn door(s: &mut Site, ajar: bool) {
    let (z, y) = (FACE_Z - 0.35, [cave::FLOOR_M, MOUTH.y + 0.1]);
    for side in [-1.0, 1.0] {
        let leaf = if ajar {
            [side * 1.3, z, 2.0, 0.08]
        } else {
            [side * (MOUTH.x + 0.1), z - 0.7, 0.08, 1.4]
        };
        s.block(BRONZE[0], leaf, y[0], y[1]);
        if ajar {
            // Its panels, let into the leaf.
            for (k, x) in [0.8, 1.6].into_iter().enumerate() {
                let y0 = y[0] + 0.25 + 0.1 * k as f32;
                s.block(BRONZE[1], [side * x, z + 0.05, 0.55, 0.04], y0, y[1] - 0.9);
            }
        }
    }
}

/// The stage's inks, faded toward the wall.
struct Inks<F: Fn(Colour) -> Colour> {
    faded: F,
}

impl<F: Fn(Colour) -> Colour> Inks<F> {
    fn on(&self, colour: Colour, layer: usize) -> Ink {
        Ink((self.faded)(colour), layer)
    }

    /// One of the great bulls: black outline and legs, and a dappled face.
    fn bull(&self, s: &mut Site, wall: &Wall, at: Pose) {
        let (black, white) = (self.on(BLACK, 5), self.on(WHITE, 4));
        draw(s, wall, &BULL, at, [Some(white), Some(black)]);
        trace(s, wall, &BULL, at, black, 0.013);
        draw(s, wall, &BULL_LEGS, at, [Some(black), None]);
        for (i, [x, y]) in DAPPLES.iter().enumerate() {
            let x = if at.right { -x } else { *x };
            let p = at.at + Vec2::new(x, *y) * at.size;
            dab(s, wall, black, p, 0.0055 * at.size, 300 + i as u32);
        }
    }

    /// A horse in `coat` with a black mane and legs.
    fn horse(&self, s: &mut Site, wall: &Wall, coat: Colour, layer: usize, at: Pose) {
        let black = self.on(BLACK, layer + 1);
        let coat = self.on(coat, layer);
        draw(s, wall, &HORSE, at, [Some(coat), Some(black)]);
        draw(s, wall, &MANE, at, [Some(black), None]);
    }

    /// A stag or hind in one colour.
    fn deer(&self, s: &mut Site, wall: &Wall, colour: Colour, at: Pose) {
        let ink = Some(self.on(colour, 3));
        draw(s, wall, &DEER, at, [ink, ink]);
    }

    /// The stains of ochre the wall carries under its animals.
    fn stains(&self, s: &mut Site, wall: &Wall, stains: &[[f32; 3]]) {
        for (i, [x, y, r]) in stains.iter().enumerate() {
            let tone = blend(OCHRE, CALCITE[1], 0.45 + 0.1 * (i % 3) as f32);
            let outline: Vec<Vec2> = (0..12)
                .map(|k| {
                    let d = Vec2::from_angle(TAU * k as f32 / 12.0) * Vec2::new(2.1, 0.75);
                    let wander = 0.7 + 0.5 * rock::chance(k + 40 * i, 17);
                    Vec2::new(*x, *y) + d * *r * wander
                })
                .collect();
            fill(s, wall, self.on(tone, 0), &rounded(&outline, true, 2));
        }
    }
}

/// From the way in: the "unicorn", then two great bulls face to face over horses and stags.
fn hall_left<F: Fn(Colour) -> Colour>(s: &mut Site, ink: &Inks<F>) {
    let wall = &CAVE.wall(Side::Left, HALL[0]);
    ink.stains(
        s,
        wall,
        &[
            [2.2, 2.7, 0.35],
            [5.2, 2.9, 0.4],
            [9.0, 2.2, 0.45],
            [8.8, 0.9, 0.4],
            [12.4, 2.4, 0.5],
            [15.8, 1.5, 0.4],
        ],
    );
    let black = ink.on(BLACK, 3);
    let beast = pose(2.75, 0.5, 2.3).facing_right();
    let pale = ink.on(blend(OCHRE, WHITE, 0.6), 2);
    draw(s, wall, &UNICORN, beast, [Some(pale), Some(black)]);
    trace(s, wall, &UNICORN, beast, black, 0.014);
    for (i, [x, y]) in [[-0.45, 0.5], [-0.62, 0.42], [-0.78, 0.5], [-0.35, 0.36]]
        .into_iter()
        .enumerate()
    {
        let p = beast.at + Vec2::new(x, y) * beast.size;
        let ring: Vec<Vec2> = (0..=9)
            .map(|k| p + Vec2::from_angle(TAU * k as f32 / 9.0) * Vec2::new(0.13, 0.09))
            .collect();
        line(s, wall, black, &ring, 0.025 + 0.002 * i as f32);
    }
    // A brown horse with a black head, half hidden by the bull's horns.
    ink.horse(s, wall, BROWN, 1, pose(6.6, 2.05, 1.5).facing_right());
    ink.bull(s, wall, pose(8.0, 0.35, 4.3).facing_right());
    ink.bull(s, wall, pose(9.9, 0.12, 5.0));
    // The frieze along the foot of the wall.
    for (x, y, size, coat) in [
        (4.6, 0.12, 1.4, BLACK),
        (6.2, 0.08, 1.5, BLACK),
        (7.7, 0.16, 1.3, BLACK),
    ] {
        ink.horse(s, wall, coat, 7, pose(x, y, size).facing_right());
    }
    for (x, y, size, coat) in [
        (11.4, 0.1, 1.7, RED),
        (13.1, 0.06, 1.8, RED),
        (15.0, 0.1, 1.6, BROWN),
    ] {
        ink.horse(s, wall, coat, 7, pose(x, y, size));
    }
    for (x, y, size, colour) in [
        (8.35, 0.75, 0.62, RED),
        (8.95, 0.5, 0.6, OCHRE),
        (8.5, 0.15, 0.5, BLACK),
        (9.3, 1.3, 0.5, RED),
    ] {
        ink.deer(s, wall, colour, pose(x, y, size));
    }
    // A row of strokes before the first bull's face.
    for k in 0..5 {
        let p = Vec2::new(8.25 + 0.09 * k as f32, 2.35 - 0.04 * k as f32);
        line(
            s,
            wall,
            ink.on(RED, 3),
            &[p, p + Vec2::new(0.05, 0.16)],
            0.03,
        );
    }
}

/// The far wall: two more bulls, heading deeper, with red cows between.
fn hall_right<F: Fn(Colour) -> Colour>(s: &mut Site, ink: &Inks<F>) {
    let wall = &CAVE.wall(Side::Right, HALL[1]);
    ink.stains(
        s,
        wall,
        &[
            [1.4, 2.7, 0.4],
            [4.6, 1.2, 0.45],
            [8.4, 2.4, 0.5],
            [12.9, 2.2, 0.45],
            [15.2, 1.1, 0.4],
        ],
    );
    ink.bull(s, wall, pose(0.75, 0.3, 4.4));
    ink.bull(s, wall, pose(6.3, 0.06, 5.2));
    let cow = |s: &mut Site, at: Pose| {
        let (red, line) = (ink.on(RED, 7), ink.on(BROWN, 8));
        draw(s, wall, &AUROCHS, at, [Some(red), Some(line)]);
    };
    cow(s, pose(3.5, 0.08, 2.3));
    cow(s, pose(5.3, 0.06, 1.0));
    cow(s, pose(9.7, 0.1, 2.4));
    cow(s, pose(12.7, 0.9, 2.2));
    for (x, y, size, colour) in [
        (12.4, 0.15, 0.6, BLACK),
        (13.5, 0.1, 0.62, BLACK),
        (14.6, 0.15, 0.6, RED),
        (15.6, 0.3, 0.6, BLACK),
    ] {
        ink.deer(s, wall, colour, pose(x, y, size));
    }
    ink.horse(s, wall, OCHRE, 2, pose(15.0, 1.7, 1.6));
}

/// The Axial Gallery: red cows and yellow horses down both walls, signs between them, and the
/// horse that falls backward at its end.
fn gallery<F: Fn(Colour) -> Colour>(s: &mut Site, ink: &Inks<F>) {
    let left = &CAVE.wall(Side::Left, GALLERY[0]);
    let right = &CAVE.wall(Side::Right, GALLERY[1]);
    let cow = |s: &mut Site, wall: &Wall, at: Pose| {
        let (red, black) = (ink.on(RED, 1), ink.on(BLACK, 2));
        draw(s, wall, &AUROCHS, at, [Some(red), Some(black)]);
    };
    cow(s, left, pose(2.6, 0.35, 2.5).facing_right());
    ink.horse(s, left, OCHRE, 1, pose(3.4, 0.3, 1.5));
    ink.horse(s, left, OCHRE, 1, pose(5.2, 0.45, 1.5));
    // The great black bull.
    draw(
        s,
        left,
        &AUROCHS,
        pose(7.2, 0.12, 2.8),
        [Some(ink.on(BLACK, 1)), Some(ink.on(BLACK, 1))],
    );
    ink.horse(s, left, BROWN, 1, pose(10.8, 0.4, 1.4));
    // Upside down, its legs in the air.
    ink.horse(s, left, OCHRE, 1, pose(13.6, 1.6, 1.4).turned(PI));

    ink.horse(s, right, OCHRE, 1, pose(1.2, 0.3, 1.4));
    // Two ibexes face each other across a grid.
    for at in [pose(4.6, 0.5, 1.0).facing_right(), pose(5.5, 0.5, 1.0)] {
        let (body, horns) = (ink.on(BROWN, 1), ink.on(BLACK, 2));
        draw(s, right, &IBEX, at, [Some(body), Some(horns)]);
    }
    grid(s, right, ink.on(RED, 1), Vec2::new(4.85, 0.6));
    // The cow that leaps over a row of small horses.
    let leap = pose(7.4, 0.75, 2.4).turned(-0.12);
    draw(
        s,
        right,
        &AUROCHS,
        leap,
        [Some(ink.on(RED, 2)), Some(ink.on(BLACK, 3))],
    );
    for k in 0..4 {
        let at = pose(7.3 + 0.75 * k as f32, 0.05, 0.62);
        ink.horse(s, right, BROWN, 0, at);
    }
    ink.horse(s, right, OCHRE, 1, pose(10.8, 0.4, 1.5));
    cow(s, right, pose(12.6, 0.3, 1.9));
    for wall in [left, right] {
        for k in 0..9 {
            let p = Vec2::new(6.9 + 0.13 * k as f32, 0.12);
            dab(s, wall, ink.on(BLACK, 1), p, 0.035, 400 + k as u32);
        }
    }
}

/// A ruled rectangle, one of the cave's signs.
fn grid(s: &mut Site, wall: &Wall, ink: Ink, at: Vec2) {
    let size = Vec2::new(0.42, 0.34);
    for k in 0..4 {
        let t = k as f32 / 3.0;
        let (across, up) = (Vec2::new(size.x * t, 0.0), Vec2::new(0.0, size.y * t));
        line(
            s,
            wall,
            ink,
            &[at + across, at + across + size * Vec2::Y],
            0.025,
        );
        line(s, wall, ink, &[at + up, at + up + size * Vec2::X], 0.025);
    }
}

/// A great bull's body and head; [`BULL_LEGS`] go under it.
const BULL: Figure = Figure {
    fills: &[&[
        [0.0, 0.335],
        [0.02, 0.375],
        [0.05, 0.44],
        [0.075, 0.505],
        [0.115, 0.525],
        [0.18, 0.54],
        [0.28, 0.585],
        [0.38, 0.565],
        [0.50, 0.55],
        [0.66, 0.565],
        [0.82, 0.59],
        [0.93, 0.565],
        [0.975, 0.48],
        [0.97, 0.34],
        [0.90, 0.25],
        [0.78, 0.225],
        [0.62, 0.175],
        [0.44, 0.165],
        [0.31, 0.17],
        [0.225, 0.235],
        [0.19, 0.33],
        [0.165, 0.365],
        [0.12, 0.345],
        [0.06, 0.31],
        [0.02, 0.305],
    ]],
    lines: &[
        (
            0.014,
            &[
                [0.075, 0.49],
                [0.01, 0.485],
                [-0.045, 0.52],
                [-0.065, 0.58],
                [-0.045, 0.64],
            ],
        ),
        (
            0.014,
            &[
                [0.105, 0.52],
                [0.105, 0.57],
                [0.085, 0.63],
                [0.035, 0.66],
                [-0.015, 0.65],
            ],
        ),
        (0.012, &[[0.13, 0.525], [0.15, 0.57], [0.155, 0.60]]),
        (
            0.013,
            &[[0.965, 0.52], [1.02, 0.46], [1.045, 0.32], [1.04, 0.16]],
        ),
        (0.010, &[[0.30, 0.27], [0.34, 0.31], [0.37, 0.32]]),
        (0.010, &[[0.0, 0.335], [0.03, 0.345]]),
    ],
};

const BULL_LEGS: Figure = Figure {
    fills: &[
        &[
            [0.215, 0.255],
            [0.29, 0.18],
            [0.25, 0.11],
            [0.195, 0.02],
            [0.15, 0.0],
            [0.185, 0.10],
        ],
        &[
            [0.32, 0.19],
            [0.39, 0.18],
            [0.37, 0.10],
            [0.375, 0.0],
            [0.325, 0.0],
            [0.335, 0.10],
        ],
        &[
            [0.78, 0.24],
            [0.90, 0.27],
            [0.875, 0.13],
            [0.90, 0.0],
            [0.845, 0.0],
            [0.83, 0.12],
        ],
        &[
            [0.89, 0.26],
            [0.972, 0.36],
            [0.955, 0.15],
            [0.99, 0.01],
            [0.94, 0.0],
            [0.91, 0.13],
        ],
    ],
    lines: &[],
};

/// The dapples on a bull's face, and its eye.
const DAPPLES: &[[f32; 2]] = &[
    [0.088, 0.445],
    [0.094, 0.448],
    [0.06, 0.415],
    [0.075, 0.395],
    [0.10, 0.405],
    [0.12, 0.43],
    [0.115, 0.465],
    [0.135, 0.49],
    [0.05, 0.375],
    [0.085, 0.365],
    [0.15, 0.45],
    [0.11, 0.38],
];

/// The stiff black mane laid along the neck of [`HORSE`].
pub(super) const MANE: Figure = Figure {
    fills: &[&[
        [0.13, 0.92],
        [0.17, 0.95],
        [0.21, 0.89],
        [0.29, 0.83],
        [0.37, 0.71],
        [0.33, 0.68],
        [0.25, 0.75],
        [0.17, 0.84],
    ]],
    lines: &[],
};

/// The "unicorn": a heavy-bellied beast with two straight horns.
const UNICORN: Figure = Figure {
    fills: &[&[
        [0.0, 0.62],
        [0.06, 0.70],
        [0.13, 0.74],
        [0.21, 0.70],
        [0.32, 0.66],
        [0.55, 0.63],
        [0.80, 0.66],
        [0.95, 0.58],
        [0.97, 0.42],
        [0.91, 0.24],
        [0.91, 0.0],
        [0.85, 0.0],
        [0.82, 0.22],
        [0.70, 0.13],
        [0.52, 0.11],
        [0.38, 0.19],
        [0.35, 0.0],
        [0.29, 0.0],
        [0.27, 0.25],
        [0.20, 0.43],
        [0.13, 0.56],
        [0.05, 0.56],
    ]],
    lines: &[
        (0.016, &[[0.09, 0.73], [-0.26, 0.92]]),
        (0.016, &[[0.12, 0.74], [-0.20, 0.98]]),
        (0.016, &[[0.96, 0.52], [1.02, 0.44], [1.02, 0.34]]),
    ],
};

#[cfg(test)]
pub(super) const ALL: &[&Figure] = &[&BULL, &BULL_LEGS, &MANE, &UNICORN];
