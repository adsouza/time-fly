//! Site 1 of the Plain of Jars: a crescent of great stone jars before a limestone knoll with a
//! cave in it, lit from above by two holes in its roof. `+x` runs east.
use super::*;

const HALF: f32 = 66.;
const LOW: f32 = 0.66;
const LIMESTONE: Colour = [134, 130, 120];
/// The rock inside the cave, away from the sun.
const CAVE: Colour = [98, 92, 84];
const JAR: Colour = [150, 140, 124];
/// Thin grass, in the tone of the plateau round the jars.
const GRASS: Colour = [96, 100, 52];
/// Dark streaks where rain runs down the cliff.
const STAIN: Colour = [116, 112, 104];
/// The width of the knoll's squares, and where its rows begin.
const CELL: f32 = 2.;
const WEST: f32 = 28.;
const NORTH: f32 = -30.;
const COLUMNS: usize = 18;
const ROWS: usize = 45;
/// The cave: its room in columns and rows of the knoll, the rows of its mouth, and its two holes.
const ROOM: [[usize; 2]; 2] = [[2, 9], [9, 16]];
const MOUTH: [usize; 2] = [11, 14];
const HOLES: [[usize; 2]; 2] = [[4, 11], [7, 13]];
/// The top of the mouth and the roof of the room.
const LINTEL: f32 = 4.6;
const ROOF: f32 = 6.4;

#[derive(Clone, Copy, PartialEq)]
enum Time {
    Jars,
    Graves,
    Bombed,
    Now,
}

pub(super) fn field(s: &mut Site) {
    let time = match s.phase.unwrap_or("now") {
        "jars" => Time::Jars,
        "graves" => Time::Graves,
        "bombed" => Time::Bombed,
        _ => Time::Now,
    };
    s.block(GRASS, [0., 0., 2. * HALF, 2. * HALF], 0., LOW);
    knoll(s, time);
    cave(s, time);
    let craters = [
        (-14., -40., 5.5),
        (4., 34., 6.5),
        (-46., 6., 5.),
        (12., 2., 4.5),
    ];
    let open = matches!(time, Time::Bombed | Time::Now);
    let mut n = 0;
    for i in 0..150 {
        // A crescent that bends round the cave's mouth, and stragglers outside it.
        let a = PI * (0.62 + 0.8 * spread(i * 7 + 3));
        let r = 17. + 44. * spread(i * 13 + 5).powf(0.8);
        let p = Vec2::new(30. + r * a.cos() * 1.25, r * a.sin() * 1.05 - 4.);
        let pit = |&(x, z, r): &(f32, f32, f32)| p.distance(Vec2::new(x, z)) < r + 2.4;
        let trail = p.y.abs() < 2.4 && time == Time::Now;
        if p.x > WEST - 3.
            || p.abs().max_element() > HALF - 3.
            || open && craters.iter().any(pit)
            || trail
        {
            continue;
        }
        n += 1;
        let hurt = i % 9 == 4 || time == Time::Bombed && i % 5 == 2;
        jar(s, p, i, if hurt && time != Time::Jars { 0.45 } else { 1. });
        if time != Time::Jars && i % 6 == 1 {
            let q = p + Vec2::new(2.6, 1.4);
            // A disc that marks a grave.
            s.post(
                JAR,
                q,
                &[(0.9, 0.5), (0.8, 0.98), (0.3, 1.04)],
                s.steps(12, 9, 6),
            );
        }
    }
    debug_assert!(n > 60);
    // The largest jar of all.
    jar_of(s, Vec2::new(-52., -44.), [1.35, 3.], 1.);
    if open {
        for (x, z, r) in craters {
            let raw = time == Time::Bombed;
            let c = if raw { EARTH } else { GRASS };
            let rim = [(r, LOW), (0.8 * r, 1.4), (0.5 * r, 0.76)];
            s.post(c, Vec2::new(x, z), &rim, s.steps(16, 11, 7));
        }
    }
    if time == Time::Now {
        s.block(PATH, [-19., 0., 94., 2.], 0.3, 0.74);
    }
    if time == Time::Graves {
        // Blocks of pale quartz over the newest graves.
        s.strewn(
            [214, 206, 192],
            [-6., -4., 60., 70.],
            LOW,
            s.steps(40, 24, 12),
            0.7,
        );
    }
    let many = [12, 16, 5, 14][time as usize];
    s.jungle([0., 0., 124., 124.], many, |p| {
        (p.length() > 52. && p.x < 24.).then_some(LOW)
    });
}

/// The jar numbered `i`, of a size of its own.
fn jar(s: &mut Site, p: Vec2, i: usize, share: f32) {
    let h = 1.1 + 1.5 * spread(i * 11 + 6).powi(2);
    let r = h * (0.4 + 0.1 * spread(i + 60));
    jar_of(s, p, [r, h], share);
}

/// A jar `[r, h]` hollowed from one stone, whole or broken down to `share` of its height.
fn jar_of(s: &mut Site, p: Vec2, [r, h]: [f32; 2], share: f32) {
    let y = |k: f32| 0.5 + h * k;
    let n = s.steps(12, 8, 5);
    if share < 1. {
        let line = [
            (0.86 * r, y(0.)),
            (r, y(share)),
            (0.72 * r, y(share)),
            (0.66 * r, y(0.6 * share)),
        ];
        s.post(JAR, p, &line, n);
        let q = p + Vec2::new(1.3 * r, 0.6 * r);
        s.taper(JAR, [q.x, q.y, r, 0.7 * r], 0.4, 1.1, [0.7 * r, 0.4 * r]);
        return;
    }
    let line = [
        (0.86 * r, y(0.)),
        (r, y(0.45)),
        (0.84 * r, y(0.94)),
        (0.9 * r, y(1.)),
        (0.58 * r, y(1.)),
        (0.54 * r, y(0.3)),
    ];
    s.post(JAR, p, &line, n);
    let pit = [(0.53 * r, y(0.3)), (0.53 * r, y(0.31))];
    s.post(SHADE, p, &pit, s.steps(8, 6, 4));
}

/// The knoll's height at a corner of its squares: steep to the west, where the cave is.
fn rise(i: usize, k: usize) -> f32 {
    let u = i as f32 / COLUMNS as f32;
    let v = k as f32 / ROWS as f32;
    let round = (PI * v).sin().max(0.).powf(0.7);
    let back = (1. - (1.4 * (u - 0.3).max(0.)).powi(2)).max(0.) * (1. - u).powf(0.35);
    let near = (-(v - 0.28).powi(2) * 14.).exp();
    let front = 0.3 + 0.5 * near + (0.7 - 0.5 * near) * (3. * u).min(1.);
    let rough = 0.05 * ((i * 7 + k * 3) as f32).sin();
    (round * back * front * (0.62 + 0.5 * near + rough) * 14.).max(0.6)
}

fn corner(i: usize, k: usize) -> Vec2 {
    // The cliff's face is not straight, except at the cave's mouth.
    let bay = if i == 0 && !(MOUTH[0]..=MOUTH[1]).contains(&k) {
        1.7 * spread(k * 7 + 1)
    } else {
        0.
    };
    Vec2::new(WEST + bay + CELL * i as f32, NORTH + CELL * k as f32)
}

fn inside([[a, b], [c, d]]: [[usize; 2]; 2], i: usize, k: usize) -> bool {
    (a..b).contains(&i) && (c..d).contains(&k)
}

/// The knoll: its skin of rock and brush, pierced by the cave's mouth and holes, and the solid
/// rock round the cave.
fn knoll(s: &mut Site, time: Time) {
    let ground = |i, k| point(corner(i, k), rise(i, k));
    let foot = |i, k| point(corner(i, k), 0.);
    for i in 0..COLUMNS {
        for k in 0..ROWS {
            let hole = HOLES.contains(&[i, k]);
            let quad = [
                ground(i, k),
                ground(i + 1, k),
                ground(i + 1, k + 1),
                ground(i, k + 1),
            ];
            let steep = (quad[0].y - quad[2].y).abs() > 1.6 || i < 2;
            let c = if steep || spread(i * 13 + k * 29) < 0.3 {
                LIMESTONE
            } else {
                GRASS
            };
            if !hole {
                for t in [[0, 1, 2], [0, 2, 3]] {
                    face(s.m.part(c), &t.map(|j| quad[j]), Vec3::Y);
                }
            }
            solid(s, i, k, hole);
        }
    }
    // The cliff in the west, and the low edges elsewhere.
    for k in 0..ROWS {
        let mouth = (MOUTH[0]..MOUTH[1]).contains(&k);
        let lo = if mouth { LINTEL } else { 0. };
        let up = Vec3::Y * lo;
        let west = [
            foot(0, k) + up,
            foot(0, k + 1) + up,
            ground(0, k + 1),
            ground(0, k),
        ];
        let c = if k % 3 == 1 { STAIN } else { LIMESTONE };
        face(s.m.part(c), &west, Vec3::NEG_X);
        let i = COLUMNS;
        let east = [foot(i, k), foot(i, k + 1), ground(i, k + 1), ground(i, k)];
        face(s.m.part(GRASS), &east, Vec3::X);
    }
    for i in 0..COLUMNS {
        for (k, out) in [(0, Vec3::NEG_Z), (ROWS, Vec3::Z)] {
            let side = [foot(i, k), foot(i + 1, k), ground(i + 1, k), ground(i, k)];
            face(s.m.part(LIMESTONE), &side, out);
        }
    }
    let many = if time == Time::Bombed { 8 } else { 34 };
    for j in 0..s.steps(many, many * 2 / 3, many / 3) {
        let (i, k) = (3 + (j * 5) % 13, 3 + (j * 11) % 39);
        if HOLES
            .iter()
            .any(|h| h[0].abs_diff(i) < 2 && h[1].abs_diff(k) < 2)
        {
            continue;
        }
        let h = 4. + 3.4 * spread(j * 3 + 1);
        s.tree(corner(i, k), rise(i, k) - 0.4, h);
    }
}

/// What a fly bumps into in one square of the knoll.
fn solid(s: &mut Site, i: usize, k: usize, hole: bool) {
    let mouth = i < ROOM[0][0] && (MOUTH[0]..MOUTH[1]).contains(&k);
    let lo = if hole {
        return;
    } else if mouth {
        LINTEL
    } else if inside(ROOM, i, k) {
        ROOF
    } else {
        0.
    };
    let hi = 0.25 * (rise(i, k) + rise(i + 1, k) + rise(i, k + 1) + rise(i + 1, k + 1));
    if hi > lo + 0.1 {
        let p = corner(i, k) + 0.5 * CELL;
        s.m.collide(point(p, 0.5 * (lo + hi)), Vec3::new(CELL, hi - lo, CELL));
    }
}

/// The inside of the cave: rough walls, a roof with two shafts of daylight, and a floor of earth.
fn cave(s: &mut Site, time: Time) {
    let [[a, b], [c, d]] = ROOM;
    let [p, q] = [corner(a, c), corner(b, d)];
    let mid = 0.5 * (p + q);
    let size = q - p;
    let mouth = [corner(0, MOUTH[0]), corner(a, MOUTH[1])];
    let part = s.m.part(CAVE);
    let mut quad = |c: [Vec3; 4], out: Vec3| face(part, &c, out);
    // The roof, square by square, and the sides of the holes in it.
    for i in a..b {
        for k in c..d {
            let at = |u: usize, v: usize, y: f32| point(corner(i + u, k + v), y);
            if !HOLES.contains(&[i, k]) {
                let y = |u: usize, v: usize| ROOF - 0.5 * spread((i + u) * 9 + (k + v) * 4);
                let c = [(0, 0), (1, 0), (1, 1), (0, 1)].map(|(u, v)| at(u, v, y(u, v)));
                quad([c[0], c[1], c[2], c[3]], Vec3::NEG_Y);
                continue;
            }
            let sides = [
                ([(0, 0), (1, 0)], Vec3::Z),
                ([(0, 1), (1, 1)], Vec3::NEG_Z),
                ([(0, 0), (0, 1)], Vec3::X),
                ([(1, 0), (1, 1)], Vec3::NEG_X),
            ];
            for (ends, out) in sides {
                let [e, f] = ends.map(|(u, v)| (at(u, v, ROOF - 0.5), rise(i + u, k + v)));
                let top = |g: (Vec3, f32)| Vec3::new(g.0.x, g.1, g.0.z);
                quad([e.0, f.0, top(f), top(e)], out);
            }
        }
    }
    // Walls, with the passage to the mouth.
    let rect = |a: Vec2, b: Vec2, lo: f32, hi: f32| {
        [point(a, lo), point(b, lo), point(b, hi), point(a, hi)]
    };
    let [nw, ne, se, sw] = [p, Vec2::new(q.x, p.y), q, Vec2::new(p.x, q.y)];
    quad(rect(nw, ne, 0., ROOF), Vec3::Z);
    quad(rect(sw, se, 0., ROOF), Vec3::NEG_Z);
    quad(rect(ne, se, 0., ROOF), Vec3::NEG_X);
    let [m0, m1] = [mouth[0].y, mouth[1].y];
    let on = |z: f32| Vec2::new(p.x, z);
    quad(rect(nw, on(m0), 0., ROOF), Vec3::X);
    quad(rect(on(m1), sw, 0., ROOF), Vec3::X);
    quad(rect(on(m0), on(m1), LINTEL, ROOF), Vec3::X);
    let out = |z: f32| Vec2::new(WEST, z);
    quad(rect(out(m0), on(m0), 0., LINTEL), Vec3::Z);
    quad(rect(out(m1), on(m1), 0., LINTEL), Vec3::NEG_Z);
    let over = [out(m0), on(m0), on(m1), out(m1)].map(|p| point(p, LINTEL));
    quad(over, Vec3::NEG_Y);
    s.block(EARTH, [mid.x, mid.y, size.x, size.y], 0.3, 0.8);
    s.block(EARTH, [WEST + 2., 0.5 * (m0 + m1), 4., m1 - m0], 0.3, 0.8);
    // Boulders by the walls, and under each hole a patch of light on the floor.
    for (i, (x, z)) in [(-5.4, -5.), (5.2, -5.4), (5., 5.2), (-4.8, 5.4)]
        .into_iter()
        .enumerate()
    {
        let k = 1.6 + 0.5 * spread(i);
        let at = [mid.x + x, mid.y + z, 1.3 * k, k];
        s.taper(LIMESTONE, at, 0.6, 0.8 + 0.8 * k, [0.8 * k, 0.5 * k]);
    }
    for [i, k] in HOLES {
        let at = corner(i, k) + 0.5 * CELL;
        s.block([206, 186, 146], [at.x, at.y, 1.8, 1.8], 0.7, 0.83);
    }
    if time == Time::Graves {
        s.block(SHADE, [mid.x + 1., mid.y + 2., 1.8, 1.8], 0.7, 0.9);
    }
    if time == Time::Now {
        // An altar with a small Buddha, and incense before it.
        s.block(SANDSTONE, [q.x - 1.6, mid.y, 1.4, 2.6], 0.7, 1.6);
        s.seated(GOLD, Vec2::new(q.x - 1.6, mid.y), Vec2::NEG_X, 1.6, 1.1);
    }
}
