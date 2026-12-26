//! Nalanda: eight monasteries in a row and the temples facing them across a wide walk. Drawn on
//! the surveyed walls; `+x` runs a little south of east, square to the row.
use super::*;

/// The survey laid square to the walls, moved so that the model stands in its middle.
const SHIFT: Vec2 = Vec2::new(6., 36.);
/// Each monastery on the survey: its west and east walls, then its north and south ones.
const HALLS: [[f32; 4]; 8] = [
    [3., 70., -242., -188.],
    [3., 70., -184., -130.],
    [3., 69., -126., -72.],
    [2., 68., -68., -14.5],
    [2., 68., -11., 40.],
    [2., 68., 45., 96.],
    [2., 67., 98., 140.],
    [2., 67., 145., 196.],
];
/// The temples west of the walk, the same way.
const TEMPLES: [[f32; 4]; 3] = [
    [-125., -54., -315., -262.],
    [-114., -42., -152., -99.],
    [-114., -52., 1., 55.],
];
const GREAT: Vec2 = Vec2::new(-5., 217.);
const PLASTER_WALL: Colour = [214, 190, 152];

pub(super) fn town(s: &mut Site) {
    let phase = s.phase.unwrap_or("dug");
    let lay = |[a, b, c, d]: [f32; 4]| {
        [
            0.5 * (a + b) + SHIFT.x,
            0.5 * (c + d) + SHIFT.y,
            b - a,
            d - c,
        ]
    };
    for (i, hall) in HALLS.into_iter().enumerate() {
        // The first monastery and the one beside it came first, by the great temple.
        if phase == "first" && i < 6 {
            continue;
        }
        let at = lay(hall);
        match phase {
            "first" | "great" => monastery(s, at),
            "burnt" => ashes(s, at, i),
            "lost" => buried(s, at, i),
            _ => dug(s, at),
        }
    }
    if phase != "first" {
        for at in TEMPLES {
            shrine(s, lay(at), phase);
        }
    }
    let p = GREAT + SHIFT;
    if phase == "lost" {
        s.placed(p, 0., |s| {
            let line = [(24., 0.), (19., 6.), (11., 14.), (5., 17.5), (0., 18.)];
            s.mound(TURF, &line, 4.);
        });
        return;
    }
    s.placed(p, 0., |s| great_temple(s, phase));
}

/// Two storeys of cells round a paved court, with a porch toward the walk.
fn monastery(s: &mut Site, [x, z, l, w]: [f32; 4]) {
    let (deep, h) = (9., 9.);
    let c = BRICK;
    for side in [-1., 1.] {
        s.block(c, [x, z + side * 0.5 * (w - deep), l, deep], 0., h);
        let half = 0.5 * (w - 2. * deep - 4.);
        let v = side * (2. + 0.5 * half);
        s.block(c, [x - 0.5 * (l - deep), z + v, deep, half], 0., h);
        s.block(c, [x - 0.5 * l - 3., z + side * 6., 6., 6.], 0., 6.4);
    }
    s.block(c, [x + 0.5 * (l - deep), z, deep, w - 2. * deep], 0., h);
    s.block(c, [x - 0.5 * (l - deep), z, deep, 4.], 4.4, h);
    s.block(TILE, [x - 0.5 * l - 3., z, 6.4, 18.4], 6.4, 7.);
    let court = [x, z, l - 2. * deep, w - 2. * deep];
    s.block(SAND, court, 0., 0.62);
    for y in [4.3, h] {
        verandah(s, court, y);
    }
    s.block(TILE, [x, z - 0.5 * (w - deep), l, deep + 0.8], h, h + 0.5);
    s.block(TILE, [x, z + 0.5 * (w - deep), l, deep + 0.8], h, h + 0.5);
    for side in [-1., 1.] {
        let at = [x + side * 0.5 * (l - deep), z, deep + 0.4, w - 2. * deep];
        s.block(TILE, at, h, h + 0.5);
    }
    // The shrine opposite the gate, under its own tower.
    let at = [x + 0.5 * l - 8., z, 11., 11.];
    s.taper(PLASTER_WALL, at, h + 0.5, h + 9., [5., 5.]);
    s.cupola(GOLD, Vec2::new(at[0], z), h + 9., 1.7, 2.6);
    if s.near() {
        for y in [1.4, 5.8] {
            for side in [-1., 1.] {
                let at = Vec3::new(x, y, z + side * (0.5 * w + 0.02));
                s.lights(SHADE, at, Vec2::Y * side, [9., 6.6], [0.9, 1.5]);
            }
        }
    }
}

/// A gallery round the inside of a court, its roof at `y`.
fn verandah(s: &mut Site, [x, z, l, w]: [f32; 4], y: f32) {
    let lo = if y > 5. { 4.7 } else { 0.62 };
    for side in [-1., 1.] {
        s.block(TILE, [x, z + side * (0.5 * w - 1.3), l, 2.6], y, y + 0.4);
        let at = [x + side * (0.5 * l - 1.3), z, 2.6, w - 5.2];
        s.block(TILE, at, y, y + 0.4);
        let n = s.steps(10, 6, 0);
        for i in 0..n {
            let u = (l - 3.) * (i as f32 / (n - 1) as f32 - 0.5);
            let at = [x + u, z + side * (0.5 * w - 2.4), 0.4, 0.4];
            s.block(TIMBER, at, lo, y);
        }
    }
}

/// The walls of a monastery soon after the fire: roofless, black at the top.
fn ashes(s: &mut Site, [x, z, l, w]: [f32; 4], i: usize) {
    let deep = 9.;
    for side in [-1., 1.] {
        for off in [0.5, 0.5 - deep / w] {
            let at = [x, z + side * off * w, l, 1.8];
            let tall = 4.4 + 2. * spread(i * 3 + side as usize);
            s.broken(BRICK, inside(at, [x, z, l, w]), 0., tall);
        }
        let at = [x + side * (0.5 * l - 0.9), z + 5. * side, 1.8, w - 14.];
        s.broken(CHARRED, at, 0., 5.);
    }
    for k in 0..s.steps(5, 3, 1) {
        // Fallen beams and roof tiles lie in the court.
        let p = Vec2::new(
            x + 0.6 * l * (spread(i * 7 + k) - 0.5),
            z + 0.4 * w * (spread(i * 5 + 3 * k) - 0.5),
        );
        s.taper(CHARRED, [p.x, p.y, 8., 5.], 0., 1.5, [3., 1.5]);
    }
}

/// A monastery under earth and grass: a low bank round a hollow, with bricks showing.
fn buried(s: &mut Site, [x, z, l, w]: [f32; 4], i: usize) {
    for side in [-1., 1.] {
        let at = [x, z + side * 0.5 * (w - 12.), l, 12.];
        s.taper(TURF, at, 0., 2.6 + spread(i + 9), [l - 6., 5.]);
        let at = [x + side * 0.5 * (l - 12.), z, 12., w - 14.];
        s.taper(TURF, at, 0., 2.5, [5., w - 14.]);
        let p = Vec2::new(x + side * 0.3 * l, z + side * 0.5 * (w - 12.));
        s.block(OLD_BRICK, [p.x, p.y, 5., 1.6], 0., 4.2);
        s.tree(p + Vec2::new(8., 1.), 2., 6. + 4. * spread(i * 3));
    }
}

const CHARRED: Colour = [88, 66, 56];

/// `at` pushed in so that it keeps within `rect`.
fn inside(at: [f32; 4], rect: [f32; 4]) -> [f32; 4] {
    let half = 0.5 * (rect[3] - at[3]);
    [
        at[0],
        at[1].clamp(rect[1] - half, rect[1] + half),
        at[2],
        at[3],
    ]
}

/// The dug-out plan: thick outer walls, a ring of cells and the court.
fn dug(s: &mut Site, [x, z, l, w]: [f32; 4]) {
    let c = OLD_BRICK;
    let deep = 9.;
    let mean = 2.;
    s.rooms_left(c, [x, z, l, w], [1, 1], 1.9, [0., mean]);
    s.rooms_left(
        c,
        [x, z, l - 2. * deep, w - 2. * deep],
        [1, 1],
        1.1,
        [0., 1.4],
    );
    let n = s.steps(9, 5, 0);
    for side in [-1., 1.] {
        for i in 1..n {
            let u = l * (i as f32 / n as f32 - 0.5);
            let at = [x + u, z + side * 0.5 * (w - deep), 1., deep - 1.];
            s.block(c, at, 0., 1.2 + 0.8 * spread(i * 7 + side as usize));
        }
        let at = [x - 0.5 * l - 2.4, z + side * 6., 4.8, 4.];
        s.block(c, at, 0., 1.5);
    }
    s.block(c, [x + 0.5 * l - 8., z, 7., 8.], 0., 2.2);
}

/// A temple on a high base with a tower over the middle and a smaller one at each corner.
fn shrine(s: &mut Site, [x, z, l, w]: [f32; 4], phase: &str) {
    if phase == "lost" {
        s.taper(TURF, [x, z, l, w], 0., 4., [0.6 * l, 0.6 * w]);
        s.taper(TURF, [x, z, 0.6 * l, 0.6 * w], 4., 9., [6., 6.]);
        return;
    }
    if phase != "great" {
        let c = OLD_BRICK;
        s.rooms_left(c, [x, z, l, w], [1, 1], 1.6, [0., 1.6]);
        s.block(c, [x, z, 0.62 * l, 0.62 * w], 0., 3.);
        s.broken(c, [x, z - 0.2 * w, 0.4 * l, 3.], 3., 3.);
        s.broken(c, [x - 0.18 * l, z, 3., 0.36 * w], 3., 4.);
        return;
    }
    s.block(BRICK, [x, z, l, w], 0., 2.);
    s.block(PLASTER_WALL, [x, z, 0.66 * l, 0.7 * w], 2., 8.);
    spire(s, Vec2::new(x, z), 8., [18., 26.]);
    for i in 0..4 {
        let way = Vec2::from_angle(0.25 * PI + 0.5 * PI * i as f32) * 2_f32.sqrt();
        let p = Vec2::new(x, z) + way * Vec2::new(0.42 * l, 0.42 * w);
        spire(s, p, 2., [7., 11.]);
    }
    let foot = Vec3::new(x + 0.5 * l + 5., 0., z);
    let head = Vec3::new(x + 0.33 * l, 8., z);
    s.climb(BRICK, foot, head, 7., 0.);
    let at = Vec3::new(x + 0.33 * l + 0.05, 8., z);
    s.block(SHADE, [x + 9.1, z, 0.2, 3.], at.y, at.y + 4.);
}

/// A square tower, `[wide, high]`, drawn in by tiers under a gilded top.
fn spire(s: &mut Site, p: Vec2, lo: f32, [wide, high]: [f32; 2]) {
    let n = s.steps(6, 4, 2);
    for i in 0..n {
        let [a, b] = [i, i + 1].map(|k| k as f32 / n as f32);
        let [w0, w1] = [a, b].map(|t| wide * (1. - 0.66 * t));
        let [y0, y1] = [a, b].map(|t| lo + high * t);
        s.taper(PLASTER_WALL, [p.x, p.y, w0, w0], y0, y1, [w1, w1]);
        if s.near() {
            let lip = w0 + 0.05 * wide;
            s.block(BRICK, [p.x, p.y, lip, lip], y0, y0 + 0.03 * high);
        }
    }
    let r = 0.2 * wide;
    let y = lo + high;
    let line = [
        (0.8 * r, y),
        (r, y + 0.4 * r),
        (0.6 * r, y + r),
        (0., y + 2. * r),
    ];
    s.post(GOLD, p, &line, s.steps(14, 8, 5));
}

/// The great temple by the south end: stairs up a stepped mass to a shrine, towers of stucco
/// saints at its corners and small stupas all about.
fn great_temple(s: &mut Site, phase: &str) {
    let whole = matches!(phase, "first" | "great");
    let c = if whole { PLASTER_WALL } else { OLD_BRICK };
    // It was small at first, and was built over six times.
    let k = if phase == "first" { 0.55 } else { 1. };
    let tiers = [[34., 38., 6.], [27., 30., 12.], [20., 22., 18.]];
    let mut lo = 0.;
    for [l, w, hi] in tiers {
        s.block(c, [0., 0., k * l, k * w], lo, k * hi);
        if s.near() {
            let lip = [0., 0., k * l + 0.6, k * w + 0.6];
            s.block(c, lip, k * hi - 0.7, k * hi - 0.2);
        }
        lo = k * hi;
    }
    if whole {
        spire(s, Vec2::ZERO, lo, [k * 13., k * 17.]);
    } else {
        s.rooms_left(c, [0., 0., 11., 11.], [1, 1], 1.6, [lo, 2.6]);
    }
    s.climb(
        c,
        Vec3::new(0., 0., -k * 24.),
        Vec3::new(0., k * 18., -k * 10.),
        k * 9.,
        0.,
    );
    for (i, (u, v)) in [(1., 1.), (1., -1.), (-1., 1.), (-1., -1.)]
        .into_iter()
        .enumerate()
    {
        // The fourth tower is gone.
        if whole || i != 3 {
            let p = Vec2::new(u * k * 17.5, v * k * 19.);
            let tall = if whole { 15. } else { 12. };
            s.taper(c, [p.x, p.y, k * 6., k * 6.], 0., k * tall, [k * 3.4; 2]);
            if whole {
                s.cupola(c, p, k * tall, k * 1.7, k * 2.6);
            }
            corner_saints(s, p, k, [u, v]);
        }
    }
    for i in 0..s.steps(26, 20, 8) {
        let a = TAU * i as f32 / s.steps(26, 20, 8) as f32;
        let p = Vec2::new(23.4 * a.cos(), 24.6 * a.sin());
        if p.y < -14. && p.x.abs() < 8. {
            continue;
        }
        let r = 0.8 + 0.7 * spread(i * 3);
        s.block(c, [p.x, p.y, 2.2 * r, 2.2 * r], 0., 0.9 * r);
        s.cupola(c, p, 0.9 * r, r, if whole { 1.7 * r } else { 0.8 * r });
    }
}

fn corner_saints(s: &mut Site, p: Vec2, k: f32, [u, v]: [f32; 2]) {
    if !s.near() || k < 1. {
        return;
    }
    for y in [2.4, 6., 9.4] {
        let wide = 3. - 0.11 * y;
        for out in [Vec2::X * u, Vec2::Y * v] {
            let at = point(p + out * (wide + 0.02), y);
            s.lights(SHADE, at, out, [2., 2.], [1.1, 2.1]);
        }
    }
}
