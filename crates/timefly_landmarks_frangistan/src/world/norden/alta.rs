//! The rocks at Alta, where people cut reindeer, bears and boats into the stone at the edge of the sea. The
//! land has gone up since, so the pictures are on a hillside now. `+z` slopes down to the water.
use super::*;

const ROCK: Colour = [132, 124, 120];
const RED: Colour = [170, 72, 54];
const CUT: Colour = [206, 198, 186];
const HEATH: Colour = [120, 132, 84];

pub(super) fn rocks(s: &mut Site) {
    let new = s.phase == Some("now");
    let cut = s.phase == Some("shore");
    for (i, (p, l, w, turn)) in [
        (Vec2::new(-20., 2.), 22., 13., 0.2),
        (Vec2::new(4., 8.), 18., 12., -0.1),
        (Vec2::new(25., 0.), 17., 13., 0.34),
        (Vec2::new(-2., -11.), 14., 8., 0.05),
    ]
    .into_iter()
    .enumerate()
    {
        s.placed(p, turn, |s| slab(s, l, w, i, if new { RED } else { CUT }));
    }
    for i in 0..s.steps(22, 14, 8) {
        let v = Vec2::from_angle(2.4 * i as f32) * (20. + 0.9 * i as f32);
        s.boulder(
            ROCK,
            Vec2::new(1.2 * v.x, 0.7 * v.y),
            0.2,
            0.6 + 0.2 * (i % 4) as f32,
        );
    }
    if cut {
        // Down at the water with stones for hammers, and a boat made of skins.
        folk(
            s,
            &[(-14., 11.), (-12., 12.), (8., 16.), (26., 8.6), (-30., 10.)],
            0.62,
        );
        s.placed(Vec2::new(-32., 20.), 0.3, |s| {
            for side in [-1., 1.] {
                s.beam(
                    [172, 140, 102],
                    Vec3::new(-3., 1.9, 0.),
                    Vec3::new(0., 1.3, 0.9 * side),
                    0.2,
                );
                s.beam(
                    [172, 140, 102],
                    Vec3::new(0., 1.3, 0.9 * side),
                    Vec3::new(3.2, 2.1, 0.),
                    0.2,
                );
            }
            s.block([150, 118, 84], [0., 0., 4.2, 1.2], 0.6, 1.2);
        });
        tent(s, Vec2::new(-26., -18.));
        tent(s, Vec2::new(16., -20.));
    } else {
        for i in 0..14 {
            let v = Vec2::from_angle(2.4 * i as f32) * (24. + 1.4 * i as f32);
            birch(s, Vec2::new(1.3 * v.x, 0.8 * v.y), i);
        }
    }
    if new {
        walk(s);
        folk(
            s,
            &[
                (-20., 11.6),
                (-18.6, 12.),
                (6., 17.),
                (7.2, 16.4),
                (30., 10.),
            ],
            1.3,
        );
    }
}

/// A smooth sloping rock with pictures all over it.
fn slab(s: &mut Site, l: f32, w: f32, seed: usize, paint: Colour) {
    let [hi, lo] = [3.4, 0.7];
    let [a, b, c, d] = [
        Vec3::new(-0.5 * l, hi, -0.5 * w),
        Vec3::new(0.5 * l, hi - 0.5, -0.44 * w),
        Vec3::new(0.46 * l, lo, 0.5 * w),
        Vec3::new(-0.5 * l, lo, 0.42 * w),
    ];
    s.taper(
        HEATH,
        [0., -0.4 * w, l + 2., 0.6 * w],
        0.,
        2.6,
        [l - 2., 0.2 * w],
    );
    let part = s.m.part(ROCK);
    face(part, &[a, b, c], Vec3::Y);
    face(part, &[a, c, d], Vec3::Y);
    for [p, q] in [[a, b], [b, c], [c, d], [d, a]] {
        let mid = 0.5 * (p + q);
        face(
            part,
            &[p, q, Vec3::new(q.x, 0., q.z), Vec3::new(p.x, 0., p.z)],
            Vec3::new(mid.x, 0., mid.z),
        );
    }
    if !s.near() {
        return;
    }
    // On the slope: u along it and v down it.
    let at = |u: f32, v: f32| {
        let y = hi - (hi - lo) * (v + 0.5) - 0.25 * (u + 0.5) * (0.5 - v);
        Vec3::new(u * l * 0.92, y + 0.12, v * w * 0.86)
    };
    for i in 0..14 {
        let u = -0.42 + 0.14 * (i % 7) as f32 + 0.02 * ((i * 5 + seed) % 3) as f32;
        let v = if i < 7 { -0.16 } else { 0.24 } + 0.05 * ((i * 3 + seed) % 4) as f32;
        let line: &[[f32; 4]] = match (i + seed) % 5 {
            // A boat with people standing in it.
            0 => &[
                [-1., 0., 1., 0.],
                [1., 0., 1.3, -0.5],
                [-1., 0., -1.2, -0.3],
                [-0.4, 0., -0.4, -0.6],
                [0.3, 0., 0.3, -0.6],
            ],
            // Somebody with a bow.
            1 => &[
                [0., -0.2, 0., -0.9],
                [0., -0.2, -0.3, 0.3],
                [0., -0.2, 0.3, 0.3],
                [-0.4, -0.6, 0.7, -0.6],
                [0.7, -1., 0.7, -0.2],
            ],
            // And the rest are reindeer, which is about right.
            _ => &[
                [-0.7, 0., 0.6, -0.1],
                [-0.6, 0., -0.6, 0.6],
                [0.4, 0., 0.4, 0.6],
                [0.6, -0.1, 1., -0.5],
                [1., -0.5, 0.8, -1.1],
                [1., -0.5, 1.3, -1.],
            ],
        };
        for [x0, y0, x1, y1] in line {
            let k = 0.75;
            let p = at(u + k * x0 / l, v + k * y0 / w);
            let q = at(u + k * x1 / l, v + k * y1 / w);
            s.rod(paint, p, q, 0.07);
        }
    }
}

/// The wooden walk they put up so that nobody treads on the reindeer.
fn walk(s: &mut Site) {
    let line = [
        (-44., 6.),
        (-30., 11.),
        (-16., 12.),
        (-4., 16.6),
        (10., 17.),
        (22., 10.6),
        (36., 9.6),
        (46., 0.),
    ]
    .map(Vec2::from);
    for w in line.windows(2) {
        let [a, b] = [w[0], w[1]];
        s.placed(0.5 * (a + b), (b - a).to_angle(), |s| {
            let l = a.distance(b) + 0.8;
            s.block(LOG, [0., 0., l, 2.], 1.1, 1.3);
            s.beam(
                LOG,
                Vec3::new(-0.5 * l, 2.3, -0.95),
                Vec3::new(0.5 * l, 2.3, -0.95),
                0.09,
            );
            for i in 0..(l / 2.4) as usize {
                let x = -0.5 * l + 0.8 + 2.4 * i as f32;
                for z in [-0.95, 0.95] {
                    s.block(LOG, [x, z, 0.14, 0.14], 0.3, if z < 0. { 2.3 } else { 1.2 });
                }
            }
        });
    }
}

fn tent(s: &mut Site, p: Vec2) {
    s.post(
        [176, 146, 108],
        p,
        &[(2.8, 0.), (0.35, 4.4), (0., 4.5)],
        s.steps(10, 8, 6),
    );
    if s.near() {
        for i in 0..4 {
            let v = 0.4 * Vec2::from_angle(0.8 + 1.57 * i as f32);
            s.rod(OAK, point(p - v, 3.9), point(p + 1.6 * v, 5.4), 0.06);
        }
    }
}

fn birch(s: &mut Site, p: Vec2, i: usize) {
    let h = 4.4 + 0.5 * (i % 4) as f32;
    s.post(WHITE, p, &[(0.13, 0.), (0.08, 0.6 * h)], 5);
    s.post(
        [132, 152, 82],
        p,
        &[(0.3, 0.35 * h), (1.3, 0.6 * h), (0.8, 0.86 * h), (0., h)],
        s.steps(7, 5, 4),
    );
}
