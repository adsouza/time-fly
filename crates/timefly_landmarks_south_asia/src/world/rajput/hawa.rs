//! The Hawa Mahal of Jaipur, the Palace of Winds: a five-storey screen of little windows only one
//! room deep, with two courts behind it. `+x` looks out over the street, a little south of east.
use super::*;

const PINK: [Colour; 2] = [[196, 116, 96], [208, 112, 88]];
const LIME: Colour = [242, 228, 208];
/// The front wall, and the floor its lowest row of windows stands on, over the shops.
const FACE: f32 = 17.;
const FLOOR: f32 = 5.;
const STOREY: f32 = 3.;
/// How many bays each storey has, from the lowest.
const BAYS: [usize; 5] = [13, 13, 11, 7, 3];
const GAP: f32 = 3.4;

pub(super) fn mahal(s: &mut Site) {
    let c = PINK[usize::from(s.phase == Some("now"))];
    // The shops at the foot, and the wings either side.
    let long = BAYS[0] as f32 * GAP + 1.;
    s.block(c, [FACE - 3., 0., 6., 76.], 0., FLOOR);
    for side in [-1., 1.] {
        let mid = side * 0.25 * (76. + long);
        let w = 0.5 * (76. - long);
        s.block(c, [FACE - 3.4, mid, 5.2, w], FLOOR, FLOOR + 6.);
        s.block(LIME, [FACE - 3.4, mid, 5.6, w], FLOOR + 5.4, FLOOR + 5.8);
        let line = Vec3::new(FACE - 0.8, FLOOR + 1., mid);
        s.lights(SHADE, line, Vec2::X, [4., 3.2], [1.2, 2.6]);
    }
    let shops = s.steps(20, 20, 0);
    for i in 0..shops {
        let z = 3.7 * (i as f32 - 9.5);
        s.patch(
            SHADE,
            Vec3::new(FACE + 0.05, 0., z),
            Vec2::X,
            [-1.2, 1.2],
            [0.2, 3.2],
        );
    }
    s.block(LIME, [FACE - 2.6, 0., 6., 76.4], FLOOR - 0.5, FLOOR);
    for (i, &n) in BAYS.iter().enumerate() {
        storey(s, c, i, n);
    }
    crest(s, c);
    behind(s, c);
}

fn storey(s: &mut Site, c: Colour, i: usize, n: usize) {
    let lo = FLOOR + STOREY * i as f32;
    let hi = lo + STOREY;
    let long = n as f32 * GAP + 1.;
    // The upper storeys are a single room deep.
    let deep = if i < 2 { 7. } else { 3.6 };
    s.block(c, [FACE - 0.5 * deep, 0., deep, long], lo, hi);
    s.block(LIME, [FACE + 0.1, 0., 0.3, long], hi - 0.24, hi);
    for k in 0..n {
        bay(
            s,
            c,
            Vec2::new(FACE, GAP * (k as f32 - 0.5 * (n - 1) as f32)),
            lo,
        );
    }
}

/// One bay: half of an eight-sided turret, its three faces full of little windows, under a dome.
fn bay(s: &mut Site, c: Colour, p: Vec2, lo: f32) {
    let line = [[0., -1.4], [1.1, -0.75], [1.1, 0.75], [0., 1.4]].map(|q| p + Vec2::from(q));
    let top = lo + 2.05;
    s.polygon(c, &line, lo + 0.1, top);
    let rim = line.map(|q| p + (q - p) * 1.16);
    if s.near() {
        s.polygon(LIME, &rim, lo, lo + 0.14);
        s.polygon(LIME, &rim, top, top + 0.1);
    }
    let [y0, y1] = [lo + 0.36, top - 0.12];
    for (a, b, across) in [
        (line[0], line[1], 2),
        (line[1], line[2], 3),
        (line[2], line[3], 2),
    ] {
        let out = (b - a).normalize().perp() * -1.;
        let half = 0.44 * a.distance(b);
        let at = point(0.5 * (a + b) + out * 0.03, 0.);
        if !s.full() {
            s.patch(SHADE, at, out, [-0.8 * half, 0.8 * half], [y0, y1]);
            continue;
        }
        let up = 3;
        let [w, h] = [2. * half / across as f32, (y1 - y0) / up as f32];
        for i in 0..across {
            for j in 0..up {
                let u = -half + w * i as f32;
                let y = y0 + h * j as f32;
                let pane = ([u + 0.16 * w, u + 0.84 * w], [y + 0.14 * h, y + 0.86 * h]);
                s.patch(SHADE, at, out, pane.0, pane.1);
            }
        }
    }
    let n = s.steps(5, 3, 2);
    let r = 1.2;
    s.shell(c, n, s.steps(4, 2, 1), |u, v| {
        let (sin, cos) = (PI * (u - 0.5)).sin_cos();
        let (up, out) = (0.5 * PI * v).sin_cos();
        Vec3::new(
            p.x + r * cos * out,
            top + 0.1 + 0.8 * up,
            p.y + r * sin * out,
        )
    });
}

/// The curved top of the screen, like the crown the god Krishna wears.
fn crest(s: &mut Site, c: Colour) {
    let mut top = FLOOR + 5. * STOREY;
    for (n, below) in [(3, 7), (7, 11), (11, 13)] {
        let y = top - STOREY;
        for side in [-1., 1.] {
            // A little turret stands on each step where a storey draws in.
            let z = side * 0.25 * GAP * (n + below) as f32;
            s.kiosk([c, c], Vec2::new(FACE - 1.4, z), y, 1.7, 1.5);
        }
        top -= STOREY;
    }
    let y = FLOOR + 5. * STOREY;
    for i in 0..3 {
        let z = GAP * (i as f32 - 1.);
        let h = if i == 1 { 3. } else { 2.2 };
        let p = Vec2::new(FACE - 1.4, z);
        s.cupola(c, p, y, 1.5, 0.6 * h);
        s.post([220, 178, 80], p, &[(0.16, y + 0.56 * h), (0.05, y + h)], 5);
    }
}

/// The two courts behind, with rooms on three sides of them and a gate at the back.
fn behind(s: &mut Site, c: Colour) {
    let y = [0., 7.];
    s.block(c, [FACE - 9., 0., 6., 76.], 0., FLOOR + 0.02);
    let n = s.steps(7, 7, 3);
    for (a, b) in [
        ((-20., -35.), (8., -35.)),
        ((8., -3.), (-20., -3.)),
        ((-20., 3.), (8., 3.)),
        ((8., 35.), (-20., 35.)),
    ] {
        s.cloister(c, [a.into(), b.into()], n, y, 6.);
    }
    for z in [-19., 19.] {
        s.cloister(
            c,
            [Vec2::new(-20., z + 19.), Vec2::new(-20., z - 19.)],
            n,
            y,
            6.,
        );
        s.block(LIME, [-6., z, 5., 5.], 0., 0.7);
        s.block(POOL, [-6., z, 4., 4.], 0.7, 0.76);
        s.kiosk([c, c], Vec2::new(-20., z), y[1], 3., 2.6);
    }
}
