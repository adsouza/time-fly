//! The Chausath Yogini temple at Hirapur: 10.5 m across with its porch and 2.1 m high (rank 1194).
use super::figure::{Carved, Head, Hurt, Mount, Pose, Stand, clothe};
use super::laid::{Hole, Laid, chance, core, hold, sweep};
use super::*;

pub const ID: &str = "hirapur-yogini-temple";

const SAND: [Colour; 3] = [[176, 146, 108], [163, 132, 97], [187, 159, 121]];
const PLINTH: [Colour; 3] = [[142, 108, 80], [131, 98, 73], [151, 118, 89]];
const FLAG: [Colour; 3] = [[158, 141, 118], [147, 131, 110], [167, 151, 128]];
const JOINT: Colour = [66, 52, 41];
/// The black chlorite of the figures inside, and of the slabs they stand before.
const CHLORITE: Colour = [114, 118, 114];
const SLAB: Colour = [56, 58, 58];
/// The yellowish sandstone of the figures outside.
const YELLOW: Colour = [196, 166, 118];
const CLOTH: Colour = [178, 34, 38];
const MARIGOLD: Colour = [228, 142, 32];
const WEED: Colour = [92, 118, 58];

/// The paved ground round the temple, and the floor inside it.
const GROUND: f32 = super::super::super::models::GROUND_TOP_M;
const FLOOR: f32 = GROUND + 0.07;
/// The wall's faces and top.
const OUTER: f32 = 4.4;
const INNER: f32 = 3.55;
const WALL: f32 = GROUND + 1.95;
const TOP: f32 = GROUND + 2.1;
/// The porch: half its width, its front, and half the width and the height of its door.
const PORCH: f32 = 1.42;
const FRONT: f32 = 5.66;
const DOOR: f32 = 0.43;
const LINTEL: f32 = FLOOR + 1.5;
/// Where the porch leaves the ring, as an angle.
const LEAVES: f32 = 0.329;
/// The first and last niches' ends, as angles from the door.
const JAMB: f32 = 0.165;
/// The niches' feet and heads, and the goddess's of the shrine.
const FEET: f32 = GROUND + 0.4;
const HEADS: f32 = FEET + 0.6;
const HIGH: f32 = FEET + 0.86;
const DEEP: f32 = 0.18;
/// The hall in the middle: half its width, the top of its plinth and its own top.
const HALL: f32 = 1.2;
const DAIS: f32 = GROUND + 0.5;
const CROWN: f32 = GROUND + 2.75;
const SPRING: f32 = DAIS + 1.1;
const ARCH: f32 = 0.42;

/// How the temple stands.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Age {
    New,
    /// Forgotten in the woods, its upper courses down.
    Fallen,
    Restored,
}

/// The sixty yoginis of the ring in their order, clockwise from the left of the door as one goes
/// in: how each stands, her head, her arms and her mount.
#[rustfmt::skip]
const YOGINIS: [(Pose, Head, usize, Mount); 60] = {
    use Head::*;
    use Mount as M;
    use Pose::*;
    [
        (Bent, Woman, 4, M::Man),
        (Knee, Woman, 2, M::Man),
        (Foot, Woman, 2, M::Elephant),
        (Lunge, Woman, 4, M::Low),
        (Easy, Woman, 2, M::Lotus),
        (Straight, Woman, 2, M::Waves),
        (Straight, Woman, 4, M::Fish),
        (Lunge, Woman, 2, M::Elephant),
        (Easy, Boar, 4, M::Horned),
        (Easy, Woman, 2, M::Snake),
        (Easy, Monkey, 4, M::Camel),
        (Easy, Woman, 2, M::Bird),
        (Bent, Woman, 2, M::Beast(12)),
        (Easy, Woman, 2, M::Drum),
        (Bent, Woman, 2, M::Man),
        (Straight, Woman, 4, M::Fish),
        (Easy, Woman, 4, M::Severed),
        (Easy, Buffalo, 2, M::Block),
        (Bent, Woman, 2, M::Low),
        (Dance, Woman, 2, M::Beast(14)),
        (Foot, Woman, 2, M::Beast(12)),
        (Easy, Woman, 4, M::Snake),
        (Easy, Woman, 2, M::Waves),
        (Dance, Woman, 2, M::Jars),
        (Easy, Boar, 2, M::Lotus),
        (Easy, Lion, 4, M::Lotus),
        (Easy, Woman, 2, M::Lotus),
        (Easy, Woman, 2, M::Block),
        (Straight, Woman, 2, M::Lotus),
        (Easy, Woman, 2, M::Bird),
        (Straight, Woman, 10, M::Lotus),
        (Knee, Woman, 2, M::Man),
        (Bent, Woman, 2, M::Low),
        (Easy, Snake, 4, M::Block),
        (Knee, Woman, 2, M::Cot),
        (Easy, Woman, 2, M::Horned),
        (Straight, Woman, 2, M::Bird),
        (Straight, Elephant, 2, M::Horse),
        (Bow, Woman, 2, M::Beast(8)),
        (Dance, Woman, 4, M::Low),
        (Easy, Woman, 4, M::Horned),
        (Knee, Woman, 4, M::Beast(8)),
        (Easy, Woman, 2, M::Bird),
        (Easy, Woman, 2, M::Beast(14)),
        (Straight, Woman, 4, M::Jars),
        (Easy, Woman, 2, M::Man),
        (Easy, Woman, 4, M::Lotus),
        (Easy, Woman, 2, M::Block),
        (Easy, Woman, 2, M::Shell),
        (Straight, Three, 4, M::Block),
        (Easy, Woman, 2, M::Cot),
        (Easy, Woman, 2, M::Horned),
        (Straight, Woman, 2, M::Bird),
        (Easy, Woman, 2, M::Cot),
        (Easy, Woman, 2, M::Horned),
        (Bent, Gaunt, 4, M::Horned),
        (Bent, Woman, 2, M::Horned),
        (Bent, Woman, 4, M::Fish),
        (Straight, Woman, 2, M::Bird),
        (Straight, Woman, 2, M::Horse),
    ]
};
/// Mahamaya, the shrine's own goddess, faces the door.
pub const MAHAMAYA: usize = 30;

/// Each niche's middle (an angle from the door) and width.
pub fn niches() -> [(f32, f32); 60] {
    let run = (TAU - 2. * JAMB) * INNER;
    let wide = 0.62;
    let pitch = (run - wide) / 59.;
    std::array::from_fn(|i| {
        let before = pitch * i as f32 + if i > MAHAMAYA { wide - pitch } else { 0. };
        let bay = if i == MAHAMAYA { wide } else { pitch };
        let share = if i == MAHAMAYA { 0.48 } else { 0.265 };
        (JAMB + (before + bay / 2.) / INNER, share)
    })
}

/// The nine Katyayanis' places in the outer face.
fn guards() -> [f32; 9] {
    std::array::from_fn(|i| (40. + 35. * i as f32).to_radians())
}

pub fn temple(s: &mut Site) {
    let age = match s.phase {
        Some("goddesses") => Age::New,
        Some("forgotten") => Age::Fallen,
        _ => Age::Restored,
    };
    grounds(s, age);
    ring(s, age);
    porch(s, age);
    hall(s, age);
}

fn grounds(s: &mut Site, age: Age) {
    let around = [0., TAU];
    let tones = if age == Age::Restored { FLAG } else { PLINTH };
    // Inside, a floor of flags; outside, a paved walk since the repairs and bare earth before.
    for r in [[0.02, 1.3], [1.3, 2.45], [2.45, INNER + 0.1]] {
        slabs(s, FLAG, r, around, FLOOR);
    }
    s.block(FLAG[0], [4.6, 0., 2.6, DOOR * 2. + 0.1], 0., FLOOR);
    if age == Age::Restored {
        for r in [[4.5, 5.45], [5.45, 6.3]] {
            slabs(s, tones, r, around, GROUND);
        }
    }
    if age == Age::Fallen {
        rubble(s);
    }
    for i in 0..18 {
        let a = TAU * (i as f32 + 0.5) / 18.;
        let p = Vec2::from_angle(a) * (INNER / 2.);
        s.m.collide(point(p, FLOOR / 2.), Vec3::new(1.3, FLOOR, 1.3));
    }
}

/// A flat ring of paving with its top at `top`.
fn slabs(s: &mut Site, tones: [Colour; 3], r: [f32; 2], arc: [f32; 2], top: f32) {
    let section = [[r[0], 0.2], [r[1], 0.2], [r[1], top], [r[0], top]];
    sweep(s, tones, &section, arc, 0.8);
}

/// Fallen blocks and the green that grew over them.
fn rubble(s: &mut Site) {
    if !s.near() {
        return;
    }
    for i in 0..46 {
        let a = TAU * chance(11, i);
        let inside = i % 3 == 0;
        let r = if inside {
            1.7 + 1.3 * chance(12, i)
        } else {
            4.85 + 1.5 * chance(12, i)
        };
        if a.sin().abs() < 0.25 && a.cos() > 0. {
            continue;
        }
        let p = Vec2::from_angle(a) * r;
        let size = Vec3::new(0.42, 0.2, 0.26) * (0.6 + 0.6 * chance(13, i));
        let lie = Quat::from_euler(EulerRot::YXZ, 9. * chance(14, i), 0.5 * chance(15, i), 0.2);
        let y = if inside { FLOOR } else { GROUND - 0.15 } + size.y * 0.35;
        s.m.part(SAND[i % 3]).cuboid(point(p, y), size, lie);
        s.m.collide(point(p, y), size * 0.9);
    }
    for i in 0..90 {
        let a = TAU * chance(21, i);
        let r = [2.2, 3.3, 4.75, 5.4][i % 4] + 0.3 * chance(22, i);
        let foot = point(Vec2::from_angle(a) * r, GROUND - 0.1);
        let lean = Vec2::from_angle(9. * chance(23, i)) * 0.12;
        let tall = 0.25 + 0.4 * chance(24, i);
        for k in 0..3 {
            let turn = Vec2::from_angle(k as f32 * 2.1).rotate(lean);
            let across = turn.perp() * 0.3;
            let b = s.m.part(WEED);
            let blade = [
                foot - point(across, 0.),
                foot + point(across, 0.),
                foot + point(turn, tall),
            ];
            b.add(&blade, &[[0, 1, 2], [2, 1, 0]]);
        }
    }
}

/// The highest a wall still stands, `u` metres along it from the door.
fn left(u: f32) -> f32 {
    WALL - 0.42 + 0.35 * (u * 0.9).sin() + 0.25 * (u * 2.3 + 1.).sin()
}

fn laid(age: Age, beds: &[f32], seed: u32) -> Laid<'_> {
    Laid {
        tones: SAND,
        beds,
        long: 0.42,
        rough: 0.012,
        deep: 0.2,
        through: age == Age::Fallen,
        thin: false,
        gap: 0.008,
        seed,
        fallen: (age == Age::Fallen).then_some(left),
    }
}

fn ring(s: &mut Site, age: Age) {
    let porch = [LEAVES, TAU - LEAVES];
    let whole = [JAMB, TAU - JAMB];
    let g = GROUND;
    for (r, y) in [
        (4.7, [0.1, g + 0.26]),
        (4.6, [g + 0.26, g + 0.38]),
        (4.5, [g + 0.38, g + 0.48]),
    ] {
        let section = [
            [4.1, y[0]],
            [r, y[0]],
            [r, y[1] - 0.03],
            [r - 0.03, y[1]],
            [4.1, y[1]],
        ];
        sweep(s, PLINTH, &section, porch, 0.75);
    }
    let beds = [0.48, 0.66, 0.92, 1.18, 1.46, 1.7, 1.95].map(|y| g + y);
    let guards = guards();
    let holes = guards.map(|a| Hole::about(a * OUTER, 0.44, [beds[1], beds[4]]));
    laid(age, &beds, 1).face(s, porch.map(|a| a * OUTER), &holes, |u, y, d| {
        point(Vec2::from_angle(u / OUTER) * (OUTER + d), y)
    });
    for (i, a) in guards.into_iter().enumerate() {
        guard(s, i, a, [beds[1], beds[4]]);
    }

    let niches = niches();
    let mut holes = niches.map(|(a, wide)| Hole::about(a * INNER, wide, [FEET, HEADS]));
    holes[MAHAMAYA].y[1] = HIGH;
    let beds = [
        FLOOR,
        FEET - 0.15,
        FEET,
        HEADS,
        HIGH,
        1.46 + g,
        1.7 + g,
        WALL,
    ];
    laid(age, &beds, 2).face(s, whole.map(|a| a * INNER), &holes, |u, y, d| {
        point(Vec2::from_angle(u / INNER) * (INNER - d), y)
    });
    // The ledge over the niches, broken by the shrine's taller one.
    let ledge = [
        [INNER + 0.1, HEADS],
        [INNER - 0.1, HEADS + 0.02],
        [INNER - 0.1, HEADS + 0.07],
        [INNER + 0.1, HEADS + 0.1],
    ];
    let (a, wide) = niches[MAHAMAYA];
    let shrine = (wide / 2. + 0.03) / INNER;
    for arc in [[JAMB, a - shrine], [a + shrine, TAU - JAMB]] {
        sweep(s, SAND, &ledge, arc, 0.35);
    }
    let low = if age == Age::Fallen {
        WALL - 0.75
    } else {
        WALL
    };
    let filling = if age == Age::Fallen { PLINTH[1] } else { JOINT };
    core(
        s,
        filling,
        [INNER + DEEP + 0.04, OUTER - 0.19],
        porch,
        [0.2, low],
    );
    for (i, (a, wide)) in niches.into_iter().enumerate() {
        niche(s, age, i, a, wide);
    }

    let coping = [
        [INNER - 0.08, WALL],
        [OUTER + 0.1, WALL],
        [OUTER + 0.24, WALL + 0.05],
        [OUTER + 0.24, TOP - 0.03],
        [OUTER + 0.16, TOP],
        [INNER - 0.08, TOP],
    ];
    if age != Age::Fallen {
        sweep(s, SAND, &coping, porch, 0.62);
    }
    let top = if age == Age::Fallen { WALL - 0.3 } else { TOP };
    hold(s, [INNER + 0.18, OUTER + 0.1], porch, [0., top]);
    hold(s, [INNER, INNER + 0.18], whole, [0., FEET]);
    hold(s, [INNER - 0.06, INNER + 0.18], whole, [HIGH, top]);
    hold(s, [OUTER, 4.7], porch, [0., g + 0.4]);
}

/// The slab at a niche's back and the goddess before it.
fn niche(s: &mut Site, age: Age, i: usize, a: f32, wide: f32) {
    let out = Vec2::from_angle(a);
    let high = if i == MAHAMAYA { HIGH } else { HEADS };
    let back = out * (INNER + DEEP);
    let half = out.perp() * wide / 2.;
    face(
        s.m.part(SLAB),
        &[
            point(back - half, FEET),
            point(back + half, FEET),
            point(back + half, high),
            point(back - half, high),
        ],
        point(-out, 0.),
    );
    let (pose, head, arms, mount) = YOGINIS[i];
    let carved = Carved {
        pose,
        head,
        arms,
        mount,
        luck: 100 + i as u32,
        hurt: Hurt::Whole,
        lean: false,
    };
    let stand = Stand {
        feet: point(out * (INNER + 0.105), FEET),
        toward: -out,
        tall: (high - FEET) * 0.93,
    };
    stand.set(s, CHLORITE, &carved);
    // Those who are worshipped today are dressed.
    if age == Age::Restored && i == MAHAMAYA {
        clothe(s, &stand, CLOTH, MARIGOLD);
    }
}

/// A Katyayani in the outer face, on a severed head and under a parasol.
fn guard(s: &mut Site, i: usize, a: f32, [lo, hi]: [f32; 2]) {
    let out = Vec2::from_angle(a);
    let half = out.perp() * 0.22;
    let back = out * (OUTER - 0.16);
    let corner = |side: f32, y: f32| point(back + half * side, y);
    face(
        s.m.part(PLINTH[1]),
        &[
            corner(-1., lo),
            corner(1., lo),
            corner(1., hi),
            corner(-1., hi),
        ],
        point(out, 0.),
    );
    let stand = Stand {
        feet: point(out * (OUTER - 0.08), lo),
        toward: out,
        tall: (hi - lo) * 0.84,
    };
    let carved = Carved {
        pose: [Pose::Easy, Pose::Straight, Pose::Bent][i % 3],
        head: Head::Woman,
        arms: 2,
        mount: Mount::Severed,
        luck: 300 + i as u32,
        hurt: Hurt::Whole,
        lean: false,
    };
    stand.set(s, YELLOW, &carved);
    if s.full() {
        let y = hi - 0.09;
        let c = out * (OUTER - 0.06);
        s.m.part(YELLOW).add(
            &std::array::from_fn::<_, 9, _>(|k| {
                if k == 8 {
                    point(c, y + 0.075)
                } else {
                    point(c + radial(k, 8) * 0.15, y)
                }
            }),
            &std::array::from_fn::<_, 8, _>(|k| [(k + 1) % 8, k, 8]),
        );
    }
}

/// The porch on the east with its two door guardians, and two more figures inside it.
fn porch(s: &mut Site, age: Age) {
    let g = GROUND;
    let beds = [
        g + 0.36,
        g + 0.48,
        g + 0.74,
        g + 1.0,
        g + 1.28,
        LINTEL,
        LINTEL + 0.2,
        WALL,
    ];
    let foot = [INNER + 0.75, FRONT];
    let guard = [beds[1], beds[4]];
    for side in [-1., 1.] {
        for (z, x, y) in [
            (1.56, 5.8, [0., g + 0.24]),
            (1.49, 5.73, [g + 0.24, g + 0.36]),
        ] {
            let wide = z - DOOR;
            s.block(
                PLINTH[0],
                [(4.1 + x) / 2., side * (DOOR + wide / 2.), x - 4.1, wide],
                y[0],
                y[1],
            );
        }
        let mid = side * (DOOR + PORCH) / 2.;
        laid(age, &beds, 3).face(
            s,
            [DOOR, PORCH],
            &[Hole::about(mid.abs(), 0.46, guard)],
            |u, y, d| Vec3::new(FRONT + d, y, side * u),
        );
        laid(age, &beds, 5).face(s, foot, &[], |u, y, d| Vec3::new(u, y, side * (PORCH + d)));
        let hero = [beds[1], beds[4]];
        laid(age, &beds[..6], 6).face(
            s,
            [INNER - 0.05, FRONT - 0.25],
            &[Hole::about(4.75, 0.34, hero)],
            |u, y, d| Vec3::new(u, y, side * (DOOR - d)),
        );
        let low = if age == Age::Fallen {
            WALL - 0.75
        } else {
            WALL
        };
        let (a, b) = (DOOR + 0.17, PORCH - 0.19);
        s.block(
            if age == Age::Fallen { PLINTH[1] } else { JOINT },
            [
                (INNER + FRONT) / 2.,
                side * (a + b) / 2.,
                FRONT - INNER - 0.4,
                b - a,
            ],
            0.2,
            low,
        );
        let hall = age != Age::Fallen;
        s.m.collide(
            Vec3::new((INNER + FRONT) / 2., if hall { TOP } else { low } / 2., mid),
            Vec3::new(FRONT - INNER, if hall { TOP } else { low }, PORCH - DOOR),
        );
        for (feet, toward, tall, luck) in [
            (Vec3::new(FRONT - 0.08, guard[0], mid), Vec2::X, 0.76, 0),
            (
                Vec3::new(4.75, hero[0], side * (DOOR + 0.09)),
                -Vec2::Y * side,
                0.7,
                1,
            ),
        ] {
            let stand = Stand { feet, toward, tall };
            let carved = Carved {
                pose: [Pose::Easy, Pose::Dance][luck],
                head: if luck == 0 { Head::Woman } else { Head::Gaunt },
                arms: 2,
                mount: [Mount::Block, Mount::Man][luck],
                luck: 340 + luck as u32,
                hurt: Hurt::Whole,
                lean: false,
            };
            stand.set(s, YELLOW, &carved);
        }
    }
    if age == Age::Fallen {
        return;
    }
    // The lintels roof the way in, and a raised slab marks the door.
    for i in 0..4 {
        let x = INNER + 0.02 + 0.53 * i as f32;
        s.block(
            SAND[i % 3],
            [x + 0.26, 0., 0.52, DOOR * 2. + 0.3],
            LINTEL,
            LINTEL + 0.2,
        );
    }
    s.block(SAND[2], [FRONT - 0.12, 0., 0.4, 1.5], LINTEL, LINTEL + 0.2);
    let over = [LINTEL + 0.2, WALL];
    laid(age, &over, 8).face(s, [-DOOR, DOOR], &[], |u, y, d| Vec3::new(FRONT + d, y, u));
    laid(age, &over, 9).face(s, [-DOOR, DOOR], &[], |u, y, d| Vec3::new(INNER - d, y, u));
    for i in 0..5 {
        let x = INNER - 0.08 + 0.47 * i as f32;
        s.block(
            SAND[(i + 1) % 3],
            [x + 0.23, 0., 0.46, 2. * PORCH + 0.3],
            WALL,
            TOP,
        );
    }
    s.taper(
        SAND[1],
        [FRONT - 0.3, 0., 0.85, 1.9],
        TOP,
        TOP + 0.17,
        [0.75, 1.75],
    );
}

/// The open hall in the middle, the Chandi Mandapa, with two niches in each of its four faces.
fn hall(s: &mut Site, age: Age) {
    s.block(PLINTH[0], [0., 0., 2.9, 2.9], 0.2, FLOOR + 0.2);
    s.block(PLINTH[2], [0., 0., 2.72, 2.72], FLOOR + 0.2, DAIS - 0.1);
    s.block(FLAG[1], [0., 0., 2.6, 2.6], DAIS - 0.1, DAIS);
    let foot = DAIS + 0.13;
    let head = foot + 0.68;
    let mut beds = vec![DAIS, foot, foot + 0.23, foot + 0.46, head, head + 0.15];
    beds.extend((0..=6).map(|i| SPRING + (CROWN - 0.1 - SPRING) * i as f32 / 6.));
    beds.dedup_by(|a, b| (*a - *b).abs() < 0.04);
    let place = (ARCH + HALL) / 2.;
    // Arches came with the repairs. Before them a beam spanned each opening.
    let arched = age == Age::Restored;
    let mut holes = vec![
        Hole::about(-place, 0.31, [foot, head]),
        Hole::about(place, 0.31, [foot, head]),
        Hole::about(0., 2. * ARCH, [DAIS, SPRING]),
    ];
    for bed in beds.windows(2).filter(|b| b[0] >= SPRING - 0.01) {
        let rise = (bed[0] + bed[1]) / 2. - SPRING;
        let wide = if arched {
            (0.5_f32 * 0.5 - rise * rise).max(0.).sqrt()
        } else if rise < 0.3 {
            0.72
        } else {
            0.
        };
        if wide > 0. {
            holes.push(Hole::about(0., 2. * wide, [bed[0], bed[1]]));
        }
    }
    let wall = Laid {
        deep: 0.32,
        through: true,
        thin: false,
        long: 0.34,
        seed: 12,
        fallen: (age == Age::Fallen).then_some(|u| DAIS + 0.95 + 0.4 * (u * 4.).sin()),
        ..laid(age, &beds, 12)
    };
    for k in 0..4 {
        let out = Vec2::from_angle(k as f32 * PI / 2.);
        let along = out.perp();
        let at = |u: f32, y: f32, d: f32| point(out * (HALL + d) + along * u, y);
        wall.face(s, [-HALL, HALL], &holes, at);
        if arched {
            voussoirs(s, at);
        } else if age == Age::New {
            let size = (along.abs() * 1.44 + out.abs() * 0.34).to_array();
            let c = out * (HALL - 0.16);
            s.block(SAND[2], [c.x, c.y, size[0], size[1]], SPRING, SPRING + 0.3);
        }
        for (j, side) in [-1., 1.].into_iter().enumerate() {
            image(s, 2 * k + j, out, along * side * place, [foot, head]);
        }
        let top = if age == Age::Fallen {
            DAIS + 0.7
        } else {
            CROWN
        };
        for side in [-1., 1.] {
            let c = out * (HALL - 0.16) + along * side * place;
            let size = along.abs() * (HALL - ARCH) + out.abs() * 0.32;
            s.m.collide(
                point(c, (DAIS + top) / 2.),
                Vec3::new(size.x, top - DAIS, size.y),
            );
        }
        if age != Age::Fallen {
            let c = out * (HALL - 0.16);
            let size = along.abs() * 2. * ARCH + out.abs() * 0.32;
            let lo = SPRING + ARCH * 0.8;
            s.m.collide(
                point(c, (lo + CROWN) / 2.),
                Vec3::new(size.x, CROWN - lo, size.y),
            );
            let c = out * (HALL - 0.18);
            let size = (along.abs() * 2.52 + out.abs() * 0.48).to_array();
            s.block(
                SAND[k % 3],
                [c.x, c.y, size[0], size[1]],
                CROWN - 0.1,
                CROWN,
            );
        }
    }
}

/// The ring of wedge stones round an opening's round head, with mortar between them.
fn voussoirs(s: &mut Site, at: impl Fn(f32, f32, f32) -> Vec3) {
    let n = s.steps(11, 7, 4);
    for i in 0..n {
        let turn = |t: f32| Vec2::from_angle(PI * t / n as f32);
        let (a, b) = (turn(i as f32 + 0.03), turn(i as f32 + 0.97));
        let ends = [turn(i as f32), turn(i as f32 + 1.)];
        let mortar = |r: f32, d: f32| ends.map(|e| at(e.x * r, SPRING + e.y * r, d));
        let [front, back] = [-0.01, -0.3].map(|d| (mortar(ARCH + 0.012, d), mortar(0.64, d)));
        let part = s.m.part(JOINT);
        for ([a, b], [c, d], away) in [
            (front.0, front.1, front.0[0] - back.0[0]),
            (back.0, back.1, back.0[0] - front.0[0]),
            (front.0, back.0, front.0[0] - front.1[0]),
        ] {
            face(part, &[a, b, d, c], away);
        }
        let ring = [a * ARCH, a * 0.58, b * 0.58, b * ARCH];
        let [front, back] = [0.018, -0.325].map(|d| ring.map(|p| at(p.x, SPRING + p.y, d)));
        let mid = front.iter().chain(&back).sum::<Vec3>() / 8.;
        let part = s.m.part(SAND[(i * 2) % 3]);
        for side in [front, back] {
            face(part, &side, side.iter().sum::<Vec3>() / 4. - mid);
        }
        for k in 0..4 {
            let j = (k + 1) % 4;
            let side = [front[k], front[j], back[j], back[k]];
            face(part, &side, side.iter().sum::<Vec3>() / 4. - mid);
        }
    }
}

/// The images of the hall: the last four yoginis, one of whose niches is empty, and four bhairavas.
fn image(s: &mut Site, i: usize, out: Vec2, aside: Vec2, [lo, hi]: [f32; 2]) {
    let back = out * (HALL - DEEP) + aside;
    let half = out.perp() * 0.165;
    face(
        s.m.part(SLAB),
        &[
            point(back - half, lo),
            point(back + half, lo),
            point(back + half, hi),
            point(back - half, hi),
        ],
        point(out, 0.),
    );
    let (pose, arms, mount) = match i {
        0 => (Pose::Seat, 10, Mount::Man),
        1 => (Pose::Bent, 4, Mount::Horned),
        2 => (Pose::Pillar, 2, Mount::Lotus),
        3 => (Pose::Easy, 4, Mount::Horse),
        4 => (Pose::Seat, 10, Mount::Lotus),
        5 => return,
        6 => (Pose::Seat, 10, Mount::Man),
        _ => (Pose::Dance, 2, Mount::Horned),
    };
    let stand = Stand {
        feet: point(out * (HALL - 0.105) + aside, lo),
        toward: out,
        tall: (hi - lo) * 0.93,
    };
    let carved = Carved {
        pose,
        head: Head::Woman,
        arms,
        mount,
        luck: 400 + i as u32,
        hurt: Hurt::Whole,
        lean: false,
    };
    stand.set(s, CHLORITE, &carved);
}
