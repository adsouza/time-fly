//! Trim: a keep of twenty corners, a square with a tower on the middle of each side, inside a long ring of
//! wall by the Boyne. `+x` is south-east, along the river, and `-z` is the river's side.
use super::*;

/// The keep's middle, and how far its walls turn from the landmark's frame.
const KEEP: Vec2 = Vec2::new(3.9, -0.2);
const TURN: f32 = -PI / 3.;
/// The square middle, and the towers on its west, south and east sides, then the lost one.
const CORE: [f32; 4] = [-0.2, -3.2, 18.8, 23.];
const SIDES: [[f32; 4]; 4] = [
    [-12.2, -5.4, 5.6, 6.3],
    [-1., 11.4, 9.5, 6.8],
    [12.2, -4.9, 6.2, 8.3],
    [-0.4, -17.8, 9.4, 6.6],
];
/// How high the middle, its corner turrets and the towers on its sides stand.
const HEAD: f32 = 21.;
const TURRETS: f32 = 26.;
const TOWERS: f32 = 19.5;
const WALL: f32 = 7.6;

/// The ring of wall, clockwise from the gate of the Dublin road; the last runs along the river.
const RING: [&[[f32; 2]]; 5] = [
    &[
        [67.5, 1.2],
        [48.1, 22.],
        [43.5, 27.8],
        [21.4, 41.6],
        [-8.2, 59.],
    ],
    &[[-8.2, 59.], [-38.4, 53.4], [-54.4, 14.]],
    &[[-64., -3.], [-71.4, -17.8], [-77., -31.]],
    &[
        [-72.5, -39.5],
        [-49.8, -48.8],
        [-24., -52.],
        [31., -54.6],
        [52.4, -51.5],
        [81.1, -48.5],
    ],
    &[[81.1, -48.5], [82.2, -32.4], [79.1, -17.9], [76.5, -8.]],
];
/// The round towers on the ring, all on its landward side but the last.
const ROUND: [[f32; 2]; 5] = [
    [46., 25.4],
    [21.4, 42.2],
    [-8.2, 58.],
    [-38.4, 53.],
    [80.6, -48.],
];

pub(super) fn castle(s: &mut Site) {
    let phase = s.phase.unwrap_or("today").to_owned();
    let whole = matches!(phase.as_str(), "complete" | "hall" | "decline");
    s.with_finish(Finish::Stone, |s| {
        let stone = if phase == "complete" || phase == "works" || phase == "hall" {
            NEW
        } else {
            OLD
        };
        if phase == "works" {
            ringwork(s);
        } else {
            ring(s, stone, whole);
            gates(s, stone, whole);
        }
        s.placed(KEEP, TURN, |s| match phase.as_str() {
            "works" => half_built(s, stone),
            _ => keep(s, stone, whole),
        });
        match phase.as_str() {
            "hall" => great_hall(s, stone, true),
            "decline" => great_hall(s, stone, false),
            "ruin" | "today" => footings(s, stone),
            _ => {}
        }
    });
    if phase == "ruin" {
        for (i, w) in RING[1].windows(2).enumerate() {
            let [a, b] = [Vec2::from(w[0]), Vec2::from(w[1])];
            let out = -(b - a).normalize().perp();
            let mid = 0.5 * (a + b) + out * 0.8 * if i == 0 { 1. } else { -1. };
            let wall = Wall {
                at: mid,
                out: out * if i == 0 { 1. } else { -1. },
                lod: s.lod,
            };
            ivy(s, wall, [-7., 6.], [0., WALL]);
        }
    }
}

/// The keep's foot spreads out in a plinth; each tower stands a little lower than the middle.
fn keep(s: &mut Site, c: Colour, whole: bool) {
    let [x, z, l, w] = CORE;
    let t = 3.;
    s.taper(c, [x, z, l + 3., w + 3.], 0., 2.8, [l + 0.2, w + 0.2]);
    let holes = |lo: f32| [-5.6, 5.6].map(|u| Opening::new(u, 0.9, lo, lo + 2., Head::Round));
    let (a, b) = (0.5 * (l - t), 0.5 * (w - t));
    let sides = [
        [Vec2::new(x - a, z - b - 1.5), Vec2::new(x - a, z + b + 1.5)],
        [Vec2::new(x + a, z - b - 1.5), Vec2::new(x + a, z + b + 1.5)],
        [Vec2::new(x - a + 1.5, z - b), Vec2::new(x + a - 1.5, z - b)],
        [Vec2::new(x - a + 1.5, z + b), Vec2::new(x + a - 1.5, z + b)],
    ];
    s.block(c, [x, z, l - 2. * t, w - 2. * t], 0., 3.);
    for line in sides {
        for [lo, hi] in [[0., 9.], [9., 15.4], [15.4, HEAD]] {
            let wall = Pierced {
                line,
                thick: t,
                y: [lo, hi],
            };
            let cut = holes(lo + 1.6);
            wall.build(s, c, if lo > 0. { &cut } else { &[] });
        }
    }
    // A wall across the middle, as the masons left it.
    s.block(c, [x, z, 1.6, w - 2. * t], 0., 17.);
    for (i, rect) in SIDES.into_iter().enumerate() {
        let [x, z, l, w] = rect;
        if i == 3 && !whole {
            s.strewn(c, rect, 0., s.steps(14, 8, 4), 1.4);
            continue;
        }
        s.taper(c, [x, z, l + 2.4, w + 2.4], 0., 2.8, [l + 0.1, w + 0.1]);
        s.block(c, rect, 0., TOWERS);
        for (wall, _) in Wall::sides(rect, s.lod) {
            for y in [4., 9.8, 15.2] {
                let o = Opening::new(0.6, 0.6, y, y + 1.9, Head::Round);
                s.window([DARK, DRESSED], wall, o);
            }
        }
        teeth(s, c, rect, TOWERS, whole);
    }
    for (i, k) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
        let rect = [x + i * (0.5 * l - 2.4), z + k * (0.5 * w - 2.4), 4.8, 4.8];
        let top = if whole || i + k < 1. {
            TURRETS
        } else {
            TURRETS - 1.4
        };
        s.block(c, rect, HEAD - 0.1, top);
        teeth(s, c, rect, top, whole);
        for (wall, _) in Wall::sides(rect, s.lod) {
            let o = Opening::new(0., 0.6, HEAD + 1.4, HEAD + 3.2, Head::Round);
            s.window([DARK, DRESSED], wall, o);
        }
    }
    let line = |a: [f32; 2], b: [f32; 2]| [Vec2::from(a), Vec2::from(b)];
    let (a, b) = (0.5 * l - 0.4, 0.5 * w - 0.4);
    for ends in [
        line([x - a, z - b + 5.], [x - a, z + b - 5.]),
        line([x + a, z - b + 5.], [x + a, z + b - 5.]),
        line([x - a + 5., z - b], [x + a - 5., z - b]),
        line([x - a + 5., z + b], [x + a - 5., z + b]),
    ] {
        if whole {
            s.merlons(c, ends, HEAD, 2.8, [1.7, 1.4, 0.7]);
        } else {
            let (mid, size) = (0.5 * (ends[0] + ends[1]), (ends[1] - ends[0]).abs());
            s.broken(
                c,
                [mid.x, mid.y, size.x.max(0.8), size.y.max(0.8)],
                HEAD - 0.1,
                0.9,
            );
        }
    }
    // Two roofs side by side while the lords lived here.
    for side in [-1., 1.] {
        let roof = [x + side * 3.6, z, 7., w - 2. * t];
        if whole {
            s.gabled(SHINGLE, roof, [HEAD - 4., HEAD - 0.2]);
        } else {
            s.block(LEAD, roof, 12.4, 12.7);
        }
    }
    // The door is on the first floor of the east tower, up a flight of steps.
    let [x, z, l, w] = SIDES[2];
    let door = Wall::new([x, z - 0.5 * w], [0., -1.], s.lod);
    s.window(
        [OAK, DRESSED],
        door,
        Opening::new(0., 1.7, 3.4, 6.2, Head::Round),
    );
    let foot = Vec3::new(x + 0.5 * l + 6., 0., z - 0.5 * w - 1.4);
    s.climb(c, foot, Vec3::new(x + 1.6, 3.4, foot.z), 2.2, 0.);
    s.block(c, [x, foot.z, 3.4, 2.6], 0., 3.4);
}

fn teeth(s: &mut Site, c: Colour, [x, z, l, w]: [f32; 4], y: f32, whole: bool) {
    let (a, b) = (0.5 * l - 0.35, 0.5 * w - 0.35);
    for side in [-1., 1.] {
        if whole {
            let across = Vec2::new(x, z + side * b);
            let along = Vec2::new(x + side * a, z);
            let size = [1.3, 1.3, 0.7];
            s.merlons(
                c,
                [across - Vec2::X * a, across + Vec2::X * a],
                y,
                2.2,
                size,
            );
            s.merlons(c, [along - Vec2::Y * b, along + Vec2::Y * b], y, 2.2, size);
        } else {
            s.broken(c, [x, z + side * b, l, 0.7], y - 0.1, 0.8);
            s.broken(c, [x + side * a, z, 0.7, w - 1.4], y - 0.1, 0.7);
        }
    }
}

/// The first keep: stone to the second floor inside a scaffold, with the winter's straw on it.
fn half_built(s: &mut Site, c: Colour) {
    let [x, z, l, w] = CORE;
    let high = 12.4;
    s.taper(c, [x, z, l + 3., w + 3.], 0., 2.8, [l + 0.2, w + 0.2]);
    s.room(c, CORE, 3., [0., high], [[0.; 2]; 4]);
    s.block(c, [x, z, 1.6, w - 6.], 0., high - 1.);
    s.block(SHINGLE, [x, z, l - 6., w - 6.], 7.6, 8.);
    for side in [-1., 1.] {
        s.broken(c, [x, z + side * (0.5 * w - 1.5), l, 3.], high - 0.1, 1.4);
    }
    for rect in SIDES {
        let [x, z, l, w] = rect;
        s.taper(c, [x, z, l + 2.4, w + 2.4], 0., 2.8, [l + 0.1, w + 0.1]);
        s.block(c, rect, 0., high - 2.2);
        s.broken(c, rect, high - 2.3, 1.2);
    }
    // Poles, ledges and a crane with its wheel.
    let (a, b) = (0.5 * l + 2., 0.5 * w + 2.);
    let n = s.steps(5, 3, 2);
    for side in [-1., 1.] {
        for i in 0..=n {
            let u = i as f32 / n as f32 - 0.5;
            for p in [
                Vec2::new(x + 2. * a * u, z + side * b),
                Vec2::new(x + side * a, z + 2. * b * u),
            ] {
                s.rod(OAK, point(p, 0.), point(p, high + 2.4), 0.11);
            }
        }
        for y in [5., 9., high] {
            s.block(OAK, [x, z + side * (b - 0.8), 2. * a, 1.4], y, y + 0.14);
            s.block(OAK, [x + side * (a - 0.8), z, 1.4, 2. * b], y, y + 0.14);
        }
    }
    let mast = Vec3::new(x + 3., high - 1., z);
    s.rod(OAK, mast, mast + Vec3::Y * 7., 0.22);
    let tip = mast + Vec3::new(8., 9., 3.);
    s.rod(OAK, mast + Vec3::Y * 4., tip, 0.16);
    s.rod(OAK, tip, tip - Vec3::Y * 9., 0.05);
}

/// Before the stone wall: a bank of earth and a fence of split oak.
fn ringwork(s: &mut Site) {
    let n = s.steps(40, 24, 14);
    let on = |i: usize| KEEP + radial(i, n) * Vec2::new(33., 30.);
    for i in 0..n {
        // Left open on the south for the gate.
        if (i as f32 / n as f32 - 0.25).abs() < 0.03 {
            continue;
        }
        let line = [on(i), on(i + 1)];
        let mid = 0.5 * (line[0] + line[1]);
        let out = (mid - KEEP).normalize();
        s.walling(LAWN, [line[0] - out, line[1] - out], 5., [0., 1.2]);
        s.walling(LAWN, line, 2.8, [0., 2.2]);
        s.walling(OAK, line, 0.35, [2.1, 5.]);
        if s.full() {
            let way = (line[1] - line[0]) / 4.;
            for k in 0..4 {
                let p = line[0] + way * (k as f32 + 0.5);
                s.block(OAK, [p.x, p.y, 0.5, 0.5], 4.9, 5.7);
            }
        }
    }
    let gate = KEEP + Vec2::new(0., 30.);
    s.placed(gate, 0.5 * PI, |s| {
        s.gateway(OAK, Vec2::ZERO, [0., 7.4], [7., 3.], &[[0., 3., 4.]]);
    });
    for (x, z, l, w) in [
        (-40., 26., 12., 6.),
        (-46., -20., 9., 5.),
        (44., -30., 14., 6.),
        (46., 8., 9., 5.),
    ] {
        s.block(MUD, [x, z, l, w], 0., 2.4);
        s.gabled(STRAW, [x, z, l + 1., w + 1.4], [2.2, 5.4]);
    }
}

/// The ring of wall. The river's side falls first.
fn ring(s: &mut Site, c: Colour, whole: bool) {
    for (i, part) in RING.iter().enumerate() {
        for w in part.windows(2) {
            let ends = [Vec2::from(w[0]), Vec2::from(w[1])];
            if whole {
                s.walling(c, ends, 1.7, [0., WALL]);
                s.merlons(c, ends, WALL, 2.8, [1.7, 1.4, 0.7]);
                continue;
            }
            let long = ends[0].distance(ends[1]);
            let n = ((long / if s.near() { 4.5 } else { 11. }).ceil() as usize).max(1);
            for k in 0..n {
                let at = |k: usize| ends[0].lerp(ends[1], k as f32 / n as f32);
                let ragged = spread(k * 7 + i * 13 + long as usize);
                let high = if i == 3 {
                    0.9 + 3. * ragged * ragged
                } else {
                    WALL - 0.4 - 2.2 * ragged
                };
                s.walling(c, [at(k), at(k + 1)], 1.6, [0., high]);
            }
        }
    }
    let n = s.steps(16, 10, 6);
    for (i, p) in ROUND.into_iter().enumerate() {
        let (p, r) = (Vec2::from(p), 3.7);
        let high = if whole {
            11.4
        } else {
            9. - 1.3 * (i % 3) as f32
        };
        s.post(c, p, &[(r + 0.7, 0.), (r, 2.4), (r, high)], n);
        if whole {
            s.arc(c, p, [r - 0.6, 0.6], [0., TAU], n, [high - 0.1, high + 0.7]);
            s.cone_roof(SHINGLE, p, r - 0.3, [high, high + 3.6]);
        }
        for k in 0..3 {
            let wall = Wall::round(p, r, 0.4 + 0.7 * (i + 2 * k) as f32, s.lod);
            s.window(
                [DARK, DRESSED],
                wall,
                Opening::new(0., 0.4, 4.2, 5.9, Head::Flat),
            );
        }
    }
    // The square towers of the river's side.
    for [x, z, l, w] in [
        [-78.2, -37.2, 9., 9.],
        [-22., -52.6, 8., 6.],
        [31., -54.8, 4.6, 5.],
    ] {
        let high = if whole { 11. } else { 6. };
        s.block(c, [x, z, l, w], 0., high);
        teeth(s, c, [x, z, l, w], high, whole);
    }
}

/// The gate to the town, with its eight-sided head, and the round gate of the Dublin road with a long
/// barbican over the ditch.
fn gates(s: &mut Site, c: Colour, whole: bool) {
    let town = Vec2::new(-57.4, 3.2);
    s.placed(town, 65_f32.to_radians(), |s| {
        let wide = 10.;
        let arch = Opening::new(0., 3., 0., 4.2, Head::Round);
        for side in [-1., 1.] {
            s.block(
                c,
                [side * 0.25 * (wide + 3.), 0., 0.5 * (wide - 3.), 13.],
                0.,
                8.,
            );
        }
        s.block(c, [0., 0., 3., 13.], 4.2, 8.);
        for (z, out) in [(6.5, 1.), (-6.5, -1.)] {
            let wall = Wall::new([0., z], [0., out], s.lod);
            wall.arch(s.m.part(c), arch, [3., 4.22], [-13., 0.]);
        }
        let n = 8;
        let high = if whole { 14. } else { 12.6 };
        s.post(c, Vec2::ZERO, &[(5.6, 7.9), (5.2, high)], n);
        if whole {
            s.arc(
                c,
                Vec2::ZERO,
                [4.4, 0.7],
                [0., TAU],
                n,
                [high - 0.1, high + 1.1],
            );
        }
        for k in 0..4 {
            let v = Vec2::from_angle(PI / 8. + 0.5 * PI * k as f32);
            s.light(DARK, point(v * 5.1, 9.6), v, [0.7, 1.9], false);
        }
    });
    let gate = Vec2::new(70.4, -3.4);
    s.placed(gate, 28_f32.to_radians(), |s| {
        let n = s.steps(20, 12, 8);
        let high = if whole { 13.6 } else { 12.4 };
        s.post(c, Vec2::ZERO, &[(6.4, 0.), (5.9, 2.), (5.9, high)], n);
        if whole {
            for k in 0..8 {
                let p = Vec2::from_angle(TAU * (k as f32 + 0.5) / 8.) * 5.4;
                s.block(c, [p.x, p.y, 1.5, 1.5], high - 0.1, high + 1.3);
            }
        }
        // The passage runs out over the ditch to a small gate of its own.
        for side in [-1., 1.] {
            s.block(c, [9., side * 2.5, 9., 1.2], 0., 6.4);
        }
        let arch = Opening::new(0., 3.8, 0., 4.4, Head::Round);
        let front = Wall::new([13.5, 0.], [1., 0.], s.lod);
        for side in [-1., 1.] {
            s.block(c, [12.2, side * 2.6, 2.6, 1.6], 0., 8.6);
        }
        s.block(c, [12.2, 0., 2.6, 6.8], 4.4, 8.6);
        front.arch(s.m.part(c), arch, [3.8, 4.42], [-2.6, 0.]);
        s.light(DARK, Vec3::new(5.9, 0., 0.), Vec2::X, [2.6, 3.8], false);
        s.light(DARK, Vec3::new(-6., 0., 0.), Vec2::NEG_X, [2.6, 3.8], false);
        s.light(DARK, Vec3::new(5.9, 7.6, 0.), Vec2::X, [0.8, 1.8], false);
    });
}

/// The great hall by the river, long and wide with a steep roof, and the lord's rooms beside it.
fn great_hall(s: &mut Site, c: Colour, roofed: bool) {
    let hall = [6., -44., 31., 13.];
    let rooms = [-18., -43., 11., 9.];
    for (rect, eaves, ridge) in [(hall, 7., 14.6), (rooms, 7.8, 12.4)] {
        let [x, z, l, w] = rect;
        let line = |k: f32| {
            let edge = z + k * 0.5 * (w - 1.2);
            [Vec2::new(x - 0.5 * l, edge), Vec2::new(x + 0.5 * l, edge)]
        };
        let holes: Vec<_> = bays(l - 2., (l / 5.5) as usize)
            .map(|u| Opening::new(u, 1.3, 2.4, 5.6, Head::Pointed))
            .collect();
        for k in [-1., 1.] {
            let wall = Pierced {
                line: line(k),
                thick: 1.2,
                y: [0., eaves],
            };
            wall.build(s, c, &holes);
            let end = x + k * 0.5 * (l - 1.2);
            s.block(c, [end, z, 1.2, w - 2.4], 0., eaves);
            s.gabled(c, [end, z, 1.2, w], [eaves - 0.02, ridge - 0.2]);
        }
        if roofed {
            s.gabled(SHINGLE, [x, z, l - 0.6, w + 0.9], [eaves - 0.1, ridge]);
        } else {
            // What is left of the roof: bare couples of oak.
            for u in bays(l - 3., s.steps(9, 6, 3)) {
                let top = Vec3::new(x + u, ridge - 0.2, z);
                for k in [-0.5, 0.5] {
                    s.rod(OAK, Vec3::new(x + u, eaves, z + k * w), top, 0.16);
                }
            }
        }
    }
    if roofed {
        s.post(OAK, Vec2::new(6., -44.), &[(0.9, 13.6), (0.9, 16.)], 8);
    }
}

/// All that shows of the hall today: the lowest courses of its walls and the feet of its pillars.
fn footings(s: &mut Site, c: Colour) {
    for [x, z, l, w] in [
        [6., -44., 31., 13.],
        [-18., -43., 11., 9.],
        [40., -40., 14., 8.],
    ] {
        for k in [-0.5, 0.5] {
            s.broken(c, [x, z + k * (w - 1.2), l, 1.2], 0., 1.);
            s.broken(c, [x + k * (l - 1.2), z, 1.2, w - 2.4], 0., 1.1);
        }
    }
    for k in 0..4 {
        for side in [-2.2, 2.2] {
            s.block(c, [-3. + 6. * k as f32, -44. + side, 1., 1.], 0., 0.8);
        }
    }
}
