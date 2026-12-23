//! The Chausath Yogini temple on the bare rock at Ranipur-Jharial: a ring 16.6 m across round a
//! pavilion of the dancing Shiva, with three small shrines beside it (rank 1195).
use super::figure::{Carved, Head, Hurt, Mount, Pose, Stand};
use super::laid::{Hole, Laid, chance, core, hold, sweep};
use super::*;

pub const ID: &str = "ranipur-jharial-yogini-temple";

const GRANITE: [Colour; 3] = [[139, 122, 104], [126, 110, 94], [151, 135, 116]];
/// The later stones that fill the south door.
const FILL: [Colour; 3] = [[112, 101, 91], [104, 93, 84], [120, 109, 98]];
const SHRINE: [Colour; 3] = [[148, 124, 100], [134, 112, 91], [159, 136, 111]];
const ROCK: Colour = [131, 121, 112];
const JOINT: Colour = [58, 50, 43];
const SLAB: Colour = [92, 80, 68];
/// The goddesses, newly carved and then weathered.
const CARVED: Colour = [186, 160, 126];
const WORN: Colour = [122, 108, 94];
const SHADE: Colour = [40, 35, 31];

/// The ring's middle in the model: the site's rectangle also takes in the shrines.
pub const RING: Vec2 = Vec2::new(-14., -6.);
const FLOOR: f32 = super::super::super::models::GROUND_TOP_M;
/// The wall's published faces, 16.6 m and 13.6 m across.
pub const OUTER: f32 = 8.3;
pub const INNER: f32 = 6.8;
const FACE: f32 = 8.14;
const WALL: f32 = FLOOR + 2.17;
const TOP: f32 = FLOOR + 2.45;
const FEET: f32 = FLOOR + 0.55;
const HEADS: f32 = FEET + 1.15;
const DEEP: f32 = 0.34;
/// Half the widths of the east and the south doors.
const EAST: f32 = 0.55;
const SOUTH: f32 = 0.45;
/// Yoginis between the east door and the south one. The other 49 go on to the east door again.
const FIRST: usize = 15;
/// The niches left empty by the two lost yoginis.
const LOST: [usize; 2] = [22, 51];

pub fn temple(s: &mut Site) {
    let old = s.phase != Some("goddesses");
    rock(s);
    let mut ring = Site {
        founded: false,
        m: Model::default(),
        lod: s.lod,
        phase: s.phase,
    };
    temple_ring(&mut ring, old);
    pavilion(&mut ring, old);
    s.m.extend_placed(ring.m, RING, 0.);
    // Each shrine: its middle, its plan, its height and its platform's.
    for (i, (at, plan, tall, dais)) in [
        ([7.7, -4.2], [3.05, 2.25], 4.8, 0.6),
        ([21.7, -2.6], [3.15, 2.4], 4.93, 0.85),
        ([7., 12.9], [1.9, 1.9], 3.7, 1.),
    ]
    .into_iter()
    .enumerate()
    {
        let mut one = Site {
            founded: false,
            m: Model::default(),
            lod: s.lod,
            phase: s.phase,
        };
        shrine(&mut one, plan, tall, dais, old && i == 1);
        s.m.extend_placed(one.m, at.into(), 0.);
    }
}

/// The bare rock the whole site stands on, swelling a little out of the ground.
fn rock(s: &mut Site) {
    let half = Vec2::new(27.8, 19.8);
    let n = s.steps(44, 24, 12);
    let edge = |i: usize| {
        let d = radial(i % n, n);
        // Between an ellipse and a rectangle, with a ragged rim.
        let square = (d.x.powi(4) + d.y.powi(4)).powf(-0.25);
        d * half * square * (0.95 + 0.05 * chance(3, i % n))
    };
    for i in 0..n {
        let b = s.m.part(ROCK);
        let (p, q) = (edge(i), edge(i + 1));
        let (a, c) = (p * 0.96, q * 0.96);
        let top = [Vec3::Y * FLOOR, point(a, FLOOR), point(c, FLOOR)];
        face(b, &top, Vec3::Y);
        let side = [
            point(a, FLOOR),
            point(c, FLOOR),
            point(q, 0.1),
            point(p, 0.1),
        ];
        face(b, &side, point(p + q, 1.));
    }
    for (x, z) in [(49., 18.), (45., 28.), (36., 33.)] {
        s.m.collide(Vec3::Y * FLOOR / 2., Vec3::new(x, FLOOR, z));
    }
}

/// The wall's arcs between its doors.
fn arcs(r: f32) -> [[f32; 2]; 2] {
    let south = PI / 2.;
    [
        [EAST / r, south - SOUTH / r],
        [south + SOUTH / r, TAU - EAST / r],
    ]
}

/// Each niche's middle, as an angle from the east door by the south, and its width.
pub fn niches() -> Vec<(f32, f32)> {
    let mut all = Vec::with_capacity(64);
    for ([a, b], n) in arcs(INNER).into_iter().zip([FIRST, 64 - FIRST]) {
        let post = 0.2 / INNER;
        let bay = (b - a - 2. * post) / n as f32;
        all.extend((0..n).map(|i| (a + post + bay * (i as f32 + 0.5), bay * INNER - 0.15)));
    }
    all
}

fn temple_ring(s: &mut Site, old: bool) {
    let g = FLOOR;
    let beds = [0.24, 0.56, 0.86, 1.2, 1.5, 1.86, 2.17].map(|y| g + y);
    let laid = Laid {
        tones: GRANITE,
        beds: &beds,
        long: 0.85,
        rough: 0.06,
        deep: 0.36,
        through: false,
        thin: false,
        gap: 0.02,
        seed: 31,
        fallen: None,
    };
    let holes: Vec<_> = niches()
        .iter()
        .map(|&(a, wide)| Hole::about(a * INNER, wide, [FEET, HEADS]))
        .collect();
    let within = [
        FLOOR,
        FLOOR + 0.28,
        FEET,
        FEET + 0.4,
        FEET + 0.8,
        HEADS,
        WALL,
    ];
    for i in 0..2 {
        let on = |r: f32| arcs(r)[i];
        laid.face(s, on(FACE).map(|a| a * FACE), &[], |u, y, d| {
            point(Vec2::from_angle(u / FACE) * (FACE + d), y)
        });
        Laid {
            beds: &within,
            rough: 0.03,
            long: 0.7,
            seed: 32,
            ..laid
        }
        .face(s, on(INNER).map(|a| a * INNER), &holes, |u, y, d| {
            point(Vec2::from_angle(u / INNER) * (INNER - d), y)
        });
        let kerb = [
            [7.7, 0.1],
            [OUTER + 0.1, 0.1],
            [OUTER, g + 0.24],
            [7.7, g + 0.24],
        ];
        sweep(s, GRANITE, &kerb, on(OUTER), 1.1);
        // The coping is rounded off by the rain.
        let coping = [
            [INNER - 0.04, WALL],
            [OUTER - 0.04, WALL],
            [OUTER - 0.02, WALL + 0.12],
            [OUTER - 0.22, TOP - 0.05],
            [7.6, TOP],
            [INNER + 0.14, TOP - 0.04],
            [INNER - 0.04, WALL + 0.13],
        ];
        sweep(s, GRANITE, &coping, on(INNER), 1.05);
        let deep = [INNER + DEEP + 0.05, FACE - 0.34];
        core(s, JOINT, deep, on(INNER + 0.4), [0.2, WALL]);
        hold(s, [INNER + DEEP, OUTER], on(INNER), [0., TOP]);
        hold(s, [INNER, INNER + DEEP], on(INNER), [0., FEET]);
        hold(s, [INNER, INNER + DEEP], on(INNER), [HEADS, TOP]);
        jambs(s, on(INNER));
    }
    for (i, (a, wide)) in niches().into_iter().enumerate() {
        niche(s, old, i, a, wide);
    }
    if old {
        // The south door, filled with other stones.
        let span = [PI / 2. - SOUTH / INNER, PI / 2. + SOUTH / INNER];
        for (r, sign, seed) in [(FACE - 0.1, 1., 41), (INNER + 0.1, -1., 42)] {
            let fill = Laid {
                tones: FILL,
                beds: &beds[..],
                long: 0.4,
                seed,
                ..laid
            };
            fill.face(s, span.map(|a| a * r), &[], |u, y, d| {
                point(Vec2::from_angle(u / r) * (r + sign * d), y - 0.1)
            });
        }
        s.block(FILL[1], [0., 7.5, 1.1, 1.2], 0.2, FLOOR + 0.3);
        s.m.collide(Vec3::new(0., WALL / 2., 7.5), Vec3::new(1.1, WALL, 1.4));
    }
    // Steps up to the east door's sill.
    s.block(GRANITE[2], [7.6, 0., 1.6, 2. * EAST], 0.2, FLOOR + 0.2);
    s.block(GRANITE[1], [8.62, 0., 0.45, 1.5], 0.2, FLOOR + 0.12);
}

/// Upright slabs that end the wall at each side of a door.
fn jambs(s: &mut Site, [a, b]: [f32; 2]) {
    for (end, aside) in [(a, 1.), (b, -1.)] {
        let out = Vec2::from_angle(end);
        let along = out.perp() * aside;
        let at = |r: f32, w: f32| out * r + along * w;
        let outline = [
            at(INNER + 0.02, -0.03),
            at(FACE, -0.03),
            at(FACE, 0.2),
            at(INNER + 0.02, 0.2),
        ];
        let part = s.m.part(GRANITE[2]);
        prism(part, &outline, 0.2, WALL, true);
    }
}

/// A dancer against her slab. All of them dance alike, and differ in their arms and heads.
fn niche(s: &mut Site, old: bool, i: usize, a: f32, wide: f32) {
    let out = Vec2::from_angle(a);
    let back = out * (INNER + DEEP);
    let half = out.perp() * wide / 2.;
    face(
        s.m.part(SLAB),
        &[
            point(back - half, FEET),
            point(back + half, FEET),
            point(back + half, HEADS),
            point(back - half, HEADS),
        ],
        point(-out, 0.),
    );
    if old && LOST.contains(&i) {
        return;
    }
    let luck = 500 + i as u32;
    let head = match i % 9 {
        3 => Head::Lion,
        5 => [Head::Elephant, Head::Boar, Head::Buffalo][i / 9 % 3],
        7 => [Head::Snake, Head::Monkey][i / 9 % 2],
        _ => Head::Woman,
    };
    let carved = Carved {
        pose: if chance(luck, 1) > 0.8 {
            Pose::Lunge
        } else {
            Pose::Dance
        },
        head,
        arms: [2, 4, 4, 6, 8][(chance(luck, 2) * 4.99) as usize],
        mount: Mount::Block,
        luck,
        hurt: Hurt::Whole,
        lean: false,
    };
    let stand = Stand {
        // Their slabs have no beasts, only a sill, half of which the wall hides.
        feet: point(out * (INNER + 0.2), FEET - 0.1),
        toward: -out,
        tall: HEADS - FEET + 0.03,
    };
    stand.set(s, if old { WORN } else { CARVED }, &carved);
}

/// The pavilion: four pillars and a stone roof over the dancing Shiva.
fn pavilion(s: &mut Site, old: bool) {
    let g = FLOOR;
    s.block(GRANITE[1], [0., 0., 3.1, 3.1], 0.2, g + 0.28);
    s.block(GRANITE[0], [0., 0., 2.9, 2.9], g + 0.28, g + 0.55);
    let foot = g + 0.55;
    let head = foot + 1.4;
    for x in [-1.05, 1.05] {
        for z in [-1.05, 1.05] {
            s.block(GRANITE[2], [x, z, 0.5, 0.5], foot, foot + 0.16);
            s.block(GRANITE[0], [x, z, 0.38, 0.38], foot + 0.16, head);
            s.block(GRANITE[2], [x, z, 0.94, 0.4], head, head + 0.13);
            s.block(GRANITE[1], [x, z, 0.4, 0.94], head + 0.13, head + 0.25);
        }
    }
    let eaves = head + 0.25;
    for z in [-1.05, 1.05] {
        s.block(GRANITE[0], [0., z, 2.6, 0.42], eaves, eaves + 0.2);
    }
    for (i, tone) in GRANITE.into_iter().enumerate() {
        let x = (i as f32 - 1.) * 1.03;
        s.block(tone, [x, 0., 1.01, 3.05], eaves + 0.2, eaves + 0.38);
    }
    s.taper(
        GRANITE[1],
        [0., 0., 2.7, 2.7],
        eaves + 0.38,
        eaves + 0.6,
        [1.3, 1.3],
    );
    s.block(GRANITE[2], [0., 0., 0.8, 0.8], eaves + 0.6, eaves + 0.72);

    // Shiva's slab, with his bull and Ganesha at his feet.
    let stone = if old { WORN } else { CARVED };
    s.block(SLAB, [-0.3, 0., 0.2, 1.05], foot, foot + 1.36);
    let dancer = |pose, head, arms, mount, luck| Carved {
        pose,
        head,
        arms,
        mount,
        luck,
        hurt: Hurt::Whole,
        lean: false,
    };
    for (z, tall, y, carved) in [
        (
            0.,
            1.3,
            0.04,
            dancer(Pose::Dance, Head::Three, 8, Mount::Block, 600),
        ),
        (
            0.37,
            0.4,
            0.,
            dancer(Pose::Seat, Head::Elephant, 4, Mount::Block, 601),
        ),
    ] {
        Stand {
            feet: Vec3::new(-0.15, foot + y, z),
            toward: Vec2::X,
            tall,
        }
        .set(s, stone, &carved);
    }
    if s.full() {
        let bull = super::figure::bull();
        s.m.smooth_part(stone).append_with(&bull, |p| {
            Vec3::new(-0.12 + p.z, foot + p.y * 1.7, -0.37 - p.x * 1.1)
        });
    }
}

/// A small stone shrine with a curved tower of stepped courses, its door to the east.
fn shrine(s: &mut Site, [long, wide]: [f32; 2], tall: f32, dais: f32, broken: bool) {
    let g = FLOOR;
    let base = g + dais;
    s.block(
        SHRINE[1],
        [0., 0., long + 1.1, wide + 1.1],
        0.2,
        g + dais * 0.55,
    );
    s.block(
        SHRINE[0],
        [0., 0., long + 0.9, wide + 0.9],
        g + dais * 0.55,
        base,
    );
    s.block(
        SHRINE[2],
        [long / 2. + 0.8, 0., 0.6, 0.9],
        0.2,
        g + dais * 0.5,
    );
    // The square cell stands at the back of the plan, the shallow porch before it.
    let x = (wide - long) / 2.;
    let hall = base + tall * 0.36;
    // Each course is a square with two offsets on every side.
    let step = |s: &mut Site, tone: Colour, w: f32, lo: f32, hi: f32| {
        s.block(tone, [x, 0., w * 0.9, w * 0.9], lo, hi);
        if s.near() {
            s.block(tone, [x, 0., w * 0.965, w * 0.66], lo, hi);
            s.block(tone, [x, 0., w * 0.66, w * 0.965], lo, hi);
        }
        if s.full() {
            s.block(tone, [x, 0., w, w * 0.36], lo, hi);
            s.block(tone, [x, 0., w * 0.36, w], lo, hi);
        }
    };
    let beds = [0., 0.07, 0.14, 0.2, 0.84, 0.91, 1.];
    for (i, b) in beds.windows(2).enumerate() {
        let w = [1., 0.94, 0.98, 0.88, 0.95, 1.][i];
        let y = |t: f32| base + (hall - base) * t;
        step(s, SHRINE[i % 3], wide * w, y(b[0]), y(b[1]));
    }
    let n = s.steps(11, 7, 4);
    let crown = base + tall * 0.86;
    for i in 0..n {
        if broken && i + 2 > n {
            break;
        }
        let t = i as f32 / n as f32;
        let w = wide * 0.94 * (1. - 0.12 * t - 0.36 * t * t * t);
        let y = |i: usize| hall + (crown - hall) * i as f32 / n as f32;
        let bed = 0.24 * (y(1) - y(0));
        step(s, SHRINE[(i + 1) % 3], w * 0.94, y(i), y(i) + bed);
        step(s, SHRINE[i % 3], w, y(i) + bed, y(i + 1));
    }
    if !broken {
        s.turn(
            SHRINE[1],
            [x, 0.],
            &[(wide * 0.2, crown), (wide * 0.2, crown + 0.12)],
        );
        amalaka(
            s,
            SHRINE[2],
            Vec2::new(x, 0.),
            crown + 0.1,
            wide * 0.36,
            tall * 0.1,
        );
        s.turn(
            SHRINE[2],
            [x, 0.],
            &[
                (wide * 0.17, base + tall * 0.95),
                (wide * 0.09, base + tall * 0.985),
                (0., base + tall),
            ],
        );
    }
    // The porch: two piers, a lintel and a stepped gable over the dark of the door.
    let front = long / 2.;
    let back = x + wide * 0.44;
    let mid = (front + back) / 2.;
    let deep = front - back;
    let door = base + (hall - base) * 0.8;
    for side in [-1., 1.] {
        s.block(
            SHRINE[2],
            [mid, side * wide * 0.25, deep, wide * 0.16],
            base,
            door,
        );
    }
    s.block(SHADE, [back + 0.02, 0., 0.06, wide * 0.34], base, door);
    s.block(SHRINE[0], [mid, 0., deep + 0.08, wide * 0.72], door, hall);
    for (i, tone) in SHRINE.into_iter().enumerate() {
        let t = i as f32;
        s.block(
            tone,
            [
                mid - 0.05 * t,
                0.,
                deep * (1. - 0.12 * t),
                wide * (0.6 - 0.14 * t),
            ],
            hall + 0.2 * t,
            hall + 0.2 * (t + 1.),
        );
    }
}

/// The ribbed stone cushion on a tower's neck.
pub fn amalaka(s: &mut Site, c: Colour, at: Vec2, y: f32, r: f32, tall: f32) {
    let n = s.steps(28, 16, 8);
    let rib = |i: usize| if i.is_multiple_of(2) { 1. } else { 0.86 };
    for (lo, hi, a, b) in [
        (0., 0.32, 0.72, 1.),
        (0.32, 0.68, 1., 1.),
        (0.68, 1., 1., 0.68),
    ] {
        for i in 0..n {
            let edge = |i: usize, t: f32, w: f32| {
                point(at + radial(i % n, n) * r * w * rib(i), y + tall * t)
            };
            let side = [
                edge(i, lo, a),
                edge(i + 1, lo, a),
                edge(i + 1, hi, b),
                edge(i, hi, b),
            ];
            face(s.m.part(c), &side, point(radial(2 * i + 1, 2 * n), 0.));
        }
    }
    let lid: Vec<Vec3> = (0..n)
        .map(|i| point(at + radial(i, n) * r * 0.68 * rib(i), y + tall))
        .collect();
    let b = s.m.part(c);
    for i in 0..n {
        face(b, &[point(at, y + tall), lid[i], lid[(i + 1) % n]], Vec3::Y);
    }
    s.m.collide(point(at, y + tall / 2.), Vec3::new(1.5 * r, tall, 1.5 * r));
}
