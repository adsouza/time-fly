//! The Asian galleries over the Egyptian ones: the hall of Buddhas off the balcony, the long
//! gallery beyond it, and the room before the Astor Court.
use super::*;
use crate::parts::lathe_sides;

const CEILING: f32 = 19.;
const GOLD: Colour = [150, 116, 66];
const SANDSTONE: Colour = [150, 136, 116];
const EARTH: Colour = [150, 104, 72];

const BUDDHAS: Hall = Hall {
    wing: [32., 46.5, 45., 78.5],
    hall: [32., 46., 48.8, 77.],
    y: [UPPER, CEILING],
    top: EAVES,
    ways: [&[], &[], &[], &[[50., 54.4, 16.6]]],
    foot: UPPER,
    stone: LIMESTONE,
    lining: PLASTER,
    paving: WOOD,
};
const LONG: Hall = Hall {
    wing: [46.5, 101., 45., 56.5],
    hall: [46.5, 100.4, 48.8, 55.7],
    ways: [&[], &[], &[], &[[50., 54.4, 16.6]]],
    ..BUDDHAS
};
const LAST: Hall = Hall {
    wing: [101., 109.5, 45., 89.8],
    hall: [101., 108.8, 48.8, 77.],
    ways: [&[], &[], &[], &[[65.1, 68.7, 16.2]]],
    top: CORNER,
    ..BUDDHAS
};

pub(super) fn draw(s: &mut Site) {
    for hall in [&BUDDHAS, &LONG, &LAST] {
        hall.build_on(&mut s.m, UPPER - 0.7);
    }
    mural(s);
    // Standing and seated figures down the first hall, clear of the way through.
    for (x, z, high, c) in [
        (42.6, 58.6, 4., SANDSTONE),
        (42.6, 73.6, 3.6, SANDSTONE),
        (36., 57.6, 2.6, GOLD),
        (36., 70.6, 2.6, GOLD),
    ] {
        plinth(s, BLACK, [x - 0.8, x + 0.8, z - 0.8, z + 0.8], UPPER, 0.5);
        buddha(s, c, v(x, UPPER + 0.5, z), PI, high, x < 40.);
    }
    let y = UPPER;
    // Cases of pots down both sides of the long gallery.
    for (k, x) in [52., 60., 68., 76., 84., 92.].into_iter().enumerate() {
        for z in [49.4, 55.1] {
            case(s, [x - 2., x + 2., z - 0.45, z + 0.45], y, k);
        }
    }
    for (k, z) in [57., 61.5, 73.].into_iter().enumerate() {
        case(s, [101.4, 102.3, z - 1.7, z + 1.7], y, k + 3);
    }
    for (x, z) in [(105., 75.4), (105., 58.)] {
        plinth(s, BLACK, [x - 0.6, x + 0.6, z - 0.6, z + 0.6], y, 0.9);
        jar(s, v(x, y + 0.9, z), 1.3, [70, 92, 140]);
    }
    // Lions of stone either side of the way to the garden.
    for z in [63.6, 70.2] {
        plinth(s, SANDSTONE, [107.2, 108.4, z - 0.5, z + 0.5], y, 0.7);
        lion(s, v(107.8, y + 0.7, z));
    }
    for (hall, xs, zs) in [
        (&BUDDHAS, vec![39.], vec![54., 63., 72.]),
        (&LONG, vec![52., 64., 76., 88., 97.], vec![52.2]),
        (&LAST, vec![105.], vec![53., 63., 73.]),
    ] {
        for x in &xs {
            for z in &zs {
                lamp(
                    s,
                    0.52,
                    v(*x, CEILING - 0.9, *z),
                    9.5,
                    hall.room_and([0.6, 0.7, 0., 0.]),
                );
            }
        }
    }
}

/// The wall painting of the Buddha of Medicine from Shanxi, about 1319: 15 m of earth colours,
/// the Buddha in the middle and his followers about him.
fn mural(s: &mut Site) {
    let side = Wall::new([46., 66.4], [-1., 0.], s.lod);
    let y = [UPPER + 0.5, UPPER + 6.1];
    side.rib(s.m.part([140, 112, 82]), [-7.4, 7.4], y, 0.05);
    if !s.full() {
        return;
    }
    let ring = |u: f32, y: f32, r: f32, d: f32| -> Vec<Vec3> {
        (0..14)
            .map(|k| Vec2::from_angle(TAU * k as f32 / 14.) * r)
            .map(|p| side.point(u + p.x, y + p.y, d))
            .collect()
    };
    let out = point(side.out, 0.);
    const ROBES: [Colour; 4] = [[132, 60, 46], [86, 100, 80], [160, 124, 82], [96, 72, 58]];
    for k in 0..22 {
        let u = -6.8 + 13.6 * (k as f32 + 0.5) / 22.;
        if u.abs() < 1.7 {
            continue;
        }
        let row = (k * 5 % 3) as f32;
        let (foot, tall) = (UPPER + 0.6 + 1.2 * row, 2.5 - 0.25 * row);
        let d = 0.07 + 0.01 * (2. - row);
        let p = |a: f32, b: f32| side.point(u + a * tall, foot + b * tall, d);
        let robe = [p(-0.2, 0.), p(0.2, 0.), p(0.13, 0.78), p(-0.13, 0.78)];
        face(s.m.part(ROBES[k * 3 % 4]), &robe, out);
        let halo = ring(u, foot + 0.88 * tall, 0.17 * tall, d + 0.003);
        face(s.m.part([104, 116, 92]), &halo, out);
        let head = ring(u, foot + 0.87 * tall, 0.08 * tall, d + 0.006);
        face(s.m.part([196, 160, 120]), &head, out);
    }
    let y = UPPER + 0.7;
    let halo = ring(0., y + 3.2, 1.9, 0.11);
    face(s.m.part([88, 108, 90]), &halo, out);
    let robe = [
        (-1.7, 0.),
        (1.7, 0.),
        (1.2, 1.3),
        (0.75, 2.6),
        (-0.75, 2.6),
        (-1.2, 1.3),
    ]
    .map(|(u, h)| side.point(u, y + h, 0.12));
    face(s.m.part([150, 52, 40]), &robe, out);
    let halo = ring(0., y + 3.3, 0.85, 0.125);
    face(s.m.part([178, 142, 84]), &halo, out);
    let head = ring(0., y + 3.2, 0.5, 0.13);
    face(s.m.part([206, 170, 126]), &head, out);
}

/// A Buddha facing `yaw`, standing or seated.
fn buddha(s: &mut Site, c: Colour, at: Vec3, yaw: f32, high: f32, seated: bool) {
    let st = Stand::new(at, yaw, high);
    let n = s.steps(12, 7, 0);
    let b = s.m.part(c);
    let robe: &[(Vec3, f32, f32)] = if seated {
        &[
            (Vec3::new(0.04, 0., 0.), 0.36, 0.26),
            (Vec3::new(0.05, 0.12, 0.), 0.38, 0.28),
            (Vec3::new(0., 0.24, 0.), 0.2, 0.14),
            (Vec3::new(0., 0.5, 0.), 0.22, 0.12),
            (Vec3::new(0., 0.62, 0.), 0.14, 0.09),
            (Vec3::new(0., 0.67, 0.), 0.06, 0.06),
        ]
    } else {
        &[
            (Vec3::new(0., 0., 0.), 0.13, 0.1),
            (Vec3::new(0., 0.3, 0.), 0.15, 0.1),
            (Vec3::new(0., 0.6, 0.), 0.13, 0.08),
            (Vec3::new(0., 0.76, 0.), 0.14, 0.075),
            (Vec3::new(0., 0.82, 0.), 0.09, 0.05),
            (Vec3::new(0., 0.85, 0.), 0.035, 0.035),
        ]
    };
    tube(b, &st, robe, n);
    let (y, k) = if seated { (0.66, 1.5) } else { (0.845, 0.9) };
    let head = [
        (0., 0.4),
        (0.03, 0.75),
        (0.07, 0.85),
        (0.11, 0.75),
        (0.135, 0.45),
        (0.165, 0.32),
        (0.185, 0.08),
    ]
    .map(|(up, r)| (v(0.005, y + up * k, 0.), 0.062 * r * k, 0.066 * r * k));
    tube(b, &st, &head, n);
    let arms = if seated {
        [-1., 1.].map(|z| {
            vec![
                v(0., 0.58, 0.2 * z),
                v(0.04, 0.36, 0.28 * z),
                v(0.22, 0.29, 0.08 * z),
            ]
        })
    } else {
        [
            vec![v(0., 0.77, -0.13), v(0.02, 0.6, -0.17), v(0.13, 0.5, -0.15)],
            vec![v(0., 0.77, 0.13), v(0.03, 0.62, 0.18), v(0.14, 0.72, 0.15)],
        ]
    };
    for joints in arms {
        let r = if seated { 0.055 } else { 0.032 };
        limb(b, &st, &joints, &[r, 0.85 * r, 0.6 * r], n);
    }
    let wide = if seated { 0.7 } else { 0.32 };
    s.m.collide(at + Vec3::Y * high / 2., v(wide, 1., wide) * high);
}

/// A case of pots under glass, which is left out.
fn case(s: &mut Site, at: [f32; 4], y: f32, seed: usize) {
    const GLAZES: [Colour; 5] = [
        [126, 150, 132],
        [176, 176, 168],
        [74, 98, 146],
        [150, 70, 54],
        [104, 82, 60],
    ];
    plinth(s, [92, 86, 78], at, y, 0.95);
    let [x0, x1, z0, z1] = at;
    let long = if x1 - x0 > z1 - z0 { Vec3::X } else { Vec3::Z };
    let mid = v((x0 + x1) / 2., y + 0.95, (z0 + z1) / 2.);
    let len = (x1 - x0).max(z1 - z0);
    s.m.collide(mid + Vec3::Y * 0.6, v(x1 - x0, 1.2, z1 - z0));
    if !s.full() {
        return;
    }
    for (k, u) in bays(len - 0.3, 5).enumerate() {
        let h = 0.4 + 0.12 * ((k * 3 + seed) % 5) as f32;
        jar(s, mid + long * u, h, GLAZES[(k * 2 + seed) % 5]);
    }
    for (a, b) in [(x0, z0), (x1, z0), (x0, z1), (x1, z1)] {
        let p = v(a, y + 0.95, b);
        crate::parts::wire(s.m.part(BRONZE), p, p + Vec3::Y * 1.2, 0.015);
    }
}

/// A jar `h` tall.
pub(super) fn jar(s: &mut Site, at: Vec3, h: f32, c: Colour) {
    let shape = [
        (0.16, 0.),
        (0.32, 0.45),
        (0.34, 0.68),
        (0.16, 0.9),
        (0.18, 1.),
    ]
    .map(|(r, y)| (0.9 * r * h, at.y + y * h));
    let n = s.steps(9, 6, 0);
    lathe_sides(s.m.round_part(c), at.xz(), &shape, n, 0.);
}

/// A guardian lion, sitting and looking along `-x`.
fn lion(s: &mut Site, at: Vec3) {
    let st = Stand::new(at, PI, 1.);
    let n = s.steps(8, 5, 0);
    let b = s.m.part(EARTH);
    let body = [
        (v(-0.3, 0.12, 0.), 0.2, 0.14),
        (v(-0.15, 0.3, 0.), 0.22, 0.2),
        (v(0.08, 0.58, 0.), 0.2, 0.18),
        (v(0.16, 0.8, 0.), 0.19, 0.17),
    ];
    tube(b, &st, &body, n);
    let head = [
        (v(0.02, 0.9, 0.), 0.2, 0.19),
        (v(0.2, 0.95, 0.), 0.22, 0.21),
        (v(0.36, 0.9, 0.), 0.14, 0.12),
        (v(0.4, 0.88, 0.), 0.06, 0.05),
    ];
    tube(b, &st, &head, n);
    for z in [-0.14, 0.14] {
        let joints = [v(0.16, 0.62, z), v(0.24, 0.3, z), v(0.26, 0., z)];
        limb(b, &st, &joints, &[0.09, 0.07, 0.08], n);
    }
    s.m.collide(at + Vec3::Y * 0.6, v(1., 1.2, 0.6));
}
