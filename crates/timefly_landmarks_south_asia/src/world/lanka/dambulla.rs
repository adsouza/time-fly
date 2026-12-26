//! The cave temple of Dambulla: five painted rooms under the brow of a great rock, side by side
//! behind one white arcade. `+x` runs east-south-east along the terrace and the caves look out
//! along `+z`. The model stands on the terrace, 90 m above the plain.
use super::*;

const HALF: Vec2 = Vec2::new(74., 38.);
const FLOOR: f32 = 0.64;
/// The caves' front wall, and the brow of rock over it.
const FRONT: f32 = 4.5;
const BROW: f32 = 13.;
/// The rock's flat bedding just over the deepest cave.
const ROOF: f32 = 8.8;
const ROCK: Colour = [138, 110, 78];
/// The painted ceilings, red and ochre, and the walls below them.
const PAINT: Colour = [170, 82, 54];
const OCHRE: Colour = [206, 156, 84];

/// One cave: where it begins and ends along the terrace, how deep it runs and how high it is
/// behind its front wall.
struct Cave {
    x: [f32; 2],
    deep: f32,
    high: f32,
    doors: &'static [f32],
}

/// From the first, by the gate, to the last.
const CAVES: [Cave; 5] = [
    Cave {
        x: [44.4, 61.],
        deep: 8.,
        high: 5.,
        doors: &[52.6],
    },
    Cave {
        x: [-9., 43.],
        deep: 23.,
        high: 7.,
        doors: &[4., 28.],
    },
    Cave {
        x: [-35., -10.4],
        deep: 19.,
        high: 7.,
        doors: &[-22.6],
    },
    Cave {
        x: [-49.4, -36.4],
        deep: 9.,
        high: 5.,
        doors: &[-43.],
    },
    Cave {
        x: [-62., -50.8],
        deep: 8.,
        high: 4.6,
        doors: &[-56.4],
    },
];

pub(super) fn caves(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let court = if phase == "cells" { EARTH } else { SAND };
    s.block(court, [0., 0., 2. * HALF.x, 2. * HALF.y], 0., FLOOR);
    hillside(s);
    let painted = matches!(phase, "painted" | "now");
    for (i, cave) in CAVES.iter().enumerate() {
        room(s, cave, phase);
        if phase == "cells" {
            continue;
        }
        // The fifth was a store until the last kings of Kandy, and the third is their work.
        if painted || matches!(i, 0 | 1 | 3) {
            furnish(s, i, painted);
        }
    }
    front(s, phase);
    terrace(s, phase);
}

const EARTH: Colour = [158, 126, 92];

/// How high the rock stands at `(x, z)` over the terrace: a brow at the front, then a long bare
/// slope to the summit behind.
fn hill(x: f32, z: f32) -> f32 {
    let back = (FRONT + 1.5 - z).max(0.);
    let lean = 1. - 0.12 * x / HALF.x;
    let brow = BROW + 0.7 * (0.13 * x + 1.).sin() + 0.4 * (0.31 * x).sin();
    // Rain has worn broad gutters down the slope.
    let worn = (0.05 * back).min(1.) * (0.16 * x + 0.05 * back).sin();
    let whole = brow + back * (0.92 + 0.04 * (0.11 * x).sin()) * lean + worn;
    // It rounds off to the terrace beyond the first cave.
    let end = ((HALF.x - x) / (HALF.x - END + 0.9 * back)).clamp(0., 1.);
    whole * (1. - (1. - end).powi(3))
}

/// Where the rock begins to round off, just past the first cave.
const END: f32 = 62.;

fn hillside(s: &mut Site) {
    let brow = FRONT + 1.5;
    let (n, m) = (s.steps(37, 20, 10), s.steps(11, 7, 4));
    let slope = |u: f32, v: f32| {
        let x = HALF.x * (2. * u - 1.);
        let z = brow + (-HALF.y - brow) * v;
        Vec3::new(x, hill(x, z), z)
    };
    s.shell(ROCK, n, m, slope);
    let brow_at = |u: f32, y: f32| Vec3::new(HALF.x * (2. * u - 1.), y, brow);
    // The brow juts out over the caves, with a drip ledge cut along it.
    s.shell(ROCK, n, 1, |u, v| {
        let x = HALF.x * (2. * u - 1.);
        let lo = if x > END { 0. } else { ROOF };
        brow_at(u, lo + (hill(x, brow) - lo).max(0.) * v)
    });
    s.block(DRIP, [0., brow - 0.1, 124., 0.5], 10., 10.3);
    for side in [-1., 1.] {
        s.shell(ROCK, m, 1, |u, v| {
            let z = brow + (-HALF.y - brow) * u;
            let x = side * HALF.x;
            Vec3::new(x, hill(x, z) * v, z)
        });
    }
    s.shell(ROCK, n, 1, |u, v| {
        let x = HALF.x * (2. * u - 1.);
        Vec3::new(x, hill(x, -HALF.y) * v, -HALF.y)
    });
    // Solid rock from the caves' roof up.
    let cell = 4.;
    for i in 0..37 {
        for k in 0..11 {
            let x = cell * (i as f32 + 0.5) - HALF.x;
            let z = brow - cell * (k as f32 + 0.5);
            let top = hill(x, z);
            let lo = if x > END { 0. } else { ROOF };
            let size = Vec3::new(cell, top - lo, cell);
            if size.y > 0. {
                s.m.collide(Vec3::new(x, 0.5 * (lo + top), z), size);
            }
        }
    }
    s.block(
        ROCK,
        [
            0.5 * (END - HALF.x),
            0.5 * (brow - HALF.y),
            END + HALF.x,
            brow + HALF.y,
        ],
        ROOF - 0.1,
        ROOF,
    );
    // Rock beside each cave and behind it.
    let mut edge = END;
    for cave in &CAVES {
        let [a, b] = cave.x;
        s.block(
            ROCK,
            [
                0.5 * (b + edge),
                0.5 * (brow - HALF.y),
                edge - b,
                brow + HALF.y,
            ],
            0.,
            ROOF,
        );
        let back = FRONT - cave.deep;
        let at = [0.5 * (a + b), 0.5 * (back - HALF.y), b - a, back + HALF.y];
        s.block(ROCK, at, 0., ROOF);
        edge = a;
    }
    let long = edge + HALF.x;
    s.block(
        ROCK,
        [
            0.5 * (edge - HALF.x),
            0.5 * (brow - HALF.y),
            long,
            brow + HALF.y,
        ],
        0.,
        ROOF,
    );
    // Bushes root in the cracks.
    for i in 0..s.steps(26, 18, 10) {
        let x = 134. * (spread(i * 7 + 1) - 0.5);
        let z = -36. + 34. * spread(i * 5 + 2);
        s.tree(Vec2::new(x, z), hill(x, z) - 0.5, 2. + 1.6 * spread(i));
    }
}

/// The wet black line where rain leaves the rock.
const DRIP: Colour = [90, 72, 56];

/// The inside of one cave: a floor, a ceiling that comes down to meet it at the back, and the
/// wall that closes its mouth.
fn room(s: &mut Site, cave: &Cave, phase: &str) {
    let [a, b] = cave.x;
    let (x, wide) = (0.5 * (a + b), b - a);
    let bare = phase == "cells";
    let (roof, wall) = if bare { (ROCK, ROCK) } else { (PAINT, OCHRE) };
    let low = 2.6;
    let n = (wide / s.steps(3, 5, 12) as f32).ceil() as usize;
    let m = s.steps(8, 5, 2);
    let sag = |u: f32, v: f32| {
        let rough = 0.16 * (9. * u + 3. * v).sin() * (PI * v).sin();
        FLOOR + cave.high + (low - cave.high) * v.powf(1.4) - rough
    };
    s.shell(roof, n, m, |u, v| {
        Vec3::new(a + wide * u, sag(u, v), FRONT - cave.deep * v)
    });
    let slices = 6;
    for k in 0..slices {
        let v = (k as f32 + 0.5) / slices as f32;
        let y = sag(0.5, v) + 0.1;
        let z = FRONT - cave.deep * v;
        let size = Vec3::new(wide, ROOF - y, cave.deep / slices as f32);
        s.m.collide(Vec3::new(x, 0.5 * (y + ROOF), z), size);
    }
    for side in [-1., 1.] {
        let at = [
            x + side * (0.5 * wide - 0.06),
            FRONT - 0.5 * cave.deep,
            0.12,
            cave.deep,
        ];
        s.block(wall, at, FLOOR, FLOOR + low);
        s.shell(wall, m, 1, |u, v| {
            let y = FLOOR + low - 0.1;
            let at = x + side * (0.5 * wide - 0.12);
            Vec3::new(
                at,
                y + (sag(0.5 + 0.5 * side, u) - y + 0.1).max(0.) * v,
                FRONT - cave.deep * u,
            )
        });
    }
    s.block(
        wall,
        [x, FRONT - cave.deep + 0.1, wide, 0.2],
        FLOOR,
        FLOOR + low + 0.1,
    );
    // Over the mouth, rock comes down to the top of the front wall.
    s.block(ROCK, [x, FRONT + 0.75, wide, 1.5], FLOOR + cave.high, ROOF);
    if bare {
        return;
    }
    if s.near() {
        painted_roof(s, cave, &sag);
    }
    // The front wall, with its doors.
    let c = if phase == "gilt" { MUD } else { LIME };
    let door = [1.7, 2.8];
    let mut from = a;
    for &d in cave.doors {
        let to = d - 0.5 * door[0];
        s.block(
            c,
            [0.5 * (from + to), FRONT + 0.3, to - from, 0.6],
            FLOOR,
            FLOOR + cave.high,
        );
        s.block(
            c,
            [d, FRONT + 0.3, door[0], 0.6],
            FLOOR + door[1],
            FLOOR + cave.high,
        );
        s.block(
            TIMBER,
            [d, FRONT + 0.3, door[0] + 0.3, 0.7],
            FLOOR + door[1],
            FLOOR + door[1] + 0.2,
        );
        from = d + 0.5 * door[0];
    }
    s.block(
        c,
        [0.5 * (from + b), FRONT + 0.3, b - from, 0.6],
        FLOOR,
        FLOOR + cave.high,
    );
}

/// Rows of small Buddhas painted across a ceiling, each a dab of ochre with a pale halo.
fn painted_roof(s: &mut Site, cave: &Cave, sag: &impl Fn(f32, f32) -> f32) {
    let [a, b] = cave.x;
    let gap = if s.full() { 1.5 } else { 3. };
    let (n, m) = (((b - a) / gap) as usize, (cave.deep / gap) as usize);
    let at = |x: f32, z: f32| {
        let y = sag((x - a) / (b - a), (FRONT - z) / cave.deep) - 0.05;
        Vec3::new(x, y, z)
    };
    for i in 0..n {
        for k in 0..m {
            let x = a + gap * (i as f32 + 0.5);
            let z = FRONT - gap * (k as f32 + 0.5);
            let r = 0.32 * gap;
            let c = if (i + k) % 5 == 0 { LIME } else { OCHRE };
            let dab = [at(x - r, z), at(x, z - r), at(x + r, z), at(x, z + r)];
            face(s.m.part(c), &dab, Vec3::NEG_Y);
        }
    }
}

const MUD: Colour = [198, 170, 134];

/// The Buddhas of one cave.
fn furnish(s: &mut Site, i: usize, all: bool) {
    let cave = &CAVES[i];
    let [a, b] = cave.x;
    let x = 0.5 * (a + b);
    let back = FRONT - cave.deep;
    match i {
        0 => {
            // Fourteen metres of him, cut from the rock, with his friend at his feet.
            s.sleeper(GOLD, Vec2::new(x + 0.4, back + 2.6), Vec2::X, FLOOR, 14.);
            let p = Vec2::new(a + 1., back + 2.4);
            s.standing(OCHRE, p, Vec2::Y, FLOOR, 2.1);
        }
        1 => {
            rows(s, [a, b], back, all);
            s.standing(GOLD, Vec2::new(4., back + 6.), Vec2::Y, FLOOR + 0.5, 3.3);
            s.door_frame(OCHRE, Vec2::new(4., back + 5.3), false, FLOOR, [2.6, 3.7]);
            dagoba(s, Vec2::new(32., back + 10.), 2.9, 4.6);
            for k in 0..8 {
                let way = Vec2::from_angle(TAU * k as f32 / 8.);
                let p = Vec2::new(32., back + 10.) + way * 3.7;
                s.seated(GOLD, p, way, FLOOR + 0.4, 1.3);
            }
            // The pot that catches the water that drips up the roof, as people say, and down.
            s.block(TIMBER, [18., back + 13., 2.4, 2.4], FLOOR, FLOOR + 0.8);
            let pot = [(0.3, 0.1), (0.5, 0.4), (0.3, 0.7), (0.4, 0.8)].map(|(r, y)| (r, FLOOR + y));
            s.post(GOLD, Vec2::new(18., back + 13.), &pot, 8);
        }
        2 => {
            rows(s, [a, b], back, true);
            s.sleeper(GOLD, Vec2::new(a + 2., back + 9.6), Vec2::NEG_Y, FLOOR, 9.);
            s.seated(GOLD, Vec2::new(x, back + 7.), Vec2::Y, FLOOR + 0.9, 3.);
            s.block(OCHRE, [x, back + 7., 3.4, 2.6], FLOOR, FLOOR + 0.9);
            s.standing(
                LIME,
                Vec2::new(b - 2.6, back + 14.),
                Vec2::NEG_X,
                FLOOR,
                1.9,
            );
        }
        3 => {
            dagoba(s, Vec2::new(x, back + 4.2), 1.4, 2.7);
            for k in 0..5 {
                let u = 2.3 * (k as f32 - 2.);
                let tall = if k == 2 { 2. } else { 1.5 };
                s.seated(
                    GOLD,
                    Vec2::new(x + u, back + 1.4),
                    Vec2::Y,
                    FLOOR + 0.4,
                    tall,
                );
            }
            s.block(OCHRE, [x, back + 1.4, 12.4, 1.8], FLOOR, FLOOR + 0.4);
        }
        _ => {
            s.sleeper(GOLD, Vec2::new(x, back + 2.2), Vec2::X, FLOOR, 9.);
            for side in [-1., 1.] {
                let p = Vec2::new(x + side * 4.4, back + 5.);
                s.standing(GOLD, p, Vec2::X * -side, FLOOR, 2.1);
            }
        }
    }
}

/// Buddhas along the back wall and both ends of a large cave.
fn rows(s: &mut Site, [a, b]: [f32; 2], back: f32, all: bool) {
    let gap = if all { 2.3 } else { 4.6 };
    let shelf = [0.5 * (a + b), back + 1.5, b - a - 0.6, 2.2];
    s.block(OCHRE, shelf, FLOOR, FLOOR + 0.5);
    let n = ((b - a - 5.) / gap) as usize;
    for i in 0..n {
        let p = Vec2::new(a + 3. + gap * i as f32, back + 1.6);
        if i % 4 == 1 {
            s.standing(GOLD, p, Vec2::Y, FLOOR + 0.5, 1.9);
        } else {
            s.seated(GOLD, p, Vec2::Y, FLOOR + 0.5, 1.6);
        }
    }
    for (x, way) in [(b - 1.6, Vec2::NEG_X)] {
        for k in 0..if all { 4 } else { 2 } {
            let p = Vec2::new(x, back + 4.6 + 2.2 * k as f32);
            s.seated(GOLD, p, way, FLOOR + 0.5, 1.6);
        }
        s.block(OCHRE, [x, back + 7.6, 2., 9.4], FLOOR, FLOOR + 0.5);
    }
}

/// A small dagoba inside a cave.
fn dagoba(s: &mut Site, p: Vec2, r: f32, h: f32) {
    let line = [
        (r, 0.),
        (r, 0.12 * h),
        (0.86 * r, 0.12 * h),
        (0.84 * r, 0.4 * h),
        (0.5 * r, 0.62 * h),
        (0.18 * r, 0.66 * h),
        (0.18 * r, 0.76 * h),
        (0., h),
    ]
    .map(|(r, y)| (r, FLOOR + y));
    s.post(LIME, p, &line, s.steps(18, 12, 7));
}

/// What stands before the caves: nothing, a lean-to of tiles, or the arcade of 1938.
fn front(s: &mut Site, phase: &str) {
    if matches!(phase, "cells" | "gilt") {
        return;
    }
    let [w, e] = [-62.6, 61.6];
    let (long, x) = (e - w, 0.5 * (w + e));
    let z = 9.6;
    s.block(PAVE, [x, 7.8, long + 1., 5.8], FLOOR, FLOOR + 0.3);
    if phase == "painted" {
        let n = 32;
        for i in 0..=n {
            let u = w + long * i as f32 / n as f32;
            s.block(TIMBER, [u, z, 0.3, 0.3], FLOOR, FLOOR + 3.1);
        }
        lean_to(s, TILE, [w, e], [z + 0.7, 3.], [FRONT + 0.6, 4.7]);
        return;
    }
    let n = 34;
    let gap = long / n as f32;
    for i in 0..n {
        let u = w + gap * (i as f32 + 0.5);
        s.bay(
            LIME,
            Vec2::new(u, z),
            FLOOR,
            [0.74 * gap, FLOOR + 3.5, FLOOR + 4.4],
            [0.26 * gap, 0.5],
            false,
        );
    }
    s.block(LIME, [x, z, long, 0.6], FLOOR + 4.3, FLOOR + 5.1);
    lean_to(s, TILE, [w, e], [z - 0.3, 5.], [FRONT + 0.6, 6.]);
    for side in [w, e] {
        s.block(LIME, [side, 7.4, 0.5, 4.9], FLOOR, FLOOR + 5.);
    }
    // A gabled porch before each door.
    for cave in &CAVES {
        for &d in cave.doors {
            let at = [d, z + 1., 5., 2.4];
            for side in [-1., 1.] {
                s.block(LIME, [d + side * 2., z + 1.9, 0.6, 0.6], FLOOR, FLOOR + 4.2);
            }
            s.block(LIME, at, FLOOR + 4.2, FLOOR + 5.2);
            let gable = [Vec2::new(-2.7, 0.), Vec2::new(2.7, 0.), Vec2::new(0., 2.3)];
            s.relief(
                LIME,
                Vec3::new(d, FLOOR + 5.2, z - 0.1),
                Vec2::Y,
                &gable,
                2.3,
            );
            s.m.collide(Vec3::new(d, FLOOR + 6., z + 1.), Vec3::new(3., 1.6, 2.3));
        }
    }
}

/// A sloping roof from `[z, y]` at its eaves up to the rock.
fn lean_to(s: &mut Site, c: Colour, [w, e]: [f32; 2], low: [f32; 2], high: [f32; 2]) {
    let at = |x: f32, p: [f32; 2], d: f32| Vec3::new(x, FLOOR + p[1] + d, p[0]);
    let part = s.m.part(c);
    for (d, up) in [(0.14, Vec3::Y), (0., Vec3::NEG_Y)] {
        face(
            part,
            &[at(w, low, d), at(e, low, d), at(e, high, d), at(w, high, d)],
            up,
        );
    }
    face(
        part,
        &[
            at(w, low, 0.),
            at(e, low, 0.),
            at(e, low, 0.14),
            at(w, low, 0.14),
        ],
        Vec3::Z,
    );
    for k in 0..4 {
        let t = (k as f32 + 0.5) / 4.;
        let mid = at(0.5 * (w + e), low, 0.07).lerp(at(0.5 * (w + e), high, 0.07), t);
        let size = Vec3::new(
            e - w,
            (high[1] - low[1]) / 4. + 0.1,
            (low[0] - high[0]) / 4.,
        );
        s.m.collide(mid, size);
    }
}

const PAVE: Colour = [186, 176, 160];

fn terrace(s: &mut Site, phase: &str) {
    let bare = matches!(phase, "cells" | "gilt");
    // The holy fig in its walled square, and the pond of lotuses.
    let fig = Vec2::new(-26., 25.);
    let c = if bare { GNEISS } else { LIME };
    s.block(c, [fig.x, fig.y, 9., 9.], FLOOR, FLOOR + 1.3);
    s.post(
        TIMBER,
        fig,
        &[(0.7, FLOOR + 1.), (0.4, FLOOR + 5.5)],
        s.steps(8, 6, 4),
    );
    for i in 0..s.steps(7, 5, 3) {
        let q = fig + Vec2::from_angle(2.4 * i as f32) * (1.2 + 0.5 * i as f32);
        let y = FLOOR + 4.6 + 0.7 * (i % 3) as f32;
        let r = 2.6;
        let crown = [
            (0.4 * r, y),
            (r, y + 0.7 * r),
            (0.7 * r, y + 1.4 * r),
            (0., y + 1.8 * r),
        ];
        s.post(LEAF, q, &crown, s.steps(9, 7, 5));
    }
    s.room(
        GNEISS,
        [-52., 24., 11., 8.],
        0.6,
        [FLOOR, FLOOR + 0.9],
        [[0., 0.]; 4],
    );
    s.block(WATER, [-52., 24., 9.8, 6.8], FLOOR, FLOOR + 0.4);
    // The wall along the terrace's edge.
    let edge = HALF.y - 1.2;
    s.block(c, [0., edge, 146., 0.6], FLOOR, FLOOR + 1.);
    if bare {
        for i in 0..s.steps(9, 7, 5) {
            s.tree(
                Vec2::new(15. * i as f32 - 62., 33.),
                FLOOR - 0.2,
                5. + 2. * spread(i),
            );
        }
        return;
    }
    // The gatehouse at the east end, by the first cave.
    let [x, z] = [64., 22.];
    let doors = [[2.4, 2.9], [2.4, 2.9], [0., 0.], [0., 0.]];
    s.room(LIME, [x, z, 10., 9.], 0.7, [FLOOR, FLOOR + 4.], doors);
    s.hip_roof(TILE, [x, z, 12., 11.], FLOOR + 3.9, 3.4);
    if phase == "now" {
        s.block(LIME, [x - 0.2, z, 4., 4.], FLOOR + 5.4, FLOOR + 8.);
        s.hip_roof(TILE, [x - 0.2, z, 5.4, 5.4], FLOOR + 7.9, 2.);
    }
    for i in 0..s.steps(8, 6, 4) {
        let x = 12. * i as f32 - 10.;
        palm(s, Vec2::new(x.min(56.), 33.6), FLOOR, 7. + 3. * spread(i));
    }
}
