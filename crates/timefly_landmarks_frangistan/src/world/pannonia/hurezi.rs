//! Hurezi, the monastery of Prince Constantin Brâncoveanu: a church of 1693 with ten carved columns before
//! its door, in a yard with arcades all round. `+x` is east, where the altar is.
use super::*;

const BRICKS: Colour = [168, 108, 84];
const CARVED: Colour = [214, 202, 176];
const FRESCO: [Colour; 4] = [[74, 98, 142], [176, 86, 62], [206, 166, 92], [104, 132, 98]];

pub(super) fn monastery(s: &mut Site) {
    let now = s.phase.unwrap_or("now") == "now";
    s.block(GRASS, [-8., 0.5, 98., 66.], 0., 0.62);
    church(s);
    if !now {
        let line = [
            Vec2::new(-50., -28.),
            Vec2::new(36., -28.),
            Vec2::new(36., 30.),
            Vec2::new(-50., 30.),
        ];
        s.with_finish(Finish::Stone, |s| {
            ringed(s, [176, 164, 142], &line, [0., 4.4], 1.2, false);
        });
        return;
    }
    s.block(FLAGS, [-30., 0., 22., 3.4], 0., LOW + 0.03);
    // Cells on the north side, the monks' dining hall on the west, the prince's house on the south.
    arcaded(s, [-9., -26., 88., 10.], Vec2::Y, 24);
    arcaded(s, [-47., 3., 11., 48.], Vec2::X, 11);
    arcaded(s, [12., 25.6, 44., 11.], Vec2::NEG_Y, 11);
    arcaded(s, [-27.5, 26., 26., 10.], Vec2::NEG_Y, 7);
    s.block(LIME, [36., 1., 1.2, 44.], 0., 4.6);
    s.block(TILES, [36., 1., 2., 44.], 4.6, 5.);
    bell_gate(s);
    chapel(s);
    loggia(s);
    for (i, p) in [(-26., -12.), (-24., 13.), (26., 15.), (28., -14.)]
        .iter()
        .enumerate()
    {
        tree(s, Vec2::from(*p), 7. + (i % 3) as f32, i);
    }
}

fn church(s: &mut Site) {
    let [lo, hi] = [-8.4, 13.4];
    let x = 0.5 * (lo + hi);
    let half = 5.;
    let wall = 8.6;
    s.block(LIME, [x, 0., hi - lo, 2. * half], 0., wall);
    for (p, r) in [
        (Vec2::new(hi, 0.), 4.2),
        (Vec2::new(7.4, -half), 3.2),
        (Vec2::new(7.4, half), 3.2),
    ] {
        s.post(LIME, p, &[(r, 0.), (r, wall)], 10);
        s.steep(SHINGLES, p, [r + 0.9, wall - 0.2, wall + 2.6], 10);
    }
    // A rope of stone round the middle, with blind arches above and square frames below.
    s.block(CARVED, [x, 0., hi - lo + 0.3, 2. * half + 0.3], 4.6, 4.9);
    for side in [-1., 1.] {
        let v = Vec2::new(0., side);
        for u in bays(11., 4) {
            let at = Vec2::new(lo + 5.7 + u, side * (half + 0.05));
            s.light(CARVED, point(at, 5.2), v, [2.2, 2.8], false);
            s.light(LIME, point(at + v * 0.05, 5.2), v, [1.8, 2.5], false);
            s.square_pane(CARVED, point(at, 1.4), v, [1.4, 2.6]);
            s.square_pane(PANE, point(at + v * 0.05, 1.7), v, [0.8, 2.]);
        }
    }
    s.light(
        PANE,
        Vec3::new(hi + 4.05, 2., 0.),
        Vec2::X,
        [0.8, 2.2],
        false,
    );
    porch(s, lo, half, wall);
    s.taper(
        SHINGLES,
        [x - 3., 0., hi - lo + 8., 2. * half + 1.8],
        wall - 0.1,
        wall + 2.9,
        [hi - lo - 3., 1.],
    );
    for (u, r, top) in [(7.4, 2.4, 19.), (-4.4, 2.1, 17.4)] {
        spire(s, Vec2::new(u, 0.), r, [wall + 1.4, top]);
    }
}

/// An eight-sided tower with a narrow window in each side.
fn spire(s: &mut Site, p: Vec2, r: f32, [lo, hi]: [f32; 2]) {
    s.block(LIME, [p.x, p.y, 2.2 * r, 2.2 * r], lo - 1., lo + 1.8);
    s.post(LIME, p, &[(r, lo + 1.6), (r, hi - 2.6)], 8);
    for i in 0..8 {
        let v = Vec2::from_angle(std::f32::consts::FRAC_PI_4 * (i as f32 + 0.5));
        let at = p + v * (r * 0.925 + 0.04);
        s.light(CARVED, point(at, lo + 2.2), v, [1., hi - lo - 5.4], false);
        s.light(
            PANE,
            point(at + v * 0.05, lo + 2.5),
            v,
            [0.5, hi - lo - 6.],
            false,
        );
    }
    s.post(CARVED, p, &[(r + 0.4, hi - 2.7), (r + 0.4, hi - 2.3)], 8);
    s.steep(SHINGLES, p, [r + 0.7, hi - 2.4, hi], 8);
    cross(s, p, hi - 0.2, 1.4);
}

/// The open porch on ten columns, with every wall inside it painted.
fn porch(s: &mut Site, lo: f32, half: f32, wall: f32) {
    let deep = 5.4;
    let x = lo - 0.5 * deep;
    s.block(FLAGS, [x, 0., deep + 1.6, 2. * half + 1.], 0., 1.);
    let front = lo - deep + 0.4;
    let mut line = vec![];
    for i in 0..6 {
        line.push(Vec2::new(
            front,
            -half + 0.4 + (2. * half - 0.8) * i as f32 / 5.,
        ));
    }
    for side in [-1., 1.] {
        for k in 1..3 {
            line.push(Vec2::new(front + 2. * k as f32, side * (half - 0.4)));
        }
    }
    for &p in &line {
        let turned = [(0.42, 1.), (0.3, 1.4), (0.27, 4.2), (0.42, 4.7), (0.42, 5.)];
        s.post(CARVED, p, &turned, 10);
    }
    // The wall over the columns stands on round arches.
    s.block(LIME, [x, 0., deep, 2. * half], 6.4, wall);
    for w in line[..6].windows(2) {
        let mid = 0.5 * (w[0] + w[1]);
        s.arch_bay(LIME, [mid.x, mid.y, 0.7, w[1].y - w[0].y], 5., 1., 6.5);
    }
    for side in [-1., 1.] {
        s.block(LIME, [x, side * (half - 0.35), deep, 0.7], 5.9, 6.5);
    }
    let back = lo - 0.05;
    if s.near() {
        for row in 0..2 {
            for (i, u) in bays(2. * half - 0.8, 9).enumerate() {
                if u.abs() < 1.2 && row == 0 {
                    continue;
                }
                let at = Vec3::new(back, 1.4 + 2.4 * row as f32, u);
                s.square_pane(FRESCO[(i + row) % 4], at, Vec2::NEG_X, [0.9, 2.1]);
            }
        }
    }
    let door = Vec3::new(back - 0.02, 1., 0.);
    s.square_pane(CARVED, door, Vec2::NEG_X, [2.2, 3.2]);
    s.square_pane(OAK, door - Vec3::X * 0.05, Vec2::NEG_X, [1.4, 2.5]);
}

/// A wing of two floors whose side towards the yard, `v`, is all arches.
fn arcaded(s: &mut Site, [x, z, l, w]: [f32; 4], v: Vec2, n: usize) {
    let eaves = 7.4;
    let long = if v.x == 0. { l } else { w };
    let half = 0.5 * if v.x == 0. { w } else { l };
    s.block(LIME, [x, z, l, w], 0., eaves);
    s.ridged(SHINGLES, [x, z, l + 1.8, w + 1.8], eaves - 0.1, 3.8);
    let mid = Vec2::new(x, z);
    for (f, y) in [LOW, 4.1].iter().enumerate() {
        for u in bays(long - 0.6, n) {
            let at = mid + v * (half + 0.05) + v.perp() * u;
            let wide = (long - 0.6) / n as f32 - 0.7;
            s.light(DARK, point(at, *y), v, [wide, 2.9], false);
            if f == 1 {
                let q = at + v * 0.06;
                s.square_pane(LIME, point(q, *y), v, [wide, 0.8]);
            }
            let q = at + v.perp() * 0.5 * (wide + 0.7) + v * 0.1;
            s.post(CARVED, q, &[(0.24, *y), (0.2, y + 1.9), (0.3, y + 2.2)], 8);
        }
    }
    s.block(CARVED, [x, z, l + 0.3, w + 0.3], 3.7, 3.95);
    // The outside looks like a fort: few windows, and small ones.
    for u in bays(long - 4., n / 2) {
        let at = mid - v * (half + 0.05) + v.perp() * u;
        s.square_pane(PANE, point(at, 5.), -v, [0.7, 1.1]);
    }
}

/// The bell tower over the gate on the south side.
fn bell_gate(s: &mut Site) {
    let p = Vec2::new(-12.2, 26.4);
    s.block(LIME, [p.x, p.y, 7., 7.4], 0., 15.);
    s.block(CARVED, [p.x, p.y, 7.5, 7.9], 9.6, 10.);
    for v in SIDES {
        let half = if v.x == 0. { 3.75 } else { 3.55 };
        for u in [-1.5, 1.5] {
            s.light(
                DARK,
                point(p + v * half + v.perp() * u, 11.),
                v,
                [1.5, 2.8],
                false,
            );
        }
    }
    for side in [-1., 1.] {
        let v = Vec2::new(0., side);
        s.light(DARK, point(p + v * 3.76, LOW), v, [3., 4.], false);
    }
    s.taper(SHINGLES, [p.x, p.y, 8.8, 9.2], 14.9, 19., [0.3, 0.3]);
    cross(s, p, 18.8, 1.4);
}

/// The chapel above the dining hall, with a round tower of its own.
fn chapel(s: &mut Site) {
    let p = Vec2::new(-46., -1.);
    s.block(LIME, [p.x, p.y, 14., 7.4], 7., 12.4);
    s.taper(SHINGLES, [p.x, p.y, 15.6, 9.], 12.3, 15.4, [7., 0.6]);
    spire(s, p, 1.8, [13.2, 21.]);
    for side in [-1., 1.] {
        for u in [-4., 0., 4.] {
            let at = Vec3::new(p.x + u, 8.6, p.y + side * 3.75);
            s.light(PANE, at, Vec2::new(0., side), [0.8, 2.4], false);
        }
    }
}

/// Dionisie's balcony: a stair and a little porch of carved stone that stands out from the cells.
fn loggia(s: &mut Site) {
    let p = Vec2::new(-14., -19.);
    s.block(LIME, [p.x, p.y, 5., 4.4], 0., 3.9);
    s.light(
        DARK,
        Vec3::new(p.x, LOW, p.y + 2.25),
        Vec2::Y,
        [2.4, 2.8],
        false,
    );
    s.block(CARVED, [p.x, p.y + 2., 5., 0.4], 3.9, 4.8);
    for x in [-2.2, 0., 2.2] {
        let q = Vec2::new(p.x + x, p.y + 1.9);
        s.post(CARVED, q, &[(0.26, 4.8), (0.2, 6.4), (0.32, 6.9)], 8);
    }
    s.block(CARVED, [p.x, p.y, 5.2, 4.8], 6.9, 7.3);
    s.taper(SHINGLES, [p.x, p.y, 6.4, 6.], 7.2, 9.4, [1., 1.]);
    s.climb(
        CARVED,
        Vec3::new(p.x + 7.4, LOW, p.y + 0.6),
        Vec3::new(p.x + 2.5, 3.9, p.y + 0.6),
        1.6,
        0.,
    );
    s.block(BRICKS, [p.x - 2.2, p.y, 0.4, 4.2], 3.9, 4.7);
}
