//! The Alto de Segovia in Tierradentro: painted tombs cut like houses into a ridge of soft rock,
//! drawn as a cut block of the ridge with its deepest tomb open to fly down into. `+x` runs east.
use super::*;

const TUFF: Colour = [196, 168, 128];
const LIME: Colour = [234, 226, 206];
const RED: Colour = [172, 58, 42];
const BLACK: Colour = [48, 42, 42];
const URN: Colour = [160, 104, 70];
const TIN: Colour = [150, 88, 62];

/// The top of the ridge, the chamber's floor and the height of its roof.
const TOP: f32 = 7.6;
const FLOOR: f32 = 1.;
const ROOF: f32 = 4.2;
/// The chamber's half length and half width, about the origin.
const HALL: [f32; 2] = [5.6, 3.6];
/// The shaft: its middle along `x`, and half its length and width.
const SHAFT: [f32; 3] = [-9., 2.4, 1.5];
/// The ridge's half length and width at its top and how much wider its foot is.
const RIDGE: [f32; 3] = [30., 17., 9.];

/// Other tombs' mouths on the ridge.
const MOUTHS: [[f32; 2]; 7] = [
    [-24., -11.],
    [-22., 9.],
    [12., -11.],
    [14., 10.],
    [22., -3.],
    [25., 11.],
    [-2., 12.],
];

pub(super) fn tombs(s: &mut Site) {
    let fresh = s.phase == Some("fresh");
    hill(s);
    chamber(s, fresh);
    if s.phase == Some("lost") {
        s.taper(
            BRUSH,
            [SHAFT[0], 0., 5.6, 4.],
            TOP - 0.05,
            TOP + 0.5,
            [4.4, 2.8],
        );
        for [x, z] in MOUTHS {
            s.taper(BRUSH, [x, z, 3.4, 3.], TOP, TOP + 0.4, [2., 1.6]);
        }
        s.forest([0., 0., 56., 30.], 22, [3., 7.], |_| Some(TOP));
        return;
    }
    for (i, [x, z]) in MOUTHS.into_iter().enumerate() {
        s.block(SHADE, [x, z, 2., 1.5], TOP, TOP + 0.05);
        if fresh {
            // Each tomb is shut under slabs and a heap of earth until the next burial.
            s.taper(TUFF, [x, z, 3.4, 3.], TOP, TOP + 0.7, [1.8, 1.4]);
            if i % 2 == 0 {
                let p = Vec2::new(x + 3.6, z + 1.);
                s.round_wall(TUFF, p, [2.2, 0.3], [TOP, TOP + 1.7], i as f32, 1.);
                s.cone(p, 2.7, [TOP + 1.6, 1.9]);
            }
        } else {
            cover(s, [x, z, 4.6, 4.2]);
        }
    }
    if !fresh {
        cover(s, [SHAFT[0], 0., 7., 5.4]);
    }
}

/// A small tiled roof on posts, over a tomb's mouth.
fn cover(s: &mut Site, [x, z, l, w]: [f32; 4]) {
    for (a, b) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
        let p = Vec2::new(x + a * (0.5 * l - 0.3), z + b * (0.5 * w - 0.3));
        s.post(TIMBER, p, &[(0.09, TOP), (0.09, TOP + 2.3)], 5);
    }
    s.gable(TIN, [x, z, l, w], TOP + 2.2, 0.9);
}

/// The block of the ridge, solid but for the shaft and the chamber.
fn hill(s: &mut Site) {
    let [l, w, out] = RIDGE;
    let [hall, deep] = HALL;
    let [sx, sl, sw] = SHAFT;
    let mut fill = |x: [f32; 2], z: [f32; 2], y: [f32; 2]| {
        let at = [
            0.5 * (x[0] + x[1]),
            0.5 * (z[0] + z[1]),
            x[1] - x[0],
            z[1] - z[0],
        ];
        s.block(TUFF, at, y[0], y[1] - 0.12);
        s.block(GRASS, at, y[1] - 0.12, y[1]);
    };
    let (west, east) = (sx - sl, sx + sl);
    fill([-l, west], [-w, w], [0., TOP]);
    fill([hall, l], [-w, w], [0., TOP]);
    for k in [-1., 1.] {
        let side = |a: f32| if k < 0. { [-w, -a] } else { [a, w] };
        fill([west, east], side(sw), [0., TOP]);
        fill([east, -hall], side(1.), [0., TOP]);
        fill([-hall, hall], side(deep), [0., TOP]);
    }
    fill([east, -hall], [-1., 1.], [FLOOR + 2., TOP]);
    fill([-hall, hall], [-deep, deep], [ROOF, TOP]);
    s.block(
        TUFF,
        [0.5 * (west + hall), 0., hall - west, 2. * deep - 0.04],
        0.,
        FLOOR,
    );
    // Grass slopes down on every side.
    let foot = [Vec2::new(l + out, w + out), Vec2::new(l, w)];
    for (i, away) in [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y]
        .into_iter()
        .enumerate()
    {
        let across = away.perp();
        let p = |half: Vec2, k: f32, y: f32| {
            let far = (away * half).length();
            let wide = (across * half).length();
            point(away * far + across * k * wide, y)
        };
        let quad = [
            p(foot[0], -1., 0.),
            p(foot[0], 1., 0.),
            p(foot[1], 1., TOP),
            p(foot[1], -1., TOP),
        ];
        let c = if i % 2 == 0 { MOSS } else { BRUSH };
        face(s.m.part(c), &quad, point(away, 1.));
        for k in 0..3 {
            let t = (k as f32 + 0.5) / 3.;
            let mid = away * ((away * foot[1]).length() + out * t);
            let size = away.abs() * out / 3. + across.abs() * 2. * (across * foot[1]).length();
            let y = TOP * (1. - t);
            s.m.collide(point(mid, 0.5 * y), Vec3::new(size.x, y, size.y));
        }
    }
    // Steps wind down round the shaft, a block at each turn.
    for i in 0..12 {
        let t = i as f32 / 12.;
        let y = TOP - 0.7 - (TOP - 0.7 - FLOOR) * t;
        let (x, z) = match i % 4 {
            0 => (-1., -1.),
            1 => (1., -1.),
            2 => (1., 1.),
            _ => (-1., 1.),
        };
        let at = [sx + x * (sl - 0.6), z * (sw - 0.45), 1.2, 0.9];
        s.block(LIME, at, (y - 0.3).max(FLOOR), y);
    }
}

/// The painted chamber: a wall of niches between pilasters, and two free pillars.
fn chamber(s: &mut Site, fresh: bool) {
    let [hall, deep] = HALL;
    let wash = if fresh { LIME } else { [218, 204, 178] };
    for i in 0..2 {
        let x = 2.3 * (2. * i as f32 - 1.);
        s.block(wash, [x, 0., 0.8, 0.8], FLOOR, ROOF);
        if s.near() {
            for (out, half) in [
                (Vec2::X, 0.4),
                (Vec2::NEG_X, 0.4),
                (Vec2::Y, 0.4),
                (Vec2::NEG_Y, 0.4),
            ] {
                let at = point(Vec2::new(x, 0.) + out * (half + 0.012), FLOOR);
                mask(s, at, out);
            }
        }
    }
    let sides = [
        (Vec2::Y, deep, hall, 5),
        (Vec2::NEG_Y, deep, hall, 5),
        (Vec2::X, hall, deep, 3),
    ];
    for (way, far, half, n) in sides {
        // `way` points out of the wall into the room's far side; the wall's face looks back.
        let out = -way;
        let along = out.perp();
        let wall = point(way * (far - 0.02), FLOOR);
        let high = ROOF - FLOOR;
        s.patch(wash, wall, out, [-half, half], [0., high]);
        let gap = 2. * half / n as f32;
        for i in 0..=n {
            let u = gap * i as f32 - half;
            let q = way * (far - 0.3) + along * u.clamp(0.25 - half, half - 0.25);
            let size = (way.abs() * 0.6 + along.abs() * 0.5).to_array();
            s.block(wash, [q.x, q.y, size[0], size[1]], FLOOR, ROOF);
            if s.near() && i > 0 && i < n {
                mask(s, point(q + out * 0.312, FLOOR), out);
            }
        }
        if s.near() {
            for i in 0..n {
                let u = gap * (i as f32 + 0.5) - half;
                diamonds(
                    s,
                    wall + point(out * 0.03 + along * u, 0.3),
                    out,
                    [gap - 0.5, high - 0.5],
                );
            }
        }
        for i in 0..n {
            let u = gap * (i as f32 + 0.5) - half;
            let p = way * (far - 0.75) + along * u;
            let r = 0.24 + 0.06 * spread(i + n);
            let line = [
                (0.6 * r, FLOOR),
                (r, FLOOR + 0.3),
                (0.5 * r, FLOOR + 0.52),
                (0.7 * r, FLOOR + 0.6),
            ];
            s.post(URN, p, &line, s.steps(9, 6, 4));
        }
    }
    // The roof slopes like a house's, with painted rafters.
    if s.near() {
        for i in 0..9 {
            let x = hall * (i as f32 - 4.) / 4.4;
            let c = if i % 2 == 0 { RED } else { BLACK };
            s.block(c, [x, 0., 0.16, 2. * deep - 1.3], ROOF - 0.06, ROOF - 0.01);
        }
    }
}

/// A wall panel of crossing red and black lines, with a smaller diamond in each.
fn diamonds(s: &mut Site, at: Vec3, out: Vec2, [w, h]: [f32; 2]) {
    let along = point(out.perp(), 0.);
    let n = 3;
    let step = h / n as f32;
    for i in 0..n {
        let mid = at + Vec3::Y * step * (i as f32 + 0.5);
        let nested = [(1., RED), (0.76, LIME), (0.5, BLACK), (0.24, LIME)];
        for (k, (share, c)) in nested.into_iter().enumerate() {
            let lift = point(out, 0.) * 0.006 * k as f32;
            let (a, b) = (0.5 * w * share, 0.5 * step * share);
            let quad = [
                mid + lift - along * a,
                mid + lift - Vec3::Y * b,
                mid + lift + along * a,
                mid + lift + Vec3::Y * b,
            ];
            face(s.m.part(c), &quad, point(out, 0.));
        }
    }
}

/// A face in red and black high on a pillar, over a band of angles.
fn mask(s: &mut Site, at: Vec3, out: Vec2) {
    let up = |y: f32| at + Vec3::Y * y;
    s.patch(RED, up(1.9), out, [-0.2, 0.2], [0., 0.05]);
    s.patch(BLACK, up(2.1), out, [-0.15, -0.05], [0., 0.07]);
    s.patch(BLACK, up(2.1), out, [0.05, 0.15], [0., 0.07]);
    s.patch(RED, up(2.3), out, [-0.22, 0.22], [0., 0.08]);
    for i in 0..3 {
        let c = if i % 2 == 0 { BLACK } else { RED };
        s.patch(c, up(0.5 + 0.35 * i as f32), out, [-0.22, 0.22], [0., 0.12]);
    }
}
