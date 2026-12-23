//! Persepolis: a terrace the size of a small town, with the halls Darius, Xerxes and Artaxerxes
//! filled it with, burnt by Alexander in 330 BC.
//!
//! `+x` runs south along the terrace and `+z` west, out over the plain. The plans are the outlines
//! mapped by OpenStreetMap, moved by [`Z`].
use super::*;

const CEDAR: Colour = [118, 82, 54];
const GLAZE: Colour = [62, 108, 128];
/// The terrace's height above the plain.
const T: f32 = 12.;
/// From the surveyed frame to the footprint's middle.
const Z: f32 = 42.;

/// The great audience hall: its middle, its platform, and the space between its columns.
const APADANA: Vec2 = Vec2::new(-13., 43. + Z);
const PLINTH: f32 = 2.6;
const BAY: f32 = 8.65;
const COLUMN: [f32; 2] = [0.95, 19.3];

#[derive(Clone, Copy, PartialEq, PartialOrd)]
enum Age {
    City,
    Burnt,
    Sand,
    Dug,
    Kept,
}

pub(super) fn terrace(s: &mut Site) {
    let age = match s.phase {
        Some("burnt") => Age::Burnt,
        Some("sand") => Age::Sand,
        Some("dug") => Age::Dug,
        Some("kept") => Age::Kept,
        _ => Age::City,
    };
    s.with_finish(Finish::Stone, |s| {
        platform(s);
        great_stair(s);
        gate_of_nations(s, age);
        apadana(s, age);
        hundred_columns(s, age);
        small_palaces(s, age);
    });
    s.with_finish(Finish::Plaster, |s| mud_halls(s, age));
    if age == Age::Kept {
        // The light roof over the eastern stair's carvings.
        for x in 0..6 {
            for z in [-39., -20.] {
                let p = Vec2::new(-57. + 20. * x as f32, z + Z);
                s.beam(METAL, point(p, T), point(p, T + 7.5), 0.18);
            }
        }
        s.block(
            [206, 202, 190],
            [-7., -29.5 + Z, 104., 21.],
            T + 7.5,
            T + 7.9,
        );
    }
}

fn platform(s: &mut Site) {
    for [x0, x1, z0, z1] in [
        [-222., 222., -190., 77.],
        [-77., 222., 77., 98.],
        [-77., 38., 98., 107.],
    ] {
        let at = [0.5 * (x0 + x1), 0.5 * (z0 + z1) + Z, x1 - x0, z1 - z0];
        s.block(LIME, at, 0., T);
    }
    // Courses of huge blocks, some standing a little proud.
    if s.near() {
        for i in 0..s.steps(60, 24, 1) {
            let n = s.steps(60, 24, 1) as f32;
            let x = -74. + 292. * (i as f32 + 0.5) / n;
            let front = if x < 38. { 107. } else { 98. };
            let y = 1. + (T - 4.) * spread(i);
            s.block(
                [156, 150, 136],
                [x, front + Z + 0.05, 180. / n, 0.3],
                y,
                y + 1.8,
            );
        }
    }
}

/// Two flights parting from the foot and meeting again at the top, shallow enough for a horse.
fn great_stair(s: &mut Site) {
    let x = -140.5;
    let land = 6.2;
    for side in [-1., 1.] {
        let at = |u: f32, y: f32, z: f32| Vec3::new(x + side * u, y, z + Z);
        s.climb(LIME, at(3., 0., 89.), at(35., land, 89.), 7., 0.);
        s.block(LIME, [x + side * 39., 85. + Z, 8., 15.8], 0., land);
        s.climb(LIME, at(35., land, 81.2), at(4., T, 81.2), 7.6, 0.);
    }
    s.block(LIME, [x, 81.2 + Z, 8., 7.6], 0., T);
}

/// A bull with a man's head or its own, half out of the doorway it guards, facing `side` along `z`.
fn guardian(s: &mut Site, p: Vec2, side: f32, wings: bool) {
    let mut part = |x: f32, z: f32, l: f32, w: f32, lo: f32, hi: f32| {
        s.block(LIME, [p.x + x, p.y + side * z, l, w], T + lo, T + hi);
    };
    part(0., -1.4, 1.5, 4.4, 0., 0.9);
    part(0., -1.5, 1.4, 4., 2.2, 4.2);
    part(0., 0.5, 1.5, 1.1, 0.9, 4.6);
    part(0., 0.7, 1.1, 1., 4.6, 6.);
    for x in [-0.45, 0.45] {
        part(x, 0.7, 0.45, 0.6, 0.9, 2.2);
        part(x, -3., 0.45, 0.6, 0.9, 2.2);
    }
    if wings {
        part(0., -2., 1.7, 2.6, 4.2, 5.2);
        part(0., 0.7, 1.2, 1.1, 6., 6.9);
    }
}

fn gate_of_nations(s: &mut Site, age: Age) {
    let p = Vec2::new(-142.5, 45. + Z);
    let door = [3.9, 11.];
    if age == Age::City {
        s.with_finish(Finish::Plaster, |s| {
            let walls = [p.x, p.y, 34., 32.];
            let doors = [[0., 0.], [5., 11.], door, door];
            s.room(PLASTER, walls, 4.6, [T, T + 17.5], doors);
            s.teeth(GLAZE, walls, T + 18.6, 2.4);
            s.block(CEDAR, [p.x, p.y, 33.6, 31.6], T + 17.5, T + 18.6);
        });
    }
    for side in [-1., 1.] {
        // Each doorway is two piers of a few vast blocks, a guardian worked into each.
        for x in [-1., 1.] {
            let at = Vec2::new(p.x + x * 2.9, p.y + side * 16.2);
            guardian(s, at, side, side < 0.);
            let tall = if age >= Age::Sand { 9.5 } else { 11. };
            s.block(LIME, [at.x, p.y + side * 13.6, 1.8, 4.7], T, T + tall);
        }
        if age < Age::Sand {
            s.block(LIME, [p.x, p.y + side * 13.6, 7.6, 4.7], T + 11., T + 12.4);
        }
    }
    for (i, (x, z)) in [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)]
        .into_iter()
        .enumerate()
    {
        // Two stood through it all; a third was put up again.
        let share = match age {
            Age::City | Age::Burnt => 1.,
            Age::Sand => [1., 1., 0., 0.][i],
            _ => [1., 1., 1., 0.][i],
        };
        s.bull_column(p + Vec2::new(x, z) * 6., T, [0.8, 16.5], share);
    }
}

/// Where the Apadana's 72 columns stand: 36 in the hall, then twelve in each of three porches.
fn apadana_columns() -> Vec<Vec2> {
    let row = |i: usize| (i as f32 - 2.5) * BAY;
    let mut all = Vec::new();
    for i in 0..6 {
        for k in 0..6 {
            all.push(Vec2::new(row(i), row(k)));
        }
    }
    for way in [Vec2::NEG_X, Vec2::NEG_Y, Vec2::Y] {
        for out in [42.5, 51.] {
            for k in 0..6 {
                all.push(way * out + way.perp() * row(k));
            }
        }
    }
    all.into_iter().map(|p| p + APADANA).collect()
}

fn apadana(s: &mut Site, age: Age) {
    let p = APADANA;
    let floor = T + PLINTH;
    s.block(LIME, [p.x - 4.5, p.y, 105., 112.], T, floor);
    for (way, out) in [(Vec2::NEG_X, 57.), (Vec2::NEG_Y, 56.)] {
        apadana_stairs(s, way, out, floor);
    }
    apadana_columns_left(s, age, floor);
    apadana_walls(s, age, floor);
}

/// Double stairs up to the hall on one side, carved with the peoples bringing gifts.
fn apadana_stairs(s: &mut Site, way: Vec2, out: f32, floor: f32) {
    let p = APADANA;
    let across = way.perp();
    let front = p + way * (out + 5.);
    s.block(
        LIME,
        {
            let size = (way.abs() * 5. + across.abs() * 28.).to_array();
            let at = p + way * (out + 2.5);
            [at.x, at.y, size[0], size[1]]
        },
        T,
        floor,
    );
    for side in [-1., 1.] {
        for (from, to, off) in [(38., 28., 2.5), (28., 14., 6.8)] {
            let a = p + way * (out + off) + across * side * from;
            let b = p + way * (out + off) + across * side * to;
            let wide = if off < 5. { 5. } else { 3.6 };
            s.climb(LIME, point(a, T), point(b, floor), wide, T);
        }
    }
    if !s.near() {
        return;
    }
    // Rows of small carved figures along the stair's face.
    let n = s.steps(46, 16, 1);
    for tier in 0..s.steps(3, 1, 1) {
        for i in 0..n {
            let u = 54. * ((i as f32 + 0.5) / n as f32 - 0.5);
            let h = (T + 0.25 + 0.75 * tier as f32, 0.6);
            if u.abs() > 27. - 8. * tier as f32 {
                continue;
            }
            let at = if u.abs() < 14. {
                front
            } else {
                front + way * 3.6
            };
            let at = at + across * u;
            let size = way.abs() * 0.14 + across.abs() * 0.4;
            s.block(
                [188, 182, 168],
                [at.x, at.y, size.x, size.y],
                h.0,
                h.0 + h.1,
            );
        }
    }
}

/// Which columns were left: 25 were counted in 1621, 13 stood in the 20th century.
fn apadana_columns_left(s: &mut Site, age: Age, floor: f32) {
    for (i, at) in apadana_columns().into_iter().enumerate() {
        let hidden = age == Age::City && i < 36 && !s.full();
        if hidden {
            continue;
        }
        let luck = spread(i * 5 + 2);
        let left = match age {
            Age::City => 1.,
            Age::Burnt => 0.62,
            Age::Sand => 0.34,
            _ => 0.18,
        };
        if luck < left {
            // Every capital but the first's roof beams burnt; most bulls fell.
            let share = if age == Age::City || spread(i + 90) < 0.25 {
                1.
            } else {
                0.8 + 0.06 * spread(i)
            };
            s.bull_column(at, floor, COLUMN, share);
        } else if age != Age::Sand {
            s.bull_column(at, floor, COLUMN, 0.);
            if age >= Age::Dug && luck > 0.86 && s.near() {
                let way = Vec2::from_angle(6. * luck * i as f32);
                s.fallen(LIME, at + way * 2.6, way, floor, 0.8, 3);
            }
        }
    }
}

fn apadana_walls(s: &mut Site, age: Age, floor: f32) {
    let p = APADANA;
    let hall = [p.x, p.y, 71., 71.];
    let doors = [[4., 12.]; 4];
    s.with_finish(Finish::Plaster, |s| match age {
        Age::City => {
            let top = floor + COLUMN[1];
            s.room(PLASTER, hall, 5.2, [floor, top], doors);
            for out in [Vec2::NEG_X, Vec2::NEG_Y, Vec2::Y] {
                let size = out.abs() * 20. + out.perp().abs() * 55.;
                let at = p + out * 45.5;
                s.block(CEDAR, [at.x, at.y, size.x, size.y], top, top + 1.3);
                s.teeth(GLAZE, [at.x, at.y, size.x, size.y], top + 1.3, 2.4);
            }
            s.block(CEDAR, [p.x, p.y, 71.4, 71.4], top, top + 1.6);
            s.block(ROOF, [p.x, p.y, 69., 69.], top + 1.6, top + 2.2);
            s.teeth(GLAZE, [p.x, p.y, 71.4, 71.4], top + 1.6, 2.8);
            for (x, z) in [(-1., -1.), (-1., 1.), (0.96, -1.), (0.96, 1.)] {
                let at = [p.x + x * 46., p.y + z * 45.8, 20., 20.];
                s.block(PLASTER, at, floor, top + 2.4);
                s.teeth(GLAZE, at, top + 2.4, 2.4);
            }
            s.block(PLASTER, [p.x + 41.5, p.y, 11., 70.], floor, floor + 11.);
        }
        Age::Burnt => {
            for (at, mean) in walls_of(hall, 5.2) {
                s.broken(MUD, at, floor, mean);
            }
        }
        Age::Sand => {
            for (at, _) in walls_of(hall, 9.) {
                let [x, z, l, w] = at;
                s.taper(EARTH, [x, z, l, w], floor, floor + 1.4, [0.8 * l, 0.5 * w]);
            }
        }
        _ => {
            for (at, _) in walls_of(hall, 5.2) {
                s.broken(MUD, at, floor, 0.5);
            }
        }
    });
}

/// The four walls round a hall, each in two lengths either side of its door, with a mean height
/// for a burnt one.
fn walls_of([x, z, l, w]: [f32; 4], t: f32) -> Vec<([f32; 4], f32)> {
    let mut out = Vec::new();
    for side in [-1., 1.] {
        for half in [-1., 1.] {
            let (u, v) = (0.25 * l + 1.2, 0.25 * w + 1.2);
            let (a, b) = (0.5 * l - 2.4, 0.5 * w - 2.4);
            out.push(([x + half * u, z + side * 0.5 * (w - t), a, t], 5.));
            out.push(([x + side * 0.5 * (l - t), z + half * v, t, b], 4.));
        }
    }
    out
}

/// The throne hall: ten rows of ten columns, 14 m high, entered from a porch on the north.
fn hundred_columns(s: &mut Site, age: Age) {
    let p = Vec2::new(16., -101. + Z);
    let [r, h] = [0.7, 13.];
    let floor = T + 0.6;
    s.block(LIME, [p.x - 3.5, p.y, 82., 74.], T, floor);
    for i in 0..10 {
        for k in 0..10 {
            if age == Age::City && !s.full() {
                continue;
            }
            let at = p + (Vec2::new(i as f32, k as f32) - 4.5) * 6.2;
            let stub = match age {
                Age::City => 1.,
                Age::Burnt => 0.75 * f32::from(spread(i * 10 + k) < 0.3),
                Age::Sand => continue,
                // One was put together again.
                _ => f32::from((i, k) == (1, 2)),
            };
            if age == Age::City {
                // Under the roof only a fly at the door sees them.
                s.post(
                    LIME,
                    at,
                    &[(1.5 * r, floor), (r, floor + 0.8), (0.9 * r, floor + h)],
                    8,
                );
                continue;
            }
            s.bull_column(at, floor, [r, h], stub);
        }
    }
    for k in 0..8 {
        for row in 0..2 {
            let at = p + Vec2::new(-39. - 5. * row as f32, (k as f32 - 3.5) * 6.6);
            match age {
                Age::City => s.bull_column(at, floor, [r, h], 1.),
                Age::Sand => (),
                _ => s.bull_column(at, floor, [r, h], 0.),
            }
        }
    }
    let hall = [p.x, p.y, 73., 73.];
    if age == Age::City {
        s.with_finish(Finish::Plaster, |s| {
            let doors = [[3.4, 8.]; 4];
            s.room(PLASTER, hall, 3.3, [floor, floor + h], doors);
            s.block(CEDAR, [p.x, p.y, 73.4, 73.4], floor + h, floor + h + 1.2);
            s.block(ROOF, [p.x, p.y, 71., 71.], floor + h + 1.2, floor + h + 1.7);
            s.teeth(GLAZE, [p.x, p.y, 73.4, 73.4], floor + h + 1.2, 2.6);
            let porch = [p.x - 41.5, p.y, 11., 56.];
            s.block(CEDAR, porch, floor + h, floor + h + 1.2);
            s.teeth(GLAZE, porch, floor + h + 1.2, 2.4);
            for z in [-1., 1.] {
                s.block(
                    PLASTER,
                    [p.x - 41., p.y + z * 32., 10., 9.],
                    floor,
                    floor + h,
                );
            }
        });
        return;
    }
    // Doors and windows of dark stone outlasted the walls of brick between them.
    let tall = if age == Age::Sand { 4.6 } else { 6.6 };
    for side in [-1., 1.] {
        for u in [-22., -13., 13., 22.] {
            let (a, b) = (
                Vec2::new(p.x + side * 34.8, p.y + u),
                Vec2::new(p.x + u, p.y + side * 34.8),
            );
            s.door_frame(LIME, a, true, floor, [1.5, 0.62 * tall]);
            s.door_frame(LIME, b, false, floor, [1.5, 0.62 * tall]);
        }
        for u in [-6.5, 6.5] {
            let (a, b) = (
                Vec2::new(p.x + side * 34.8, p.y + u),
                Vec2::new(p.x + u, p.y + side * 34.8),
            );
            s.door_frame(LIME, a, true, floor, [2.4, tall]);
            s.door_frame(LIME, b, false, floor, [2.4, tall]);
        }
    }
    if age == Age::Burnt {
        s.with_finish(Finish::Plaster, |s| {
            for (at, mean) in walls_of(hall, 3.3) {
                s.broken(MUD, at, floor, 0.6 * mean);
            }
        });
    }
}

/// The palaces of Darius, Xerxes and the last kings, and the council hall between them.
fn small_palaces(s: &mut Site, age: Age) {
    // Middle, size, podium, columns each way, their height, and the hall's half-width.
    let halls: [([f32; 4], f32, usize, f32, f32); 5] = [
        // The Tachara of Darius.
        ([61.5, 66.5, 43., 33.], 2.6, 4, 7.5, 8.),
        // The Hadish of Xerxes, on the terrace's highest ground.
        ([127.5, 23., 73., 57.], 2.2, 6, 9., 18.),
        // The council hall, with three doors.
        ([63.5, -35., 39., 22.], 1.4, 2, 7.5, 5.5),
        // The palaces on the south-western side.
        ([72.5, 23.5, 37., 54.], 1.6, 4, 6.5, 8.),
        ([146., 74.5, 40., 47.], 1.2, 4, 6.5, 8.),
    ];
    for (i, ([x, z, l, w], podium, n, h, half)) in halls.into_iter().enumerate() {
        let z = z + Z;
        let floor = T + podium;
        s.block(LIME, [x, z, l, w], T, floor);
        // Steps up on the west, their teeth carved from the same stone.
        s.climb(
            LIME,
            Vec3::new(x - 0.3 * l, T, z + 0.5 * w + 2.),
            Vec3::new(x - 0.05 * l, floor, z + 0.5 * w + 2.),
            3.6,
            T,
        );
        for a in 0..n {
            for b in 0..n {
                let u = Vec2::new(a as f32, b as f32) - 0.5 * (n - 1) as f32;
                let at = Vec2::new(x, z) + u * (2. * half / n as f32);
                match age {
                    Age::City | Age::Sand => (),
                    _ => s.bull_column(at, floor, [0.4, h], 0.),
                }
            }
        }
        if age == Age::City {
            s.with_finish(Finish::Plaster, |s| {
                let room = [x, z, l - 2., w - 2.];
                let doors = [[2., 4.5]; 4];
                s.room(PLASTER, room, 1.6, [floor, floor + h], doors);
                s.block(CEDAR, [x, z, l - 1.6, w - 1.6], floor + h, floor + h + 0.9);
                s.teeth(GLAZE, [x, z, l - 1.6, w - 1.6], floor + h + 0.9, 2.);
                // The hall stands above the rooms round it.
                let up = [x, z, 2. * half + 3., 2. * half + 3.];
                s.block(PLASTER, up, floor + h + 0.9, floor + h + 2.6);
                s.teeth(GLAZE, up, floor + h + 2.6, 2.);
            });
            continue;
        }
        // Polished door and window frames in rows, the walls between them gone.
        if i == 3 && age != Age::Burnt {
            continue;
        }
        let tall = if age == Age::Sand { 3.2 } else { 4.4 };
        for side in [-1., 1.] {
            for (k, u) in [-0.75, -0.42, 0., 0.42, 0.75].into_iter().enumerate() {
                let edge = half + 1.;
                let up = if k == 2 { tall } else { 0.7 * tall };
                let size = [if k == 2 { 1.6 } else { 1.1 }, up];
                s.door_frame(
                    LIME,
                    Vec2::new(x + side * edge, z + u * edge),
                    true,
                    floor,
                    size,
                );
                if k != 2 || i != 2 {
                    s.door_frame(
                        LIME,
                        Vec2::new(x + u * edge, z + side * edge),
                        false,
                        floor,
                        size,
                    );
                }
            }
        }
    }
    // The last gate was never finished.
    if age != Age::Sand {
        let p = Vec2::new(-117., -115. + Z);
        s.block(LIME, [p.x, p.y, 42., 36.], T, T + 0.6);
        for (x, z) in [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)] {
            let at = p + Vec2::new(x, z) * 7.;
            if age == Age::City {
                s.block(
                    LIME,
                    [at.x, at.y, 2.6, 2.6],
                    T + 0.6,
                    T + 1.4 + spread(5) * 3.,
                );
            } else {
                s.bull_column(at, T + 0.6, [0.8, 12.], 0.);
            }
            s.block(
                LIME,
                [p.x + x * 3.2, p.y + z * 15., 2., 4.6],
                T + 0.6,
                T + 3. + 2. * spread((x + 2. * z + 9.) as usize),
            );
        }
    }
}

/// The treasury, the women's quarters, the garrison's rooms and the long hall of 32 columns: mud
/// brick under flat roofs, round courts.
fn mud_halls(s: &mut Site, age: Age) {
    // Each a rectangle of the plan and its height; the courts are left out.
    let halls: [([f32; 4], f32); 13] = [
        // Treasury.
        ([49., 74., -175., -94.], 8.),
        ([74., 124., -120., -94.], 8.),
        ([74., 124., -175., -156.], 8.),
        ([124., 198., -175., -94.], 9.),
        // The women's quarters, an L of small flats round their halls.
        ([110., 164., -88., -55.], 8.5),
        ([164., 193., -88., -46.], 8.5),
        ([164., 205., -46., -2.], 7.),
        ([164., 194., -2., 52.], 7.),
        // Garrison and the hall of 32 columns, along the mountain.
        ([-138., -88., -175., -138.], 6.),
        ([-88., -55., -175., -149.], 9.),
        ([-55., 10., -175., -139.], 6.),
        ([10., 49., -175., -139.], 6.5),
        // Storerooms by the southern edge.
        ([95., 122., 60., 96.], 5.),
    ];
    for (i, ([x0, x1, z0, z1], h)) in halls.into_iter().enumerate() {
        let at = [0.5 * (x0 + x1), 0.5 * (z0 + z1) + Z, x1 - x0, z1 - z0];
        // One wing of the women's quarters was built up again in the 1930s, and is the museum.
        let again = age >= Age::Dug && i == 4;
        if age == Age::City || again {
            s.block(PLASTER, at, T, T + h);
            s.block(
                ROOF,
                [at[0], at[1], at[2] + 0.6, at[3] + 0.6],
                T + h,
                T + h + 0.6,
            );
            s.teeth(GLAZE, at, T + h + 0.6, 2.2);
            let n = s.steps(9, 5, 0);
            for k in 0..n {
                let z = at[1] + 0.5 * at[3];
                let x = x0 + at[2] * (k as f32 + 0.5) / n as f32;
                s.block(DARK, [x, z, 1.5, 0.2], T, T + 0.45 * h);
            }
            continue;
        }
        let (mean, c) = match age {
            Age::Burnt => (0.42 * h, MUD),
            Age::Sand => {
                s.taper(EARTH, at, T, T + 2.6, [0.6 * at[2], 0.5 * at[3]]);
                continue;
            }
            _ => (0.9, MUD),
        };
        for (wall, _) in walls_of(at, 2.) {
            s.broken(c, wall, T, mean);
        }
        if age == Age::Burnt || i < 4 {
            for k in 1..4 {
                let x = x0 + at[2] * k as f32 / 4.;
                s.broken(c, [x, at[1], 1.4, at[3] - 4.], T, 0.8 * mean);
            }
        }
        if age >= Age::Dug && i == 3 {
            // Rows of column feet in the treasury's great hall.
            for a in 0..s.steps(10, 5, 0) {
                for b in 0..s.steps(9, 4, 0) {
                    let u = Vec2::new(0.1 + 0.09 * a as f32, 0.1 + 0.1 * b as f32);
                    let p = Vec2::new(x0, z0 + Z) + u * Vec2::new(at[2], at[3]);
                    s.block(LIME, [p.x, p.y, 1., 1.], T, T + 0.5);
                }
            }
        }
    }
}
