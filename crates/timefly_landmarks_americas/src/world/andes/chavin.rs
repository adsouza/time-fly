//! Chavín de Huántar: the old temple round its sunken circular court, with the Lanzón in the
//! gallery behind it, and the great new temple that faced a square court to the east. `+x` runs
//! along the bearing of 104 degrees, out of the temples' front.
use super::*;

const SANDSTONE: Colour = [176, 158, 126];
const GRANITE: Colour = [198, 194, 184];
const BLACK: Colour = [74, 78, 80];
const WHITE: Colour = [226, 224, 216];
const LANZON: Colour = [212, 204, 184];
const SILT: Colour = [138, 116, 84];
const PAVING: Colour = [190, 180, 156];

/// The great temple, the block in front of the Lanzón and the north wing: along `x` and `z`,
/// their lengths and widths, and height.
const GREAT: ([f32; 4], f32) = ([-67., 14., 71., 73.], 14.);
const HEART: ([f32; 4], f32) = ([-79., -39., 28., 33.], 11.);
const NORTH: ([f32; 4], f32) = ([-55., -60., 42., 9.], 7.5);
/// The round court's middle and radius.
const ROUND: (Vec2, f32) = (Vec2::new(-50., -39.), 10.2);
/// The square court's middle and half its side.
const SQUARE: (Vec2, f32) = (Vec2::new(71.7, 17.), 24.8);
/// The gallery's floor, and half the width and the height of its passage.
const FLOOR: f32 = 2.2;
const WAY: [f32; 2] = [1.1, 2.3];

pub(super) fn temples(s: &mut Site) {
    match s.phase {
        Some("old") => {
            heart(s, 1.);
            north(s, 1.);
            wing(s);
            round_court(s);
        }
        Some("new") => {
            heart(s, 1.);
            north(s, 1.);
            great(s, 1.);
            round_court(s);
            square_court(s, true);
        }
        Some("village") => {
            heart(s, 0.8);
            north(s, 0.7);
            great(s, 0.92);
            round_court(s);
            square_court(s, false);
            homes(s);
        }
        Some("buried") => {
            great(s, 0.86);
            let at = HEART.0;
            s.taper(
                SILT,
                [at[0] + 8., at[1] - 8., 62., 50.],
                0.,
                7.5,
                [34., 26.],
            );
            let p = SQUARE.0;
            s.taper(SILT, [p.x - 4., p.y, 80., 96.], 0., 1.8, [70., 86.]);
            s.forest([p.x, p.y, 60., 80.], 14, [3., 6.], |_| Some(1.6));
        }
        _ => {
            heart(s, 0.8);
            north(s, 0.7);
            great(s, 0.86);
            round_court(s);
            square_court(s, false);
        }
    }
}

/// A battered wall of stone laid in courses, thick ones between thin, with a flat top.
fn pile(s: &mut Site, [x, z, l, w]: [f32; 4], h: f32) {
    let lean = 0.22;
    let size = |y: f32| [l - lean * y, w - lean * y];
    if !s.near() {
        s.taper(SANDSTONE, [x, z, l, w], 0., h, size(h));
        return;
    }
    let n = s.steps((h / 1.5) as usize, (h / 2.8) as usize, 1);
    for i in 0..n {
        let [a, b] = [i, i + 1].map(|k| h * k as f32 / n as f32);
        let mid = a + 0.78 * (b - a);
        for (c, a, b) in [(SANDSTONE, a, mid), (GRANITE, mid, b)] {
            let [l0, w0] = size(a);
            s.taper(c, [x, z, l0, w0], a, b, size(b));
        }
    }
}

fn great(s: &mut Site, share: f32) {
    let ([x, z, l, w], h) = GREAT;
    let top = h * share;
    pile(s, [x, z, l, w], top);
    if share < 0.9 {
        // Grass over the fallen upper courses.
        let up = [l - 7., w - 7.];
        s.taper(
            MOSS,
            [x - 1., z, up[0], up[1]],
            top - 0.1,
            top + 1.1,
            [l - 18., w - 20.],
        );
    } else {
        s.block(PAVING, [x, z, l - 5., w - 5.], top - 0.1, top + 0.15);
        for side in [-1., 1.] {
            let at = [x - 8., z + side * 15., 18., 16.];
            s.room(
                SANDSTONE,
                at,
                1.2,
                [top, top + 3.4],
                [[0.; 2], [2.4, 2.6], [0.; 2], [0.; 2]],
            );
            s.block(
                THATCH,
                [x - 8., z + side * 15., 19., 17.],
                top + 3.4,
                top + 3.8,
            );
        }
    }
    // Stone heads, half man and half cat, stood out all round below the top.
    if s.near() {
        let y = 0.7 * h;
        let lean = 0.11 * y;
        for i in 0..14 {
            let u = (i as f32 - 6.5) * 4.9;
            for (out, half, long) in [
                (Vec2::X, 0.5 * l, w),
                (Vec2::Y, 0.5 * w, l),
                (Vec2::NEG_Y, 0.5 * w, l),
            ] {
                let lost = share < 1. && (i, out.x as i32, out.y as i32) != (9, 0, 1);
                if u.abs() > 0.5 * long - 2. || lost {
                    continue;
                }
                let p = Vec2::new(x, z) + out * (half - lean) + out.perp() * u;
                tenon(s, p, out, y);
            }
        }
    }
    portal(s, share);
}

/// A head on a stone peg driven into the wall.
fn tenon(s: &mut Site, p: Vec2, out: Vec2, y: f32) {
    let turned = |a: f32, b: f32| if out.x == 0. { [b, a] } else { [a, b] };
    let mut put = |c: Colour, off: f32, u: f32, [deep, wide]: [f32; 2], lo: f32, hi: f32| {
        let q = p + out * off + out.perp() * u;
        let [l, w] = turned(deep, wide);
        s.block(c, [q.x, q.y, l, w], y + lo, y + hi);
    };
    put(LANZON, 0.45, 0., [1.1, 0.85], 0., 0.95);
    put(LANZON, 1.05, 0., [0.24, 0.3], 0.3, 0.62);
    for side in [-1., 1.] {
        put(BLACK, 1.02, side * 0.24, [0.1, 0.2], 0.56, 0.74);
    }
    put(BLACK, 1.02, 0., [0.1, 0.6], 0.1, 0.2);
}

/// The Black and White Portal, its two carved round columns before the great temple's door.
fn portal(s: &mut Site, share: f32) {
    let ([x, z, l, _], _) = GREAT;
    let front = x + 0.5 * l;
    s.block(WHITE, [front + 3., z - 6., 8., 12.], 0., 0.9);
    s.block(BLACK, [front + 3., z + 6., 8., 12.], 0., 0.92);
    for (side, c) in [(-1., WHITE), (1., BLACK)] {
        let p = Vec2::new(front + 3.6, z + side * 2.3);
        s.post(c, p, &[(0.42, 0.9), (0.4, 3.4)], s.steps(14, 8, 6));
        if share >= 1. {
            s.block(c, [front + 3.6, z + side * 2.35, 1.1, 4.7], 3.4, 4.3);
        }
    }
    let out = Vec2::X;
    let at = Vec3::new(front - 0.04, 0.9, z);
    s.patch(SHADE, at, out, [-1.4, 1.4], [0., 2.6]);
    // Steps from the door down to the lower court.
    let foot = front + 7.;
    for (side, c) in [(-1., WHITE), (1., BLACK)] {
        let v = z + side * 5.;
        s.climb(
            c,
            Vec3::new(foot + 3., 0., v),
            Vec3::new(foot, 0.9, v),
            10.,
            0.,
        );
    }
}

/// The old temple's heart, with a passage from its stair to the chamber where the Lanzón stands.
fn heart(s: &mut Site, share: f32) {
    let ([x, z, l, w], h) = HEART;
    let h = h * share;
    let (front, back) = (x + 0.5 * l, x - 0.5 * l);
    let [half, tall] = WAY;
    // The chamber: from `rear` to `mouth`, `wide` each way, `roof` high for the stone in it.
    let (mouth, rear, wide, roof) = (x - 1., x - 6.4, 2.6, FLOOR + 5.);
    let side = 0.5 * w - half;
    for k in [-1., 1.] {
        let v = z + k * (half + 0.5 * side);
        s.block(
            SANDSTONE,
            [0.5 * (front + mouth), v, front - mouth, side],
            0.,
            h,
        );
        let deep = 0.5 * w - wide;
        let v = z + k * (wide + 0.5 * deep);
        s.block(
            SANDSTONE,
            [0.5 * (mouth + rear), v, mouth - rear, deep],
            0.,
            h,
        );
    }
    s.block(SANDSTONE, [0.5 * (rear + back), z, rear - back, w], 0., h);
    s.block(
        PAVING,
        [0.5 * (front + rear), z, front - rear, 2. * wide - 0.02],
        0.,
        FLOOR,
    );
    s.block(
        GRANITE,
        [0.5 * (front + mouth), z, front - mouth, 2. * half],
        FLOOR + tall,
        h - 0.02,
    );
    s.block(
        GRANITE,
        [0.5 * (mouth + rear), z, mouth - rear, 2. * wide],
        roof,
        h - 0.02,
    );
    // Light that finds its way down the shafts to the stone.
    let (lo, hi) = (
        Vec3::new(rear, FLOOR, z - wide),
        Vec3::new(front, roof, z + wide),
    );
    let shaft = Vec3::new(0.46, 0.40, 0.31);
    s.m.light_in(shaft, Vec3::new(mouth + 1.6, FLOOR + 1.9, z), 6., [lo, hi]);
    // Thin courses on the outside.
    if s.near() {
        for i in 0..4 {
            let y = h * (0.2 + 0.2 * i as f32);
            for k in [-1., 1.] {
                s.block(GRANITE, [x, z + k * 0.5 * w, l + 0.3, 0.3], y, y + 0.5);
                let v = z + k * (half + 0.5 * side + 0.2);
                s.block(GRANITE, [front, v, 0.3, side - 0.4], y, y + 0.5);
            }
        }
    }
    let foot = Vec3::new(front + 4., 0., z);
    s.climb(PAVING, foot, Vec3::new(front, FLOOR, z), 7., 0.);
    lanzon(s, Vec2::new(0.5 * (mouth + rear), z));
    if share < 1. {
        let cap = [l - 5., w - 6.];
        s.taper(MOSS, [x, z, cap[0], cap[1]], h, h + 0.9, [l - 13., w - 15.]);
    }
}

/// A blade of white granite, carved as a standing god with a cat's fangs and snakes for hair.
fn lanzon(s: &mut Site, p: Vec2) {
    let y = FLOOR;
    s.taper(LANZON, [p.x, p.y, 0.5, 0.36], y, y + 1., [0.9, 0.56]);
    s.block(LANZON, [p.x, p.y, 0.9, 0.56], y + 1., y + 3.1);
    s.taper(LANZON, [p.x, p.y, 0.9, 0.56], y + 3.1, y + 4.53, [0.5, 0.3]);
    if !s.near() {
        return;
    }
    // It looks east, down the passage.
    let x = p.x + 0.47;
    s.block(SOOT, [x, p.y, 0.05, 0.5], y + 2.02, y + 2.16);
    for side in [-1., 1.] {
        s.block(SOOT, [x, p.y + side * 0.14, 0.05, 0.14], y + 2.5, y + 2.66);
        s.taper(
            WHITE,
            [x + 0.02, p.y + side * 0.16, 0.05, 0.08],
            y + 1.9,
            y + 2.16,
            [0.05, 0.03],
        );
        s.block(SOOT, [x, p.y + side * 0.2, 0.05, 0.05], y + 1.1, y + 1.8);
        for k in 0..4 {
            let v = y + 2.8 + 0.3 * k as f32;
            s.block(SOOT, [x - 0.05, p.y + side * 0.1, 0.12, 0.05], v, v + 0.2);
        }
    }
}

fn north(s: &mut Site, share: f32) {
    pile(s, NORTH.0, NORTH.1 * share);
}

/// The old temple's south wing, before the great temple swallowed it.
fn wing(s: &mut Site) {
    pile(s, [-70., 2., 50., 40.], 10.);
    s.block(PAVING, [-70., 2., 44., 34.], 9.9, 10.15);
}

/// The round court, sunk within its terrace, with jaguars and masked figures along its wall.
fn round_court(s: &mut Site) {
    let (p, r) = ROUND;
    let h = 1.6;
    let gate = 0.24;
    let n = s.steps(20, 10, 6);
    for (a, b) in [(gate, PI - gate), (PI + gate, TAU - gate)] {
        s.arc(PAVING, p, [r, 3.2], [a, b], n, [0., h]);
    }
    s.block(GRANITE, [p.x, p.y, 1.1 * r, 1.1 * r], 0., 0.62);
    if !s.full() {
        return;
    }
    for i in 0..28 {
        let a = PI * (i as f32 + 0.5) / 14.;
        if a.sin().abs() < 0.32 {
            continue;
        }
        let q = p + Vec2::from_angle(a) * (r - 0.06);
        segment_at(s, WHITE, q, a, [1.5, 0.12], [0.62, 1.1]);
        segment_at(
            s,
            SOOT,
            q - Vec2::from_angle(a) * 0.05,
            a,
            [0.7, 0.1],
            [0.78, 0.94],
        );
    }
}

/// A slab `long` across the direction `a`, set at `q`.
fn segment_at(s: &mut Site, c: Colour, q: Vec2, a: f32, [long, deep]: [f32; 2], y: [f32; 2]) {
    let half = Vec2::from_angle(a).perp() * 0.5 * long;
    segment(&mut s.m, c, q - half, q + half, y[0], y[1], deep);
}

/// The square court, its rim raised round it, with stairs in the middle of each side, and a long
/// platform to the north and the south.
fn square_court(s: &mut Site, whole: bool) {
    let (p, half) = SQUARE;
    let h = 1.7;
    let c = if whole { PAVING } else { GRANITE };
    for (out, stair) in [
        (Vec2::X, 4.),
        (Vec2::NEG_X, 6.),
        (Vec2::Y, 4.),
        (Vec2::NEG_Y, 4.),
    ] {
        let across = out.perp();
        let long = half + 6.;
        for side in [-1., 1.] {
            // Two sides run past the corners and two stop short of them.
            let end = if out.x == 0. { half } else { long };
            let mid = p + out * (half + 3.) + across * side * 0.5 * (end + stair);
            let size = (out.abs() * 6. + across.abs() * (end - stair)).to_array();
            s.block(c, [mid.x, mid.y, size[0], size[1]], 0., h);
        }
        let a = point(p + out * (half - 0.4), 0.);
        s.climb(WHITE, a, point(p + out * (half + 3.), h), 2. * stair, 0.);
        let q = p + out * (half + 4.5);
        let size = (out.abs() * 3. + across.abs() * 2. * stair).to_array();
        s.block(WHITE, [q.x, q.y, size[0], size[1]], 0., h + 0.02);
    }
    for side in [-1., 1.] {
        let at = [p.x - 6., p.y + side * 41.5, 58., 15.];
        if whole {
            pile(s, at, 5.);
            s.room(
                SANDSTONE,
                [at[0], at[1], 24., 9.],
                1.,
                [5., 8.],
                [[0.; 2], [0.; 2], [2., 2.4], [2., 2.4]],
            );
            s.block(THATCH, [at[0], at[1], 25., 10.], 8., 8.5);
        } else {
            pile(s, at, 3.2);
            s.taper(MOSS, [at[0], at[1], 52., 11.], 3.2, 4.2, [40., 5.]);
        }
    }
}

/// Stone huts built in the old round court and at the temples' feet once the rites had ended.
fn homes(s: &mut Site) {
    let (p, r) = ROUND;
    let mut spots: Vec<_> = (0..5)
        .map(|i| p + Vec2::from_angle(1.25 * i as f32 + 0.6) * (r - 3.6))
        .collect();
    spots.extend((0..9).map(|i| {
        let u = i as f32;
        Vec2::new(
            -22. + 7.5 * (i % 4) as f32,
            -58. + 4.6 * u + 5. * spread(i + 4),
        )
    }));
    for (i, q) in spots.into_iter().enumerate() {
        let r = 2.2 + 0.7 * spread(i * 3 + 1);
        s.round_wall(SANDSTONE, q, [r, 0.5], [0., 1.9], i as f32, 1.);
        s.cone(q, r + 0.4, [1.8, 1.9]);
    }
}
